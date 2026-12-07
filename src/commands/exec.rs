use std::io::Write;
use std::sync::Arc;
use std::time::{Duration, Instant};

use futures::future::join_all;
use globset::Glob;
use serde::Serialize;
use tokio::sync::Semaphore;

use crate::cli::ExecArgs;
use crate::config::{resolve_alias, NodeConfig, OutputFormat, ResolvedConfig};
use crate::error::{PvectlError, Result};
use crate::output::style_prefix;
use crate::pve::client::ProxmoxClient;
use crate::pve::models::{GuestInfo, GuestKind};
use crate::pve::{resolve_target_with, MultiNodeCoordinator, TargetResolveOptions};
use crate::ssh::{
    run_pct_exec, run_pct_exec_stream, run_ssh, run_ssh_stream, shell_escape, SshOptions,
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

/// Construct the guest argv, wrapping in `sh -c` when `--cwd`, `--env`, or `--script` is used.
pub fn build_guest_command(
    cmd: &[String],
    cwd: Option<&str>,
    envs: &[(String, String)],
    script_content: Option<&str>,
) -> Result<Vec<String>> {
    if cwd == Some("") {
        return Err(PvectlError::InvalidInput(
            "--cwd cannot be empty".to_string(),
        ));
    }

    if let Some(script) = script_content {
        if script.contains('\0') {
            return Err(PvectlError::InvalidInput(
                "script cannot contain NUL bytes".to_string(),
            ));
        }

        let has_shebang = script.starts_with("#!");
        let mut lines = vec![
            "_pvectl_tmp=$(mktemp /tmp/pvectl-script.XXXXXX) || exit 1".to_string(),
            "trap 'rm -f \"$_pvectl_tmp\"' EXIT".to_string(),
            "trap 'rm -f \"$_pvectl_tmp\"; exit 130' INT".to_string(),
            "trap 'rm -f \"$_pvectl_tmp\"; exit 143' TERM".to_string(),
            "trap 'rm -f \"$_pvectl_tmp\"; exit 129' HUP".to_string(),
            format!(
                "printf '%s' {} > \"$_pvectl_tmp\" || exit 1",
                shell_escape(script)
            ),
        ];
        if has_shebang {
            lines.push("chmod 0700 \"$_pvectl_tmp\" || exit 1".to_string());
        }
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
        if has_shebang {
            lines.push("\"$_pvectl_tmp\" \"$@\"".to_string());
        } else {
            lines.push("sh \"$_pvectl_tmp\" \"$@\"".to_string());
        }

        let mut argv = vec![
            "sh".to_string(),
            "-c".to_string(),
            lines.join("\n"),
            "pvectl".to_string(),
        ];
        argv.extend(cmd.iter().cloned());
        return Ok(argv);
    }

    if cmd.is_empty() {
        return Err(PvectlError::InvalidInput(
            "specify -- <CMD...> or --script <PATH>".to_string(),
        ));
    }

    if cwd.is_none() && envs.is_empty() {
        return Ok(cmd.to_vec());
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
    parts.push("exec \"$@\"".to_string());

    let mut argv = vec![
        "sh".to_string(),
        "-c".to_string(),
        parts.join(" && "),
        "pvectl".to_string(),
    ];
    argv.extend(cmd.iter().cloned());
    Ok(argv)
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
    let effective_cmd = build_guest_command(
        &args.cmd,
        args.cwd.as_deref(),
        &envs,
        script_content.as_deref(),
    )?;

    let coord = MultiNodeCoordinator::from_config(cfg);
    let node_filter = cfg.default_node.as_deref();
    let (effective_node, effective_target) = if is_fanout {
        (node_filter, None)
    } else {
        let t = args.target.as_deref().unwrap_or_default();
        let (n, tgt) = resolve_alias(&cfg.aliases, t, node_filter)?;
        (n, Some(tgt))
    };
    let (all_guests, warnings) = coord.list_guests(cfg, effective_node).await?;
    for warn in warnings {
        eprintln!("warning: {warn}");
    }

    let targets: Vec<GuestInfo> = if is_fanout {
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
        vec![resolve_target_with(
            effective_target.unwrap_or_default(),
            effective_node,
            &all_guests,
            TargetResolveOptions {
                running_only: args.running,
                fuzzy: args.fuzzy,
                kind: None,
            },
        )?]
    };

    if targets.is_empty() {
        return Err(PvectlError::NotFound {
            target: "matching guests".to_string(),
        });
    }

    let timeout_secs = resolve_exec_timeout(args.stream, cfg.timeout_secs, explicit_timeout);
    let global_insecure = cfg.insecure;
    let ssh_opts = SshOptions::from_config(cfg, timeout_secs, args.stdin);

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
            &effective_cmd,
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
    let cmd = effective_cmd;

    let futures = targets.into_iter().map(|guest| {
        let sem = Arc::clone(&sem);
        let cmd = cmd.clone();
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
        default_node: None,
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

async fn exec_on_guest_stream(
    guest: &GuestInfo,
    node_cfg: &NodeConfig,
    cmd: &[String],
    timeout_secs: u64,
    global_insecure: bool,
    ssh_opts: &SshOptions,
    out: &mut dyn Write,
) -> Result<i32> {
    match guest.kind {
        GuestKind::Lxc => {
            run_pct_exec_stream(node_cfg.effective_ssh_host(), guest.vmid, cmd, ssh_opts).await
        }
        GuestKind::Qemu => {
            if ssh_opts.inherit_stdin {
                return run_ssh_stream(&guest.name, cmd, ssh_opts).await;
            }
            let client = single_node_client(node_cfg, timeout_secs, global_insecure)?;
            match client.agent_exec(&guest.node, guest.vmid, cmd).await {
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
                    // Fallback to SSH directly to guest hostname when QEMU guest-agent is unavailable.
                    run_ssh_stream(&guest.name, cmd, ssh_opts).await
                }
            }
        }
    }
}

async fn exec_on_guest(
    guest: &GuestInfo,
    node_cfg: &NodeConfig,
    cmd: &[String],
    timeout_secs: u64,
    global_insecure: bool,
    ssh_opts: &SshOptions,
) -> Result<ExecResult> {
    match guest.kind {
        GuestKind::Lxc => {
            let output =
                run_pct_exec(node_cfg.effective_ssh_host(), guest.vmid, cmd, ssh_opts).await?;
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
                let output = run_ssh(&guest.name, cmd, ssh_opts).await?;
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

            match client.agent_exec(&guest.node, guest.vmid, cmd).await {
                Ok(started) => {
                    poll_qemu_agent_exec(&client, guest, started.pid, timeout_secs).await
                }
                Err(_) => {
                    // Fallback to SSH directly to guest hostname when QEMU guest-agent is unavailable.
                    let output = run_ssh(&guest.name, cmd, ssh_opts).await?;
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
        // Passthrough when no cwd/env/script
        let plain = build_guest_command(&["uname".into(), "-a".into()], None, &[], None).unwrap();
        assert_eq!(plain, vec!["uname", "-a"]);

        // --cwd only
        let cwd_only = build_guest_command(&["ls".into()], Some("/opt/my app"), &[], None).unwrap();
        assert_eq!(
            cwd_only,
            vec![
                "sh",
                "-c",
                "cd -- '/opt/my app' && exec \"$@\"",
                "pvectl",
                "ls"
            ]
        );

        // --env only
        let envs = vec![("FOO".into(), "bar baz".into())];
        let env_only = build_guest_command(&["env".into()], None, &envs, None).unwrap();
        assert_eq!(
            env_only,
            vec![
                "sh",
                "-c",
                "export FOO='bar baz' && exec \"$@\"",
                "pvectl",
                "env"
            ]
        );

        // --cwd + --env combined
        let both = build_guest_command(&["pwd".into()], Some("/srv"), &envs, None).unwrap();
        assert_eq!(
            both,
            vec![
                "sh",
                "-c",
                "cd -- /srv && export FOO='bar baz' && exec \"$@\"",
                "pvectl",
                "pwd"
            ]
        );

        // --script without shebang uses sh
        let script_plain =
            build_guest_command(&["arg1".into()], Some("/tmp"), &envs, Some("echo \"$1\""))
                .unwrap();
        assert_eq!(&script_plain[..2], &["sh", "-c"]);
        assert_eq!(&script_plain[3..], &["pvectl", "arg1"]);
        assert!(script_plain[2].contains("sh \"$_pvectl_tmp\" \"$@\""));
        assert!(!script_plain[2].contains("chmod 0700"));

        // --script with shebang uses chmod + direct exec (not shell exec)
        let script_shebang =
            build_guest_command(&[], None, &[], Some("#!/bin/sh\necho hi\n")).unwrap();
        assert!(script_shebang[2].contains("chmod 0700 \"$_pvectl_tmp\" || exit 1"));
        assert!(script_shebang[2].contains("\"$_pvectl_tmp\" \"$@\""));
        assert!(!script_shebang[2].contains("exec \"$_pvectl_tmp\""));

        // Error cases
        assert!(build_guest_command(&["ls".into()], Some(""), &[], None).is_err());
        assert!(build_guest_command(&[], None, &[], None).is_err());
        assert!(build_guest_command(&[], None, &[], Some("a\0b")).is_err());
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
        let cmd_argv = build_guest_command(
            &[
                "sh".into(),
                "-c".into(),
                "printf '%s|%s|%s' \"$PWD\" \"$MSG\" \"$K2\"".into(),
            ],
            Some(target_str),
            &envs,
            None,
        )
        .unwrap();
        let out = std::process::Command::new(&cmd_argv[0])
            .args(&cmd_argv[1..])
            .output()
            .unwrap();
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
        let script_argv = build_guest_command(
            &["hello world".into()],
            Some(target_str),
            &envs,
            Some(&script),
        )
        .unwrap();
        let out = std::process::Command::new(&script_argv[0])
            .args(&script_argv[1..])
            .output()
            .unwrap();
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

        // 3. Shebang --script cleans up temp file and passes args
        let marker2 = dir.path().join("tmp_path2.txt");
        let marker2_str = marker2.to_str().unwrap();
        let shebang_script = format!(
            "#!/bin/sh\nprintf '%s' \"$0\" > {m}\nprintf '%s' \"$1\"\n",
            m = shell_escape(marker2_str)
        );
        let shebang_argv =
            build_guest_command(&["pos1".into()], None, &[], Some(&shebang_script)).unwrap();
        let out2 = std::process::Command::new(&shebang_argv[0])
            .args(&shebang_argv[1..])
            .output()
            .unwrap();
        assert!(out2.status.success(), "{:?}", out2);
        assert_eq!(String::from_utf8_lossy(&out2.stdout), "pos1");
        let tmp_created2 = std::fs::read_to_string(&marker2).unwrap();
        assert!(
            !std::path::Path::new(&tmp_created2).exists(),
            "temp script {tmp_created2} was not cleaned up"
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
