use std::io::Write;
use std::sync::Arc;

use futures::future::join_all;
use serde::Serialize;
use tokio::sync::Semaphore;

use crate::cli::{
    NodeArgs, NodeCommands, NodeExecArgs, NodePullArgs, NodePushArgs, NodeStatsArgs, NodeUsbArgs,
    RrdTimeframe,
};
use crate::commands::ct::format_rrd_cells;
use crate::commands::exec::{
    build_guest_command, build_stage_script_command, build_staged_script_exec_command,
    parse_env_vars, resolve_exec_timeout, GuestCommand,
};
use crate::commands::transfer::{
    build_qemu_mkdir_remote_cmd, build_qemu_pull_recursive_remote_cmd, build_qemu_pull_remote_cmd,
    build_qemu_push_remote_cmd, extract_tar_to_dir, parse_remote_spec, plan_push,
    resolve_pull_dest, trim_trailing_slashes, PlannedPushFile,
};
use crate::config::{select_nodes, NodeConfig, OutputFormat, ResolvedConfig};
use crate::error::{PvectlError, Result};
use crate::output::{style_prefix, write_output};
use crate::pve::models::{summarize_rrd, RrdDataPoint, RrdSummary, UsbDevice};
use crate::pve::MultiNodeCoordinator;
use crate::ssh::{
    run_ssh, run_ssh_raw, run_ssh_stream, run_ssh_stream_with_input, run_ssh_with_input, SshOptions,
};

