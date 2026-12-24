use std::io::Write;
use std::sync::Arc;
use std::time::{Duration, Instant};

use futures::future::join_all;
use globset::Glob;
use serde::Serialize;
use tokio::sync::Semaphore;

use crate::cli::{ExecArgs, GuestTypeFilter};
use crate::commands::transfer::resolve_qemu_ssh_host;
use crate::config::{resolve_alias, NodeConfig, OutputFormat, ResolvedConfig};
use crate::error::{PvectlError, Result};
use crate::output::style_prefix;
use crate::pve::client::ProxmoxClient;
use crate::pve::models::{GuestInfo, GuestKind};
use crate::pve::{
    resolve_target_with, try_fast_path_guest, MultiNodeCoordinator, TargetResolveOptions,
};
use crate::ssh::{
    run_pct_exec, run_pct_exec_stream, run_pct_exec_stream_with_input, run_pct_exec_with_input,
    run_ssh, run_ssh_stream, run_ssh_stream_with_input, run_ssh_with_input, shell_escape,
    SshOptions,
};

#[derive(Debug, Clone, Serialize)]
pub struct ExecResult {
    pub node: String,
    pub vmid: u64,
    pub name: String,
    pub exit_code: i32,
    pub stdout: String,
    pub stderr: String,
}

/// Resolve the execution timeout: explicit `-t`/`--timeout` wins; otherwise `--stream` defaults to `0` (unbounded).
pub fn resolve_exec_timeout(
    stream: bool,
    configured_timeout_secs: u64,
    explicit_timeout: Option<u64>,
) -> u64 {
    if let Some(t) = explicit_timeout {
        t
    } else if stream {
        0
    } else {
        configured_timeout_secs
    }
}

fn is_valid_env_name(name: &str) -> bool {
    let mut bytes = name.bytes();
    let Some(first) = bytes.next() else {
        return false;
    };
    (first.is_ascii_alphabetic() || first == b'_')
        && bytes.all(|b| b.is_ascii_alphanumeric() || b == b'_')
}

/// Parse repeatable `KEY=VAL` arguments into validated `(key, value)` pairs.
pub fn parse_env_vars(raw: &[String]) -> Result<Vec<(String, String)>> {
    let mut vars = Vec::with_capacity(raw.len());
    for entry in raw {
        let Some((key, val)) = entry.split_once('=') else {
            return Err(PvectlError::InvalidInput(format!(
                "invalid --env '{entry}': expected KEY=VAL"
            )));
        };
        if !is_valid_env_name(key) {
            return Err(PvectlError::InvalidInput(format!(
                "invalid environment variable name '{key}' in --env"
            )));
        }
        vars.push((key.to_string(), val.to_string()));
    }
    Ok(vars)
}

/// Built guest command argv plus optional stdin payload (used for `--script`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GuestCommand {
    pub argv: Vec<String>,
    pub stdin_payload: Option<String>,
}

/// Validate script content (reject NUL bytes) and normalize CRLF (`\r\n`) to LF (`\n`).
pub fn normalize_script_content(script: &str) -> Result<String> {
    if script.contains('\0') {
        return Err(PvectlError::InvalidInput(
            "script cannot contain NUL bytes".to_string(),
        ));
    }
    Ok(script.replace("\r\n", "\n"))
}

fn append_script_cleanup_traps(lines: &mut Vec<String>) {
    lines.push("trap 'rm -f \"$_pvectl_tmp\"' EXIT".to_string());
    lines.push("trap 'rm -f \"$_pvectl_tmp\"; exit 130' INT".to_string());
    lines.push("trap 'rm -f \"$_pvectl_tmp\"; exit 143' TERM".to_string());
    lines.push("trap 'rm -f \"$_pvectl_tmp\"; exit 129' HUP".to_string());
}

fn validate_extra_paths(extra_paths: &[String]) -> Result<()> {
    for p in extra_paths {
        if p.is_empty() {
            return Err(PvectlError::InvalidInput(
                "--path cannot be empty".to_string(),
            ));
        }
        if p.contains('\0') {
            return Err(PvectlError::InvalidInput(
                "--path cannot contain NUL bytes".to_string(),
            ));
        }
    }
    Ok(())
}

fn format_path_prepend(extra_paths: &[String]) -> Option<String> {
    if extra_paths.is_empty() {
        return None;
    }
    let prefix = extra_paths
        .iter()
        .map(|p| shell_escape(p))
        .collect::<Vec<_>>()
        .join(":");
    Some(format!("export PATH={prefix}\"${{PATH:+:$PATH}}\""))
}

fn append_script_exec_lines(
    lines: &mut Vec<String>,
    has_shebang: bool,
    cwd: Option<&str>,
    envs: &[(String, String)],
    extra_paths: &[String],
    redirect_dev_null: bool,
) {
    if let Some(dir) = cwd {
        lines.push(format!("cd -- {} || exit 1", shell_escape(dir)));
    }
    if !envs.is_empty() {
        let assignments: Vec<String> = envs
            .iter()
            .map(|(k, v)| format!("{k}={}", shell_escape(v)))
            .collect();
        lines.push(format!("export {} || exit 1", assignments.join(" ")));
    }
    if let Some(path_export) = format_path_prepend(extra_paths) {
        lines.push(format!("{path_export} || exit 1"));
    }
    let suffix = if redirect_dev_null { " </dev/null" } else { "" };
    if has_shebang {
        lines.push(format!("\"$_pvectl_tmp\" \"$@\"{suffix}"));
    } else {
        lines.push(format!("sh \"$_pvectl_tmp\" \"$@\"{suffix}"));
    }
}

/// Build the remote shell command that stages a script from stdin into a temp file and prints its path.
pub fn build_stage_script_command(has_shebang: bool) -> Vec<String> {
    let mut lines = vec![
        "_pvectl_tmp=$(mktemp /tmp/pvectl-script.XXXXXX) || exit 1".to_string(),
        "cat > \"$_pvectl_tmp\" || { rm -f \"$_pvectl_tmp\"; exit 1; }".to_string(),
    ];
    if has_shebang {
        lines
            .push("chmod 0700 \"$_pvectl_tmp\" || { rm -f \"$_pvectl_tmp\"; exit 1; }".to_string());
    }
    lines.push("printf '%s' \"$_pvectl_tmp\"".to_string());
    vec!["sh".to_string(), "-c".to_string(), lines.join("\n")]
}

