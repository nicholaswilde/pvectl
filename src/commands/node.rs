use std::future::Future;
use std::io::Write;
use std::sync::Arc;

use chrono::{DateTime, Local, NaiveDate, NaiveDateTime, TimeZone};
use futures::future::join_all;
use serde::Serialize;
use serde_json::{Map, Value};
use tokio::sync::Semaphore;

use crate::cli::{
    NodeAptArgs, NodeAptCommands, NodeArgs, NodeCertArgs, NodeCertCommands, NodeCertUploadArgs,
    NodeCommands, NodeDisksArgs, NodeDisksCommands, NodeDisksLsArgs, NodeDisksSmartArgs,
    NodeDisksWipeArgs, NodeDisksZfsArgs, NodeDisksZfsCommands, NodeDisksZfsCreateArgs, NodeDnsArgs,
    NodeDnsCommands, NodeDnsSetArgs, NodeExecArgs, NodeHostsArgs, NodeHostsCommands,
    NodeHostsSetArgs, NodeJournalArgs, NodeNetArgs, NodeNetBondArgs, NodeNetBridgeArgs,
    NodeNetCommands, NodeNetUpdateArgs, NodePciArgs, NodePowerArgs, NodePowerCommands,
    NodePullArgs, NodePushArgs, NodeRepoArgs, NodeRepoCommands, NodeServiceActionArgs,
    NodeServicesArgs, NodeServicesCommands, NodeStatsArgs, NodeSubscriptionArgs,
    NodeSubscriptionCommands, NodeTimeArgs, NodeTimeCommands, NodeUsbArgs, RrdTimeframe,
};
use crate::commands::ct::{format_rrd_cells, parse_config_pairs};
use crate::commands::exec::{
    build_guest_command, build_stage_script_command, build_staged_script_exec_command,
    parse_env_vars, resolve_exec_timeout, GuestCommand,
};
use crate::commands::logs::parse_non_negative_relative_duration;
use crate::commands::transfer::{
    build_qemu_mkdir_remote_cmd, build_qemu_pull_recursive_remote_cmd, build_qemu_pull_remote_cmd,
    build_qemu_push_remote_cmd, extract_tar_to_dir, parse_remote_spec, plan_push,
    resolve_pull_dest, trim_trailing_slashes, PlannedPushFile,
};
use crate::commands::{ensure_all_compatible, require_force, require_force_action};
use crate::config::{select_nodes, NodeConfig, OutputFormat, ResolvedConfig};
use crate::error::{PvectlError, Result};
use crate::output::{format_bytes, format_uptime, style_prefix, style_status, write_output};
use crate::pve::client::ProxmoxClient;
use crate::pve::models::{
    summarize_rrd, AptRepositoriesResponse, AptUpdate, AptVersion, DirectoryStorage, DiskSmart,
    LvmThinPool, LvmVolumeGroup, NodeCertificate, NodeDisk, NodeDns, NodeHosts,
    NodeNetworkInterface, NodeService, NodeSubscription, NodeTime, PciDevice, RrdDataPoint,
    RrdSummary, UsbDevice, ZfsPool,
};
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
        NodeCommands::Pci(pci_args) => run_pci(pci_args, cfg, out).await,
        NodeCommands::Services(svc_args) => run_services(svc_args, cfg, out).await,
        NodeCommands::Apt(apt_args) => run_apt(apt_args, cfg, out).await,
        NodeCommands::Repo(repo_args) => run_repo(repo_args, cfg, out).await,
        NodeCommands::Cert(cert_args) => run_cert(cert_args, cfg, out).await,
        NodeCommands::Subscription(sub_args) => run_subscription(sub_args, cfg, out).await,
        NodeCommands::Net(net_args) => run_net(net_args, cfg, out).await,
        NodeCommands::Stats(stats_args) => run_stats(stats_args, cfg, out).await,
        NodeCommands::Disks(disks_args) => run_disks(disks_args, cfg, out).await,
        NodeCommands::Status { node } => run_status(node.as_deref(), cfg, out).await,
        NodeCommands::Power(power_args) => run_power(power_args, cfg, out).await,
        NodeCommands::Dns(dns_args) => run_dns(dns_args, cfg, out).await,
        NodeCommands::Hosts(hosts_args) => run_hosts(hosts_args, cfg, out).await,
        NodeCommands::Time(time_args) => run_time(time_args, cfg, out).await,
        NodeCommands::Journal(journal_args) => run_journal(journal_args, cfg, out).await,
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
        let name = resolve_node_filter(cfg, args.node.as_deref())?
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
        let effective_node = resolve_node_filter(cfg, Some(node_name))?;
        let selected = select_nodes(cfg, effective_node)?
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
    let effective_node = resolve_node_filter(cfg, Some(node_name))?;
    let ssh_opts = SshOptions::from_config(cfg, cfg.timeout_secs, false);

    if args.recursive {
        if args.local.exists() && !args.local.is_dir() {
            return Err(PvectlError::InvalidInput(format!(
                "local destination '{}' exists and is not a directory",
                args.local.display()
            )));
        }
        let node_cfg = select_nodes(cfg, effective_node)?[0];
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
    let node_cfg = select_nodes(cfg, effective_node)?[0];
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
    let per_node: Vec<Vec<UsbDevice>> =
        fanout_node_api(cfg, args.node.as_deref(), |client, node| async move {
            client.get_usb_devices(&node).await
        })
        .await?;
    let mut devices: Vec<UsbDevice> = per_node.into_iter().flatten().collect();
    sort_usb_devices(&mut devices);
    render_usb_devices(&devices, cfg.output, out)
}

async fn run_stats(args: NodeStatsArgs, cfg: &ResolvedConfig, out: &mut dyn Write) -> Result<()> {
    let node_filter = resolve_node_filter(cfg, args.node.as_deref())?;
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

pub(crate) fn opt_text(val: Option<&str>) -> String {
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

pub(crate) fn insert_extra_json_pairs(
    extra: &[String],
    map: &mut Map<String, Value>,
) -> Result<()> {
    if extra.is_empty() {
        return Ok(());
    }
    for (k, v) in parse_config_pairs(extra)? {
        map.insert(k, Value::String(v));
    }
    Ok(())
}

pub(crate) fn resolve_node_filter<'a>(
    cfg: &'a ResolvedConfig,
    node_arg: Option<&'a str>,
) -> Result<Option<&'a str>> {
    let pos = match node_arg {
        Some(raw) => {
            let trimmed = raw.trim();
            if trimmed.is_empty() {
                return Err(PvectlError::InvalidInput(
                    "node name must not be empty".to_string(),
                ));
            }
            Some(trimmed)
        }
        None => None,
    };
    let flag = cfg
        .default_node
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());
    match (flag, pos) {
        (Some(f), Some(p)) if f != p => Err(PvectlError::InvalidInput(format!(
            "conflicting node targets: -n/--node '{f}' and positional node '{p}'"
        ))),
        (_, Some(p)) => Ok(Some(p)),
        (Some(f), None) => Ok(Some(f)),
        (None, None) => Ok(None),
    }
}

pub(crate) fn resolve_single_node<'a>(
    cfg: &'a ResolvedConfig,
    node_arg: Option<&str>,
) -> Result<(&'a NodeConfig, ProxmoxClient)> {
    let filter = resolve_node_filter(cfg, node_arg)?;
    let nodes = select_nodes(cfg, filter)?;
    let node_cfg = if nodes.len() == 1 {
        nodes[0]
    } else {
        return Err(PvectlError::InvalidInput(
            "multiple nodes configured; specify a node name or pass -n/--node".to_string(),
        ));
    };
    let coord = MultiNodeCoordinator::from_config(cfg);
    let client = coord.client_for_node(node_cfg)?;
    Ok((node_cfg, client))
}