#[derive(Debug, Clone, Serialize)]
pub struct NodeExecResult {
    pub node: String,
    pub ssh_host: String,
    pub exit_code: i32,
    pub stdout: String,
    pub stderr: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct NodeTransferResult {
    pub direction: String,
    pub node: String,
    pub ssh_host: String,
    pub local: String,
    pub remote: String,
    pub bytes: usize,
    pub mode: Option<String>,
}

const NODE_TRANSFER_HEADERS: &[&str] = &[
    "DIRECTION",
    "NODE",
    "SSH_HOST",
    "BYTES",
    "MODE",
    "LOCAL",
    "REMOTE",
];

const USB_HEADERS: &[&str] = &["NODE", "BUS:DEV", "ID", "PATH", "SPEED", "DEVICE", "SERIAL"];

/// Dispatch `pvectl node` subcommands.
pub async fn run(
    args: NodeArgs,
    cfg: &ResolvedConfig,
    explicit_timeout: Option<u64>,
    out: &mut dyn Write,
) -> Result<()> {
    match args.command {
        NodeCommands::Exec(exec_args) => run_exec(exec_args, cfg, explicit_timeout, out).await,
        NodeCommands::Push(push_args) => run_push(push_args, cfg, out).await,
        NodeCommands::Pull(pull_args) => run_pull(pull_args, cfg, out).await,
        NodeCommands::Usb(usb_args) => run_usb(usb_args, cfg, out).await,
        NodeCommands::Stats(stats_args) => run_stats(stats_args, cfg, out).await,
    }
}

/// Fan out a node execution closure across `targets` bounded by `concurrency`, preserving target order.
pub async fn fanout_node_exec<F, Fut>(
    targets: Vec<NodeConfig>,
    concurrency: usize,
    runner: F,
) -> Result<Vec<NodeExecResult>>
where
    F: Fn(NodeConfig) -> Fut,
    Fut: std::future::Future<Output = Result<NodeExecResult>>,
{
    let sem = Arc::new(Semaphore::new(concurrency.max(1)));
    let runner = &runner;
    let futures = targets.into_iter().map(|node_cfg| {
        let sem = Arc::clone(&sem);
        async move {
            let _permit = sem
                .acquire()
                .await
                .map_err(|e| PvectlError::Other(e.to_string()))?;
            runner(node_cfg).await
        }
    });

    join_all(futures).await.into_iter().collect()
}

async fn stage_script_on_node(
    node_cfg: &NodeConfig,
    normalized_script: &str,
    has_shebang: bool,
    ssh_opts: &SshOptions,
) -> Result<String> {
    let stage_cmd = build_stage_script_command(has_shebang);
    let stage_opts = SshOptions {
        inherit_stdin: false,
        ..ssh_opts.clone()
    };
    let output = run_ssh_with_input(
        node_cfg.effective_ssh_host(),
        &stage_cmd,
        normalized_script.as_bytes(),
        &stage_opts,
    )
    .await?;
    if output.exit_code != 0 {
        return Err(PvectlError::ExecFailed {
            exit_code: output.exit_code,
            message: if output.stderr.trim().is_empty() {
                format!(
                    "failed staging script on {} (exit {})",
                    node_cfg.name, output.exit_code
                )
            } else {
                output.stderr.trim().to_string()
            },
        });
    }
    let path = output.stdout.trim().to_string();
    if path.is_empty() {
        return Err(PvectlError::Other(format!(
            "failed staging script on {}: empty temp path",
            node_cfg.name
        )));
    }
    Ok(path)
}

async fn run_exec(
    args: NodeExecArgs,
    cfg: &ResolvedConfig,
    explicit_timeout: Option<u64>,
    out: &mut dyn Write,
) -> Result<()> {
    if args.stream && cfg.output == OutputFormat::Json {
        return Err(PvectlError::InvalidInput(
            "--stream cannot be used with --output json".to_string(),
        ));
    }
    if args.stream && args.all {
        return Err(PvectlError::InvalidInput(
            "--stream cannot be used with --all".to_string(),
        ));
    }
    if args.stdin && args.all {
        return Err(PvectlError::InvalidInput(
            "--stdin cannot be used with --all".to_string(),
        ));
    }
    if args.all && args.node.is_some() {
        return Err(PvectlError::InvalidInput(
            "cannot specify both <NODE> and --all".to_string(),
        ));
    }
    if args.all && cfg.default_node.is_some() {
        return Err(PvectlError::InvalidInput(
            "cannot specify both --node and --all".to_string(),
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
        script_content.as_deref(),
    )?;

    let targets: Vec<NodeConfig> = if args.all {
        select_nodes(cfg, None)?.into_iter().cloned().collect()
    } else {
        let name = args
            .node
            .as_deref()
            .or(cfg.default_node.as_deref())
            .ok_or_else(|| PvectlError::InvalidInput("specify <NODE> or --all".to_string()))?;
        select_nodes(cfg, Some(name))?
            .into_iter()
            .cloned()
            .collect()
    };

    let timeout_secs = resolve_exec_timeout(args.stream, cfg.timeout_secs, explicit_timeout);
    let ssh_opts = SshOptions::from_config(cfg, timeout_secs, args.stdin);

    if args.stdin {
        if let Some(normalized) = effective_cmd.stdin_payload.take() {
            let has_shebang = normalized.starts_with("#!");
            let remote_tmp =
                stage_script_on_node(&targets[0], &normalized, has_shebang, &ssh_opts).await?;
            let staged_argv = build_staged_script_exec_command(
                &remote_tmp,
                has_shebang,
                &args.cmd,
                args.cwd.as_deref(),
                &envs,
            )?;
            effective_cmd = GuestCommand {
                argv: staged_argv,
                stdin_payload: None,
            };
        }
    }

    if args.stream {
        let node_cfg = &targets[0];
        let ssh_host = node_cfg.effective_ssh_host();
        let exit_code = match effective_cmd.stdin_payload.as_deref() {
            Some(payload) => {
                run_ssh_stream_with_input(
                    ssh_host,
                    &effective_cmd.argv,
                    payload.as_bytes(),
                    &ssh_opts,
                )
                .await?
            }
            None => run_ssh_stream(ssh_host, &effective_cmd.argv, &ssh_opts).await?,
        };
        if exit_code != 0 {
            return Err(PvectlError::ExecFailed {
                exit_code,
                message: format!("{} exited with {}", node_cfg.name, exit_code),
            });
        }
        return Ok(());
    }

    let is_fanout = args.all;
    let cmd = effective_cmd.argv;
    let stdin_payload = effective_cmd.stdin_payload;
    let results = fanout_node_exec(targets, cfg.concurrency, |node_cfg| {
        let cmd = cmd.clone();
        let stdin_payload = stdin_payload.clone();
        let ssh_opts = ssh_opts.clone();
        async move {
            let ssh_host = node_cfg.effective_ssh_host().to_string();
            let output = match stdin_payload.as_deref() {
                Some(payload) => {
                    run_ssh_with_input(&ssh_host, &cmd, payload.as_bytes(), &ssh_opts).await?
                }
                None => run_ssh(&ssh_host, &cmd, &ssh_opts).await?,
            };
            Ok(NodeExecResult {
                node: node_cfg.name,
                ssh_host,
                exit_code: output.exit_code,
                stdout: output.stdout,
                stderr: output.stderr,
            })
        }
    })
    .await?;

    render_node_exec_results(&results, cfg.output, is_fanout, out)?;

    if is_fanout {
        let failed = results.iter().filter(|r| r.exit_code != 0).count();
        if failed > 0 {
            return Err(PvectlError::ExecFailed {
                exit_code: 1,
                message: format!("{failed} of {} node(s) failed", results.len()),
            });
        }
    } else if let Some(first) = results.first() {
        if first.exit_code != 0 {
            return Err(PvectlError::ExecFailed {
                exit_code: first.exit_code,
                message: format!("{} exited with {}", first.node, first.exit_code),
            });
        }
    }

    Ok(())
}

fn check_node_ssh_exit(exit_code: i32, stderr: &str, action: &str, node: &str) -> Result<()> {
    if exit_code == 0 {
        return Ok(());
    }
    let msg = if stderr.trim().is_empty() {
        format!("{action} {node} exited with {exit_code}")
    } else {
        stderr.trim().to_string()
    };
    Err(PvectlError::ExecFailed {
        exit_code,
        message: msg,
    })
}

async fn push_node_files(
    node_cfg: &NodeConfig,
    files: &[(PlannedPushFile, Vec<u8>)],
    remote_dirs: &[String],
    is_batch: bool,
    mkdir: bool,
    ssh_opts: &SshOptions,
) -> Result<Vec<NodeTransferResult>> {
    let ssh_host = node_cfg.effective_ssh_host();
    if is_batch && !remote_dirs.is_empty() {
        for chunk in remote_dirs.chunks(100) {
            let cmd = build_qemu_mkdir_remote_cmd(chunk);
            let mkdir_out = run_ssh(ssh_host, &cmd, ssh_opts).await?;
            check_node_ssh_exit(
                mkdir_out.exit_code,
                &mkdir_out.stderr,
                "mkdir on",
                &node_cfg.name,
            )?;
        }
    }

    let mut results = Vec::with_capacity(files.len());
    for (file, payload) in files {
        let remote_cmd =
            build_qemu_push_remote_cmd(&file.remote_path, file.mode.as_deref(), !is_batch && mkdir);
        let output = run_ssh_with_input(ssh_host, &remote_cmd, payload, ssh_opts).await?;
        check_node_ssh_exit(output.exit_code, &output.stderr, "push to", &node_cfg.name)?;
        results.push(NodeTransferResult {
            direction: "push".to_string(),
            node: node_cfg.name.clone(),
            ssh_host: ssh_host.to_string(),
            local: file.local.display().to_string(),
            remote: format!("{}:{}", node_cfg.name, file.remote_path),
            bytes: payload.len(),
            mode: file.mode.clone(),
        });
    }
    Ok(results)
}

async fn run_push(args: NodePushArgs, cfg: &ResolvedConfig, out: &mut dyn Write) -> Result<()> {
    let (sources, remote_spec) = args.split_sources_and_remote()?;
    let (targets, remote_path): (Vec<NodeConfig>, &str) = if args.all {
        if cfg.default_node.is_some() {
            return Err(PvectlError::InvalidInput(
                "cannot specify both --node and --all".to_string(),
            ));
        }
        if remote_spec.trim().is_empty() {
            return Err(PvectlError::InvalidInput(
                "remote path cannot be empty".to_string(),
            ));
        }
        if !remote_spec.starts_with('/') && remote_spec.contains(':') {
            return Err(PvectlError::InvalidInput(
                "with --all, specify a remote path without a <node>: prefix".to_string(),
            ));
        }
        let selected = select_nodes(cfg, None)?.into_iter().cloned().collect();
        (selected, remote_spec)
    } else {
        let (node_name, rp) = parse_remote_spec(remote_spec)?;
        let selected = select_nodes(cfg, Some(node_name))?
            .into_iter()
            .cloned()
            .collect();
        (selected, rp)
    };

    let plan = plan_push(
        sources,
        remote_path,
        args.mode.as_deref(),
        args.recursive,
        args.mkdir,
    )?;

    let mut prepared = Vec::with_capacity(plan.files.len());
    for file in plan.files {
        let payload = std::fs::read(&file.local)?;
        prepared.push((file, payload));
    }
    let prepared = Arc::new(prepared);
    let remote_dirs = Arc::new(plan.remote_dirs);
    let ssh_opts = SshOptions::from_config(cfg, cfg.timeout_secs, false);

    let sem = Arc::new(Semaphore::new(cfg.concurrency.max(1)));
    let futures = targets.into_iter().map(|node_cfg| {
        let sem = Arc::clone(&sem);
        let prepared = Arc::clone(&prepared);
        let remote_dirs = Arc::clone(&remote_dirs);
        let ssh_opts = ssh_opts.clone();
        let is_batch = plan.is_batch;
        let mkdir = args.mkdir;
        async move {
            let _permit = sem
                .acquire()
                .await
                .map_err(|e| PvectlError::Other(e.to_string()))?;
            push_node_files(
                &node_cfg,
                &prepared,
                &remote_dirs,
                is_batch,
                mkdir,
                &ssh_opts,
            )
            .await
        }
    });

    let all_results: Vec<NodeTransferResult> = join_all(futures)
        .await
        .into_iter()
        .collect::<Result<Vec<_>>>()?
        .into_iter()
        .flatten()
        .collect();

    if !plan.is_batch && !args.all {
        if let Some(first) = all_results.first() {
            return render_node_transfer_result(first, cfg.output, out);
        }
    }
    render_node_transfer_results(&all_results, cfg.output, out)
}

async fn run_pull(args: NodePullArgs, cfg: &ResolvedConfig, out: &mut dyn Write) -> Result<()> {
    let (node_name, remote_path) = parse_remote_spec(&args.remote)?;
    let ssh_opts = SshOptions::from_config(cfg, cfg.timeout_secs, false);

    if args.recursive {
        if args.local.exists() && !args.local.is_dir() {
            return Err(PvectlError::InvalidInput(format!(
                "local destination '{}' exists and is not a directory",
                args.local.display()
            )));
        }
        let node_cfg = select_nodes(cfg, Some(node_name))?[0];
        let ssh_host = node_cfg.effective_ssh_host();
        let remote_cmd = build_qemu_pull_recursive_remote_cmd(remote_path);
        let raw = run_ssh_raw(ssh_host, &remote_cmd, &ssh_opts).await?;
        check_node_ssh_exit(raw.exit_code, &raw.stderr, "pull from", &node_cfg.name)?;

        let extracted = extract_tar_to_dir(
            &raw.stdout,
            &args.local,
            node_name,
            trim_trailing_slashes(remote_path),
            &node_cfg.name,
            0,
            &node_cfg.name,
        )?;
        let results: Vec<NodeTransferResult> = extracted
            .into_iter()
            .map(|r| NodeTransferResult {
                direction: r.direction,
                node: r.node,
                ssh_host: ssh_host.to_string(),
                local: r.local,
                remote: r.remote,
                bytes: r.bytes,
                mode: r.mode,
            })
            .collect();
        return render_node_transfer_results(&results, cfg.output, out);
    }

    let dest_path = resolve_pull_dest(&args.local, remote_path)?;
    let node_cfg = select_nodes(cfg, Some(node_name))?[0];
    let ssh_host = node_cfg.effective_ssh_host();
    let remote_cmd = build_qemu_pull_remote_cmd(remote_path);
    let raw = run_ssh_raw(ssh_host, &remote_cmd, &ssh_opts).await?;
    check_node_ssh_exit(raw.exit_code, &raw.stderr, "pull from", &node_cfg.name)?;

    std::fs::write(&dest_path, &raw.stdout)?;
    let result = NodeTransferResult {
        direction: "pull".to_string(),
        node: node_cfg.name.clone(),
        ssh_host: ssh_host.to_string(),
        local: dest_path.display().to_string(),
        remote: args.remote,
        bytes: raw.stdout.len(),
        mode: None,
    };
    render_node_transfer_result(&result, cfg.output, out)
}

async fn run_usb(args: NodeUsbArgs, cfg: &ResolvedConfig, out: &mut dyn Write) -> Result<()> {
    let node_filter = args.node.as_deref().or(cfg.default_node.as_deref());
    let nodes = select_nodes(cfg, node_filter)?;
    let coord = MultiNodeCoordinator::from_config(cfg);
    let sem = Arc::new(Semaphore::new(cfg.concurrency.max(1)));

    let futures = nodes.into_iter().map(|node_cfg| {
        let sem = Arc::clone(&sem);
        let node_cfg = node_cfg.clone();
        let coord = &coord;
        async move {
            let _permit = sem.acquire().await.ok();
            let client = coord.client_for_node(&node_cfg)?;
            client.get_usb_devices(&node_cfg.name).await
        }
    });

    let results = join_all(futures).await;
    let mut devices = Vec::new();
    let mut errors = Vec::new();
    let mut succeeded: usize = 0;

    for res in results {
        match res {
            Ok(entries) => {
                succeeded += 1;
                devices.extend(entries);
            }
            Err(e) => errors.push(e),
        }
    }

    if succeeded == 0 && !errors.is_empty() {
        return Err(errors.remove(0));
    }
    for err in errors {
        eprintln!("warning: {err}");
    }

    sort_usb_devices(&mut devices);
    render_usb_devices(&devices, cfg.output, out)
}

async fn run_stats(args: NodeStatsArgs, cfg: &ResolvedConfig, out: &mut dyn Write) -> Result<()> {
    let node_filter = args.node.as_deref().or(cfg.default_node.as_deref());
    let nodes = select_nodes(cfg, node_filter)?;
    let coord = MultiNodeCoordinator::from_config(cfg);
    let sem = Arc::new(Semaphore::new(cfg.concurrency.max(1)));
    let timeframe = args.timeframe;

    let futures = nodes.into_iter().map(|node_cfg| {
        let sem = Arc::clone(&sem);
        let node_cfg = node_cfg.clone();
        let coord = &coord;
        async move {
            let _permit = sem.acquire().await.ok();
            let client = coord.client_for_node(&node_cfg)?;
            let points = client
                .get_node_rrddata(&node_cfg.name, timeframe.as_str())
                .await?;
            Ok::<_, PvectlError>((node_cfg.name, points))
        }
    });

    #[derive(Serialize)]
    struct NodeStatsResult {
        node: String,
        timeframe: RrdTimeframe,
        summary: RrdSummary,
        points: Vec<RrdDataPoint>,
    }

    let mut stats = Vec::new();
    let mut errors = Vec::new();
    let mut succeeded = 0usize;

    for res in join_all(futures).await {
        match res {
            Ok((node, points)) => {
                succeeded += 1;
                let summary = summarize_rrd(&points);
                stats.push(NodeStatsResult {
                    node,
                    timeframe,
                    summary,
                    points,
                });
            }
            Err(e) => errors.push(e),
        }
    }

    if succeeded == 0 && !errors.is_empty() {
        return Err(errors.remove(0));
    }
    for err in errors {
        eprintln!("warning: {err}");
    }

    stats.sort_by(|a, b| a.node.cmp(&b.node));

    let rows: Vec<Vec<String>> = stats
        .iter()
        .map(|s| {
            let cells = format_rrd_cells(&s.summary);
            vec![
                s.node.clone(),
                s.timeframe.as_str().to_string(),
                cells.cpu,
                cells.cpu_avg_max,
                cells.mem,
                cells.load,
                cells.net_io,
            ]
        })
        .collect();

    write_output(
        out,
        cfg.output,
        &[
            "NODE",
            "TIMEFRAME",
            "CPU%",
            "CPU AVG/MAX",
            "MEM",
            "LOAD",
            "NET IN/OUT",
        ],
        rows,
        &stats,
    )
}

fn sort_usb_devices(devices: &mut [UsbDevice]) {
    devices.sort_by(|a, b| {
        a.node
            .cmp(&b.node)
            .then_with(|| a.busnum.cmp(&b.busnum))
            .then_with(|| a.devnum.cmp(&b.devnum))
            .then_with(|| a.vendid.cmp(&b.vendid))
            .then_with(|| a.prodid.cmp(&b.prodid))
    });
}

fn opt_text(val: Option<&str>) -> String {
    val.map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("-")
        .to_string()
}

fn usb_device_row(dev: &UsbDevice) -> Vec<String> {
    vec![
        dev.node.clone(),
        dev.bus_dev(),
        dev.usb_id(),
        opt_text(dev.usbpath.as_deref()),
        opt_text(dev.speed.as_deref()),
        dev.display_device(),
        opt_text(dev.serial.as_deref()),
    ]
}

fn render_usb_devices(
    devices: &[UsbDevice],
    format: OutputFormat,
    out: &mut dyn Write,
) -> Result<()> {
    let rows: Vec<Vec<String>> = devices.iter().map(usb_device_row).collect();
    write_output(out, format, USB_HEADERS, rows, &devices)
}

fn node_transfer_row(result: &NodeTransferResult) -> Vec<String> {
    vec![
        result.direction.clone(),
        result.node.clone(),
        result.ssh_host.clone(),
        result.bytes.to_string(),
        result.mode.clone().unwrap_or_else(|| "-".to_string()),
        result.local.clone(),
        result.remote.clone(),
    ]
}

fn render_node_transfer_result(
    result: &NodeTransferResult,
    format: OutputFormat,
    out: &mut dyn Write,
) -> Result<()> {
    write_output(
        out,
        format,
        NODE_TRANSFER_HEADERS,
        vec![node_transfer_row(result)],
        result,
    )
}

fn render_node_transfer_results(
    results: &[NodeTransferResult],
    format: OutputFormat,
    out: &mut dyn Write,
) -> Result<()> {
    let rows = results.iter().map(node_transfer_row).collect();
    write_output(out, format, NODE_TRANSFER_HEADERS, rows, &results)
}

fn render_node_exec_results(
    results: &[NodeExecResult],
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
                if !r.stderr.is_empty() {
                    eprint!("{}", r.stderr);
                }
                return Ok(());
            }
            for r in results {
                let tag = format!("[{}]", r.node);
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
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::time::Duration;

    use super::*;

    fn node_cfg(name: &str) -> NodeConfig {
        NodeConfig {
            name: name.to_string(),
            api_url: format!("https://{name}.lan:8006"),
            ssh_host: Some(format!("root@{name}.lan")),
            token_id: None,
            token_env: Some("PVECTL_TEST_TOK".to_string()),
            token_cmd: None,
            keyring_user: None,
            mac: None,
            broadcast: None,
            wol_relay: None,
            insecure: Some(true),
        }
    }

    #[test]
    fn test_render_node_exec_result() {
        let res = NodeExecResult {
            node: "pve01".to_string(),
            ssh_host: "root@pve01.lan".to_string(),
            exit_code: 0,
            stdout: "Bus 002 Device 003: ID 0bc2:ab31\n".to_string(),
            stderr: "warn line\n".to_string(),
        };

        let mut json_out = Vec::new();
        render_node_exec_results(
            std::slice::from_ref(&res),
            OutputFormat::Json,
            false,
            &mut json_out,
        )
        .unwrap();
        let parsed: serde_json::Value = serde_json::from_slice(&json_out).unwrap();
        assert_eq!(parsed["node"], "pve01");
        assert_eq!(parsed["ssh_host"], "root@pve01.lan");
        assert_eq!(parsed["exit_code"], 0);
        assert_eq!(parsed["stdout"], "Bus 002 Device 003: ID 0bc2:ab31\n");
        assert_eq!(parsed["stderr"], "warn line\n");

        let mut plain_out = Vec::new();
        render_node_exec_results(
            std::slice::from_ref(&res),
            OutputFormat::Plain,
            false,
            &mut plain_out,
        )
        .unwrap();
        assert_eq!(
            String::from_utf8(plain_out).unwrap(),
            "Bus 002 Device 003: ID 0bc2:ab31\n"
        );

        let mut table_out = Vec::new();
        render_node_exec_results(&[res], OutputFormat::Table, false, &mut table_out).unwrap();
        assert_eq!(
            String::from_utf8(table_out).unwrap(),
            "Bus 002 Device 003: ID 0bc2:ab31\n"
        );
    }

    #[test]
    fn test_render_node_exec_fanout() {
        let results = vec![
            NodeExecResult {
                node: "pve01".to_string(),
                ssh_host: "pve01".to_string(),
                exit_code: 0,
                stdout: "Linux pve01\n".to_string(),
                stderr: String::new(),
            },
            NodeExecResult {
                node: "pve02".to_string(),
                ssh_host: "pve02".to_string(),
                exit_code: 2,
                stdout: String::new(),
                stderr: String::new(),
            },
        ];

        let mut json_out = Vec::new();
        render_node_exec_results(&results, OutputFormat::Json, true, &mut json_out).unwrap();
        let parsed: serde_json::Value = serde_json::from_slice(&json_out).unwrap();
        assert!(parsed.is_array());
        assert_eq!(parsed.as_array().unwrap().len(), 2);
        assert_eq!(parsed[0]["node"], "pve01");
        assert_eq!(parsed[1]["exit_code"], 2);

        let mut plain_out = Vec::new();
        render_node_exec_results(&results, OutputFormat::Plain, true, &mut plain_out).unwrap();
        let plain_str = String::from_utf8(plain_out).unwrap();
        assert_eq!(plain_str, "[pve01] Linux pve01\n[pve02] (exit 2)\n");

        let mut table_out = Vec::new();
        render_node_exec_results(&results, OutputFormat::Table, true, &mut table_out).unwrap();
        let table_str = String::from_utf8(table_out).unwrap();
        assert!(table_str.contains("Linux pve01"));
        assert!(table_str.contains("(exit 2)"));
    }

    #[tokio::test]
    async fn test_fanout_node_exec_respects_concurrency_and_order() {
        let targets = vec![
            node_cfg("pve01"),
            node_cfg("pve02"),
            node_cfg("pve03"),
            node_cfg("pve04"),
        ];
        let in_flight = Arc::new(AtomicUsize::new(0));
        let max_in_flight = Arc::new(AtomicUsize::new(0));

        let results = fanout_node_exec(targets, 2, |cfg| {
            let in_flight = Arc::clone(&in_flight);
            let max_in_flight = Arc::clone(&max_in_flight);
            async move {
                let current = in_flight.fetch_add(1, Ordering::SeqCst) + 1;
                max_in_flight.fetch_max(current, Ordering::SeqCst);
                tokio::time::sleep(Duration::from_millis(20)).await;
                in_flight.fetch_sub(1, Ordering::SeqCst);
                Ok(NodeExecResult {
                    ssh_host: cfg.effective_ssh_host().to_string(),
                    node: cfg.name,
                    exit_code: 0,
                    stdout: "ok\n".to_string(),
                    stderr: String::new(),
                })
            }
        })
        .await
        .unwrap();

        assert!(
            max_in_flight.load(Ordering::SeqCst) <= 2,
            "exceeded concurrency limit: {}",
            max_in_flight.load(Ordering::SeqCst)
        );
        let names: Vec<_> = results.iter().map(|r| r.node.as_str()).collect();
        assert_eq!(names, vec!["pve01", "pve02", "pve03", "pve04"]);
    }

    #[test]
    fn test_usb_sort_and_render() {
        let mut devices = vec![
            UsbDevice {
                node: "pve04".to_string(),
                busnum: Some(2),
                devnum: Some(3),
                vendid: "0bc2".to_string(),
                prodid: "ab31".to_string(),
                manufacturer: Some("Seagate".to_string()),
                product: Some("Backup Plus".to_string()),
                serial: Some(" ".to_string()),
                usbpath: Some("2-1".to_string()),
                speed: Some("5000".to_string()),
                class: Some(0),
                level: Some(1),
                port: Some(1),
            },
            UsbDevice {
                node: "pve01".to_string(),
                busnum: Some(1),
                devnum: Some(1),
                vendid: "1d6b".to_string(),
                prodid: "0002".to_string(),
                manufacturer: None,
                product: Some("xHCI".to_string()),
                serial: None,
                usbpath: None,
                speed: Some("480".to_string()),
                class: None,
                level: None,
                port: None,
            },
        ];
        sort_usb_devices(&mut devices);
        assert_eq!(devices[0].node, "pve01");
        assert_eq!(devices[1].node, "pve04");

        let mut plain_out = Vec::new();
        render_usb_devices(&devices, OutputFormat::Plain, &mut plain_out).unwrap();
        let plain_str = String::from_utf8(plain_out).unwrap();
        assert_eq!(
            plain_str,
            "pve01\t001:001\t1d6b:0002\t-\t480\txHCI\t-\npve04\t002:003\t0bc2:ab31\t2-1\t5000\tSeagate Backup Plus\t-\n"
        );

        let mut json_out = Vec::new();
        render_usb_devices(&devices, OutputFormat::Json, &mut json_out).unwrap();
        let parsed: serde_json::Value = serde_json::from_slice(&json_out).unwrap();
        assert_eq!(parsed.as_array().unwrap().len(), 2);
        assert_eq!(parsed[1]["vendid"], "0bc2");

        let mut table_out = Vec::new();
        render_usb_devices(&devices, OutputFormat::Table, &mut table_out).unwrap();
        let table_str = String::from_utf8(table_out).unwrap();
        assert!(table_str.contains("0bc2:ab31"));
        assert!(table_str.contains("Seagate"));
    }

    #[test]
    fn test_node_transfer_result_rendering() {
        let single = NodeTransferResult {
            direction: "push".to_string(),
            node: "pve01".to_string(),
            ssh_host: "root@pve01.lan".to_string(),
            local: "a.sh".to_string(),
            remote: "pve01:/tmp/a.sh".to_string(),
            bytes: 12,
            mode: Some("0755".to_string()),
        };

        let mut json_out = Vec::new();
        render_node_transfer_result(&single, OutputFormat::Json, &mut json_out).unwrap();
        let parsed: serde_json::Value = serde_json::from_slice(&json_out).unwrap();
        assert_eq!(parsed["node"], "pve01");
        assert_eq!(parsed["bytes"], 12);

        let mut plain_out = Vec::new();
        render_node_transfer_results(
            std::slice::from_ref(&single),
            OutputFormat::Plain,
            &mut plain_out,
        )
        .unwrap();
        assert_eq!(
            String::from_utf8(plain_out).unwrap(),
            "push\tpve01\troot@pve01.lan\t12\t0755\ta.sh\tpve01:/tmp/a.sh\n"
        );

        let mut table_out = Vec::new();
        render_node_transfer_results(&[single], OutputFormat::Table, &mut table_out).unwrap();
        let table_str = String::from_utf8(table_out).unwrap();
        assert!(table_str.contains("DIRECTION"));
        assert!(table_str.contains("pve01:/tmp/a.sh"));
    }
}