fn wrap_shell_argv(script: String, cmd: &[String], login: bool) -> Vec<String> {
    let mut argv = if login {
        vec![
            "sh".to_string(),
            "-c".to_string(),
            "s=$1; shift; if command -v bash >/dev/null 2>&1; then exec bash -lc \"$s\" pvectl \"$@\"; else exec sh -lc \"$s\" pvectl \"$@\"; fi"
                .to_string(),
            "pvectl".to_string(),
            script,
        ]
    } else {
        vec![
            "sh".to_string(),
            "-c".to_string(),
            script,
            "pvectl".to_string(),
        ]
    };
    argv.extend(cmd.iter().cloned());
    argv
}

/// Build the remote shell command that executes an already-staged temp script while inheriting stdin.
pub fn build_staged_script_exec_command(
    remote_path: &str,
    has_shebang: bool,
    cmd: &[String],
    cwd: Option<&str>,
    envs: &[(String, String)],
    extra_paths: &[String],
    login: bool,
) -> Result<Vec<String>> {
    if cwd == Some("") {
        return Err(PvectlError::InvalidInput(
            "--cwd cannot be empty".to_string(),
        ));
    }
    validate_extra_paths(extra_paths)?;
    if remote_path.trim().is_empty() {
        return Err(PvectlError::InvalidInput(
            "staged script path cannot be empty".to_string(),
        ));
    }
    let mut lines = vec![format!("_pvectl_tmp={}", shell_escape(remote_path))];
    append_script_cleanup_traps(&mut lines);
    append_script_exec_lines(&mut lines, has_shebang, cwd, envs, extra_paths, false);

    Ok(wrap_shell_argv(lines.join("\n"), cmd, login))
}

/// Construct the guest command, wrapping in `sh -c` (or login shell when `login` is true) when `--cwd`, `--env`, `--path`, `--script`, or `--login` is used.
pub fn build_guest_command(
    cmd: &[String],
    cwd: Option<&str>,
    envs: &[(String, String)],
    extra_paths: &[String],
    script_content: Option<&str>,
    login: bool,
) -> Result<GuestCommand> {
    if cwd == Some("") {
        return Err(PvectlError::InvalidInput(
            "--cwd cannot be empty".to_string(),
        ));
    }
    validate_extra_paths(extra_paths)?;

    if let Some(raw_script) = script_content {
        let normalized = normalize_script_content(raw_script)?;
        let has_shebang = normalized.starts_with("#!");
        let mut lines =
            vec!["_pvectl_tmp=$(mktemp /tmp/pvectl-script.XXXXXX) || exit 1".to_string()];
        append_script_cleanup_traps(&mut lines);
        lines.push("cat > \"$_pvectl_tmp\" || exit 1".to_string());
        if has_shebang {
            lines.push("chmod 0700 \"$_pvectl_tmp\" || exit 1".to_string());
        }
        append_script_exec_lines(&mut lines, has_shebang, cwd, envs, extra_paths, true);

        return Ok(GuestCommand {
            argv: wrap_shell_argv(lines.join("\n"), cmd, login),
            stdin_payload: Some(normalized),
        });
    }

    if cmd.is_empty() {
        return Err(PvectlError::InvalidInput(
            "specify -- <CMD...> or --script <PATH>".to_string(),
        ));
    }

    if cwd.is_none() && envs.is_empty() && extra_paths.is_empty() && !login {
        return Ok(GuestCommand {
            argv: cmd.to_vec(),
            stdin_payload: None,
        });
    }

    let mut parts = Vec::new();
    if let Some(dir) = cwd {
        parts.push(format!("cd -- {}", shell_escape(dir)));
    }
    if !envs.is_empty() {
        let assignments: Vec<String> = envs
            .iter()
            .map(|(k, v)| format!("{k}={}", shell_escape(v)))
            .collect();
        parts.push(format!("export {}", assignments.join(" ")));
    }
    if let Some(path_export) = format_path_prepend(extra_paths) {
        parts.push(path_export);
    }
    parts.push("exec \"$@\"".to_string());

    Ok(GuestCommand {
        argv: wrap_shell_argv(parts.join(" && "), cmd, login),
        stdin_payload: None,
    })
}