async fn fanout_node_api<T, F, Fut>(
    cfg: &ResolvedConfig,
    node_arg: Option<&str>,
    f: F,
) -> Result<Vec<T>>
where
    F: Fn(ProxmoxClient, String) -> Fut,
    Fut: Future<Output = Result<T>>,
{
    let node_filter = resolve_node_filter(cfg, node_arg)?;
    let nodes = select_nodes(cfg, node_filter)?;
    let coord = MultiNodeCoordinator::from_config(cfg);
    let sem = Arc::new(Semaphore::new(cfg.concurrency.max(1)));

    let futures = nodes.into_iter().map(|node_cfg| {
        let sem = Arc::clone(&sem);
        let node_cfg = node_cfg.clone();
        let coord = &coord;
        let f = &f;
        async move {
            let _permit = sem.acquire().await.ok();
            let client = coord.client_for_node(&node_cfg)?;
            f(client, node_cfg.name).await
        }
    });

    let mut out_items = Vec::new();
    let mut errors = Vec::new();
    let mut succeeded = 0usize;
    for res in join_all(futures).await {
        match res {
            Ok(item) => {
                succeeded += 1;
                out_items.push(item);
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
    Ok(out_items)
}

async fn wait_optional_upid(
    client: &ProxmoxClient,
    node: &str,
    upid: &Value,
    wait: bool,
    timeout_secs: u64,
) -> Result<Option<String>> {
    if !wait {
        return Ok(None);
    }
    if upid.as_str().is_some_and(|s| s.starts_with("UPID:")) {
        let st = client.wait_for_upid_value(node, upid, timeout_secs).await?;
        Ok(Some(st.exitstatus.unwrap_or_else(|| "OK".to_string())))
    } else {
        Ok(None)
    }
}

fn bool_flag_str(val: Option<u8>) -> String {
    match val {
        Some(1) => "yes".to_string(),
        Some(0) => "no".to_string(),
        _ => "-".to_string(),
    }
}

fn format_unix_date(ts: Option<i64>) -> String {
    ts.and_then(|t| DateTime::from_timestamp(t, 0))
        .map(|dt| dt.format("%Y-%m-%d").to_string())
        .unwrap_or_else(|| "-".to_string())
}

async fn run_pci(args: NodePciArgs, cfg: &ResolvedConfig, out: &mut dyn Write) -> Result<()> {
    let per_node: Vec<Vec<PciDevice>> =
        fanout_node_api(cfg, args.node.as_deref(), |client, node| async move {
            client.get_pci_devices(&node).await
        })
        .await?;
    let mut devices: Vec<PciDevice> = per_node.into_iter().flatten().collect();
    devices.sort_by(|a, b| a.node.cmp(&b.node).then_with(|| a.id.cmp(&b.id)));

    let rows: Vec<Vec<String>> = devices
        .iter()
        .map(|d| {
            vec![
                d.node.clone(),
                d.id.clone(),
                opt_text(d.class.as_deref()),
                d.display_vendor(),
                d.display_device(),
                d.iommugroup
                    .map(|g| g.to_string())
                    .unwrap_or_else(|| "-".to_string()),
                bool_flag_str(d.mdev),
            ]
        })
        .collect();

    write_output(
        out,
        cfg.output,
        &["NODE", "ID", "CLASS", "VENDOR", "DEVICE", "IOMMU", "MDEV"],
        rows,
        &devices,
    )
}

async fn run_services(
    args: NodeServicesArgs,
    cfg: &ResolvedConfig,
    out: &mut dyn Write,
) -> Result<()> {
    match args
        .command
        .unwrap_or(NodeServicesCommands::Ls { node: None })
    {
        NodeServicesCommands::Ls { node } => {
            let per_node: Vec<Vec<NodeService>> =
                fanout_node_api(cfg, node.as_deref(), |client, n| async move {
                    client.get_node_services(&n).await
                })
                .await?;
            let mut services: Vec<NodeService> = per_node.into_iter().flatten().collect();
            services.sort_by(|a, b| a.node.cmp(&b.node).then_with(|| a.service.cmp(&b.service)));

            let rows: Vec<Vec<String>> = services
                .iter()
                .map(|s| {
                    let st = if cfg.output == OutputFormat::Table {
                        style_status(&s.state)
                    } else {
                        s.state.clone()
                    };
                    vec![
                        s.node.clone(),
                        s.service.clone(),
                        opt_text(s.name.as_deref()),
                        st,
                        opt_text(s.active_state.as_deref()),
                        opt_text(s.unit_state.as_deref()),
                        opt_text(s.desc.as_deref()),
                    ]
                })
                .collect();

            write_output(
                out,
                cfg.output,
                &[
                    "NODE",
                    "SERVICE",
                    "NAME",
                    "STATE",
                    "ACTIVE",
                    "UNIT",
                    "DESCRIPTION",
                ],
                rows,
                &services,
            )
        }
        NodeServicesCommands::Start(a) => run_service_action(a, "start", cfg, out).await,
        NodeServicesCommands::Stop(a) => run_service_action(a, "stop", cfg, out).await,
        NodeServicesCommands::Restart(a) => run_service_action(a, "restart", cfg, out).await,
        NodeServicesCommands::Reload(a) => run_service_action(a, "reload", cfg, out).await,
    }
}

async fn run_service_action(
    args: NodeServiceActionArgs,
    action: &str,
    cfg: &ResolvedConfig,
    out: &mut dyn Write,
) -> Result<()> {
    let service = args.service.trim();
    if service.is_empty() {
        return Err(PvectlError::InvalidInput(
            "service name must not be empty".to_string(),
        ));
    }
    let (node_cfg, client) = resolve_single_node(cfg, args.node.as_deref())?;
    let upid = client
        .manage_node_service(&node_cfg.name, service, action)
        .await?;
    let task_status =
        wait_optional_upid(&client, &node_cfg.name, &upid, args.wait, cfg.timeout_secs).await?;

    #[derive(Serialize)]
    struct ServiceActionResult {
        node: String,
        service: String,
        action: String,
        upid: Value,
        #[serde(skip_serializing_if = "Option::is_none")]
        task_status: Option<String>,
    }
    let res = ServiceActionResult {
        node: node_cfg.name.clone(),
        service: service.to_string(),
        action: action.to_string(),
        upid,
        task_status,
    };
    let status_col = res
        .task_status
        .clone()
        .unwrap_or_else(|| res.upid.as_str().unwrap_or("-").to_string());
    let rows = vec![vec![
        res.node.clone(),
        res.service.clone(),
        res.action.clone(),
        status_col,
    ]];
    let header = if res.task_status.is_some() {
        "STATUS"
    } else {
        "UPID"
    };
    write_output(
        out,
        cfg.output,
        &["NODE", "SERVICE", "ACTION", header],
        rows,
        &res,
    )
}

async fn run_apt(args: NodeAptArgs, cfg: &ResolvedConfig, out: &mut dyn Write) -> Result<()> {
    match args
        .command
        .unwrap_or(NodeAptCommands::Updates { node: None })
    {
        NodeAptCommands::Updates { node } => {
            let per_node: Vec<Vec<AptUpdate>> =
                fanout_node_api(cfg, node.as_deref(), |client, n| async move {
                    client.get_apt_updates(&n).await
                })
                .await?;
            let mut updates: Vec<AptUpdate> = per_node.into_iter().flatten().collect();
            updates.sort_by(|a, b| a.node.cmp(&b.node).then_with(|| a.package.cmp(&b.package)));
            let rows: Vec<Vec<String>> = updates
                .iter()
                .map(|u| {
                    vec![
                        u.node.clone(),
                        u.package.clone(),
                        opt_text(u.old_version.as_deref()),
                        opt_text(u.version.as_deref()),
                        opt_text(u.priority.as_deref()),
                        opt_text(u.origin.as_deref()),
                    ]
                })
                .collect();
            write_output(
                out,
                cfg.output,
                &["NODE", "PACKAGE", "CURRENT", "NEW", "PRIORITY", "ORIGIN"],
                rows,
                &updates,
            )
        }
        NodeAptCommands::Update { node, notify, wait } => {
            let (node_cfg, client) = resolve_single_node(cfg, node.as_deref())?;
            let upid = client.run_apt_update(&node_cfg.name, notify).await?;
            let task_status =
                wait_optional_upid(&client, &node_cfg.name, &upid, wait, cfg.timeout_secs).await?;

            #[derive(Serialize)]
            struct AptRefreshResult {
                node: String,
                notify: bool,
                upid: Value,
                #[serde(skip_serializing_if = "Option::is_none")]
                task_status: Option<String>,
            }
            let res = AptRefreshResult {
                node: node_cfg.name.clone(),
                notify,
                upid,
                task_status,
            };
            let col = res
                .task_status
                .clone()
                .unwrap_or_else(|| res.upid.as_str().unwrap_or("-").to_string());
            let header = if res.task_status.is_some() {
                "STATUS"
            } else {
                "UPID"
            };
            write_output(
                out,
                cfg.output,
                &["NODE", "ACTION", header],
                vec![vec![res.node.clone(), "apt-update".to_string(), col]],
                &res,
            )
        }
        NodeAptCommands::Versions { node } => {
            let per_node: Vec<Vec<AptVersion>> =
                fanout_node_api(cfg, node.as_deref(), |client, n| async move {
                    client.get_apt_versions(&n).await
                })
                .await?;
            let mut versions: Vec<AptVersion> = per_node.into_iter().flatten().collect();
            versions.sort_by(|a, b| a.node.cmp(&b.node).then_with(|| a.package.cmp(&b.package)));
            let rows: Vec<Vec<String>> = versions
                .iter()
                .map(|v| {
                    vec![
                        v.node.clone(),
                        v.package.clone(),
                        opt_text(v.version.as_deref()),
                        opt_text(v.running_kernel.as_deref()),
                    ]
                })
                .collect();
            write_output(
                out,
                cfg.output,
                &["NODE", "PACKAGE", "VERSION", "KERNEL"],
                rows,
                &versions,
            )
        }
    }
}

async fn run_repo(args: NodeRepoArgs, cfg: &ResolvedConfig, out: &mut dyn Write) -> Result<()> {
    match args.command.unwrap_or(NodeRepoCommands::Ls { node: None }) {
        NodeRepoCommands::Ls { node } => {
            let mut responses: Vec<AptRepositoriesResponse> =
                fanout_node_api(cfg, node.as_deref(), |client, n| async move {
                    client.get_apt_repositories(&n).await
                })
                .await?;
            responses.sort_by(|a, b| a.node.cmp(&b.node));

            let mut rows = Vec::new();
            for resp in &responses {
                for file in &resp.files {
                    for (idx, repo) in file.repositories.iter().enumerate() {
                        let enabled_str = if repo.enabled { "enabled" } else { "disabled" };
                        let enabled_cell = if cfg.output == OutputFormat::Table {
                            style_status(enabled_str)
                        } else {
                            enabled_str.to_string()
                        };
                        rows.push(vec![
                            resp.node.clone(),
                            file.path.clone(),
                            idx.to_string(),
                            enabled_cell,
                            if repo.types.is_empty() {
                                "-".to_string()
                            } else {
                                repo.types.join(" ")
                            },
                            if repo.uris.is_empty() {
                                "-".to_string()
                            } else {
                                repo.uris.join(" ")
                            },
                            if repo.suites.is_empty() {
                                "-".to_string()
                            } else {
                                repo.suites.join(" ")
                            },
                            if repo.components.is_empty() {
                                "-".to_string()
                            } else {
                                repo.components.join(" ")
                            },
                        ]);
                    }
                }
            }
            write_output(
                out,
                cfg.output,
                &[
                    "NODE",
                    "PATH",
                    "IDX",
                    "STATUS",
                    "TYPES",
                    "URIS",
                    "SUITES",
                    "COMPONENTS",
                ],
                rows,
                &responses,
            )
        }
        NodeRepoCommands::Add { handle, node } => {
            let h = handle.trim();
            if h.is_empty() {
                return Err(PvectlError::InvalidInput(
                    "repository handle must not be empty".to_string(),
                ));
            }
            let (node_cfg, client) = resolve_single_node(cfg, node.as_deref())?;
            client.add_apt_repository(&node_cfg.name, h).await?;

            #[derive(Serialize)]
            struct RepoAddResult {
                node: String,
                action: String,
                handle: String,
            }
            let res = RepoAddResult {
                node: node_cfg.name.clone(),
                action: "added".to_string(),
                handle: h.to_string(),
            };
            write_output(
                out,
                cfg.output,
                &["NODE", "ACTION", "HANDLE"],
                vec![vec![
                    res.node.clone(),
                    res.action.clone(),
                    res.handle.clone(),
                ]],
                &res,
            )
        }
        NodeRepoCommands::Enable { path, index, node } => {
            run_repo_toggle(&path, index, true, node.as_deref(), cfg, out).await
        }
        NodeRepoCommands::Disable { path, index, node } => {
            run_repo_toggle(&path, index, false, node.as_deref(), cfg, out).await
        }
    }
}

async fn run_repo_toggle(
    repo_path: &str,
    index: usize,
    enabled: bool,
    node_arg: Option<&str>,
    cfg: &ResolvedConfig,
    out: &mut dyn Write,
) -> Result<()> {
    let trimmed = repo_path.trim();
    if trimmed.is_empty() {
        return Err(PvectlError::InvalidInput(
            "repository file path must not be empty".to_string(),
        ));
    }
    let (node_cfg, client) = resolve_single_node(cfg, node_arg)?;
    client
        .change_apt_repository_state(&node_cfg.name, trimmed, index, enabled)
        .await?;

    #[derive(Serialize)]
    struct RepoToggleResult {
        node: String,
        path: String,
        index: usize,
        enabled: bool,
    }
    let res = RepoToggleResult {
        node: node_cfg.name.clone(),
        path: trimmed.to_string(),
        index,
        enabled,
    };
    let state_str = if enabled { "enabled" } else { "disabled" };
    let state_cell = if cfg.output == OutputFormat::Table {
        style_status(state_str)
    } else {
        state_str.to_string()
    };
    write_output(
        out,
        cfg.output,
        &["NODE", "PATH", "IDX", "STATUS"],
        vec![vec![
            res.node.clone(),
            res.path.clone(),
            res.index.to_string(),
            state_cell,
        ]],
        &res,
    )
}

async fn run_cert(args: NodeCertArgs, cfg: &ResolvedConfig, out: &mut dyn Write) -> Result<()> {
    match args.command.unwrap_or(NodeCertCommands::Ls { node: None }) {
        NodeCertCommands::Ls { node } => {
            let per_node: Vec<Vec<NodeCertificate>> =
                fanout_node_api(cfg, node.as_deref(), |client, n| async move {
                    client.get_node_certificates(&n).await
                })
                .await?;
            let mut certs: Vec<NodeCertificate> = per_node.into_iter().flatten().collect();
            certs.sort_by(|a, b| {
                a.node
                    .cmp(&b.node)
                    .then_with(|| a.filename.cmp(&b.filename))
            });
            let rows: Vec<Vec<String>> = certs
                .iter()
                .map(|c| {
                    vec![
                        c.node.clone(),
                        c.filename.clone(),
                        opt_text(c.subject.as_deref()),
                        opt_text(c.issuer.as_deref()),
                        format_unix_date(c.notafter),
                        if c.san.is_empty() {
                            "-".to_string()
                        } else {
                            c.san.join(", ")
                        },
                    ]
                })
                .collect();
            write_output(
                out,
                cfg.output,
                &["NODE", "FILE", "SUBJECT", "ISSUER", "EXPIRES", "SAN"],
                rows,
                &certs,
            )
        }
        NodeCertCommands::Renew {
            node,
            force,
            order,
            wait,
        } => {
            let (node_cfg, client) = resolve_single_node(cfg, node.as_deref())?;
            let upid = client
                .renew_acme_certificate(&node_cfg.name, force, order)
                .await?;
            let task_status =
                wait_optional_upid(&client, &node_cfg.name, &upid, wait, cfg.timeout_secs).await?;

            #[derive(Serialize)]
            struct CertRenewResult {
                node: String,
                action: String,
                force: bool,
                upid: Value,
                #[serde(skip_serializing_if = "Option::is_none")]
                task_status: Option<String>,
            }
            let res = CertRenewResult {
                node: node_cfg.name.clone(),
                action: if order {
                    "acme-order".to_string()
                } else {
                    "acme-renew".to_string()
                },
                force,
                upid,
                task_status,
            };
            let col = res
                .task_status
                .clone()
                .unwrap_or_else(|| res.upid.as_str().unwrap_or("-").to_string());
            let header = if res.task_status.is_some() {
                "STATUS"
            } else {
                "UPID"
            };
            write_output(
                out,
                cfg.output,
                &["NODE", "ACTION", header],
                vec![vec![res.node.clone(), res.action.clone(), col]],
                &res,
            )
        }
        NodeCertCommands::Upload(u) => run_cert_upload(u, cfg, out).await,
    }
}

async fn run_cert_upload(
    args: NodeCertUploadArgs,
    cfg: &ResolvedConfig,
    out: &mut dyn Write,
) -> Result<()> {
    let certs_pem = std::fs::read_to_string(&args.cert)?;
    if certs_pem.trim().is_empty() {
        return Err(PvectlError::InvalidInput(format!(
            "certificate file '{}' is empty",
            args.cert.display()
        )));
    }
    let key_pem = std::fs::read_to_string(&args.key)?;
    if key_pem.trim().is_empty() {
        return Err(PvectlError::InvalidInput(format!(
            "private key file '{}' is empty",
            args.key.display()
        )));
    }
    let (node_cfg, client) = resolve_single_node(cfg, args.node.as_deref())?;
    client
        .upload_custom_certificate(
            &node_cfg.name,
            &certs_pem,
            &key_pem,
            args.force,
            args.restart,
        )
        .await?;

    #[derive(Serialize)]
    struct CertUploadResult {
        node: String,
        action: String,
        cert_file: String,
        force: bool,
        restart: bool,
    }
    let res = CertUploadResult {
        node: node_cfg.name.clone(),
        action: "uploaded".to_string(),
        cert_file: args.cert.display().to_string(),
        force: args.force,
        restart: args.restart,
    };
    write_output(
        out,
        cfg.output,
        &["NODE", "ACTION", "CERT_FILE", "RESTART"],
        vec![vec![
            res.node.clone(),
            res.action.clone(),
            res.cert_file.clone(),
            res.restart.to_string(),
        ]],
        &res,
    )
}

async fn run_subscription(
    args: NodeSubscriptionArgs,
    cfg: &ResolvedConfig,
    out: &mut dyn Write,
) -> Result<()> {
    match args
        .command
        .unwrap_or(NodeSubscriptionCommands::Get { node: None })
    {
        NodeSubscriptionCommands::Get { node } => {
            let mut subs: Vec<NodeSubscription> =
                fanout_node_api(cfg, node.as_deref(), |client, n| async move {
                    client.get_node_subscription(&n).await
                })
                .await?;
            subs.sort_by(|a, b| a.node.cmp(&b.node));
            let rows: Vec<Vec<String>> = subs
                .iter()
                .map(|s| {
                    let st = if cfg.output == OutputFormat::Table {
                        style_status(&s.status)
                    } else {
                        s.status.clone()
                    };
                    vec![
                        s.node.clone(),
                        st,
                        opt_text(s.productname.as_deref()),
                        opt_text(s.level.as_deref()),
                        opt_text(s.key.as_deref()),
                        opt_text(s.nextduedate.as_deref()),
                    ]
                })
                .collect();
            write_output(
                out,
                cfg.output,
                &["NODE", "STATUS", "PRODUCT", "LEVEL", "KEY", "NEXT DUE"],
                rows,
                &subs,
            )
        }
        NodeSubscriptionCommands::Set { key, node } => {
            let trimmed = key.trim();
            if trimmed.is_empty() {
                return Err(PvectlError::InvalidInput(
                    "subscription key must not be empty".to_string(),
                ));
            }
            let (node_cfg, client) = resolve_single_node(cfg, node.as_deref())?;
            client
                .set_node_subscription(&node_cfg.name, trimmed)
                .await?;

            #[derive(Serialize)]
            struct SubscriptionSetResult {
                node: String,
                action: String,
                key: String,
            }
            let res = SubscriptionSetResult {
                node: node_cfg.name.clone(),
                action: "updated".to_string(),
                key: "***".to_string(),
            };
            write_output(
                out,
                cfg.output,
                &["NODE", "ACTION", "KEY"],
                vec![vec![res.node.clone(), res.action.clone(), res.key.clone()]],
                &res,
            )
        }
        NodeSubscriptionCommands::Update { node, force } => {
            let (node_cfg, client) = resolve_single_node(cfg, node.as_deref())?;
            let result = client
                .update_node_subscription(&node_cfg.name, force)
                .await?;

            #[derive(Serialize)]
            struct SubscriptionUpdateResult {
                node: String,
                action: String,
                force: bool,
                result: Value,
            }
            let res = SubscriptionUpdateResult {
                node: node_cfg.name.clone(),
                action: "refreshed".to_string(),
                force,
                result,
            };
            write_output(
                out,
                cfg.output,
                &["NODE", "ACTION", "FORCE"],
                vec![vec![
                    res.node.clone(),
                    res.action.clone(),
                    res.force.to_string(),
                ]],
                &res,
            )
        }
    }
}

pub(crate) fn build_bridge_payload(args: &NodeNetBridgeArgs) -> Result<Value> {
    let iface = args.iface.trim();
    if iface.is_empty() {
        return Err(PvectlError::InvalidInput(
            "interface name must not be empty".to_string(),
        ));
    }
    let mut map = Map::new();
    map.insert("iface".to_string(), Value::String(iface.to_string()));
    map.insert("type".to_string(), Value::String("bridge".to_string()));
    if let Some(ports) = &args.ports {
        map.insert("bridge_ports".to_string(), Value::String(ports.clone()));
    }
    if let Some(cidr) = &args.cidr {
        map.insert("cidr".to_string(), Value::String(cidr.clone()));
    }
    if let Some(gw) = &args.gateway {
        map.insert("gateway".to_string(), Value::String(gw.clone()));
    }
    if args.vlan_aware {
        map.insert("bridge_vlan_aware".to_string(), Value::from(1));
    }
    if let Some(auto) = args.autostart {
        map.insert("autostart".to_string(), Value::from(u8::from(auto)));
    }
    if let Some(c) = &args.comments {
        map.insert("comments".to_string(), Value::String(c.clone()));
    }
    insert_extra_json_pairs(&args.extra, &mut map)?;
    Ok(Value::Object(map))
}

pub(crate) fn build_bond_payload(args: &NodeNetBondArgs) -> Result<Value> {
    let iface = args.iface.trim();
    if iface.is_empty() {
        return Err(PvectlError::InvalidInput(
            "interface name must not be empty".to_string(),
        ));
    }
    let mut map = Map::new();
    map.insert("iface".to_string(), Value::String(iface.to_string()));
    map.insert("type".to_string(), Value::String("bond".to_string()));
    map.insert(
        "bond_mode".to_string(),
        Value::String(args.mode.trim().to_string()),
    );
    if let Some(slaves) = &args.slaves {
        map.insert("slaves".to_string(), Value::String(slaves.clone()));
    }
    if let Some(policy) = &args.xmit_hash_policy {
        map.insert(
            "bond_xmit_hash_policy".to_string(),
            Value::String(policy.clone()),
        );
    }
    if let Some(cidr) = &args.cidr {
        map.insert("cidr".to_string(), Value::String(cidr.clone()));
    }
    if let Some(gw) = &args.gateway {
        map.insert("gateway".to_string(), Value::String(gw.clone()));
    }
    if let Some(auto) = args.autostart {
        map.insert("autostart".to_string(), Value::from(u8::from(auto)));
    }
    if let Some(c) = &args.comments {
        map.insert("comments".to_string(), Value::String(c.clone()));
    }
    insert_extra_json_pairs(&args.extra, &mut map)?;
    Ok(Value::Object(map))
}

pub(crate) fn build_net_update_payload(args: &NodeNetUpdateArgs) -> Result<Value> {
    let mut map = Map::new();
    map.insert(
        "type".to_string(),
        Value::String(args.iface_type.trim().to_string()),
    );
    if let Some(cidr) = &args.cidr {
        map.insert("cidr".to_string(), Value::String(cidr.clone()));
    }
    if let Some(gw) = &args.gateway {
        map.insert("gateway".to_string(), Value::String(gw.clone()));
    }
    if let Some(ports) = &args.ports {
        map.insert("bridge_ports".to_string(), Value::String(ports.clone()));
    }
    if let Some(slaves) = &args.slaves {
        map.insert("slaves".to_string(), Value::String(slaves.clone()));
    }
    if let Some(auto) = args.autostart {
        map.insert("autostart".to_string(), Value::from(u8::from(auto)));
    }
    if let Some(c) = &args.comments {
        map.insert("comments".to_string(), Value::String(c.clone()));
    }
    if let Some(del) = &args.delete {
        map.insert("delete".to_string(), Value::String(del.clone()));
    }
    insert_extra_json_pairs(&args.extra, &mut map)?;
    Ok(Value::Object(map))
}

async fn run_net(args: NodeNetArgs, cfg: &ResolvedConfig, out: &mut dyn Write) -> Result<()> {
    match args.command.unwrap_or(NodeNetCommands::Ls {
        node: None,
        iface_type: None,
    }) {
        NodeNetCommands::Ls { node, iface_type } => {
            let per_node: Vec<Vec<NodeNetworkInterface>> =
                fanout_node_api(cfg, node.as_deref(), |client, n| {
                    let t = iface_type.clone();
                    async move { client.get_node_network(&n, t.as_deref()).await }
                })
                .await?;
            let mut ifaces: Vec<NodeNetworkInterface> = per_node.into_iter().flatten().collect();
            ifaces.sort_by(|a, b| a.node.cmp(&b.node).then_with(|| a.iface.cmp(&b.iface)));

            let rows: Vec<Vec<String>> = ifaces
                .iter()
                .map(|i| {
                    let cidr_or_addr = i
                        .cidr
                        .as_deref()
                        .or(i.address.as_deref())
                        .map(str::trim)
                        .filter(|s| !s.is_empty())
                        .unwrap_or("-")
                        .to_string();
                    let members = i
                        .bridge_ports
                        .as_deref()
                        .or(i.slaves.as_deref())
                        .map(str::trim)
                        .filter(|s| !s.is_empty())
                        .unwrap_or("-")
                        .to_string();
                    vec![
                        i.node.clone(),
                        i.iface.clone(),
                        i.iface_type.clone(),
                        bool_flag_str(i.active),
                        bool_flag_str(i.autostart),
                        cidr_or_addr,
                        opt_text(i.gateway.as_deref()),
                        members,
                    ]
                })
                .collect();

            write_output(
                out,
                cfg.output,
                &[
                    "NODE",
                    "IFACE",
                    "TYPE",
                    "ACTIVE",
                    "AUTO",
                    "CIDR",
                    "GATEWAY",
                    "PORTS/SLAVES",
                ],
                rows,
                &ifaces,
            )
        }
        NodeNetCommands::Bridge(b) => {
            let payload = build_bridge_payload(&b)?;
            let (node_cfg, client) = resolve_single_node(cfg, b.node.as_deref())?;
            client.create_node_network(&node_cfg.name, &payload).await?;
            render_net_mutation(
                &node_cfg.name,
                &b.iface,
                "created-bridge",
                None,
                cfg.output,
                out,
            )
        }
        NodeNetCommands::Bond(b) => {
            let payload = build_bond_payload(&b)?;
            let (node_cfg, client) = resolve_single_node(cfg, b.node.as_deref())?;
            client.create_node_network(&node_cfg.name, &payload).await?;
            render_net_mutation(
                &node_cfg.name,
                &b.iface,
                "created-bond",
                None,
                cfg.output,
                out,
            )
        }
        NodeNetCommands::Update(u) => {
            let payload = build_net_update_payload(&u)?;
            let (node_cfg, client) = resolve_single_node(cfg, u.node.as_deref())?;
            client
                .update_node_network(&node_cfg.name, u.iface.trim(), &payload)
                .await?;
            render_net_mutation(
                &node_cfg.name,
                u.iface.trim(),
                "updated",
                None,
                cfg.output,
                out,
            )
        }
        NodeNetCommands::Rm { iface, node, force } => {
            require_force(force, "node net rm")?;
            let (node_cfg, client) = resolve_single_node(cfg, node.as_deref())?;
            client
                .delete_node_network(&node_cfg.name, iface.trim())
                .await?;
            render_net_mutation(
                &node_cfg.name,
                iface.trim(),
                "deleted",
                None,
                cfg.output,
                out,
            )
        }
        NodeNetCommands::Apply { node, wait } => {
            let (node_cfg, client) = resolve_single_node(cfg, node.as_deref())?;
            let upid = client.apply_node_network(&node_cfg.name).await?;
            let task_status =
                wait_optional_upid(&client, &node_cfg.name, &upid, wait, cfg.timeout_secs).await?;
            let detail = task_status.or_else(|| upid.as_str().map(ToString::to_string));
            render_net_mutation(&node_cfg.name, "-", "applied", detail, cfg.output, out)
        }
        NodeNetCommands::Revert { node, force } => {
            require_force_action(
                force,
                "node net revert",
                "reverting pending network changes",
            )?;
            let (node_cfg, client) = resolve_single_node(cfg, node.as_deref())?;
            client.revert_node_network(&node_cfg.name).await?;
            render_net_mutation(&node_cfg.name, "-", "reverted", None, cfg.output, out)
        }
    }
}

fn render_net_mutation(
    node: &str,
    iface: &str,
    action: &str,
    detail: Option<String>,
    format: OutputFormat,
    out: &mut dyn Write,
) -> Result<()> {
    #[derive(Serialize)]
    struct NetMutationResult {
        node: String,
        iface: String,
        action: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        detail: Option<String>,
    }
    let res = NetMutationResult {
        node: node.to_string(),
        iface: iface.to_string(),
        action: action.to_string(),
        detail: detail.clone(),
    };
    let rows = vec![vec![
        res.node.clone(),
        res.iface.clone(),
        res.action.clone(),
        detail.unwrap_or_else(|| "-".to_string()),
    ]];
    write_output(
        out,
        format,
        &["NODE", "IFACE", "ACTION", "DETAIL"],
        rows,
        &res,
    )
}

async fn run_disks(args: NodeDisksArgs, cfg: &ResolvedConfig, out: &mut dyn Write) -> Result<()> {
    match args
        .command
        .unwrap_or_else(|| NodeDisksCommands::Ls(NodeDisksLsArgs::default()))
    {
        NodeDisksCommands::Ls(ls_args) => {
            let disk_type = ls_args.disk_type.clone();
            let include_partitions = ls_args.include_partitions;
            let skip_smart = ls_args.skip_smart;
            let per_node: Vec<Vec<NodeDisk>> =
                fanout_node_api(cfg, ls_args.node.as_deref(), move |client, n| {
                    let disk_type = disk_type.clone();
                    async move {
                        client
                            .get_node_disks(
                                &n,
                                include_partitions,
                                skip_smart,
                                disk_type.as_deref(),
                            )
                            .await
                    }
                })
                .await?;
            let mut disks: Vec<NodeDisk> = per_node.into_iter().flatten().collect();
            disks.sort_by(|a, b| a.node.cmp(&b.node).then_with(|| a.devpath.cmp(&b.devpath)));
            let rows: Vec<Vec<String>> = disks
                .iter()
                .map(|d| {
                    vec![
                        d.node.clone(),
                        d.devpath.clone(),
                        opt_text(d.disk_type.as_deref()),
                        d.size.map(format_bytes).unwrap_or_else(|| "-".to_string()),
                        opt_text(d.model.as_deref()),
                        opt_text(d.serial.as_deref()),
                        opt_text(d.health.as_deref()),
                        opt_text(d.used.as_deref()),
                    ]
                })
                .collect();
            write_output(
                out,
                cfg.output,
                &[
                    "NODE", "DEVPATH", "TYPE", "SIZE", "MODEL", "SERIAL", "HEALTH", "USED",
                ],
                rows,
                &disks,
            )
        }
        NodeDisksCommands::Smart(smart_args) => run_disks_smart(smart_args, cfg, out).await,
        NodeDisksCommands::Zfs(zfs_args) => run_disks_zfs(zfs_args, cfg, out).await,
        NodeDisksCommands::Lvm { node } => {
            let per_node: Vec<Vec<LvmVolumeGroup>> =
                fanout_node_api(cfg, node.as_deref(), |client, n| async move {
                    client.get_node_lvm(&n).await
                })
                .await?;
            let mut groups: Vec<LvmVolumeGroup> = per_node.into_iter().flatten().collect();
            groups.sort_by(|a, b| a.node.cmp(&b.node).then_with(|| a.name.cmp(&b.name)));
            let rows: Vec<Vec<String>> = groups
                .iter()
                .map(|g| {
                    vec![
                        g.node.clone(),
                        g.name.clone(),
                        g.size.map(format_bytes).unwrap_or_else(|| "-".to_string()),
                        g.free.map(format_bytes).unwrap_or_else(|| "-".to_string()),
                        g.lvcount
                            .map(|c| c.to_string())
                            .unwrap_or_else(|| "-".to_string()),
                    ]
                })
                .collect();
            write_output(
                out,
                cfg.output,
                &["NODE", "VG", "SIZE", "FREE", "LVCOUNT"],
                rows,
                &groups,
            )
        }
        NodeDisksCommands::Lvmthin { node } => {
            let per_node: Vec<Vec<LvmThinPool>> =
                fanout_node_api(cfg, node.as_deref(), |client, n| async move {
                    client.get_node_lvmthin(&n).await
                })
                .await?;
            let mut pools: Vec<LvmThinPool> = per_node.into_iter().flatten().collect();
            pools.sort_by(|a, b| a.node.cmp(&b.node).then_with(|| a.lv.cmp(&b.lv)));
            let rows: Vec<Vec<String>> = pools
                .iter()
                .map(|p| {
                    vec![
                        p.node.clone(),
                        p.lv.clone(),
                        opt_text(p.vg.as_deref()),
                        p.lv_size
                            .map(format_bytes)
                            .unwrap_or_else(|| "-".to_string()),
                        p.used.map(format_bytes).unwrap_or_else(|| "-".to_string()),
                        p.metadata_size
                            .map(format_bytes)
                            .unwrap_or_else(|| "-".to_string()),
                    ]
                })
                .collect();
            write_output(
                out,
                cfg.output,
                &["NODE", "LV", "VG", "SIZE", "USED", "META SIZE"],
                rows,
                &pools,
            )
        }
        NodeDisksCommands::Dir { node } => {
            let per_node: Vec<Vec<DirectoryStorage>> =
                fanout_node_api(cfg, node.as_deref(), |client, n| async move {
                    client.get_node_directory_storages(&n).await
                })
                .await?;
            let mut dirs: Vec<DirectoryStorage> = per_node.into_iter().flatten().collect();
            dirs.sort_by(|a, b| a.node.cmp(&b.node).then_with(|| a.path.cmp(&b.path)));
            let rows: Vec<Vec<String>> = dirs
                .iter()
                .map(|d| {
                    vec![
                        d.node.clone(),
                        d.path.clone(),
                        opt_text(d.device.as_deref()),
                        opt_text(d.fs_type.as_deref()),
                        opt_text(d.options.as_deref()),
                    ]
                })
                .collect();
            write_output(
                out,
                cfg.output,
                &["NODE", "PATH", "DEVICE", "FS TYPE", "OPTIONS"],
                rows,
                &dirs,
            )
        }
        NodeDisksCommands::Wipe(wipe_args) => run_disks_wipe(wipe_args, cfg, out).await,
    }
}

async fn run_disks_smart(
    args: NodeDisksSmartArgs,
    cfg: &ResolvedConfig,
    out: &mut dyn Write,
) -> Result<()> {
    let disk = args.disk.trim();
    if disk.is_empty() {
        return Err(PvectlError::InvalidInput(
            "disk path must not be empty".to_string(),
        ));
    }
    let (node_cfg, client) = resolve_single_node(cfg, args.node.as_deref())?;
    let smart: DiskSmart = client
        .get_node_disk_smart(&node_cfg.name, disk, args.health_only)
        .await?;

    #[derive(Serialize)]
    struct DiskSmartView {
        node: String,
        disk: String,
        #[serde(flatten)]
        smart: DiskSmart,
    }

    let view = DiskSmartView {
        node: node_cfg.name.clone(),
        disk: disk.to_string(),
        smart,
    };
    let health_raw = view.smart.health.as_deref().unwrap_or("-");
    let health = if cfg.output == OutputFormat::Table && health_raw != "-" {
        style_status(health_raw)
    } else {
        health_raw.to_string()
    };
    let attr_count = view
        .smart
        .attributes
        .as_ref()
        .map(|a| a.len().to_string())
        .unwrap_or_else(|| "0".to_string());
    write_output(
        out,
        cfg.output,
        &["NODE", "DISK", "TYPE", "HEALTH", "ATTRIBUTES"],
        vec![vec![
            view.node.clone(),
            view.disk.clone(),
            opt_text(view.smart.smart_type.as_deref()),
            health,
            attr_count,
        ]],
        &view,
    )
}

pub(crate) fn build_zfs_create_payload(args: &NodeDisksZfsCreateArgs) -> Result<Value> {
    let name = args.name.trim();
    if name.is_empty() {
        return Err(PvectlError::InvalidInput(
            "ZFS pool name must not be empty".to_string(),
        ));
    }
    let devices: Vec<String> = args
        .devices
        .iter()
        .map(|d| d.trim().to_string())
        .filter(|d| !d.is_empty())
        .collect();
    if devices.is_empty() {
        return Err(PvectlError::InvalidInput(
            "node disks zfs create requires at least one --devices path".to_string(),
        ));
    }
    let mut map = Map::new();
    map.insert("name".to_string(), Value::String(name.to_string()));
    map.insert("devices".to_string(), Value::String(devices.join(",")));
    map.insert(
        "raidlevel".to_string(),
        Value::String(args.raidlevel.trim().to_string()),
    );
    if let Some(ashift) = args.ashift {
        map.insert("ashift".to_string(), Value::from(ashift));
    }
    if let Some(comp) = args
        .compression
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        map.insert("compression".to_string(), Value::String(comp.to_string()));
    }
    if args.add_storage {
        map.insert("add_storage".to_string(), Value::from(1));
    }
    Ok(Value::Object(map))
}

async fn run_disks_zfs(
    args: NodeDisksZfsArgs,
    cfg: &ResolvedConfig,
    out: &mut dyn Write,
) -> Result<()> {
    match args
        .command
        .unwrap_or(NodeDisksZfsCommands::Ls { node: None })
    {
        NodeDisksZfsCommands::Ls { node } => {
            let per_node: Vec<Vec<ZfsPool>> =
                fanout_node_api(cfg, node.as_deref(), |client, n| async move {
                    client.get_node_zfs_pools(&n).await
                })
                .await?;
            let mut pools: Vec<ZfsPool> = per_node.into_iter().flatten().collect();
            pools.sort_by(|a, b| a.node.cmp(&b.node).then_with(|| a.name.cmp(&b.name)));
            let rows: Vec<Vec<String>> = pools
                .iter()
                .map(|p| {
                    let health_raw = p.health.as_deref().unwrap_or("-");
                    let health = if cfg.output == OutputFormat::Table && health_raw != "-" {
                        style_status(health_raw)
                    } else {
                        health_raw.to_string()
                    };
                    vec![
                        p.node.clone(),
                        p.name.clone(),
                        p.size.map(format_bytes).unwrap_or_else(|| "-".to_string()),
                        p.alloc.map(format_bytes).unwrap_or_else(|| "-".to_string()),
                        p.free.map(format_bytes).unwrap_or_else(|| "-".to_string()),
                        opt_text(p.frag.as_deref()),
                        opt_text(p.dedup.as_deref()),
                        health,
                    ]
                })
                .collect();
            write_output(
                out,
                cfg.output,
                &[
                    "NODE", "NAME", "SIZE", "ALLOC", "FREE", "FRAG", "DEDUP", "HEALTH",
                ],
                rows,
                &pools,
            )
        }
        NodeDisksZfsCommands::Show { name, node } => {
            let trimmed = name.trim();
            if trimmed.is_empty() {
                return Err(PvectlError::InvalidInput(
                    "ZFS pool name must not be empty".to_string(),
                ));
            }
            let (node_cfg, client) = resolve_single_node(cfg, node.as_deref())?;
            let pool = client.get_node_zfs_pool(&node_cfg.name, trimmed).await?;
            let rows = vec![vec![
                node_cfg.name.clone(),
                trimmed.to_string(),
                opt_text(pool.get("state").and_then(|v| v.as_str())),
                opt_text(pool.get("scan").and_then(|v| v.as_str())),
                opt_text(pool.get("errors").and_then(|v| v.as_str())),
            ]];
            write_output(
                out,
                cfg.output,
                &["NODE", "NAME", "STATE", "SCAN", "ERRORS"],
                rows,
                &pool,
            )
        }
        NodeDisksZfsCommands::Create(create_args) => {
            let payload = build_zfs_create_payload(&create_args)?;
            let (node_cfg, client) = resolve_single_node(cfg, create_args.node.as_deref())?;
            let upid = client
                .create_node_zfs_pool(&node_cfg.name, &payload)
                .await?;
            let task_status = wait_optional_upid(
                &client,
                &node_cfg.name,
                &upid,
                create_args.wait,
                cfg.timeout_secs,
            )
            .await?;

            #[derive(Serialize)]
            struct ZfsCreateResult {
                node: String,
                name: String,
                action: String,
                upid: Value,
                #[serde(skip_serializing_if = "Option::is_none")]
                task_status: Option<String>,
            }
            let res = ZfsCreateResult {
                node: node_cfg.name.clone(),
                name: create_args.name.trim().to_string(),
                action: "created".to_string(),
                upid,
                task_status: task_status.clone(),
            };
            let detail =
                task_status.unwrap_or_else(|| res.upid.as_str().unwrap_or("created").to_string());
            write_output(
                out,
                cfg.output,
                &["NODE", "NAME", "ACTION", "DETAIL"],
                vec![vec![
                    res.node.clone(),
                    res.name.clone(),
                    res.action.clone(),
                    detail,
                ]],
                &res,
            )
        }
    }
}

async fn run_disks_wipe(
    args: NodeDisksWipeArgs,
    cfg: &ResolvedConfig,
    out: &mut dyn Write,
) -> Result<()> {
    if !args.force {
        return Err(PvectlError::InvalidInput(
            "node disks wipe requires --yes/--force to confirm destructive disk wipe".to_string(),
        ));
    }
    let disk = args.disk.trim();
    if disk.is_empty() {
        return Err(PvectlError::InvalidInput(
            "disk path must not be empty".to_string(),
        ));
    }
    let (node_cfg, client) = resolve_single_node(cfg, args.node.as_deref())?;
    let upid = client.wipe_node_disk(&node_cfg.name, disk).await?;
    let task_status =
        wait_optional_upid(&client, &node_cfg.name, &upid, args.wait, cfg.timeout_secs).await?;

    #[derive(Serialize)]
    struct DiskWipeResult {
        node: String,
        disk: String,
        action: String,
        upid: Value,
        #[serde(skip_serializing_if = "Option::is_none")]
        task_status: Option<String>,
    }
    let res = DiskWipeResult {
        node: node_cfg.name.clone(),
        disk: disk.to_string(),
        action: "wiped".to_string(),
        upid,
        task_status: task_status.clone(),
    };
    let detail = task_status.unwrap_or_else(|| res.upid.as_str().unwrap_or("wiped").to_string());
    write_output(
        out,
        cfg.output,
        &["NODE", "DISK", "ACTION", "DETAIL"],
        vec![vec![
            res.node.clone(),
            res.disk.clone(),
            res.action.clone(),
            detail,
        ]],
        &res,
    )
}

async fn run_status(
    node_arg: Option<&str>,
    cfg: &ResolvedConfig,
    out: &mut dyn Write,
) -> Result<()> {
    let mut items: Vec<(String, Value)> = fanout_node_api(cfg, node_arg, |client, n| async move {
        let val = client.get_node_status(&n).await?;
        Ok((n, val))
    })
    .await?;
    items.sort_by(|a, b| a.0.cmp(&b.0));

    #[derive(Serialize)]
    struct NodeStatusEntry {
        node: String,
        #[serde(flatten)]
        status: Value,
    }

    let mut rows = Vec::with_capacity(items.len());
    let mut json_entries = Vec::with_capacity(items.len());
    for (node, val) in items {
        let cpu = val
            .get("cpu")
            .and_then(|v| v.as_f64())
            .map(|c| format!("{:.1}%", c * 100.0))
            .unwrap_or_else(|| "-".to_string());
        let mem_used = val
            .get("memory")
            .and_then(|m| m.get("used"))
            .and_then(|v| v.as_u64());
        let mem_total = val
            .get("memory")
            .and_then(|m| m.get("total"))
            .and_then(|v| v.as_u64());
        let memory = match (mem_used, mem_total) {
            (Some(u), Some(t)) => format!("{} / {}", format_bytes(u), format_bytes(t)),
            _ => "-".to_string(),
        };
        let swap_used = val
            .get("swap")
            .and_then(|m| m.get("used"))
            .and_then(|v| v.as_u64());
        let swap_total = val
            .get("swap")
            .and_then(|m| m.get("total"))
            .and_then(|v| v.as_u64());
        let swap = match (swap_used, swap_total) {
            (Some(u), Some(t)) => format!("{} / {}", format_bytes(u), format_bytes(t)),
            _ => "-".to_string(),
        };
        let load = val
            .get("loadavg")
            .and_then(|v| v.as_array())
            .map(|arr| {
                arr.iter()
                    .filter_map(|x| {
                        x.as_str()
                            .map(ToString::to_string)
                            .or_else(|| x.as_f64().map(|f| format!("{f:.2}")))
                    })
                    .collect::<Vec<_>>()
                    .join(", ")
            })
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "-".to_string());
        let uptime = val
            .get("uptime")
            .and_then(|v| v.as_u64())
            .map(format_uptime)
            .unwrap_or_else(|| "-".to_string());
        let kernel = val
            .get("current-kernel")
            .and_then(|k| k.get("release"))
            .and_then(|v| v.as_str())
            .or_else(|| val.get("kversion").and_then(|v| v.as_str()))
            .unwrap_or("-")
            .to_string();
        rows.push(vec![node.clone(), cpu, memory, swap, load, uptime, kernel]);
        json_entries.push(NodeStatusEntry { node, status: val });
    }

    write_output(
        out,
        cfg.output,
        &[
            "NODE", "CPU", "MEMORY", "SWAP", "LOADAVG", "UPTIME", "KERNEL",
        ],
        rows,
        &json_entries,
    )
}

async fn run_power(args: NodePowerArgs, cfg: &ResolvedConfig, out: &mut dyn Write) -> Result<()> {
    let (node, command, force) = match args.command {
        NodePowerCommands::Reboot { node, force } => (node, "reboot", force),
        NodePowerCommands::Shutdown { node, force } => (node, "shutdown", force),
    };
    if !force {
        return Err(PvectlError::InvalidInput(format!(
            "node power {command} requires --yes/--force to confirm host {command}"
        )));
    }
    let trimmed = node.trim();
    if trimmed.is_empty() {
        return Err(PvectlError::InvalidInput(
            "node name must not be empty".to_string(),
        ));
    }
    let (node_cfg, client) = resolve_single_node(cfg, Some(trimmed))?;
    let result = client.set_node_power(&node_cfg.name, command).await?;

    #[derive(Serialize)]
    struct NodePowerResult {
        node: String,
        command: String,
        result: Value,
    }
    let res = NodePowerResult {
        node: node_cfg.name.clone(),
        command: command.to_string(),
        result,
    };
    write_output(
        out,
        cfg.output,
        &["NODE", "COMMAND", "STATUS"],
        vec![vec![
            res.node.clone(),
            res.command.clone(),
            "dispatched".to_string(),
        ]],
        &res,
    )
}

pub(crate) fn build_dns_set_payload(args: &NodeDnsSetArgs) -> Result<Value> {
    let mut map = Map::new();
    if let Some(search) = args
        .search
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        map.insert("search".to_string(), Value::String(search.to_string()));
    }
    if let Some(dns1) = args
        .dns1
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        map.insert("dns1".to_string(), Value::String(dns1.to_string()));
    }
    if let Some(dns2) = args
        .dns2
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        map.insert("dns2".to_string(), Value::String(dns2.to_string()));
    }
    if let Some(dns3) = args
        .dns3
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        map.insert("dns3".to_string(), Value::String(dns3.to_string()));
    }
    if map.is_empty() {
        return Err(PvectlError::InvalidInput(
            "node dns set requires at least one of --search, --dns1, --dns2, or --dns3".to_string(),
        ));
    }
    Ok(Value::Object(map))
}