pub async fn run(
    args: ExecArgs,
    cfg: &ResolvedConfig,
    explicit_timeout: Option<u64>,
    out: &mut dyn Write,
) -> Result<()> {
    if !args.all && args.match_glob.is_none() && args.target.is_none() {
        return Err(PvectlError::InvalidInput(
            "specify <TARGET>, --all, or --match <GLOB>".to_string(),
        ));
    }

    let is_fanout = args.all || args.match_glob.is_some();
    if args.stream && is_fanout {
        return Err(PvectlError::InvalidInput(
            "--stream cannot be used with --all or --match".to_string(),
        ));
    }
    if args.stdin && is_fanout {
        return Err(PvectlError::InvalidInput(
            "--stdin cannot be used with --all or --match".to_string(),
        ));
    }
    if args.fuzzy && is_fanout {
        return Err(PvectlError::InvalidInput(
            "--fuzzy cannot be used with --all or --match".to_string(),
        ));
    }
    if args.stream && cfg.output == OutputFormat::Json {
        return Err(PvectlError::InvalidInput(
            "--stream cannot be used with --output json".to_string(),
        ));
    }

    let envs = parse_env_vars(&args.env)?;
    let script_content = args
        .script
        .as_ref()
        .map(|path| {
            std::fs::read_to_string(path).map_err(|e| {
                PvectlError::InvalidInput(format!(
                    "failed reading script '{}': {e}",
                    path.display()
                ))
            })
        })
        .transpose()?;
    let mut effective_cmd = build_guest_command(
        &args.cmd,
        args.cwd.as_deref(),
        &envs,
        &args.path,
        script_content.as_deref(),
        args.login,
    )?;

    let coord = MultiNodeCoordinator::from_config(cfg);
    let node_filter = cfg.default_node.as_deref();
    let guest_kind = args.guest_type.map(GuestTypeFilter::into_guest_kind);

    let targets: Vec<GuestInfo> = if is_fanout {
        let (all_guests, warnings, _) = coord
            .list_guests_cached(cfg, node_filter, guest_kind)
            .await?;
        for warn in warnings {
            eprintln!("warning: {warn}");
        }
        let matcher = args
            .match_glob
            .as_deref()
            .map(|pat| {
                Glob::new(pat)
                    .map(|g| g.compile_matcher())
                    .map_err(|e| PvectlError::InvalidInput(format!("invalid glob '{pat}': {e}")))
            })
            .transpose()?;

        all_guests
            .into_iter()
            .filter(|g| {
                if args.running && !g.status.eq_ignore_ascii_case("running") {
                    return false;
                }
                if let Some(ref m) = matcher {
                    if !m.is_match(&g.name) {
                        return false;
                    }
                }
                true
            })
            .collect()
    } else {
        let t = args.target.as_deref().unwrap_or_default();
        let (effective_node, effective_target) = resolve_alias(&cfg.aliases, t, node_filter)?;
        let fast_path = match guest_kind {
            Some(kind) if !args.running => {
                try_fast_path_guest(cfg, effective_node, effective_target, kind)?
            }
            _ => None,
        };
        if let Some((guest, _)) = fast_path {
            vec![guest]
        } else {
            let (all_guests, warnings, from_cache) = coord
                .list_guests_cached(cfg, effective_node, guest_kind)
                .await?;
            for warn in warnings {
                eprintln!("warning: {warn}");
            }
            let opts = TargetResolveOptions {
                running_only: args.running,
                fuzzy: args.fuzzy,
                kind: guest_kind,
            };
            let guest =
                match resolve_target_with(effective_target, effective_node, &all_guests, opts) {
                    Ok(g) => g,
                    Err(PvectlError::NotFound { .. }) if from_cache => {
                        let (fresh_guests, fresh_warnings) = coord
                            .list_guests_by_kind(cfg, effective_node, guest_kind)
                            .await?;
                        for warn in fresh_warnings {
                            eprintln!("warning: {warn}");
                        }
                        resolve_target_with(effective_target, effective_node, &fresh_guests, opts)?
                    }
                    Err(err) => return Err(err),
                };
            vec![guest]
        }
    };

    if targets.is_empty() {
        return Err(PvectlError::NotFound {
            target: "matching guests".to_string(),
        });
    }

    let timeout_secs = resolve_exec_timeout(args.stream, cfg.timeout_secs, explicit_timeout);
    let global_insecure = cfg.insecure;
    let ssh_opts = SshOptions::from_config(cfg, timeout_secs, args.stdin);

    if args.stdin {
        if let Some(normalized) = effective_cmd.stdin_payload.take() {
            let guest = &targets[0];
            let node_cfg = cfg
                .nodes
                .iter()
                .find(|n| n.name == guest.node)
                .ok_or_else(|| PvectlError::NotFound {
                    target: guest.node.clone(),
                })?;
            let has_shebang = normalized.starts_with("#!");
            let remote_tmp = stage_script_on_guest(
                guest,
                node_cfg,
                &normalized,
                has_shebang,
                timeout_secs,
                global_insecure,
                &ssh_opts,
            )
            .await?;
            let staged_argv = build_staged_script_exec_command(
                &remote_tmp,
                has_shebang,
                &args.cmd,
                args.cwd.as_deref(),
                &envs,
                &args.path,
                args.login,
            )?;
            effective_cmd = GuestCommand {
                argv: staged_argv,
                stdin_payload: None,
            };
        }
    }

    if args.stream {
        let guest = &targets[0];
        let node_cfg = cfg
            .nodes
            .iter()
            .find(|n| n.name == guest.node)
            .ok_or_else(|| PvectlError::NotFound {
                target: guest.node.clone(),
            })?;
        let exit_code = exec_on_guest_stream(
            guest,
            node_cfg,
            &effective_cmd.argv,
            effective_cmd.stdin_payload.as_deref(),
            timeout_secs,
            global_insecure,
            &ssh_opts,
            out,
        )
        .await?;
        if exit_code != 0 {
            return Err(PvectlError::ExecFailed {
                exit_code,
                message: format!("{}/{} exited with {}", guest.node, guest.name, exit_code),
            });
        }
        return Ok(());
    }

    let sem = Arc::new(Semaphore::new(cfg.concurrency.max(1)));
    let cmd = effective_cmd.argv;
    let stdin_payload = effective_cmd.stdin_payload;

    let futures = targets.into_iter().map(|guest| {
        let sem = Arc::clone(&sem);
        let cmd = cmd.clone();
        let stdin_payload = stdin_payload.clone();
        let ssh_opts = ssh_opts.clone();
        let node_cfg = cfg.nodes.iter().find(|n| n.name == guest.node).cloned();
        async move {
            let _permit = sem
                .acquire()
                .await
                .map_err(|e| PvectlError::Other(e.to_string()))?;
            let node_cfg = node_cfg.ok_or_else(|| PvectlError::NotFound {
                target: guest.node.clone(),
            })?;
            exec_on_guest(
                &guest,
                &node_cfg,
                &cmd,
                stdin_payload.as_deref(),
                timeout_secs,
                global_insecure,
                &ssh_opts,
            )
            .await
        }
    });

    let results: Vec<ExecResult> = join_all(futures)
        .await
        .into_iter()
        .collect::<Result<Vec<_>>>()?;

    render_exec_results(&results, cfg.output, is_fanout, out)?;

    if is_fanout {
        let failed = results.iter().filter(|r| r.exit_code != 0).count();
        if failed > 0 {
            return Err(PvectlError::ExecFailed {
                exit_code: 1,
                message: format!("{failed} of {} target(s) failed", results.len()),
            });
        }
    } else if let Some(first) = results.first() {
        if first.exit_code != 0 {
            return Err(PvectlError::ExecFailed {
                exit_code: first.exit_code,
                message: format!(
                    "{}/{} exited with {}",
                    first.node, first.name, first.exit_code
                ),
            });
        }
    }

    Ok(())
}

fn single_node_client(
    node_cfg: &NodeConfig,
    timeout_secs: u64,
    global_insecure: bool,
) -> Result<ProxmoxClient> {
    let coord_cfg = crate::config::ResolvedConfig {
        output: OutputFormat::Json,
        concurrency: 1,
        timeout_secs,
        insecure: global_insecure,
        logs_since: crate::config::DEFAULT_LOGS_SINCE.to_string(),
        ssh_control_master: crate::config::DEFAULT_SSH_CONTROL_MASTER,
        ssh_control_persist: crate::config::DEFAULT_SSH_CONTROL_PERSIST_SECS,
        guest_cache_ttl: crate::config::DEFAULT_GUEST_CACHE_TTL_SECS,
        default_node: None,
        default_token_id: None,
        lxc_defaults: Default::default(),
        nodes: vec![node_cfg.clone()],
        aliases: Default::default(),
        loaded_paths: vec![],
    };
    let coord = MultiNodeCoordinator::from_config(&coord_cfg);
    coord.client_for_node(node_cfg)
}

fn resolve_agent_exit_code(status: &crate::pve::models::AgentExecStatus) -> i32 {
    status
        .exitcode
        .or_else(|| status.signal.map(|sig| 128 + sig))
        .unwrap_or(0)
}

async fn poll_qemu_agent_exec(
    client: &ProxmoxClient,
    guest: &GuestInfo,
    pid: i64,
    timeout_secs: u64,
) -> Result<ExecResult> {
    let deadline = (timeout_secs > 0).then(|| Instant::now() + Duration::from_secs(timeout_secs));
    let mut poll_ms = 50u64;
    loop {
        let status = client
            .agent_exec_status(&guest.node, guest.vmid, pid)
            .await?;
        if status.exited != 0 {
            return Ok(ExecResult {
                node: guest.node.clone(),
                vmid: guest.vmid,
                name: guest.name.clone(),
                exit_code: resolve_agent_exit_code(&status),
                stdout: status.out_data.unwrap_or_default(),
                stderr: status.err_data.unwrap_or_default(),
            });
        }
        if deadline.is_some_and(|d| Instant::now() >= d) {
            return Err(PvectlError::Timeout {
                secs: timeout_secs,
                context: format!(
                    "waiting for qemu-guest-agent exec on {}/{}",
                    guest.node, guest.vmid
                ),
            });
        }
        tokio::time::sleep(Duration::from_millis(poll_ms)).await;
        poll_ms = (poll_ms * 2).min(200);
    }
}

async fn resolve_qemu_ssh_target(
    guest: &GuestInfo,
    node_cfg: &NodeConfig,
    timeout_secs: u64,
    global_insecure: bool,
) -> String {
    match single_node_client(node_cfg, timeout_secs, global_insecure) {
        Ok(client) => resolve_qemu_ssh_host(guest, &client).await,
        Err(_) => guest.name.clone(),
    }
}

async fn stage_script_on_guest(
    guest: &GuestInfo,
    node_cfg: &NodeConfig,
    normalized_script: &str,
    has_shebang: bool,
    timeout_secs: u64,
    global_insecure: bool,
    ssh_opts: &SshOptions,
) -> Result<String> {
    let stage_cmd = build_stage_script_command(has_shebang);
    let stage_opts = SshOptions {
        inherit_stdin: false,
        ..ssh_opts.clone()
    };
    let output = match guest.kind {
        GuestKind::Lxc => {
            run_pct_exec_with_input(
                node_cfg.effective_ssh_host(),
                guest.vmid,
                &stage_cmd,
                normalized_script.as_bytes(),
                &stage_opts,
            )
            .await?
        }
        GuestKind::Qemu => {
            let ssh_host =
                resolve_qemu_ssh_target(guest, node_cfg, timeout_secs, global_insecure).await;
            run_ssh_with_input(
                &ssh_host,
                &stage_cmd,
                normalized_script.as_bytes(),
                &stage_opts,
            )
            .await?
        }
    };
    if output.exit_code != 0 {
        return Err(PvectlError::ExecFailed {
            exit_code: output.exit_code,
            message: if output.stderr.trim().is_empty() {
                format!(
                    "failed staging script on {}/{} (exit {})",
                    guest.node, guest.name, output.exit_code
                )
            } else {
                output.stderr.trim().to_string()
            },
        });
    }
    let path = output.stdout.trim().to_string();
    if path.is_empty() {
        return Err(PvectlError::Other(format!(
            "failed staging script on {}/{}: empty temp path",
            guest.node, guest.name
        )));
    }
    Ok(path)
}

#[allow(clippy::too_many_arguments)]
async fn exec_on_guest_stream(
    guest: &GuestInfo,
    node_cfg: &NodeConfig,
    cmd: &[String],
    stdin_payload: Option<&str>,
    timeout_secs: u64,
    global_insecure: bool,
    ssh_opts: &SshOptions,
    out: &mut dyn Write,
) -> Result<i32> {
    match guest.kind {
        GuestKind::Lxc => match stdin_payload {
            Some(payload) => {
                run_pct_exec_stream_with_input(
                    node_cfg.effective_ssh_host(),
                    guest.vmid,
                    cmd,
                    payload.as_bytes(),
                    ssh_opts,
                )
                .await
            }
            None => {
                run_pct_exec_stream(node_cfg.effective_ssh_host(), guest.vmid, cmd, ssh_opts).await
            }
        },
        GuestKind::Qemu => {
            if ssh_opts.inherit_stdin {
                let ssh_host =
                    resolve_qemu_ssh_target(guest, node_cfg, timeout_secs, global_insecure).await;
                return run_ssh_stream(&ssh_host, cmd, ssh_opts).await;
            }
            let client = single_node_client(node_cfg, timeout_secs, global_insecure)?;
            match client
                .agent_exec_with_input(&guest.node, guest.vmid, cmd, stdin_payload)
                .await
            {
                Ok(started) => {
                    let result =
                        poll_qemu_agent_exec(&client, guest, started.pid, timeout_secs).await?;
                    write!(out, "{}", result.stdout)?;
                    out.flush()?;
                    if !result.stderr.is_empty() {
                        eprint!("{}", result.stderr);
                    }
                    Ok(result.exit_code)
                }
                Err(_) => {
                    // Fallback to SSH directly to guest IP/hostname when QEMU guest-agent is unavailable.
                    let ssh_host = resolve_qemu_ssh_host(guest, &client).await;
                    match stdin_payload {
                        Some(payload) => {
                            run_ssh_stream_with_input(&ssh_host, cmd, payload.as_bytes(), ssh_opts)
                                .await
                        }
                        None => run_ssh_stream(&ssh_host, cmd, ssh_opts).await,
                    }
                }
            }
        }
    }
}

async fn exec_on_guest(
    guest: &GuestInfo,
    node_cfg: &NodeConfig,
    cmd: &[String],
    stdin_payload: Option<&str>,
    timeout_secs: u64,
    global_insecure: bool,
    ssh_opts: &SshOptions,
) -> Result<ExecResult> {
    match guest.kind {
        GuestKind::Lxc => {
            let output = match stdin_payload {
                Some(payload) => {
                    run_pct_exec_with_input(
                        node_cfg.effective_ssh_host(),
                        guest.vmid,
                        cmd,
                        payload.as_bytes(),
                        ssh_opts,
                    )
                    .await?
                }
                None => {
                    run_pct_exec(node_cfg.effective_ssh_host(), guest.vmid, cmd, ssh_opts).await?
                }
            };
            Ok(ExecResult {
                node: guest.node.clone(),
                vmid: guest.vmid,
                name: guest.name.clone(),
                exit_code: output.exit_code,
                stdout: output.stdout,
                stderr: output.stderr,
            })
        }
        GuestKind::Qemu => {
            if ssh_opts.inherit_stdin {
                let ssh_host =
                    resolve_qemu_ssh_target(guest, node_cfg, timeout_secs, global_insecure).await;
                let output = run_ssh(&ssh_host, cmd, ssh_opts).await?;
                return Ok(ExecResult {
                    node: guest.node.clone(),
                    vmid: guest.vmid,
                    name: guest.name.clone(),
                    exit_code: output.exit_code,
                    stdout: output.stdout,
                    stderr: output.stderr,
                });
            }
            let client = single_node_client(node_cfg, timeout_secs, global_insecure)?;

            match client
                .agent_exec_with_input(&guest.node, guest.vmid, cmd, stdin_payload)
                .await
            {
                Ok(started) => {
                    poll_qemu_agent_exec(&client, guest, started.pid, timeout_secs).await
                }
                Err(_) => {
                    // Fallback to SSH directly to guest IP/hostname when QEMU guest-agent is unavailable.
                    let ssh_host = resolve_qemu_ssh_host(guest, &client).await;
                    let output = match stdin_payload {
                        Some(payload) => {
                            run_ssh_with_input(&ssh_host, cmd, payload.as_bytes(), ssh_opts).await?
                        }
                        None => run_ssh(&ssh_host, cmd, ssh_opts).await?,
                    };
                    Ok(ExecResult {
                        node: guest.node.clone(),
                        vmid: guest.vmid,
                        name: guest.name.clone(),
                        exit_code: output.exit_code,
                        stdout: output.stdout,
                        stderr: output.stderr,
                    })
                }
            }
        }
    }
}