async fn run_dns(args: NodeDnsArgs, cfg: &ResolvedConfig, out: &mut dyn Write) -> Result<()> {
    match args.command.unwrap_or(NodeDnsCommands::Get { node: None }) {
        NodeDnsCommands::Get { node } => {
            let mut items: Vec<NodeDns> =
                fanout_node_api(cfg, node.as_deref(), |client, n| async move {
                    client.get_node_dns(&n).await
                })
                .await?;
            items.sort_by(|a, b| a.node.cmp(&b.node));
            let rows: Vec<Vec<String>> = items
                .iter()
                .map(|d| {
                    vec![
                        d.node.clone(),
                        opt_text(d.search.as_deref()),
                        opt_text(d.dns1.as_deref()),
                        opt_text(d.dns2.as_deref()),
                        opt_text(d.dns3.as_deref()),
                    ]
                })
                .collect();
            write_output(
                out,
                cfg.output,
                &["NODE", "SEARCH", "DNS1", "DNS2", "DNS3"],
                rows,
                &items,
            )
        }
        NodeDnsCommands::Set(set_args) => {
            let payload = build_dns_set_payload(&set_args)?;
            let (node_cfg, client) = resolve_single_node(cfg, set_args.node.as_deref())?;
            client.set_node_dns(&node_cfg.name, &payload).await?;

            #[derive(Serialize)]
            struct DnsUpdateResult {
                node: String,
                action: String,
            }
            let res = DnsUpdateResult {
                node: node_cfg.name.clone(),
                action: "updated".to_string(),
            };
            write_output(
                out,
                cfg.output,
                &["NODE", "ACTION"],
                vec![vec![res.node.clone(), res.action.clone()]],
                &res,
            )
        }
    }
}

async fn run_hosts(args: NodeHostsArgs, cfg: &ResolvedConfig, out: &mut dyn Write) -> Result<()> {
    match args
        .command
        .unwrap_or(NodeHostsCommands::Get { node: None })
    {
        NodeHostsCommands::Get { node } => {
            let mut items: Vec<NodeHosts> =
                fanout_node_api(cfg, node.as_deref(), |client, n| async move {
                    client.get_node_hosts(&n).await
                })
                .await?;
            items.sort_by(|a, b| a.node.cmp(&b.node));
            let rows: Vec<Vec<String>> = items
                .iter()
                .map(|h| {
                    vec![
                        h.node.clone(),
                        opt_text(h.digest.as_deref()),
                        h.data.clone(),
                    ]
                })
                .collect();
            write_output(out, cfg.output, &["NODE", "DIGEST", "DATA"], rows, &items)
        }
        NodeHostsCommands::Set(set_args) => {
            let NodeHostsSetArgs {
                node,
                data,
                file,
                digest,
            } = set_args;
            if data.is_some() && file.is_some() {
                return Err(PvectlError::InvalidInput(
                    "specify only one of --data or --file".to_string(),
                ));
            }
            let content = if let Some(d) = data {
                d
            } else if let Some(path) = file {
                std::fs::read_to_string(&path).map_err(|e| {
                    PvectlError::InvalidInput(format!(
                        "failed reading hosts file '{}': {e}",
                        path.display()
                    ))
                })?
            } else {
                return Err(PvectlError::InvalidInput(
                    "node hosts set requires --data or --file".to_string(),
                ));
            };
            let mut map = Map::new();
            map.insert("data".to_string(), Value::String(content));
            if let Some(dig) = digest.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
                map.insert("digest".to_string(), Value::String(dig.to_string()));
            }
            let (node_cfg, client) = resolve_single_node(cfg, node.as_deref())?;
            client
                .set_node_hosts(&node_cfg.name, &Value::Object(map))
                .await?;

            #[derive(Serialize)]
            struct HostsUpdateResult {
                node: String,
                action: String,
            }
            let res = HostsUpdateResult {
                node: node_cfg.name.clone(),
                action: "updated".to_string(),
            };
            write_output(
                out,
                cfg.output,
                &["NODE", "ACTION"],
                vec![vec![res.node.clone(), res.action.clone()]],
                &res,
            )
        }
    }
}