fn render_exec_results(
    results: &[ExecResult],
    format: OutputFormat,
    is_fanout: bool,
    out: &mut dyn Write,
) -> Result<()> {
    match format {
        OutputFormat::Json => {
            if is_fanout {
                serde_json::to_writer_pretty(&mut *out, results)?;
            } else if let Some(first) = results.first() {
                serde_json::to_writer_pretty(&mut *out, first)?;
            }
            writeln!(out)?;
        }
        OutputFormat::Plain | OutputFormat::Table => {
            if !is_fanout && results.len() == 1 {
                let r = &results[0];
                write!(out, "{}", r.stdout)?;
                out.flush()?;
                if !r.stderr.is_empty() {
                    eprint!("{}", r.stderr);
                }
                return Ok(());
            }
            for r in results {
                let tag = format!("[{}/{}]", r.node, r.name);
                let header = if format == OutputFormat::Table {
                    style_prefix(&tag, r.exit_code == 0)
                } else {
                    tag
                };
                if r.stdout.is_empty() && r.stderr.is_empty() {
                    writeln!(out, "{header} (exit {})", r.exit_code)?;
                } else {
                    for line in r.stdout.lines() {
                        writeln!(out, "{header} {line}")?;
                    }
                    for line in r.stderr.lines() {
                        eprintln!("{header} stderr: {line}");
                    }
                }
            }
        }
    }
    out.flush()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_resolve_exec_timeout_precedence() {
        assert_eq!(resolve_exec_timeout(false, 30, None), 30);
        assert_eq!(resolve_exec_timeout(false, 30, Some(15)), 15);
        assert_eq!(resolve_exec_timeout(false, 30, Some(0)), 0);
        assert_eq!(resolve_exec_timeout(true, 30, None), 0);
        assert_eq!(resolve_exec_timeout(true, 30, Some(45)), 45);
        assert_eq!(resolve_exec_timeout(true, 30, Some(0)), 0);
        assert_eq!(resolve_exec_timeout(true, 0, None), 0);
    }

    #[test]
    fn test_parse_env_vars_valid_and_invalid() {
        let parsed = parse_env_vars(&[
            "FOO=bar".into(),
            "TOKEN=a=b=c".into(),
            "EMPTY=".into(),
            "_X1=hello world".into(),
        ])
        .unwrap();
        assert_eq!(
            parsed,
            vec![
                ("FOO".into(), "bar".into()),
                ("TOKEN".into(), "a=b=c".into()),
                ("EMPTY".into(), "".into()),
                ("_X1".into(), "hello world".into()),
            ]
        );

        for bad in ["NOEQ", "=val", "1BAD=x", "A-B=x", ""] {
            assert!(
                parse_env_vars(&[bad.to_string()]).is_err(),
                "expected error for '{bad}'"
            );
        }
    }

    #[test]
    fn test_build_guest_command_variants() {
        // Passthrough when no cwd/env/path/script/login
        let plain =
            build_guest_command(&["uname".into(), "-a".into()], None, &[], &[], None, false)
                .unwrap();
        assert_eq!(
            plain,
            GuestCommand {
                argv: vec!["uname".into(), "-a".into()],
                stdin_payload: None,
            }
        );

        // --login wraps plain command in login shell (bash -lc with sh -lc fallback)
        let login_plain =
            build_guest_command(&["which".into(), "foo".into()], None, &[], &[], None, true)
                .unwrap();
        assert_eq!(&login_plain.argv[..2], &["sh", "-c"]);
        assert!(login_plain.argv[2].contains("exec bash -lc"));
        assert!(login_plain.argv[2].contains("exec sh -lc"));
        assert_eq!(login_plain.argv[3], "pvectl");
        assert_eq!(login_plain.argv[4], "exec \"$@\"");
        assert_eq!(&login_plain.argv[5..], &["which", "foo"]);
        assert_eq!(login_plain.stdin_payload, None);

        // --cwd only
        let cwd_only =
            build_guest_command(&["ls".into()], Some("/opt/my app"), &[], &[], None, false)
                .unwrap();
        assert_eq!(
            cwd_only,
            GuestCommand {
                argv: vec![
                    "sh".into(),
                    "-c".into(),
                    "cd -- '/opt/my app' && exec \"$@\"".into(),
                    "pvectl".into(),
                    "ls".into(),
                ],
                stdin_payload: None,
            }
        );

        // --env only
        let envs = vec![("FOO".into(), "bar baz".into())];
        let env_only = build_guest_command(&["env".into()], None, &envs, &[], None, false).unwrap();
        assert_eq!(
            env_only,
            GuestCommand {
                argv: vec![
                    "sh".into(),
                    "-c".into(),
                    "export FOO='bar baz' && exec \"$@\"".into(),
                    "pvectl".into(),
                    "env".into(),
                ],
                stdin_payload: None,
            }
        );

        // --path only (single and multiple, with spaces/quotes)
        let single_path = vec!["/root/.cargo/bin".to_string()];
        let path_only =
            build_guest_command(&["cargo".into()], None, &[], &single_path, None, false).unwrap();
        assert_eq!(
            path_only,
            GuestCommand {
                argv: vec![
                    "sh".into(),
                    "-c".into(),
                    "export PATH=/root/.cargo/bin\"${PATH:+:$PATH}\" && exec \"$@\"".into(),
                    "pvectl".into(),
                    "cargo".into(),
                ],
                stdin_payload: None,
            }
        );
        let multi_path = vec!["/opt/my bin's".to_string(), "/root/.cargo/bin".to_string()];
        let paths_multi =
            build_guest_command(&["cargo".into()], None, &[], &multi_path, None, false).unwrap();
        assert_eq!(
            paths_multi.argv[2],
            "export PATH='/opt/my bin'\"'\"'s':/root/.cargo/bin\"${PATH:+:$PATH}\" && exec \"$@\""
        );

        // --cwd + --env combined
        let both =
            build_guest_command(&["pwd".into()], Some("/srv"), &envs, &[], None, false).unwrap();
        assert_eq!(
            both,
            GuestCommand {
                argv: vec![
                    "sh".into(),
                    "-c".into(),
                    "cd -- /srv && export FOO='bar baz' && exec \"$@\"".into(),
                    "pvectl".into(),
                    "pwd".into(),
                ],
                stdin_payload: None,
            }
        );

        // --login + --cwd + --env + --path executes inside login shell after profile load
        let login_both = build_guest_command(
            &["pwd".into()],
            Some("/srv"),
            &envs,
            &single_path,
            None,
            true,
        )
        .unwrap();
        assert_eq!(
            login_both.argv[4],
            "cd -- /srv && export FOO='bar baz' && export PATH=/root/.cargo/bin\"${PATH:+:$PATH}\" && exec \"$@\""
        );
        assert_eq!(&login_both.argv[5..], &["pwd"]);

        // --script without shebang uses stdin_payload + cat > temp + sh
        let script_plain = build_guest_command(
            &["arg1".into()],
            Some("/tmp"),
            &envs,
            &[],
            Some("echo \"$1\""),
            false,
        )
        .unwrap();
        assert_eq!(&script_plain.argv[..2], &["sh", "-c"]);
        assert_eq!(&script_plain.argv[3..], &["pvectl", "arg1"]);
        assert!(script_plain.argv[2].contains("cat > \"$_pvectl_tmp\" || exit 1"));
        assert!(script_plain.argv[2].contains("sh \"$_pvectl_tmp\" \"$@\" </dev/null"));
        assert!(!script_plain.argv[2].contains("chmod 0700"));
        assert!(!script_plain.argv[2].contains("echo \"$1\""));
        assert_eq!(script_plain.stdin_payload.as_deref(), Some("echo \"$1\""));

        // --script with --login wraps script runner in login shell
        let script_login =
            build_guest_command(&["arg1".into()], None, &[], &[], Some("echo \"$1\""), true)
                .unwrap();
        assert!(script_login.argv[2].contains("exec bash -lc"));
        assert!(script_login.argv[4].contains("cat > \"$_pvectl_tmp\" || exit 1"));
        assert_eq!(&script_login.argv[5..], &["arg1"]);

        // --script with CRLF shebang normalizes CRLF, uses chmod + direct exec, keeps body out of argv
        let script_shebang =
            build_guest_command(&[], None, &[], &[], Some("#!/bin/sh\r\necho hi\r\n"), false)
                .unwrap();
        assert!(script_shebang.argv[2].contains("chmod 0700 \"$_pvectl_tmp\" || exit 1"));
        assert!(script_shebang.argv[2].contains("\"$_pvectl_tmp\" \"$@\" </dev/null"));
        assert!(!script_shebang.argv[2].contains("exec \"$_pvectl_tmp\""));
        assert!(!script_shebang.argv[2].contains("echo hi"));
        assert_eq!(
            script_shebang.stdin_payload.as_deref(),
            Some("#!/bin/sh\necho hi\n")
        );

        // Staged script with --login and --path wraps in login shell
        let staged_login = build_staged_script_exec_command(
            "/tmp/pvectl-script.abc",
            true,
            &["x".into()],
            None,
            &[],
            &single_path,
            true,
        )
        .unwrap();
        assert!(staged_login[2].contains("exec bash -lc"));
        assert!(staged_login[4].contains("_pvectl_tmp=/tmp/pvectl-script.abc"));
        assert!(
            staged_login[4].contains("export PATH=/root/.cargo/bin\"${PATH:+:$PATH}\" || exit 1")
        );
        assert_eq!(&staged_login[5..], &["x"]);

        // Error cases
        assert!(build_guest_command(&["ls".into()], Some(""), &[], &[], None, false).is_err());
        assert!(build_guest_command(&[], None, &[], &[], None, false).is_err());
        assert!(build_guest_command(&[], None, &[], &[], Some("a\0b"), false).is_err());
        assert!(build_guest_command(&["ls".into()], None, &[], &["".into()], None, false).is_err());
        assert!(
            build_guest_command(&["ls".into()], None, &[], &["/a\0b".into()], None, false).is_err()
        );
        assert!(build_staged_script_exec_command(
            "/tmp/pvectl-script.abc",
            true,
            &[],
            None,
            &[],
            &["".into()],
            false,
        )
        .is_err());
    }

    #[cfg(unix)]
    fn run_guest_cmd_with_sh(
        cmd: &GuestCommand,
        extra_stdin: Option<&[u8]>,
    ) -> std::process::Output {
        use std::io::Write;
        use std::process::Stdio;

        let mut proc_cmd = std::process::Command::new(&cmd.argv[0]);
        proc_cmd
            .args(&cmd.argv[1..])
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        let stdin_bytes: Option<Vec<u8>> = cmd
            .stdin_payload
            .as_ref()
            .map(|s| s.as_bytes().to_vec())
            .or_else(|| extra_stdin.map(|b| b.to_vec()));
        if stdin_bytes.is_some() {
            proc_cmd.stdin(Stdio::piped());
        } else {
            proc_cmd.stdin(Stdio::null());
        }
        let mut child = proc_cmd.spawn().unwrap();
        let writer_handle = stdin_bytes.map(|bytes| {
            let mut stdin = child.stdin.take().unwrap();
            std::thread::spawn(move || {
                let _ = stdin.write_all(&bytes);
            })
        });
        let output = child.wait_with_output().unwrap();
        if let Some(handle) = writer_handle {
            handle.join().unwrap();
        }
        output
    }

    #[cfg(unix)]
    #[test]
    fn test_build_guest_command_real_sh_execution() {
        let dir = tempfile::tempdir().unwrap();
        let target_dir = dir.path().join("sub dir'quote");
        std::fs::create_dir_all(&target_dir).unwrap();
        let target_str = target_dir.to_str().unwrap();

        let envs = vec![
            ("MSG".into(), "it's $HOME ok".into()),
            ("K2".into(), "a=b".into()),
        ];

        // 1. --cwd + --env preserves literal values and cwd
        let cmd_built = build_guest_command(
            &[
                "sh".into(),
                "-c".into(),
                "printf '%s|%s|%s' \"$PWD\" \"$MSG\" \"$K2\"".into(),
            ],
            Some(target_str),
            &envs,
            &[],
            None,
            false,
        )
        .unwrap();
        let out = run_guest_cmd_with_sh(&cmd_built, None);
        assert!(out.status.success(), "{:?}", out);
        assert_eq!(
            String::from_utf8_lossy(&out.stdout),
            format!("{target_str}|it's $HOME ok|a=b")
        );

        // 2. Plain --script with args, cwd, env, exit code, and temp cleanup
        let marker = dir.path().join("tmp_path.txt");
        let marker_str = marker.to_str().unwrap();
        let script = format!(
            "printf '%s' \"$0\" > {m}\nprintf '%s|%s|%s' \"$PWD\" \"$MSG\" \"$1\"\nexit 42\n",
            m = shell_escape(marker_str)
        );
        let script_built = build_guest_command(
            &["hello world".into()],
            Some(target_str),
            &envs,
            &[],
            Some(&script),
            false,
        )
        .unwrap();
        let out = run_guest_cmd_with_sh(&script_built, None);
        assert_eq!(out.status.code(), Some(42));
        assert_eq!(
            String::from_utf8_lossy(&out.stdout),
            format!("{target_str}|it's $HOME ok|hello world")
        );
        let tmp_created = std::fs::read_to_string(&marker).unwrap();
        assert!(
            !std::path::Path::new(&tmp_created).exists(),
            "temp script {tmp_created} was not cleaned up"
        );

        // 3. CRLF shebang --script runs cleanly on Linux and cleans up temp file
        let marker2 = dir.path().join("tmp_path2.txt");
        let marker2_str = marker2.to_str().unwrap();
        let shebang_script = format!(
            "#!/bin/sh\r\nprintf '%s' \"$0\" > {m}\r\nprintf '%s' \"$1\"\r\n",
            m = shell_escape(marker2_str)
        );
        let shebang_built = build_guest_command(
            &["pos1".into()],
            None,
            &[],
            &[],
            Some(&shebang_script),
            false,
        )
        .unwrap();
        let out2 = run_guest_cmd_with_sh(&shebang_built, None);
        assert!(out2.status.success(), "{:?}", out2);
        assert_eq!(String::from_utf8_lossy(&out2.stdout), "pos1");
        let tmp_created2 = std::fs::read_to_string(&marker2).unwrap();
        assert!(
            !std::path::Path::new(&tmp_created2).exists(),
            "temp script {tmp_created2} was not cleaned up"
        );

        // 4. Large script (>200 KiB) stays below 1 KiB in argv and executes cleanly
        let padding = "# ".to_string() + &"x".repeat(220 * 1024) + "\n";
        let big_script = format!("#!/bin/sh\n{padding}printf '%s' \"big-$1\"\n");
        let big_built =
            build_guest_command(&["ok".into()], None, &[], &[], Some(&big_script), false).unwrap();
        let total_argv_bytes: usize = big_built.argv.iter().map(String::len).sum();
        assert!(
            total_argv_bytes < 1024,
            "expected small argv, got {total_argv_bytes} bytes"
        );
        let out3 = run_guest_cmd_with_sh(&big_built, None);
        assert!(out3.status.success(), "{:?}", out3);
        assert_eq!(String::from_utf8_lossy(&out3.stdout), "big-ok");

        // 5. Staged script helpers preserve user stdin on execution and clean up temp file
        let marker3 = dir.path().join("tmp_path3.txt");
        let marker3_str = marker3.to_str().unwrap();
        let staged_script = format!(
            "#!/bin/sh\r\nprintf '%s' \"$0\" > {m}\r\ncat\r\n",
            m = shell_escape(marker3_str)
        );
        let normalized_staged = normalize_script_content(&staged_script).unwrap();
        let stage_cmd = GuestCommand {
            argv: build_stage_script_command(true),
            stdin_payload: Some(normalized_staged),
        };
        let stage_out = run_guest_cmd_with_sh(&stage_cmd, None);
        assert!(stage_out.status.success(), "{:?}", stage_out);
        let staged_path = String::from_utf8_lossy(&stage_out.stdout)
            .trim()
            .to_string();
        assert!(!staged_path.is_empty());

        let exec_staged_argv =
            build_staged_script_exec_command(&staged_path, true, &[], None, &[], &[], false)
                .unwrap();
        let exec_staged = GuestCommand {
            argv: exec_staged_argv,
            stdin_payload: None,
        };
        let out4 = run_guest_cmd_with_sh(&exec_staged, Some(b"user-stdin-data"));
        assert!(out4.status.success(), "{:?}", out4);
        assert_eq!(String::from_utf8_lossy(&out4.stdout), "user-stdin-data");
        let tmp_created3 = std::fs::read_to_string(&marker3).unwrap();
        assert!(
            !std::path::Path::new(&tmp_created3).exists(),
            "staged temp script {tmp_created3} was not cleaned up"
        );
    }

    #[cfg(unix)]
    #[test]
    fn test_build_guest_command_login_real_shell() {
        use std::io::Write;
        use std::os::unix::fs::PermissionsExt;
        use std::process::Stdio;

        let dir = tempfile::tempdir().unwrap();
        let home_dir = dir.path().join("home");
        let custom_bin = dir.path().join("custom-bin");
        let work_dir = dir.path().join("work");
        std::fs::create_dir_all(&home_dir).unwrap();
        std::fs::create_dir_all(&custom_bin).unwrap();
        std::fs::create_dir_all(&work_dir).unwrap();

        let tool_path = custom_bin.join("pvectl-login-probe");
        std::fs::write(
            &tool_path,
            "#!/bin/sh\nprintf '%s|%s|%s' \"$PWD\" \"$PROFILE_VAR\" \"$1\"\n",
        )
        .unwrap();
        let mut perms = std::fs::metadata(&tool_path).unwrap().permissions();
        perms.set_mode(0o755);
        std::fs::set_permissions(&tool_path, perms).unwrap();

        let profile_body = format!(
            "export PATH=\"{}:$PATH\"\nexport PROFILE_VAR=from-profile\n",
            custom_bin.display()
        );
        std::fs::write(home_dir.join(".profile"), &profile_body).unwrap();
        std::fs::write(home_dir.join(".bash_profile"), &profile_body).unwrap();

        let run_login = |cmd: &GuestCommand| {
            let mut proc_cmd = std::process::Command::new(&cmd.argv[0]);
            proc_cmd
                .args(&cmd.argv[1..])
                .env("HOME", &home_dir)
                .env("PATH", "/usr/bin:/bin")
                .stdout(Stdio::piped())
                .stderr(Stdio::piped());
            if cmd.stdin_payload.is_some() {
                proc_cmd.stdin(Stdio::piped());
            } else {
                proc_cmd.stdin(Stdio::null());
            }
            let mut child = proc_cmd.spawn().unwrap();
            let writer_handle = cmd.stdin_payload.as_ref().map(|s| {
                let bytes = s.as_bytes().to_vec();
                let mut stdin = child.stdin.take().unwrap();
                std::thread::spawn(move || {
                    let _ = stdin.write_all(&bytes);
                })
            });
            let output = child.wait_with_output().unwrap();
            if let Some(handle) = writer_handle {
                handle.join().unwrap();
            }
            output
        };

        // 1. Plain command finds binary from profile PATH and preserves tricky arg verbatim
        let cmd1 = build_guest_command(
            &["pvectl-login-probe".into(), "it's $var ok".into()],
            None,
            &[],
            &[],
            None,
            true,
        )
        .unwrap();
        let out1 = run_login(&cmd1);
        assert!(out1.status.success(), "{:?}", out1);
        assert!(
            String::from_utf8_lossy(&out1.stdout).ends_with("|from-profile|it's $var ok"),
            "stdout was {:?}",
            String::from_utf8_lossy(&out1.stdout)
        );

        // 2. Explicit --cwd and --env override login profile values
        let envs = vec![("PROFILE_VAR".into(), "from-flag".into())];
        let cmd2 = build_guest_command(
            &["pvectl-login-probe".into(), "arg2".into()],
            Some(work_dir.to_str().unwrap()),
            &envs,
            &[],
            None,
            true,
        )
        .unwrap();
        let out2 = run_login(&cmd2);
        assert!(out2.status.success(), "{:?}", out2);
        assert_eq!(
            String::from_utf8_lossy(&out2.stdout),
            format!("{}|from-flag|arg2", work_dir.display())
        );

        // 3. --script with login=true runs with profile PATH and propagates exit code
        let cmd3 = build_guest_command(
            &["script-arg".into()],
            None,
            &[],
            &[],
            Some("pvectl-login-probe \"$1\"\nexit 17\n"),
            true,
        )
        .unwrap();
        let out3 = run_login(&cmd3);
        assert_eq!(out3.status.code(), Some(17));
        assert!(
            String::from_utf8_lossy(&out3.stdout).ends_with("|from-profile|script-arg"),
            "stdout was {:?}",
            String::from_utf8_lossy(&out3.stdout)
        );

        // 4. --login + --path finds BOTH ~/.profile binary and ~/.bashrc-only extra binary
        let extra_bin = dir.path().join("cargo bin's");
        std::fs::create_dir_all(&extra_bin).unwrap();
        let extra_tool = extra_bin.join("pvectl-extra-probe");
        std::fs::write(&extra_tool, "#!/bin/sh\nprintf 'extra:%s' \"$1\"\n").unwrap();
        let mut extra_perms = std::fs::metadata(&extra_tool).unwrap().permissions();
        extra_perms.set_mode(0o755);
        std::fs::set_permissions(&extra_tool, extra_perms).unwrap();
        let extra_paths = vec![extra_bin.to_str().unwrap().to_string()];

        let cmd4 = build_guest_command(
            &[
                "sh".into(),
                "-c".into(),
                "pvectl-login-probe p1 && printf ' ' && pvectl-extra-probe p2".into(),
            ],
            None,
            &[],
            &extra_paths,
            None,
            true,
        )
        .unwrap();
        let out4 = run_login(&cmd4);
        assert!(out4.status.success(), "{:?}", out4);
        let stdout4 = String::from_utf8_lossy(&out4.stdout);
        assert!(
            stdout4.contains("|from-profile|p1 extra:p2"),
            "stdout was {stdout4:?}"
        );

        // 5. --script with --login and --path finds both binaries
        let cmd5 = build_guest_command(
            &["sp2".into()],
            None,
            &[],
            &extra_paths,
            Some("pvectl-login-probe p1\nprintf ' '\npvectl-extra-probe \"$1\"\n"),
            true,
        )
        .unwrap();
        let out5 = run_login(&cmd5);
        assert!(out5.status.success(), "{:?}", out5);
        let stdout5 = String::from_utf8_lossy(&out5.stdout);
        assert!(
            stdout5.contains("|from-profile|p1 extra:sp2"),
            "stdout was {stdout5:?}"
        );

        // 6. Staged script with --login and --path finds extra binary
        let staged_script =
            "#!/bin/sh\npvectl-login-probe p1\nprintf ' '\npvectl-extra-probe \"$1\"\n";
        let stage_cmd = GuestCommand {
            argv: build_stage_script_command(true),
            stdin_payload: Some(staged_script.to_string()),
        };
        let stage_out = run_guest_cmd_with_sh(&stage_cmd, None);
        assert!(stage_out.status.success(), "{:?}", stage_out);
        let staged_path = String::from_utf8_lossy(&stage_out.stdout)
            .trim()
            .to_string();
        let exec_staged = GuestCommand {
            argv: build_staged_script_exec_command(
                &staged_path,
                true,
                &["st2".into()],
                None,
                &[],
                &extra_paths,
                true,
            )
            .unwrap(),
            stdin_payload: None,
        };
        let out6 = run_login(&exec_staged);
        assert!(out6.status.success(), "{:?}", out6);
        let stdout6 = String::from_utf8_lossy(&out6.stdout);
        assert!(
            stdout6.contains("|from-profile|p1 extra:st2"),
            "stdout was {stdout6:?}"
        );
    }

    #[test]
    fn test_resolve_agent_exit_code() {
        use crate::pve::models::AgentExecStatus;

        let ok = AgentExecStatus {
            exited: 1,
            exitcode: Some(0),
            signal: None,
            out_data: None,
            err_data: None,
        };
        assert_eq!(resolve_agent_exit_code(&ok), 0);

        let nonzero = AgentExecStatus {
            exited: 1,
            exitcode: Some(42),
            signal: None,
            out_data: None,
            err_data: None,
        };
        assert_eq!(resolve_agent_exit_code(&nonzero), 42);

        let signaled = AgentExecStatus {
            exited: 1,
            exitcode: None,
            signal: Some(9),
            out_data: None,
            err_data: None,
        };
        assert_eq!(resolve_agent_exit_code(&signaled), 137);

        let missing = AgentExecStatus {
            exited: 1,
            exitcode: None,
            signal: None,
            out_data: None,
            err_data: None,
        };
        assert_eq!(resolve_agent_exit_code(&missing), 0);
    }

    #[test]
    fn test_render_exec_results_single_target_raw_stdout() {
        let res = vec![ExecResult {
            node: "pve04".to_string(),
            vmid: 201,
            name: "omv".to_string(),
            exit_code: 0,
            stdout: "pkg1 1.0\npkg2 2.0".to_string(),
            stderr: String::new(),
        }];

        for fmt in [OutputFormat::Table, OutputFormat::Plain] {
            let mut buf = Vec::new();
            render_exec_results(&res, fmt, false, &mut buf).unwrap();
            assert_eq!(String::from_utf8(buf).unwrap(), "pkg1 1.0\npkg2 2.0");
        }
    }
}