async fn run_time(args: NodeTimeArgs, cfg: &ResolvedConfig, out: &mut dyn Write) -> Result<()> {
    match args.command.unwrap_or(NodeTimeCommands::Get { node: None }) {
        NodeTimeCommands::Get { node } => {
            let mut items: Vec<NodeTime> =
                fanout_node_api(cfg, node.as_deref(), |client, n| async move {
                    client.get_node_time(&n).await
                })
                .await?;
            items.sort_by(|a, b| a.node.cmp(&b.node));
            let rows: Vec<Vec<String>> = items
                .iter()
                .map(|t| {
                    let utc = t
                        .time
                        .and_then(|ts| DateTime::from_timestamp(ts, 0))
                        .map(|dt| dt.format("%Y-%m-%d %H:%M:%S UTC").to_string())
                        .unwrap_or_else(|| "-".to_string());
                    vec![
                        t.node.clone(),
                        opt_text(t.timezone.as_deref()),
                        utc,
                        t.localtime
                            .map(|v| v.to_string())
                            .unwrap_or_else(|| "-".to_string()),
                    ]
                })
                .collect();
            write_output(
                out,
                cfg.output,
                &["NODE", "TIMEZONE", "UTC TIME", "LOCALTIME"],
                rows,
                &items,
            )
        }
        NodeTimeCommands::Set { timezone, node } => {
            let tz = timezone.trim();
            if tz.is_empty() {
                return Err(PvectlError::InvalidInput(
                    "timezone must not be empty".to_string(),
                ));
            }
            let (node_cfg, client) = resolve_single_node(cfg, node.as_deref())?;
            client.set_node_time(&node_cfg.name, tz).await?;

            #[derive(Serialize)]
            struct TimeUpdateResult {
                node: String,
                timezone: String,
                action: String,
            }
            let res = TimeUpdateResult {
                node: node_cfg.name.clone(),
                timezone: tz.to_string(),
                action: "updated".to_string(),
            };
            write_output(
                out,
                cfg.output,
                &["NODE", "TIMEZONE", "ACTION"],
                vec![vec![
                    res.node.clone(),
                    res.timezone.clone(),
                    res.action.clone(),
                ]],
                &res,
            )
        }
    }
}

fn is_journal_cursor(line: &str) -> bool {
    let trimmed = line.trim();
    if trimmed.is_empty() || trimmed.chars().any(|c| c.is_ascii_whitespace()) {
        return false;
    }
    let mut pairs = 0usize;
    let mut has_s = false;
    let mut has_i = false;
    let mut has_b = false;
    for part in trimmed.split(';') {
        let Some((k, v)) = part.split_once('=') else {
            return false;
        };
        if k.is_empty() || v.is_empty() {
            return false;
        }
        pairs += 1;
        match k {
            "s" => has_s = true,
            "i" => has_i = true,
            "b" => has_b = true,
            _ => {}
        }
    }
    pairs >= 3 && has_s && has_i && has_b
}

fn split_journal_cursors(lines: Vec<String>) -> (Option<String>, Option<String>, Vec<String>) {
    let mut start_idx = 0usize;
    let mut end_idx = lines.len();
    let start_cursor = if start_idx < end_idx && is_journal_cursor(&lines[start_idx]) {
        let c = lines[start_idx].clone();
        start_idx += 1;
        Some(c)
    } else {
        None
    };
    let end_cursor = if start_idx < end_idx && is_journal_cursor(&lines[end_idx - 1]) {
        end_idx -= 1;
        Some(lines[end_idx].clone())
    } else {
        None
    };
    (start_cursor, end_cursor, lines[start_idx..end_idx].to_vec())
}

pub(crate) fn resolve_journal_timestamp(
    flag: &str,
    raw: &str,
    now: DateTime<Local>,
) -> Result<i64> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(PvectlError::InvalidInput(format!(
            "invalid {flag} value '': expected UNIX epoch seconds, 'now', relative duration (e.g. 0s, 30m, 1h, 2d), or 'YYYY-MM-DD[ HH:MM:SS]'"
        )));
    }
    if trimmed.eq_ignore_ascii_case("now") {
        return Ok(now.timestamp());
    }
    if let Ok(epoch) = trimmed.parse::<i64>() {
        if epoch >= 0 {
            return Ok(epoch);
        }
        return Err(PvectlError::InvalidInput(format!(
            "invalid {flag} value '{raw}': expected non-negative UNIX epoch seconds, 'now', relative duration (e.g. 0s, 30m, 1h, 2d), or 'YYYY-MM-DD[ HH:MM:SS]'"
        )));
    }
    if let Some(d) = parse_non_negative_relative_duration(trimmed) {
        return Ok((now - d).timestamp());
    }
    if let Ok(dt) = DateTime::parse_from_rfc3339(trimmed) {
        return Ok(dt.timestamp());
    }
    if let Ok(dt) = NaiveDateTime::parse_from_str(trimmed, "%Y-%m-%d %H:%M:%S") {
        let local_dt = Local.from_local_datetime(&dt).earliest().ok_or_else(|| {
            PvectlError::InvalidInput(format!(
                "invalid {flag} value '{raw}': timestamp is not representable in local timezone"
            ))
        })?;
        return Ok(local_dt.timestamp());
    }
    if let Ok(date) = NaiveDate::parse_from_str(trimmed, "%Y-%m-%d") {
        let dt = date.and_hms_opt(0, 0, 0).ok_or_else(|| {
            PvectlError::InvalidInput(format!("invalid {flag} value '{raw}': invalid date"))
        })?;
        let local_dt = Local.from_local_datetime(&dt).earliest().ok_or_else(|| {
            PvectlError::InvalidInput(format!(
                "invalid {flag} value '{raw}': timestamp is not representable in local timezone"
            ))
        })?;
        return Ok(local_dt.timestamp());
    }
    Err(PvectlError::InvalidInput(format!(
        "invalid {flag} value '{raw}': expected UNIX epoch seconds, 'now', relative duration (e.g. 0s, 30m, 1h, 2d), or 'YYYY-MM-DD[ HH:MM:SS]'"
    )))
}

async fn run_journal(
    args: NodeJournalArgs,
    cfg: &ResolvedConfig,
    out: &mut dyn Write,
) -> Result<()> {
    if args.all {
        ensure_all_compatible(true, cfg)?;
        if args.node.is_some() {
            return Err(PvectlError::InvalidInput(
                "cannot specify both node and --all".to_string(),
            ));
        }
    }
    if args.lastentries.is_some()
        && (args.since.is_some()
            || args.until.is_some()
            || args.startcursor.is_some()
            || args.endcursor.is_some())
    {
        return Err(PvectlError::InvalidInput(
            "--lastentries/--limit cannot be combined with --since, --until, --startcursor, or --endcursor"
                .to_string(),
        ));
    }
    if args.since.is_some() && args.startcursor.is_some() {
        return Err(PvectlError::InvalidInput(
            "--since cannot be combined with --startcursor".to_string(),
        ));
    }
    if args.until.is_some() && args.endcursor.is_some() {
        return Err(PvectlError::InvalidInput(
            "--until cannot be combined with --endcursor".to_string(),
        ));
    }
    let now = Local::now();
    let since_ts = args
        .since
        .as_deref()
        .map(|s| resolve_journal_timestamp("--since", s, now))
        .transpose()?;
    let until_ts = args
        .until
        .as_deref()
        .map(|s| resolve_journal_timestamp("--until", s, now))
        .transpose()?;
    if let (Some(s), Some(u)) = (since_ts, until_ts) {
        if s > u {
            return Err(PvectlError::InvalidInput(
                "--since must not be after --until".to_string(),
            ));
        }
    }
    let startcursor = match args.startcursor.as_deref() {
        Some(raw) => {
            let trimmed = raw.trim();
            if trimmed.is_empty() {
                return Err(PvectlError::InvalidInput(
                    "--startcursor must not be empty".to_string(),
                ));
            }
            Some(trimmed.to_string())
        }
        None => None,
    };
    let endcursor = match args.endcursor.as_deref() {
        Some(raw) => {
            let trimmed = raw.trim();
            if trimmed.is_empty() {
                return Err(PvectlError::InvalidInput(
                    "--endcursor must not be empty".to_string(),
                ));
            }
            Some(trimmed.to_string())
        }
        None => None,
    };
    let mut params = Vec::new();
    if let Some(n) = args.lastentries {
        params.push(("lastentries", n.to_string()));
    }
    if let Some(s) = since_ts {
        params.push(("since", s.to_string()));
    }
    if let Some(u) = until_ts {
        params.push(("until", u.to_string()));
    }
    let has_cursor = startcursor.is_some() || endcursor.is_some();
    if let Some(c) = startcursor {
        params.push(("startcursor", c));
    }
    if let Some(c) = endcursor {
        params.push(("endcursor", c));
    }

    let node_filter = resolve_node_filter(cfg, args.node.as_deref())?;
    let nodes = select_nodes(cfg, node_filter)?;
    let is_fanout = args.all || (node_filter.is_none() && nodes.len() > 1);

    #[derive(Serialize)]
    struct JournalResponse {
        node: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        start_cursor: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        end_cursor: Option<String>,
        entries: Vec<String>,
    }

    let coord = MultiNodeCoordinator::from_config(cfg);
    if !is_fanout {
        let node_cfg = nodes[0];
        let client = coord.client_for_node(node_cfg)?;
        let lines = client.get_node_journal(&node_cfg.name, &params).await?;
        let (start_cursor, end_cursor, entries) = split_journal_cursors(lines);
        let payload = JournalResponse {
            node: node_cfg.name.clone(),
            start_cursor,
            end_cursor,
            entries: entries.clone(),
        };
        let rows: Vec<Vec<String>> = entries
            .iter()
            .enumerate()
            .map(|(i, line)| vec![(i + 1).to_string(), line.clone()])
            .collect();
        return write_output(out, cfg.output, &["LINE", "ENTRY"], rows, &payload);
    }

    if has_cursor {
        return Err(PvectlError::InvalidInput(
            "--startcursor/--endcursor cannot be used with multi-node fan-out; specify a node name or pass -n/--node"
                .to_string(),
        ));
    }

    let sem = Arc::new(Semaphore::new(cfg.concurrency.max(1)));
    let params_ref = &params;
    let tasks = nodes.into_iter().map(|node_cfg| {
        let sem = Arc::clone(&sem);
        let node_cfg = node_cfg.clone();
        let coord = &coord;
        async move {
            let _permit = sem.acquire().await.ok();
            let client = coord.client_for_node(&node_cfg)?;
            let lines = client.get_node_journal(&node_cfg.name, params_ref).await?;
            let (start_cursor, end_cursor, entries) = split_journal_cursors(lines);
            Ok::<JournalResponse, PvectlError>(JournalResponse {
                node: node_cfg.name,
                start_cursor,
                end_cursor,
                entries,
            })
        }
    });

    let results = join_all(tasks).await;
    let mut succeeded = 0usize;
    let mut responses = Vec::new();
    let mut errors = Vec::new();
    for res in results {
        match res {
            Ok(resp) => {
                succeeded += 1;
                responses.push(resp);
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
    let rows: Vec<Vec<String>> = responses
        .iter()
        .flat_map(|resp| {
            resp.entries
                .iter()
                .enumerate()
                .map(|(i, line)| vec![resp.node.clone(), (i + 1).to_string(), line.clone()])
        })
        .collect();
    write_output(
        out,
        cfg.output,
        &["NODE", "LINE", "ENTRY"],
        rows,
        &responses,
    )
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

    #[test]
    fn test_net_payload_builders() {
        let br = build_bridge_payload(&NodeNetBridgeArgs {
            iface: "vmbr1".into(),
            node: None,
            ports: Some("eno1".into()),
            cidr: Some("10.10.0.1/24".into()),
            gateway: None,
            vlan_aware: true,
            autostart: Some(true),
            comments: Some("lab".into()),
            extra: vec!["mtu=9000".into()],
        })
        .unwrap();
        assert_eq!(br["iface"], "vmbr1");
        assert_eq!(br["type"], "bridge");
        assert_eq!(br["bridge_ports"], "eno1");
        assert_eq!(br["bridge_vlan_aware"], 1);
        assert_eq!(br["autostart"], 1);
        assert_eq!(br["mtu"], "9000");

        let bond = build_bond_payload(&NodeNetBondArgs {
            iface: "bond0".into(),
            node: None,
            slaves: Some("eno1 eno2".into()),
            mode: "802.3ad".into(),
            xmit_hash_policy: Some("layer3+4".into()),
            cidr: None,
            gateway: None,
            autostart: Some(false),
            comments: None,
            extra: vec![],
        })
        .unwrap();
        assert_eq!(bond["type"], "bond");
        assert_eq!(bond["bond_mode"], "802.3ad");
        assert_eq!(bond["bond_xmit_hash_policy"], "layer3+4");
        assert_eq!(bond["autostart"], 0);
    }

    #[test]
    fn test_tier4_node_builders() {
        let zfs = build_zfs_create_payload(&NodeDisksZfsCreateArgs {
            name: "tank".into(),
            devices: vec!["/dev/sdb".into(), "/dev/sdc".into()],
            raidlevel: "mirror".into(),
            ashift: Some(12),
            compression: Some("zstd".into()),
            add_storage: true,
            node: None,
            wait: false,
        })
        .unwrap();
        assert_eq!(zfs["name"], "tank");
        assert_eq!(zfs["devices"], "/dev/sdb,/dev/sdc");
        assert_eq!(zfs["raidlevel"], "mirror");
        assert_eq!(zfs["ashift"], 12);
        assert_eq!(zfs["compression"], "zstd");
        assert_eq!(zfs["add_storage"], 1);

        assert!(build_zfs_create_payload(&NodeDisksZfsCreateArgs {
            name: "tank".into(),
            devices: vec![],
            raidlevel: "single".into(),
            ashift: None,
            compression: None,
            add_storage: false,
            node: None,
            wait: false,
        })
        .is_err());

        let dns = build_dns_set_payload(&NodeDnsSetArgs {
            node: None,
            search: Some("home.arpa".into()),
            dns1: Some("1.1.1.1".into()),
            dns2: None,
            dns3: None,
        })
        .unwrap();
        assert_eq!(dns["search"], "home.arpa");
        assert_eq!(dns["dns1"], "1.1.1.1");

        assert!(build_dns_set_payload(&NodeDnsSetArgs {
            node: None,
            search: None,
            dns1: None,
            dns2: None,
            dns3: None,
        })
        .is_err());
    }

    fn resolved_cfg_with_node(default_node: Option<&str>) -> ResolvedConfig {
        ResolvedConfig {
            output: OutputFormat::Table,
            concurrency: 4,
            timeout_secs: 30,
            insecure: true,
            logs_since: "1h".to_string(),
            ssh_control_master: false,
            ssh_control_persist: 60,
            guest_cache_ttl: 15,
            default_node: default_node.map(str::to_string),
            default_token_id: None,
            lxc_defaults: crate::config::ResolvedLxcDefaults::default(),
            nodes: vec![node_cfg("pve01"), node_cfg("pve04")],
            aliases: std::collections::BTreeMap::new(),
            loaded_paths: vec![],
        }
    }

    #[test]
    fn test_resolve_node_filter() {
        let none_cfg = resolved_cfg_with_node(None);
        assert_eq!(resolve_node_filter(&none_cfg, None).unwrap(), None);
        assert_eq!(
            resolve_node_filter(&none_cfg, Some("pve01")).unwrap(),
            Some("pve01")
        );
        assert!(matches!(
            resolve_node_filter(&none_cfg, Some("   ")),
            Err(PvectlError::InvalidInput(_))
        ));

        let pve04_cfg = resolved_cfg_with_node(Some("pve04"));
        assert_eq!(
            resolve_node_filter(&pve04_cfg, None).unwrap(),
            Some("pve04")
        );
        assert_eq!(
            resolve_node_filter(&pve04_cfg, Some("pve04")).unwrap(),
            Some("pve04")
        );
        assert!(matches!(
            resolve_node_filter(&pve04_cfg, Some("pve01")),
            Err(PvectlError::InvalidInput(_))
        ));
    }

    #[test]
    fn test_journal_cursor_detection_and_splitting() {
        let c1 = "s=0123456789abcdef0123456789abcdef;i=1a2b;b=fedcba9876543210fedcba9876543210;m=123;t=456;x=789";
        let c2 = "s=0123456789abcdef0123456789abcdef;i=1a2f;b=fedcba9876543210fedcba9876543210;m=124;t=457;x=790";

        assert!(is_journal_cursor(c1));
        assert!(is_journal_cursor(c2));
        assert!(!is_journal_cursor(""));
        assert!(!is_journal_cursor("systemd started"));
        assert!(!is_journal_cursor("Dec 19 10:00:01 pve04 app: s=1;i=2;b=3"));
        assert!(!is_journal_cursor("s=1;i=2"));
        assert!(!is_journal_cursor("s=1;i=;b=3"));

        let (start, end, entries) = split_journal_cursors(vec![
            c1.to_string(),
            "line 1".to_string(),
            "line 2".to_string(),
            c2.to_string(),
        ]);
        assert_eq!(start.as_deref(), Some(c1));
        assert_eq!(end.as_deref(), Some(c2));
        assert_eq!(entries, vec!["line 1".to_string(), "line 2".to_string()]);

        let (start, end, entries) = split_journal_cursors(vec![c1.to_string(), c2.to_string()]);
        assert_eq!(start.as_deref(), Some(c1));
        assert_eq!(end.as_deref(), Some(c2));
        assert!(entries.is_empty());

        let (start, end, entries) = split_journal_cursors(vec![c1.to_string()]);
        assert_eq!(start.as_deref(), Some(c1));
        assert_eq!(end, None);
        assert!(entries.is_empty());

        let (start, end, entries) = split_journal_cursors(vec!["systemd started".to_string()]);
        assert_eq!(start, None);
        assert_eq!(end, None);
        assert_eq!(entries, vec!["systemd started".to_string()]);

        let (start, end, entries) = split_journal_cursors(vec![]);
        assert_eq!(start, None);
        assert_eq!(end, None);
        assert!(entries.is_empty());
    }

    #[test]
    fn test_resolve_journal_timestamp() {
        let now = DateTime::parse_from_rfc3339("2026-12-19T12:00:00Z")
            .unwrap()
            .with_timezone(&Local);

        assert_eq!(
            resolve_journal_timestamp("--since", "1700000000", now).unwrap(),
            1700000000
        );
        assert_eq!(resolve_journal_timestamp("--since", "0", now).unwrap(), 0);
        assert!(matches!(
            resolve_journal_timestamp("--since", "-5", now),
            Err(PvectlError::InvalidInput(_))
        ));

        assert_eq!(
            resolve_journal_timestamp("--since", "0s", now).unwrap(),
            now.timestamp()
        );
        assert_eq!(
            resolve_journal_timestamp("--since", "0m", now).unwrap(),
            now.timestamp()
        );
        assert_eq!(
            resolve_journal_timestamp("--since", "0h", now).unwrap(),
            now.timestamp()
        );
        assert_eq!(
            resolve_journal_timestamp("--since", "0d", now).unwrap(),
            now.timestamp()
        );
        assert_eq!(
            resolve_journal_timestamp("--until", "now", now).unwrap(),
            now.timestamp()
        );
        assert_eq!(
            resolve_journal_timestamp("--until", "NOW", now).unwrap(),
            now.timestamp()
        );
        assert_eq!(
            resolve_journal_timestamp("--since", "30s", now).unwrap(),
            now.timestamp() - 30
        );
        assert_eq!(
            resolve_journal_timestamp("--since", "15m", now).unwrap(),
            now.timestamp() - 15 * 60
        );
        assert_eq!(
            resolve_journal_timestamp("--since", "1h", now).unwrap(),
            now.timestamp() - 3600
        );
        assert_eq!(
            resolve_journal_timestamp("--since", "2d", now).unwrap(),
            now.timestamp() - 2 * 86_400
        );

        let rfc = resolve_journal_timestamp("--since", "2026-12-19T10:00:00Z", now).unwrap();
        assert_eq!(
            rfc,
            DateTime::parse_from_rfc3339("2026-12-19T10:00:00Z")
                .unwrap()
                .timestamp()
        );

        let ndt =
            NaiveDateTime::parse_from_str("2026-12-19 10:00:00", "%Y-%m-%d %H:%M:%S").unwrap();
        assert_eq!(
            resolve_journal_timestamp("--since", "2026-12-19 10:00:00", now).unwrap(),
            Local
                .from_local_datetime(&ndt)
                .earliest()
                .unwrap()
                .timestamp()
        );

        let d = NaiveDate::parse_from_str("2026-12-19", "%Y-%m-%d")
            .unwrap()
            .and_hms_opt(0, 0, 0)
            .unwrap();
        assert_eq!(
            resolve_journal_timestamp("--since", "2026-12-19", now).unwrap(),
            Local
                .from_local_datetime(&d)
                .earliest()
                .unwrap()
                .timestamp()
        );

        for bad in ["", "   ", "-0s", "-1h", "+1h", "abc", "1µ"] {
            assert!(
                matches!(
                    resolve_journal_timestamp("--since", bad, now),
                    Err(PvectlError::InvalidInput(_))
                ),
                "expected InvalidInput for '{bad}'"
            );
        }
    }
}
