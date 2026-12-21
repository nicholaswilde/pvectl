use std::cmp::Ordering;
use std::collections::{BTreeMap, HashSet};
use std::future::Future;
use std::io::Write;
use std::net::IpAddr;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use futures::future::join_all;
use globset::Glob;
use serde::Serialize;
use serde_json::Value;
use tokio::sync::Semaphore;

use crate::cli::{
    BackupMode, ConsoleType, CtArgs, CtCommands, CtConvertArgs, CtCreateArgs, CtMountArgs,
    CtMountCommands, CtMoveVolumeArgs, CtRestoreArgs, ExportCompress, GuestBackupArgs,
    GuestCloneArgs, GuestConsoleArgs, GuestMigrateArgs, GuestNetAddArgs, GuestNetArgs,
    GuestNetCommands, GuestPendingArgs, GuestPowerArgs, GuestResizeArgs, GuestRmArgs, GuestSetArgs,
    GuestStatsArgs, GuestTagArgs, GuestTagCommands, GuestWaitArgs, RrdTimeframe, StatusFilter,
};
use crate::commands::ip::select_primary_ip;
use crate::commands::require_force;
use crate::commands::transfer::resolve_qemu_ssh_host;
use crate::config::{resolve_alias, NodeConfig, OutputFormat, ResolvedConfig, ResolvedLxcDefaults};
use crate::error::{PvectlError, Result};
use crate::output::{format_bytes, format_rate, style_status, write_output};
use crate::pve::client::{
    is_missing_guest_error, CloneOptions, ProxmoxClient, RestoreLxcOptions, VzdumpOptions,
};
use crate::pve::models::{
    summarize_rrd, GuestInfo, GuestKind, PendingConfigEntry, RrdDataPoint, RrdSummary, TemplateInfo,
};
use crate::pve::{try_fast_path_guest, MultiNodeCoordinator, TargetResolveOptions};
use crate::ssh::{run_ssh, run_ssh_with_input, shell_escape, SshOptions, SshOutput};

use super::templates::{
    ensure_no_conflicting_backup_tasks, filter_active_vmid_tasks, filter_active_vzdump_tasks,
    format_active_vzdump_warning,
};

pub(crate) const DHCP_POLL_ATTEMPTS: usize = 15;
pub(crate) const DHCP_POLL_INTERVAL: Duration = Duration::from_secs(2);

#[derive(Debug, Serialize)]
struct CtPlan {
    node: String,
    vmid: String,
    hostname: String,
    template: String,
    pct_create: String,
    pin_dhcp: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    ip: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    bootstrap: Option<String>,
}

pub(crate) trait RemoteRunner {
    fn exec<'a>(
        &'a self,
        host: &'a str,
        remote_cmd: &'a [String],
        input: Option<&'a [u8]>,
        opts: &'a SshOptions,
    ) -> impl Future<Output = Result<SshOutput>> + 'a;

    fn check_port<'a>(
        &'a self,
        host: &'a str,
        port: u16,
        timeout: Duration,
    ) -> impl Future<Output = bool> + 'a {
        crate::wol::check_tcp_port(host, port, timeout)
    }
}

pub(crate) struct SshRunner;

impl RemoteRunner for SshRunner {
    async fn exec<'a>(
        &'a self,
        host: &'a str,
        remote_cmd: &'a [String],
        input: Option<&'a [u8]>,
        opts: &'a SshOptions,
    ) -> Result<SshOutput> {
        match input {
            Some(bytes) => run_ssh_with_input(host, remote_cmd, bytes, opts).await,
            None => run_ssh(host, remote_cmd, opts).await,
        }
    }
}

pub async fn run(args: CtArgs, cfg: &ResolvedConfig, out: &mut dyn Write) -> Result<()> {
    match args.command {
        CtCommands::Create(create_args) => run_create(create_args, cfg, out).await,
        CtCommands::Start(power_args) => {
            run_guest_power_args(power_args, GuestKind::Lxc, "start", cfg, out).await
        }
        CtCommands::Stop(power_args) => {
            run_guest_power_args(power_args, GuestKind::Lxc, "stop", cfg, out).await
        }
        CtCommands::Shutdown(power_args) => {
            run_guest_power_args(power_args, GuestKind::Lxc, "shutdown", cfg, out).await
        }
        CtCommands::Restart(power_args) => {
            run_guest_power_args(power_args, GuestKind::Lxc, "reboot", cfg, out).await
        }
        CtCommands::Status { target } => run_guest_status(&target, GuestKind::Lxc, cfg, out).await,
        CtCommands::Config { target } => run_guest_config(&target, GuestKind::Lxc, cfg, out).await,
        CtCommands::Set(set_args) => run_guest_set(set_args, GuestKind::Lxc, cfg, out).await,
        CtCommands::Clone(clone_args) => {
            run_guest_clone(clone_args, GuestKind::Lxc, cfg, out).await
        }
        CtCommands::Export(export_args) => {
            crate::commands::templates::run_ct_export(export_args, cfg, out).await
        }
        CtCommands::Backup(backup_args) => {
            run_guest_backup(backup_args, GuestKind::Lxc, cfg, out).await
        }
        CtCommands::Restore(restore_args) => run_ct_restore(restore_args, cfg, out).await,
        CtCommands::Convert(convert_args) => run_ct_convert(convert_args, cfg, out).await,
        CtCommands::Migrate(migrate_args) => {
            run_guest_migrate(migrate_args, GuestKind::Lxc, cfg, out).await
        }
        CtCommands::Template { target } => {
            run_guest_template(&target, GuestKind::Lxc, cfg, out).await
        }
        CtCommands::Resize(resize_args) => {
            run_guest_resize(resize_args, GuestKind::Lxc, cfg, out).await
        }
        CtCommands::Tag(tag_args) => run_guest_tag(tag_args, GuestKind::Lxc, cfg, out).await,
        CtCommands::Mount(mount_args) => run_ct_mount(mount_args, cfg, out).await,
        CtCommands::Net(net_args) => run_guest_net(net_args, GuestKind::Lxc, cfg, out).await,
        CtCommands::Stats(stats_args) => {
            run_guest_stats(stats_args, GuestKind::Lxc, cfg, out).await
        }
        CtCommands::Wait(wait_args) => run_guest_wait(wait_args, GuestKind::Lxc, cfg, out).await,
        CtCommands::Console(console_args) => {
            run_guest_console(console_args, GuestKind::Lxc, cfg, out).await
        }
        CtCommands::MoveVolume(move_args) => run_ct_move_volume(move_args, cfg, out).await,
        CtCommands::Pending(pending_args) => {
            run_guest_pending(pending_args, GuestKind::Lxc, cfg, out).await
        }
        CtCommands::Rm(rm_args) => run_guest_rm(rm_args, GuestKind::Lxc, cfg, out).await,
    }
}

async fn run_create(args: CtCreateArgs, cfg: &ResolvedConfig, out: &mut dyn Write) -> Result<()> {
    let target_node = cfg
        .default_node
        .as_deref()
        .ok_or_else(|| PvectlError::InvalidInput("ct create requires --node <NODE>".to_string()))?;

    let node_cfg = cfg
        .nodes
        .iter()
        .find(|n| n.name == target_node)
        .cloned()
        .ok_or_else(|| PvectlError::NotFound {
            target: format!("node '{target_node}' in config"),
        })?;

    validate_create_network(&args, &cfg.lxc_defaults)?;

    let packages = resolve_effective_packages(&args, &cfg.lxc_defaults)?;
    let bootstrap_cmd = packages
        .as_deref()
        .map(render_bootstrap_script_with_packages);

    let template_raw = args
        .template
        .as_deref()
        .unwrap_or(&cfg.lxc_defaults.template_match)
        .to_string();

    let coord = MultiNodeCoordinator::from_config(cfg);
    let ssh_timeout = if cfg.timeout_secs == 0 {
        0
    } else {
        cfg.timeout_secs.max(120)
    };
    let ssh_opts = SshOptions::from_config(cfg, ssh_timeout, false);

    if args.dry_run {
        // Bound best-effort API lookup in --dry-run so offline/sleeping nodes fall back quickly.
        let dry_client = crate::config::resolve_node_token(&node_cfg)
            .ok()
            .and_then(|tok| {
                let dry_timeout = if cfg.timeout_secs == 0 {
                    2
                } else {
                    cfg.timeout_secs.min(2)
                };
                ProxmoxClient::new(
                    &node_cfg.name,
                    &node_cfg.api_url,
                    node_cfg.is_insecure(cfg.insecure),
                    dry_timeout,
                )
                .ok()
                .map(|c| c.with_api_token(tok))
            });

        let (vmid_str, template_resolved) = match dry_client {
            Some(ref client) => {
                let vmid_fut = async {
                    match args.vmid {
                        Some(id) => id.to_string(),
                        None => client
                            .get_next_vmid()
                            .await
                            .map(|id| id.to_string())
                            .unwrap_or_else(|_| "<next-vmid>".to_string()),
                    }
                };
                let tpl_fut = async {
                    if is_explicit_template_ref(&template_raw) {
                        template_raw.clone()
                    } else {
                        resolve_template_volid::<SshRunner>(
                            client,
                            target_node,
                            &template_raw,
                            None,
                        )
                        .await
                        .unwrap_or_else(|_| template_raw.clone())
                    }
                };
                tokio::time::timeout(Duration::from_secs(2), async {
                    tokio::join!(vmid_fut, tpl_fut)
                })
                .await
                .unwrap_or_else(|_| {
                    (
                        args.vmid
                            .map(|id| id.to_string())
                            .unwrap_or_else(|| "<next-vmid>".to_string()),
                        template_raw.clone(),
                    )
                })
            }
            None => (
                args.vmid
                    .map(|id| id.to_string())
                    .unwrap_or_else(|| "<next-vmid>".to_string()),
                template_raw.clone(),
            ),
        };

        let display_args =
            build_pct_create_args(&vmid_str, &template_resolved, &args, &cfg.lxc_defaults);
        let pct_cmd_str = format_pct_display(&display_args);

        let plan = CtPlan {
            node: target_node.to_string(),
            vmid: vmid_str,
            hostname: args.hostname,
            template: template_resolved,
            pct_create: pct_cmd_str,
            pin_dhcp: args.pin_dhcp,
            ip: None,
            bootstrap: bootstrap_cmd,
        };
        if cfg.output == OutputFormat::Json {
            serde_json::to_writer_pretty(&mut *out, &plan)?;
            writeln!(out)?;
        } else {
            writeln!(out, "[dry-run node={}] {}", plan.node, plan.pct_create)?;
            if plan.pin_dhcp {
                writeln!(
                    out,
                    "[dry-run pin-dhcp] poll eth0 IPv4 -> pct set {} --net0 name=eth0,bridge={},ip=<dhcp-cidr>{},ip6={}",
                    plan.vmid,
                    args.bridge.as_deref().unwrap_or(&cfg.lxc_defaults.bridge),
                    args.gw
                        .as_deref()
                        .map(|g| format!(",gw={g}"))
                        .unwrap_or_else(|| "[,gw=<gw>]".to_string()),
                    cfg.lxc_defaults.ip6,
                )?;
            }
            if let Some(ref boot) = plan.bootstrap {
                writeln!(out, "[dry-run bootstrap] {boot}")?;
            }
        }
        return Ok(());
    }

    let pubkey_path = effective_ssh_public_keys_path(&args, &cfg.lxc_defaults);
    let pubkey_bytes = match pubkey_path {
        Some(ref p) => {
            let expanded = expand_tilde_path(p);
            let bytes = std::fs::read(&expanded).map_err(|e| {
                PvectlError::InvalidInput(format!(
                    "failed reading --ssh-public-keys '{}': {e}",
                    expanded.display()
                ))
            })?;
            if bytes.iter().all(|b| b.is_ascii_whitespace()) {
                return Err(PvectlError::InvalidInput(format!(
                    "SSH public keys file '{}' is empty",
                    expanded.display()
                )));
            }
            Some(bytes)
        }
        None => None,
    };

    let needs_api = args.vmid.is_none() || !is_explicit_template_ref(&template_raw);
    let client = if needs_api {
        Some(coord.client_for_node(&node_cfg)?)
    } else {
        None
    };

    let vmid = match args.vmid {
        Some(id) => id,
        None => client.as_ref().unwrap().get_next_vmid().await?,
    };

    let runner = SshRunner;
    let ssh_host = node_cfg.effective_ssh_host();

    let template_volid = if is_explicit_template_ref(&template_raw) {
        template_raw
    } else {
        resolve_template_volid(
            client.as_ref().unwrap(),
            target_node,
            &template_raw,
            Some((&runner, ssh_host, &ssh_opts)),
        )
        .await?
    };

    let password_cmd = args
        .password_cmd
        .as_deref()
        .or(cfg.lxc_defaults.password_cmd.as_deref());
    let password = match password_cmd {
        Some(cmd) => Some(resolve_password_cmd(cmd).await?),
        None => None,
    };

    let vmid_str = vmid.to_string();
    let exec_pct_args = build_pct_create_args_with_auth(
        &vmid_str,
        &template_volid,
        &args,
        &cfg.lxc_defaults,
        password.as_deref(),
        None,
    );
    let display_pct_args =
        build_pct_create_args(&vmid_str, &template_volid, &args, &cfg.lxc_defaults);
    let pct_cmd_str = format_pct_display(&display_pct_args);

    let lifecycle_res = execute_create_lifecycle(
        &runner,
        ssh_host,
        &ssh_opts,
        vmid,
        &exec_pct_args,
        pubkey_bytes.as_deref(),
        &args,
        &cfg.lxc_defaults,
        bootstrap_cmd.as_deref(),
        DHCP_POLL_ATTEMPTS,
        DHCP_POLL_INTERVAL,
    )
    .await;
    crate::pve::invalidate_guest_cache(&node_cfg);
    let pinned_ip = lifecycle_res?;

    let plan = CtPlan {
        node: target_node.to_string(),
        vmid: vmid_str,
        hostname: args.hostname,
        template: template_volid,
        pct_create: pct_cmd_str,
        pin_dhcp: args.pin_dhcp,
        ip: pinned_ip.clone(),
        bootstrap: bootstrap_cmd,
    };

    if let Some(ip_val) = pinned_ip {
        let rows = vec![vec![
            plan.node.clone(),
            plan.vmid.clone(),
            plan.hostname.clone(),
            ip_val,
            "created".to_string(),
        ]];
        write_output(
            out,
            cfg.output,
            &["NODE", "VMID", "HOSTNAME", "IP", "STATUS"],
            rows,
            &plan,
        )
    } else {
        let rows = vec![vec![
            plan.node.clone(),
            plan.vmid.clone(),
            plan.hostname.clone(),
            "created".to_string(),
        ]];
        write_output(
            out,
            cfg.output,
            &["NODE", "VMID", "HOSTNAME", "STATUS"],
            rows,
            &plan,
        )
    }
}

#[allow(clippy::too_many_arguments)]
async fn execute_create_lifecycle<R: RemoteRunner>(
    runner: &R,
    ssh_host: &str,
    opts: &SshOptions,
    vmid: u64,
    pct_args: &[String],
    pubkey_bytes: Option<&[u8]>,
    args: &CtCreateArgs,
    defaults: &ResolvedLxcDefaults,
    bootstrap_script: Option<&str>,
    dhcp_poll_attempts: usize,
    dhcp_poll_interval: Duration,
) -> Result<Option<String>> {
    let create_res = run_pct_create(runner, ssh_host, opts, pct_args, pubkey_bytes).await;
    if let Err(err) = create_res {
        if !args.no_rollback {
            rollback_ct(runner, ssh_host, opts, vmid).await;
        }
        return Err(err);
    }

    let post_res = execute_post_create(
        runner,
        ssh_host,
        opts,
        vmid,
        args,
        defaults,
        bootstrap_script,
        dhcp_poll_attempts,
        dhcp_poll_interval,
    )
    .await;

    match post_res {
        Ok(pinned_ip) => Ok(pinned_ip),
        Err(err) => {
            if !args.no_rollback {
                rollback_ct(runner, ssh_host, opts, vmid).await;
            }
            Err(err)
        }
    }
}

async fn run_pct_create<R: RemoteRunner>(
    runner: &R,
    ssh_host: &str,
    opts: &SshOptions,
    pct_args: &[String],
    pubkey_bytes: Option<&[u8]>,
) -> Result<()> {
    let out = if let Some(bytes) = pubkey_bytes {
        let mut remote_cmd = vec![
            "sh".to_string(),
            "-c".to_string(),
            "tmp=$(mktemp /tmp/pvectl-sshkeys.XXXXXX) || exit 1; trap 'rm -f \"$tmp\"' EXIT; chmod 600 \"$tmp\" && cat > \"$tmp\" && \"$@\" --ssh-public-keys \"$tmp\"".to_string(),
            "_".to_string(),
            "pct".to_string(),
        ];
        remote_cmd.extend(pct_args.iter().cloned());
        runner
            .exec(ssh_host, &remote_cmd, Some(bytes), opts)
            .await?
    } else {
        let mut remote_cmd = vec!["pct".to_string()];
        remote_cmd.extend(pct_args.iter().cloned());
        runner.exec(ssh_host, &remote_cmd, None, opts).await?
    };

    if out.exit_code != 0 {
        return Err(PvectlError::ExecFailed {
            exit_code: out.exit_code,
            message: non_empty_ssh_err(&out, "pct create"),
        });
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
async fn execute_post_create<R: RemoteRunner>(
    runner: &R,
    ssh_host: &str,
    opts: &SshOptions,
    vmid: u64,
    args: &CtCreateArgs,
    defaults: &ResolvedLxcDefaults,
    bootstrap_script: Option<&str>,
    dhcp_poll_attempts: usize,
    dhcp_poll_interval: Duration,
) -> Result<Option<String>> {
    let vmid_str = vmid.to_string();
    let start_cmd = vec!["pct".to_string(), "start".to_string(), vmid_str.clone()];
    let start_out = runner.exec(ssh_host, &start_cmd, None, opts).await?;
    if start_out.exit_code != 0 {
        return Err(PvectlError::ExecFailed {
            exit_code: start_out.exit_code,
            message: non_empty_ssh_err(&start_out, "pct start"),
        });
    }

    let pinned_ip = if args.pin_dhcp {
        let ip_cidr = poll_dhcp_ipv4(
            runner,
            ssh_host,
            opts,
            vmid,
            dhcp_poll_attempts,
            dhcp_poll_interval,
        )
        .await?;

        let gw = match args.gw.as_deref() {
            Some(g) => Some(g.to_string()),
            None => {
                let gw_cmd = pct_exec_vec(vmid, &["ip", "-4", "route", "show", "default"]);
                let gw_out = runner.exec(ssh_host, &gw_cmd, None, opts).await?;
                if gw_out.exit_code == 0 {
                    parse_default_gw_from_ip_route(&gw_out.stdout)
                } else {
                    None
                }
            }
        };

        let bridge = args.bridge.as_deref().unwrap_or(&defaults.bridge);
        let net0 = build_net0_value(bridge, &ip_cidr, gw.as_deref(), &defaults.ip6);
        let set_cmd = vec![
            "pct".to_string(),
            "set".to_string(),
            vmid_str,
            "--net0".to_string(),
            net0,
        ];
        let set_out = runner.exec(ssh_host, &set_cmd, None, opts).await?;
        if set_out.exit_code != 0 {
            return Err(PvectlError::ExecFailed {
                exit_code: set_out.exit_code,
                message: non_empty_ssh_err(&set_out, "pct set --net0"),
            });
        }
        Some(ip_cidr)
    } else {
        None
    };

    if let Some(script) = bootstrap_script {
        let boot_cmd = pct_exec_vec(vmid, &["sh", "-c", script]);
        let boot_out = runner.exec(ssh_host, &boot_cmd, None, opts).await?;
        if boot_out.exit_code != 0 {
            return Err(PvectlError::ExecFailed {
                exit_code: boot_out.exit_code,
                message: non_empty_ssh_err(&boot_out, "bootstrap"),
            });
        }
    }

    Ok(pinned_ip)
}

pub(crate) async fn poll_dhcp_ipv4<R: RemoteRunner>(
    runner: &R,
    ssh_host: &str,
    opts: &SshOptions,
    vmid: u64,
    attempts: usize,
    interval: Duration,
) -> Result<String> {
    let cmd = pct_exec_vec(
        vmid,
        &[
            "ip", "-4", "-o", "addr", "show", "dev", "eth0", "scope", "global",
        ],
    );
    let max_attempts = attempts.max(1);
    for attempt in 0..max_attempts {
        if let Ok(out) = runner.exec(ssh_host, &cmd, None, opts).await {
            if out.exit_code == 0 {
                if let Some(cidr) = parse_ipv4_cidr_from_ip_addr(&out.stdout) {
                    return Ok(cidr);
                }
            }
        }
        if attempt + 1 < max_attempts && !interval.is_zero() {
            tokio::time::sleep(interval).await;
        }
    }
    Err(PvectlError::Other(format!(
        "failed acquiring DHCP IPv4 address on eth0 for container {vmid} after {max_attempts} attempts"
    )))
}

pub(crate) async fn rollback_ct<R: RemoteRunner>(
    runner: &R,
    ssh_host: &str,
    opts: &SshOptions,
    vmid: u64,
) {
    let vmid_str = vmid.to_string();
    let status_cmd = vec!["pct".to_string(), "status".to_string(), vmid_str.clone()];
    let status_out = match runner.exec(ssh_host, &status_cmd, None, opts).await {
        Ok(o) => o,
        Err(e) => {
            eprintln!("warning: rollback check for CT {vmid} failed: {e}");
            return;
        }
    };
    if status_out.exit_code != 0 {
        return;
    }

    eprintln!("warning: rolling back partial container {vmid} on '{ssh_host}'...");
    let stop_cmd = vec!["pct".to_string(), "stop".to_string(), vmid_str.clone()];
    let _ = runner.exec(ssh_host, &stop_cmd, None, opts).await;

    let destroy_cmd = vec![
        "pct".to_string(),
        "destroy".to_string(),
        vmid_str,
        "--purge".to_string(),
    ];
    match runner.exec(ssh_host, &destroy_cmd, None, opts).await {
        Ok(o) if o.exit_code == 0 => {}
        Ok(o) => {
            eprintln!(
                "warning: rollback destroy failed for CT {vmid}: {}",
                non_empty_ssh_err(&o, "pct destroy")
            );
        }
        Err(e) => {
            eprintln!("warning: rollback destroy failed for CT {vmid}: {e}");
        }
    }
}

pub(crate) fn pct_exec_vec(vmid: u64, guest_cmd: &[&str]) -> Vec<String> {
    let mut cmd = vec![
        "pct".to_string(),
        "exec".to_string(),
        vmid.to_string(),
        "--".to_string(),
    ];
    cmd.extend(guest_cmd.iter().map(|s| (*s).to_string()));
    cmd
}

pub(crate) fn non_empty_ssh_err(out: &SshOutput, context: &str) -> String {
    let err = out.stderr.trim();
    if !err.is_empty() {
        return err.to_string();
    }
    let stdout = out.stdout.trim();
    if !stdout.is_empty() {
        return stdout.to_string();
    }
    format!("{context} exited with status {}", out.exit_code)
}

pub(crate) fn format_pct_display(pct_args: &[String]) -> String {
    let mut parts = Vec::with_capacity(pct_args.len() + 1);
    parts.push("pct".to_string());
    for arg in pct_args {
        parts.push(shell_escape(arg));
    }
    parts.join(" ")
}

pub(crate) async fn resolve_template_volid<R: RemoteRunner>(
    client: &ProxmoxClient,
    node: &str,
    pattern: &str,
    ssh_fallback: Option<(&R, &str, &SshOptions)>,
) -> Result<String> {
    let storages: Vec<String> = client
        .get_storages(node)
        .await?
        .into_iter()
        .filter(|s| {
            s.content
                .as_deref()
                .map(|c| c.split(',').any(|p| p.trim() == "vztmpl"))
                .unwrap_or(true)
        })
        .map(|s| s.storage)
        .collect();

    let mut templates = Vec::new();
    let mut last_err = None;
    for st in storages {
        match client.get_templates(node, &st).await {
            Ok(mut items) => templates.append(&mut items),
            Err(e) => last_err = Some(e),
        }
    }
    if templates.is_empty() {
        if let Some(err) = last_err {
            return Err(err);
        }
    }

    let mut node_arch = match client.get_node_status(node).await {
        Ok(status) => detect_arch_from_node_status(&status),
        Err(_) => None,
    };

    if node_arch.is_none() && has_multiple_candidate_arches(&templates, pattern) {
        if let Some((runner, ssh_host, ssh_opts)) = ssh_fallback {
            let uname_cmd = vec!["uname".to_string(), "-m".to_string()];
            if let Ok(out) = runner.exec(ssh_host, &uname_cmd, None, ssh_opts).await {
                if out.exit_code == 0 {
                    node_arch = normalize_arch(&out.stdout);
                }
            }
        }
    }

    select_newest_template(&templates, pattern, node_arch)
}

fn has_multiple_candidate_arches(templates: &[TemplateInfo], pattern: &str) -> bool {
    let pat_lower = pattern.trim().to_ascii_lowercase();
    let mut arches = Vec::new();
    for tpl in templates {
        let filename = template_filename(&tpl.volid);
        if filename.to_ascii_lowercase().contains(&pat_lower) {
            if let Some(arch) = extract_template_arch(filename) {
                if !arches.contains(&arch) {
                    arches.push(arch);
                }
            }
        }
    }
    arches.len() > 1
}

/// Execute `--password-cmd` locally and return the first stdout line without trailing CR/LF.
pub async fn resolve_password_cmd(cmd: &str) -> Result<String> {
    let owned = cmd.to_string();
    tokio::task::spawn_blocking(move || crate::config::run_secret_cmd(&owned, "--password-cmd"))
        .await
        .map_err(|e| PvectlError::Other(format!("failed joining --password-cmd task: {e}")))?
}

fn effective_ssh_public_keys_path(
    args: &CtCreateArgs,
    defaults: &ResolvedLxcDefaults,
) -> Option<PathBuf> {
    args.ssh_public_keys
        .clone()
        .or_else(|| defaults.ssh_public_keys.as_deref().map(PathBuf::from))
}

fn expand_tilde_path(path: &Path) -> PathBuf {
    let s = path.to_string_lossy();
    if let Some(rest) = s.strip_prefix("~/") {
        if let Ok(home) = std::env::var("HOME").or_else(|_| std::env::var("USERPROFILE")) {
            return PathBuf::from(home).join(rest);
        }
    }
    path.to_path_buf()
}

fn resolve_effective_packages(
    args: &CtCreateArgs,
    defaults: &ResolvedLxcDefaults,
) -> Result<Option<Vec<String>>> {
    if let Some(ref raw) = args.packages {
        return parse_packages_list(raw).map(Some);
    }
    if args.bootstrap {
        if defaults.packages.is_empty() {
            return Err(PvectlError::Config(
                "lxc_defaults.packages must not be empty when --bootstrap is used".to_string(),
            ));
        }
        for pkg in &defaults.packages {
            validate_package_name(pkg)?;
        }
        return Ok(Some(defaults.packages.clone()));
    }
    Ok(None)
}

/// Normalize CPU architecture strings (`x86_64`/`amd64`/`x64`, `aarch64`/`arm64`, `armhf`/`armv7*`).
pub fn normalize_arch(raw: &str) -> Option<&'static str> {
    let lower = raw.trim().to_ascii_lowercase();
    match lower.as_str() {
        "x86_64" | "amd64" | "x64" => Some("amd64"),
        "aarch64" | "arm64" => Some("arm64"),
        "armhf" | "armv7" | "armv7l" => Some("armhf"),
        _ => None,
    }
}

/// Infer Proxmox node architecture (`"amd64"`, `"arm64"`, or `"armhf"`) from `/nodes/{node}/status`.
pub fn detect_arch_from_node_status(status: &Value) -> Option<&'static str> {
    if let Some(kver) = status.get("kversion").and_then(|v| v.as_str()) {
        for token in kver.split(|c: char| !c.is_ascii_alphanumeric() && c != '_') {
            if let Some(arch) = normalize_arch(token) {
                return Some(arch);
            }
        }
    }
    if let Some(model) = status
        .get("cpuinfo")
        .and_then(|c| c.get("model"))
        .and_then(|v| v.as_str())
    {
        let lower = model.to_ascii_lowercase();
        if ["aarch64", "arm", "cortex", "neoverse", "apple"]
            .iter()
            .any(|k| lower.contains(k))
        {
            return Some("arm64");
        }
        if [
            "intel", "amd", "xeon", "ryzen", "epyc", "pentium", "celeron", "x86",
        ]
        .iter()
        .any(|k| lower.contains(k))
        {
            return Some("amd64");
        }
    }
    None
}

/// Return true if `template` is already an explicit volid (`storage:vztmpl/...`) or absolute path.
pub fn is_explicit_template_ref(template: &str) -> bool {
    template.contains(':') || template.starts_with('/')
}

pub(crate) fn template_filename(volid: &str) -> &str {
    volid
        .rsplit('/')
        .next()
        .unwrap_or(volid)
        .rsplit(':')
        .next()
        .unwrap_or(volid)
}

fn extract_template_arch(filename: &str) -> Option<&'static str> {
    for tok in filename.split(['_', '-', '.']) {
        if let Some(arch) = normalize_arch(tok) {
            return Some(arch);
        }
    }
    None
}

pub(crate) fn natural_cmp(a: &str, b: &str) -> Ordering {
    let (ab, bb) = (a.as_bytes(), b.as_bytes());
    let (mut i, mut j) = (0usize, 0usize);

    while i < ab.len() && j < bb.len() {
        if ab[i].is_ascii_digit() && bb[j].is_ascii_digit() {
            let i_start = i;
            while i < ab.len() && ab[i].is_ascii_digit() {
                i += 1;
            }
            let j_start = j;
            while j < bb.len() && bb[j].is_ascii_digit() {
                j += 1;
            }
            let a_num = a[i_start..i].parse::<u64>();
            let b_num = b[j_start..j].parse::<u64>();
            let ord = match (a_num, b_num) {
                (Ok(an), Ok(bn)) => an.cmp(&bn),
                _ => a[i_start..i].cmp(&b[j_start..j]),
            };
            if ord != Ordering::Equal {
                return ord;
            }
            let len_ord = (i - i_start).cmp(&(j - j_start));
            if len_ord != Ordering::Equal {
                return len_ord;
            }
        } else {
            let ord = ab[i].cmp(&bb[j]);
            if ord != Ordering::Equal {
                return ord;
            }
            i += 1;
            j += 1;
        }
    }
    ab.len().cmp(&bb.len())
}

/// Select the newest matching LXC template volid from available templates, filtering by node architecture.
pub fn select_newest_template(
    templates: &[TemplateInfo],
    pattern: &str,
    node_arch: Option<&str>,
) -> Result<String> {
    let trimmed = pattern.trim();
    if trimmed.is_empty() {
        return Err(PvectlError::InvalidInput(
            "template pattern must not be empty".to_string(),
        ));
    }
    let pat_lower = trimmed.to_ascii_lowercase();

    let mut matches: Vec<(&TemplateInfo, &str, Option<&'static str>)> = templates
        .iter()
        .filter_map(|t| {
            let filename = template_filename(&t.volid);
            if filename.to_ascii_lowercase().contains(&pat_lower)
                || t.volid.to_ascii_lowercase().contains(&pat_lower)
            {
                Some((t, filename, extract_template_arch(filename)))
            } else {
                None
            }
        })
        .collect();

    if matches.is_empty() {
        return Err(PvectlError::NotFound {
            target: format!("LXC template matching '{trimmed}'"),
        });
    }

    let pattern_has_arch = extract_template_arch(trimmed).is_some();
    if let Some(expected) = node_arch.and_then(normalize_arch) {
        if !pattern_has_arch {
            let any_have_arch = matches.iter().any(|(_, _, arch)| arch.is_some());
            if any_have_arch {
                matches.retain(|(_, _, arch)| *arch == Some(expected));
                if matches.is_empty() {
                    return Err(PvectlError::NotFound {
                        target: format!("LXC template matching '{trimmed}' for arch '{expected}'"),
                    });
                }
            }
        }
    }

    matches.sort_by(|(ta, fa, _), (tb, fb, _)| {
        natural_cmp(fa, fb).then_with(|| natural_cmp(&ta.volid, &tb.volid))
    });

    Ok(matches.last().unwrap().0.volid.clone())
}

fn validate_package_name(pkg: &str) -> Result<()> {
    if pkg.is_empty()
        || !pkg
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b".+=:_-".contains(&b))
    {
        return Err(PvectlError::InvalidInput(format!(
            "invalid Debian package name '{pkg}'"
        )));
    }
    Ok(())
}

/// Parse a space- or comma-separated package list and validate package tokens.
pub fn parse_packages_list(raw: &str) -> Result<Vec<String>> {
    let mut pkgs = Vec::new();
    for part in raw.split(|c: char| c.is_ascii_whitespace() || c == ',') {
        if part.is_empty() {
            continue;
        }
        validate_package_name(part)?;
        pkgs.push(part.to_string());
    }
    if pkgs.is_empty() {
        return Err(PvectlError::InvalidInput(
            "--packages must specify at least one package".to_string(),
        ));
    }
    Ok(pkgs)
}

fn validate_cidr(cidr: &str) -> Result<()> {
    let (addr_str, prefix_str) = cidr.split_once('/').ok_or_else(|| {
        PvectlError::InvalidInput(format!(
            "invalid --ip '{cidr}': expected 'dhcp', 'manual', or <IP>/<prefix>"
        ))
    })?;
    let addr: IpAddr = addr_str
        .parse()
        .map_err(|_| PvectlError::InvalidInput(format!("invalid IP address in --ip '{cidr}'")))?;
    let prefix: u8 = prefix_str
        .parse()
        .map_err(|_| PvectlError::InvalidInput(format!("invalid CIDR prefix in --ip '{cidr}'")))?;
    let max_prefix = match addr {
        IpAddr::V4(_) => 32,
        IpAddr::V6(_) => 128,
    };
    if prefix > max_prefix {
        return Err(PvectlError::InvalidInput(format!(
            "invalid CIDR prefix '/{prefix}' in --ip '{cidr}'"
        )));
    }
    Ok(())
}

/// Validate `--ip`, `--gw`, and `--pin-dhcp` network options for `ct create`.
pub fn validate_create_network(args: &CtCreateArgs, defaults: &ResolvedLxcDefaults) -> Result<()> {
    if let Some(ref ip) = args.ip {
        if args.pin_dhcp && !ip.eq_ignore_ascii_case("dhcp") {
            return Err(PvectlError::InvalidInput(
                "--pin-dhcp cannot be combined with a static --ip".to_string(),
            ));
        }
        if !ip.eq_ignore_ascii_case("dhcp") && !ip.eq_ignore_ascii_case("manual") {
            validate_cidr(ip)?;
        }
    }

    let effective_ip = args.ip.as_deref().unwrap_or(&defaults.ip);
    if let Some(ref gw) = args.gw {
        gw.parse::<IpAddr>()
            .map_err(|_| PvectlError::InvalidInput(format!("invalid gateway IP '{gw}'")))?;
        if effective_ip.eq_ignore_ascii_case("dhcp") && !args.pin_dhcp {
            return Err(PvectlError::InvalidInput(
                "--gw requires a static --ip or --pin-dhcp".to_string(),
            ));
        }
    }
    Ok(())
}

/// Format Proxmox `--net0` configuration string.
pub fn build_net0_value(bridge: &str, ip: &str, gw: Option<&str>, ip6: &str) -> String {
    let mut parts = vec![
        "name=eth0".to_string(),
        format!("bridge={bridge}"),
        format!("ip={ip}"),
    ];
    if let Some(g) = gw {
        if !g.is_empty() {
            parts.push(format!("gw={g}"));
        }
    }
    if !ip6.is_empty() {
        parts.push(format!("ip6={ip6}"));
    }
    parts.join(",")
}

/// Extract the first non-loopback/non-link-local IPv4 CIDR from `ip -4 -o addr show` output.
pub fn parse_ipv4_cidr_from_ip_addr(stdout: &str) -> Option<String> {
    for line in stdout.lines() {
        let tokens: Vec<&str> = line.split_whitespace().collect();
        for pair in tokens.windows(2) {
            if pair[0] == "inet" {
                let cidr = pair[1];
                if let Some((ip, _)) = cidr.split_once('/') {
                    if !ip.starts_with("127.") && !ip.starts_with("169.254.") {
                        return Some(cidr.to_string());
                    }
                }
            }
        }
    }
    None
}

/// Extract the default gateway IPv4 address from `ip -4 route show default` output.
pub fn parse_default_gw_from_ip_route(stdout: &str) -> Option<String> {
    for line in stdout.lines() {
        let tokens: Vec<&str> = line.split_whitespace().collect();
        if tokens.first() == Some(&"default") {
            for pair in tokens.windows(2) {
                if pair[0] == "via" && pair[1].parse::<IpAddr>().is_ok() {
                    return Some(pair[1].to_string());
                }
            }
        }
    }
    None
}

pub(crate) fn ensure_guest_kind(name: &str, actual: GuestKind, expected: GuestKind) -> Result<()> {
    if actual == expected {
        return Ok(());
    }
    let msg = match expected {
        GuestKind::Lxc => format!("target '{name}' is a QEMU VM, not an LXC container"),
        GuestKind::Qemu => format!("target '{name}' is an LXC container, not a QEMU VM"),
    };
    Err(PvectlError::InvalidInput(msg))
}

/// Resolve a guest filtering API queries by `expected_kind` first, probing the opposite kind
/// only on `NotFound` so mismatched `ct`/`vm` targets still return a descriptive `InvalidInput`.
pub(crate) async fn resolve_expected_guest(
    coord: &MultiNodeCoordinator,
    cfg: &ResolvedConfig,
    target: &str,
    expected_kind: GuestKind,
) -> Result<(GuestInfo, NodeConfig, ProxmoxClient)> {
    let opts = TargetResolveOptions {
        kind: Some(expected_kind),
        ..Default::default()
    };
    match coord
        .resolve_guest_with(cfg, target, cfg.default_node.as_deref(), opts)
        .await
    {
        Ok(found) => Ok(found),
        Err(not_found @ PvectlError::NotFound { .. }) => {
            let other_kind = match expected_kind {
                GuestKind::Lxc => GuestKind::Qemu,
                GuestKind::Qemu => GuestKind::Lxc,
            };
            let probe_opts = TargetResolveOptions {
                kind: Some(other_kind),
                ..Default::default()
            };
            if let Ok((other_guest, _, _)) = coord
                .resolve_guest_with(cfg, target, cfg.default_node.as_deref(), probe_opts)
                .await
            {
                ensure_guest_kind(&other_guest.name, other_guest.kind, expected_kind)?;
            }
            Err(not_found)
        }
        Err(err) => Err(err),
    }
}

/// Resolve a guest using the zero-discovery fast-path when `-n <node>` (or `<node>/<vmid>`
/// alias) and a numeric `<vmid>` are available, falling back to [`resolve_expected_guest`].
pub(crate) async fn resolve_expected_guest_fast_path(
    coord: &MultiNodeCoordinator,
    cfg: &ResolvedConfig,
    target: &str,
    expected_kind: GuestKind,
) -> Result<(GuestInfo, NodeConfig, ProxmoxClient)> {
    let (effective_node, effective_target) =
        resolve_alias(&cfg.aliases, target, cfg.default_node.as_deref())?;
    if let Some((guest, node_cfg)) =
        try_fast_path_guest(cfg, effective_node, effective_target, expected_kind)?
    {
        let client = coord.client_for_node(node_cfg)?;
        return Ok((guest, node_cfg.clone(), client));
    }
    resolve_expected_guest(coord, cfg, target, expected_kind).await
}

pub(crate) async fn map_missing_guest_error(
    client: &ProxmoxClient,
    guest: &GuestInfo,
    expected_kind: GuestKind,
    err: PvectlError,
) -> PvectlError {
    if !is_missing_guest_error(&err) {
        return err;
    }
    let other_kind = match expected_kind {
        GuestKind::Lxc => GuestKind::Qemu,
        GuestKind::Qemu => GuestKind::Lxc,
    };
    if let Ok(val) = client
        .get_guest_status(&guest.node, other_kind, guest.vmid)
        .await
    {
        let other_name = val
            .get("name")
            .and_then(|v| v.as_str())
            .filter(|s| !s.is_empty())
            .map(str::to_string)
            .unwrap_or_else(|| guest.vmid.to_string());
        if let Err(kind_err) = ensure_guest_kind(&other_name, other_kind, expected_kind) {
            return kind_err;
        }
    }
    PvectlError::NotFound {
        target: format!("{}/{}", guest.node, guest.vmid),
    }
}

/// On fast-path targets (`status == "unknown"`), probe `/status/current` once to verify guest
/// existence and expected kind while populating `guest.status` and `guest.name`.
pub(crate) async fn verify_fast_path_guest_status(
    client: &ProxmoxClient,
    guest: &mut GuestInfo,
    expected_kind: GuestKind,
) -> Result<()> {
    if !guest.status.eq_ignore_ascii_case("unknown") {
        return Ok(());
    }
    let val = match client
        .get_guest_status(&guest.node, expected_kind, guest.vmid)
        .await
    {
        Ok(val) => val,
        Err(err) => {
            return Err(map_missing_guest_error(client, guest, expected_kind, err).await);
        }
    };
    if let Some(status) = val
        .get("status")
        .and_then(|v| v.as_str())
        .filter(|s| !s.is_empty())
    {
        guest.status = status.to_string();
    }
    if let Some(name) = val
        .get("name")
        .and_then(|v| v.as_str())
        .filter(|s| !s.is_empty())
    {
        guest.name = name.to_string();
    }
    Ok(())
}

pub(crate) async fn run_guest_power_args(
    args: GuestPowerArgs,
    expected_kind: GuestKind,
    action: &str,
    cfg: &ResolvedConfig,
    out: &mut dyn Write,
) -> Result<()> {
    let is_bulk = args.all || args.match_glob.is_some();
    if args.target.is_some() && is_bulk {
        return Err(PvectlError::InvalidInput(
            "cannot combine <TARGET> with --all or --match".to_string(),
        ));
    }
    if args.target.is_none() && !is_bulk {
        return Err(PvectlError::InvalidInput(
            "specify <TARGET>, --all, or --match <GLOB>".to_string(),
        ));
    }
    if let Some(target) = args.target {
        return run_guest_power(&target, expected_kind, action, args.wait, cfg, out).await;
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

    let coord = MultiNodeCoordinator::from_config(cfg);
    let (all_guests, warnings) = coord
        .list_guests_by_kind(cfg, cfg.default_node.as_deref(), Some(expected_kind))
        .await?;
    for warn in warnings {
        eprintln!("warning: {warn}");
    }

    let mut targets: Vec<GuestInfo> = all_guests
        .into_iter()
        .filter(|g| matcher.as_ref().is_none_or(|m| m.is_match(&g.name)))
        .collect();
    targets.sort_by(|a, b| a.node.cmp(&b.node).then_with(|| a.vmid.cmp(&b.vmid)));

    if targets.is_empty() {
        return Err(PvectlError::NotFound {
            target: format!("matching {} guests", expected_kind.label()),
        });
    }

    let sem = Arc::new(Semaphore::new(cfg.concurrency.max(1)));
    let wait = args.wait;
    let futures = targets.into_iter().map(|guest| {
        let sem = Arc::clone(&sem);
        let coord = &coord;
        async move {
            let _permit = sem.acquire().await.ok();
            let res: Result<(&NodeConfig, Value, Option<String>)> = async {
                let node_cfg =
                    cfg.nodes
                        .iter()
                        .find(|n| n.name == guest.node)
                        .ok_or_else(|| PvectlError::NotFound {
                            target: guest.node.clone(),
                        })?;
                let client = coord.client_for_node(node_cfg)?;
                let upid = client
                    .guest_power_action(&guest.node, expected_kind, guest.vmid, action)
                    .await?;
                let task_status = if wait {
                    let st = client
                        .wait_for_upid_value(&guest.node, &upid, cfg.timeout_secs)
                        .await?;
                    Some(st.exitstatus.unwrap_or_else(|| "OK".to_string()))
                } else {
                    None
                };
                Ok((node_cfg, upid, task_status))
            }
            .await;
            match res {
                Ok((node_cfg, upid, task_status)) => Ok((guest, node_cfg, upid, task_status)),
                Err(err) => Err((guest, err)),
            }
        }
    });

    #[derive(Serialize)]
    struct BulkPowerResult {
        node: String,
        vmid: u64,
        name: String,
        action: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        upid: Option<Value>,
        #[serde(skip_serializing_if = "Option::is_none")]
        task_status: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        error: Option<String>,
    }

    let mut results = Vec::new();
    let mut touched_nodes: HashSet<String> = HashSet::new();
    let mut failed_count = 0usize;

    for outcome in join_all(futures).await {
        match outcome {
            Ok((guest, node_cfg, upid, task_status)) => {
                if touched_nodes.insert(node_cfg.name.clone()) {
                    crate::pve::invalidate_guest_cache(node_cfg);
                }
                results.push(BulkPowerResult {
                    node: guest.node,
                    vmid: guest.vmid,
                    name: guest.name,
                    action: action.to_string(),
                    upid: Some(upid),
                    task_status,
                    error: None,
                });
            }
            Err((guest, err)) => {
                failed_count += 1;
                results.push(BulkPowerResult {
                    node: guest.node,
                    vmid: guest.vmid,
                    name: guest.name,
                    action: action.to_string(),
                    upid: None,
                    task_status: wait.then(|| "ERROR".to_string()),
                    error: Some(err.to_string()),
                });
            }
        }
    }

    if wait {
        let rows = results
            .iter()
            .map(|r| {
                let raw = r
                    .error
                    .as_deref()
                    .or(r.task_status.as_deref())
                    .unwrap_or("OK");
                let status = if cfg.output == OutputFormat::Table {
                    let key = if r.error.is_some() { "error" } else { raw };
                    let styled = style_status(key);
                    if r.error.is_some() {
                        format!("{styled}: {raw}")
                    } else {
                        styled
                    }
                } else {
                    raw.to_string()
                };
                vec![
                    r.node.clone(),
                    r.vmid.to_string(),
                    r.name.clone(),
                    r.action.clone(),
                    status,
                ]
            })
            .collect();
        write_output(
            out,
            cfg.output,
            &["NODE", "VMID", "NAME", "ACTION", "STATUS"],
            rows,
            &results,
        )?;
    } else {
        let rows = results
            .iter()
            .map(|r| {
                let col = r
                    .error
                    .as_ref()
                    .map(|e| format!("ERROR: {e}"))
                    .or_else(|| r.upid.as_ref().and_then(|v| v.as_str()).map(str::to_string))
                    .unwrap_or_else(|| "-".to_string());
                vec![
                    r.node.clone(),
                    r.vmid.to_string(),
                    r.name.clone(),
                    r.action.clone(),
                    col,
                ]
            })
            .collect();
        write_output(
            out,
            cfg.output,
            &["NODE", "VMID", "NAME", "ACTION", "UPID"],
            rows,
            &results,
        )?;
    }

    if failed_count > 0 {
        return Err(PvectlError::Other(format!(
            "{failed_count} of {} {action} operations failed",
            results.len()
        )));
    }
    Ok(())
}

pub(crate) async fn run_guest_power(
    target: &str,
    expected_kind: GuestKind,
    action: &str,
    wait: bool,
    cfg: &ResolvedConfig,
    out: &mut dyn Write,
) -> Result<()> {
    let coord = MultiNodeCoordinator::from_config(cfg);
    let (guest, node_cfg, client) =
        resolve_expected_guest_fast_path(&coord, cfg, target, expected_kind).await?;

    let upid = match client
        .guest_power_action(&guest.node, guest.kind, guest.vmid, action)
        .await
    {
        Ok(upid) => upid,
        Err(err) => {
            return Err(map_missing_guest_error(&client, &guest, expected_kind, err).await);
        }
    };

    let task_status = if wait {
        let st = client
            .wait_for_upid_value(&guest.node, &upid, cfg.timeout_secs)
            .await?;
        Some(st.exitstatus.unwrap_or_else(|| "OK".to_string()))
    } else {
        None
    };
    crate::pve::invalidate_guest_cache(&node_cfg);

    #[derive(Serialize)]
    struct PowerResult {
        node: String,
        vmid: u64,
        name: String,
        action: String,
        upid: serde_json::Value,
        #[serde(skip_serializing_if = "Option::is_none")]
        task_status: Option<String>,
    }
    let res = PowerResult {
        node: guest.node,
        vmid: guest.vmid,
        name: guest.name,
        action: action.to_string(),
        upid,
        task_status: task_status.clone(),
    };
    if let Some(status) = task_status {
        let styled = if cfg.output == OutputFormat::Table {
            style_status(&status)
        } else {
            status
        };
        let rows = vec![vec![
            res.node.clone(),
            res.vmid.to_string(),
            res.name.clone(),
            res.action.clone(),
            styled,
        ]];
        write_output(
            out,
            cfg.output,
            &["NODE", "VMID", "NAME", "ACTION", "STATUS"],
            rows,
            &res,
        )
    } else {
        let rows = vec![vec![
            res.node.clone(),
            res.vmid.to_string(),
            res.name.clone(),
            res.action.clone(),
        ]];
        write_output(
            out,
            cfg.output,
            &["NODE", "VMID", "NAME", "ACTION"],
            rows,
            &res,
        )
    }
}

pub(crate) async fn run_guest_status(
    target: &str,
    expected_kind: GuestKind,
    cfg: &ResolvedConfig,
    out: &mut dyn Write,
) -> Result<()> {
    let coord = MultiNodeCoordinator::from_config(cfg);
    let (guest, _node, client) =
        resolve_expected_guest_fast_path(&coord, cfg, target, expected_kind).await?;

    let val = match client
        .get_guest_status(&guest.node, guest.kind, guest.vmid)
        .await
    {
        Ok(val) => val,
        Err(err) => {
            return Err(map_missing_guest_error(&client, &guest, expected_kind, err).await);
        }
    };
    let name = val
        .get("name")
        .and_then(|v| v.as_str())
        .filter(|s| !s.is_empty())
        .unwrap_or(&guest.name)
        .to_string();
    let status = val
        .get("status")
        .and_then(|v| v.as_str())
        .unwrap_or(&guest.status)
        .to_string();
    let styled = if cfg.output == OutputFormat::Table {
        style_status(&status)
    } else {
        status
    };
    let rows = vec![vec![
        guest.node.clone(),
        guest.vmid.to_string(),
        name,
        styled,
    ]];
    write_output(
        out,
        cfg.output,
        &["NODE", "VMID", "NAME", "STATUS"],
        rows,
        &val,
    )
}

pub(crate) async fn run_guest_clone(
    args: GuestCloneArgs,
    expected_kind: GuestKind,
    cfg: &ResolvedConfig,
    out: &mut dyn Write,
) -> Result<()> {
    let coord = MultiNodeCoordinator::from_config(cfg);
    let (guest, node_cfg, client) =
        resolve_expected_guest_fast_path(&coord, cfg, &args.source, expected_kind).await?;

    let newid = match args.newid {
        Some(id) => id,
        None => client.get_next_vmid().await?,
    };

    let opts = CloneOptions {
        newid,
        name: args.name.as_deref(),
        target: args.target_node.as_deref(),
        storage: args.storage.as_deref(),
        full: args.full,
    };

    let upid = match client
        .clone_guest(&guest.node, guest.kind, guest.vmid, &opts)
        .await
    {
        Ok(upid) => upid,
        Err(err) => {
            return Err(map_missing_guest_error(&client, &guest, expected_kind, err).await);
        }
    };

    let task_status = if args.wait {
        let st = client
            .wait_for_upid_value(&guest.node, &upid, cfg.timeout_secs)
            .await?;
        Some(st.exitstatus.unwrap_or_else(|| "OK".to_string()))
    } else {
        None
    };
    crate::pve::invalidate_guest_cache(&node_cfg);
    if let Some(ref target_node) = args.target_node {
        if let Some(target_cfg) = cfg.nodes.iter().find(|n| n.name == *target_node) {
            crate::pve::invalidate_guest_cache(target_cfg);
        }
    }

    #[derive(Serialize)]
    struct CloneResult {
        node: String,
        source_vmid: u64,
        source_name: String,
        newid: u64,
        #[serde(skip_serializing_if = "Option::is_none")]
        name: Option<String>,
        target_node: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        storage: Option<String>,
        full: bool,
        upid: serde_json::Value,
        #[serde(skip_serializing_if = "Option::is_none")]
        task_status: Option<String>,
    }

    let res = CloneResult {
        node: guest.node.clone(),
        source_vmid: guest.vmid,
        source_name: guest.name,
        newid,
        name: args.name,
        target_node: args.target_node.unwrap_or(guest.node),
        storage: args.storage,
        full: args.full,
        upid,
        task_status: task_status.clone(),
    };

    let name_col = res.name.as_deref().unwrap_or("-").to_string();
    if let Some(status) = task_status {
        let styled = if cfg.output == OutputFormat::Table {
            style_status(&status)
        } else {
            status
        };
        let rows = vec![vec![
            res.node.clone(),
            res.source_vmid.to_string(),
            res.newid.to_string(),
            name_col,
            res.target_node.clone(),
            styled,
        ]];
        write_output(
            out,
            cfg.output,
            &["NODE", "SOURCE", "NEWID", "NAME", "TARGET", "STATUS"],
            rows,
            &res,
        )
    } else {
        let rows = vec![vec![
            res.node.clone(),
            res.source_vmid.to_string(),
            res.newid.to_string(),
            name_col,
            res.target_node.clone(),
        ]];
        write_output(
            out,
            cfg.output,
            &["NODE", "SOURCE", "NEWID", "NAME", "TARGET"],
            rows,
            &res,
        )
    }
}

pub(crate) async fn run_guest_rm(
    args: GuestRmArgs,
    expected_kind: GuestKind,
    cfg: &ResolvedConfig,
    out: &mut dyn Write,
) -> Result<()> {
    if !args.force {
        let kind_cmd = match expected_kind {
            GuestKind::Lxc => "ct",
            GuestKind::Qemu => "vm",
        };
        return Err(PvectlError::InvalidInput(format!(
            "refusing to destroy {} '{}' without --force or --yes (pass `pvectl {kind_cmd} rm {} --force`)",
            expected_kind.label(),
            args.target,
            args.target
        )));
    }

    let coord = MultiNodeCoordinator::from_config(cfg);
    let (guest, node_cfg, client) =
        resolve_expected_guest_fast_path(&coord, cfg, &args.target, expected_kind).await?;

    let upid = match client
        .destroy_guest(&guest.node, guest.kind, guest.vmid, args.purge)
        .await
    {
        Ok(upid) => upid,
        Err(err) => {
            return Err(map_missing_guest_error(&client, &guest, expected_kind, err).await);
        }
    };

    let task_status = if args.wait {
        let st = client
            .wait_for_upid_value(&guest.node, &upid, cfg.timeout_secs)
            .await?;
        Some(st.exitstatus.unwrap_or_else(|| "OK".to_string()))
    } else {
        None
    };
    crate::pve::invalidate_guest_cache(&node_cfg);

    #[derive(Serialize)]
    struct RmResult {
        node: String,
        vmid: u64,
        name: String,
        action: String,
        purge: bool,
        upid: serde_json::Value,
        #[serde(skip_serializing_if = "Option::is_none")]
        task_status: Option<String>,
    }

    let res = RmResult {
        node: guest.node,
        vmid: guest.vmid,
        name: guest.name,
        action: "destroy".to_string(),
        purge: args.purge,
        upid,
        task_status: task_status.clone(),
    };

    if let Some(status) = task_status {
        let styled = if cfg.output == OutputFormat::Table {
            style_status(&status)
        } else {
            status
        };
        let rows = vec![vec![
            res.node.clone(),
            res.vmid.to_string(),
            res.name.clone(),
            res.action.clone(),
            styled,
        ]];
        write_output(
            out,
            cfg.output,
            &["NODE", "VMID", "NAME", "ACTION", "STATUS"],
            rows,
            &res,
        )
    } else {
        let rows = vec![vec![
            res.node.clone(),
            res.vmid.to_string(),
            res.name.clone(),
            res.action.clone(),
        ]];
        write_output(
            out,
            cfg.output,
            &["NODE", "VMID", "NAME", "ACTION"],
            rows,
            &res,
        )
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub(crate) struct GuestWaitResult {
    pub node: String,
    pub vmid: u64,
    pub name: String,
    pub kind: String,
    pub status: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ip: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ready: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub probe: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ports: Option<Vec<u16>>,
    pub elapsed_ms: u64,
}

fn validate_wait_args(args: &GuestWaitArgs) -> Result<()> {
    if args.status == StatusFilter::Stopped && (args.ip || args.ready || !args.ports.is_empty()) {
        return Err(PvectlError::InvalidInput(
            "--status stopped cannot be combined with --ip, --ready, or --port".to_string(),
        ));
    }
    if args.ports.contains(&0) {
        return Err(PvectlError::InvalidInput(
            "port must be between 1 and 65535".to_string(),
        ));
    }
    Ok(())
}

fn dedup_ports(ports: &[u16]) -> Vec<u16> {
    let mut unique = Vec::with_capacity(ports.len());
    for &port in ports {
        if !unique.contains(&port) {
            unique.push(port);
        }
    }
    unique
}

fn format_pending_ports(ports: &[u16], host: Option<&str>) -> String {
    let csv = ports
        .iter()
        .map(u16::to_string)
        .collect::<Vec<_>>()
        .join(",");
    match host {
        Some(h) => format!("reachable on TCP port(s) {csv} ({h})"),
        None => format!("reachable on TCP port(s) {csv}"),
    }
}

pub(crate) async fn run_guest_wait(
    args: GuestWaitArgs,
    expected_kind: GuestKind,
    cfg: &ResolvedConfig,
    out: &mut dyn Write,
) -> Result<()> {
    validate_wait_args(&args)?;

    let coord = MultiNodeCoordinator::from_config(cfg);
    let (guest, node_cfg, client) =
        resolve_expected_guest_fast_path(&coord, cfg, &args.target, expected_kind).await?;

    let timeout = (cfg.timeout_secs > 0).then(|| Duration::from_secs(cfg.timeout_secs));
    let res = wait_for_guest_with(
        &client,
        &guest,
        &node_cfg,
        &args,
        timeout,
        &SshRunner,
        Duration::from_millis(250),
        Duration::from_secs(2),
    )
    .await?;

    crate::pve::invalidate_guest_cache(&node_cfg);
    render_guest_wait_result(&res, cfg.output, out)
}

/// Build the Proxmox web UI console URL for an LXC container or QEMU VM.
pub fn build_console_url(
    api_url: &str,
    node: &str,
    vmid: u64,
    kind: GuestKind,
    console_type: ConsoleType,
) -> Result<String> {
    let mut url = url::Url::parse(api_url.trim()).map_err(|e| PvectlError::InvalidUrl {
        url: api_url.to_string(),
        reason: e.to_string(),
    })?;
    url.set_path("/");
    url.set_query(None);
    let console_val = match kind {
        GuestKind::Lxc => "lxc",
        GuestKind::Qemu => "kvm",
    };
    url.query_pairs_mut()
        .append_pair("console", console_val)
        .append_pair(console_type.as_str(), "1")
        .append_pair("vmid", &vmid.to_string())
        .append_pair("node", node);
    Ok(url.to_string())
}

pub(crate) async fn run_guest_console(
    args: GuestConsoleArgs,
    expected_kind: GuestKind,
    cfg: &ResolvedConfig,
    out: &mut dyn Write,
) -> Result<()> {
    let (effective_node, effective_target) =
        resolve_alias(&cfg.aliases, &args.target, cfg.default_node.as_deref())?;
    let (guest, node_cfg) = if let Some((g, n)) =
        try_fast_path_guest(cfg, effective_node, effective_target, expected_kind)?
    {
        (g, n.clone())
    } else {
        let coord = MultiNodeCoordinator::from_config(cfg);
        let (g, n, _client) =
            resolve_expected_guest_fast_path(&coord, cfg, &args.target, expected_kind).await?;
        (g, n)
    };

    let url = build_console_url(
        &node_cfg.api_url,
        &guest.node,
        guest.vmid,
        guest.kind,
        args.console_type,
    )?;

    if cfg.output == OutputFormat::Plain {
        writeln!(out, "{url}")?;
        return Ok(());
    }

    #[derive(Serialize)]
    struct GuestConsoleResult {
        node: String,
        #[serde(rename = "type")]
        kind: String,
        vmid: u64,
        console_type: String,
        url: String,
    }

    let res = GuestConsoleResult {
        node: guest.node.clone(),
        kind: guest.kind.label().to_string(),
        vmid: guest.vmid,
        console_type: args.console_type.as_str().to_string(),
        url: url.clone(),
    };
    let rows = vec![vec![
        res.node.clone(),
        res.kind.clone(),
        res.vmid.to_string(),
        res.console_type.clone(),
        res.url.clone(),
    ]];
    write_output(
        out,
        cfg.output,
        &["NODE", "TYPE", "VMID", "CONSOLE", "URL"],
        rows,
        &res,
    )
}

#[allow(clippy::too_many_arguments)]
pub(crate) async fn wait_for_guest_with<R: RemoteRunner>(
    client: &ProxmoxClient,
    guest: &GuestInfo,
    node_cfg: &NodeConfig,
    args: &GuestWaitArgs,
    timeout: Option<Duration>,
    runner: &R,
    initial_poll: Duration,
    max_poll: Duration,
) -> Result<GuestWaitResult> {
    validate_wait_args(args)?;

    let target_status = args.status.as_str();
    let ports = dedup_ports(&args.ports);
    let start = Instant::now();
    let deadline = timeout.map(|d| start + d);
    let mut poll_interval = initial_poll;
    let mut last_pending = target_status.to_string();
    let mut resolved_name = guest.name.clone();

    loop {
        let mut ready_now = true;
        let mut discovered_ip: Option<String> = None;
        let mut probe: Option<String> = None;

        match client
            .get_guest_status(&guest.node, guest.kind, guest.vmid)
            .await
        {
            Ok(val) => {
                if let Some(name) = val
                    .get("name")
                    .and_then(|v| v.as_str())
                    .filter(|s| !s.is_empty())
                {
                    resolved_name = name.to_string();
                }
                let status = val
                    .get("status")
                    .and_then(|v| v.as_str())
                    .unwrap_or("unknown");
                if !status.eq_ignore_ascii_case(target_status) {
                    last_pending = format!("{target_status} (current status: {status})");
                    ready_now = false;
                }
            }
            Err(e @ PvectlError::Auth { .. }) => return Err(e),
            Err(e) if is_missing_guest_error(&e) => {
                return Err(map_missing_guest_error(client, guest, guest.kind, e).await);
            }
            Err(e) => {
                last_pending = format!("{target_status} (status check failed: {e})");
                ready_now = false;
            }
        }

        if ready_now && (args.ip || !ports.is_empty()) {
            let ifaces_res = match guest.kind {
                GuestKind::Lxc => client.get_lxc_interfaces(&guest.node, guest.vmid).await,
                GuestKind::Qemu => client.get_qemu_interfaces(&guest.node, guest.vmid).await,
            };
            match ifaces_res {
                Ok(ifaces) => {
                    discovered_ip = select_primary_ip(&ifaces, false)
                        .or_else(|| select_primary_ip(&ifaces, true));
                }
                Err(e @ PvectlError::Auth { .. }) => return Err(e),
                Err(_) => {
                    discovered_ip = None;
                }
            }
            if args.ip && discovered_ip.is_none() {
                last_pending = "assigned a primary IP address".to_string();
                ready_now = false;
            }
        }

        if ready_now && args.ready {
            if deadline.is_some_and(|d| Instant::now() >= d) {
                last_pending = match guest.kind {
                    GuestKind::Lxc => "ready (pct exec)".to_string(),
                    GuestKind::Qemu => "ready (guest agent / SSH)".to_string(),
                };
                ready_now = false;
            } else {
                let probe_timeout = deadline
                    .map(|d| {
                        d.saturating_duration_since(Instant::now())
                            .as_secs()
                            .clamp(1, 5)
                    })
                    .unwrap_or(5);
                let probe_opts = SshOptions {
                    timeout_secs: probe_timeout,
                    control_master: false,
                    control_persist_secs: 0,
                    inherit_stdin: false,
                };
                match guest.kind {
                    GuestKind::Lxc => {
                        let cmd = pct_exec_vec(guest.vmid, &["true"]);
                        match runner
                            .exec(node_cfg.effective_ssh_host(), &cmd, None, &probe_opts)
                            .await
                        {
                            Ok(out) if out.exit_code == 0 => {
                                probe = Some("pct".to_string());
                            }
                            _ => {
                                last_pending = "ready (pct exec)".to_string();
                                ready_now = false;
                            }
                        }
                    }
                    GuestKind::Qemu => match client.agent_ping(&guest.node, guest.vmid).await {
                        Ok(()) => {
                            probe = Some("agent".to_string());
                        }
                        Err(e @ PvectlError::Auth { .. }) => return Err(e),
                        Err(_) => {
                            if deadline.is_some_and(|d| Instant::now() >= d) {
                                last_pending = "ready (guest agent / SSH)".to_string();
                                ready_now = false;
                            } else {
                                let ssh_host = match discovered_ip.as_deref() {
                                    Some(ip) => ip.to_string(),
                                    None => {
                                        let mut guest_with_name = guest.clone();
                                        guest_with_name.name = resolved_name.clone();
                                        resolve_qemu_ssh_host(&guest_with_name, client).await
                                    }
                                };
                                match runner
                                    .exec(&ssh_host, &["true".to_string()], None, &probe_opts)
                                    .await
                                {
                                    Ok(out) if out.exit_code == 0 => {
                                        probe = Some("ssh".to_string());
                                    }
                                    _ => {
                                        last_pending = "ready (guest agent / SSH)".to_string();
                                        ready_now = false;
                                    }
                                }
                            }
                        }
                    },
                }
            }
        }

        if ready_now && !ports.is_empty() {
            let host = discovered_ip
                .as_deref()
                .or_else(|| (!resolved_name.is_empty()).then_some(resolved_name.as_str()));
            if deadline.is_some_and(|d| Instant::now() >= d) {
                if !last_pending.starts_with("reachable on TCP port(s)") {
                    last_pending = format_pending_ports(&ports, host);
                }
                ready_now = false;
            } else {
                match host {
                    Some(host) => {
                        let probe_timeout = deadline
                            .map(|d| {
                                d.saturating_duration_since(Instant::now())
                                    .min(Duration::from_secs(2))
                            })
                            .unwrap_or(Duration::from_secs(2));
                        let results =
                            futures::future::join_all(ports.iter().map(|&port| async move {
                                (port, runner.check_port(host, port, probe_timeout).await)
                            }))
                            .await;
                        let pending: Vec<u16> = results
                            .into_iter()
                            .filter_map(|(port, ok)| (!ok).then_some(port))
                            .collect();
                        if !pending.is_empty() {
                            last_pending = format_pending_ports(&pending, Some(host));
                            ready_now = false;
                        }
                    }
                    None => {
                        last_pending = "assigned an IP address for TCP port check".to_string();
                        ready_now = false;
                    }
                }
            }
        }

        if ready_now {
            return Ok(GuestWaitResult {
                node: guest.node.clone(),
                vmid: guest.vmid,
                name: resolved_name,
                kind: guest.kind.label().to_string(),
                status: target_status.to_string(),
                ip: discovered_ip,
                ready: args.ready.then_some(true),
                probe,
                ports: (!ports.is_empty()).then_some(ports),
                elapsed_ms: start.elapsed().as_millis() as u64,
            });
        }

        if let Some(d) = deadline {
            let now = Instant::now();
            if now >= d {
                return Err(PvectlError::Timeout {
                    secs: timeout.map(|t| t.as_secs()).unwrap_or(0),
                    context: format!(
                        "waiting for {} {}/{} ({}) to become {last_pending}",
                        guest.kind.label(),
                        guest.node,
                        guest.vmid,
                        resolved_name
                    ),
                });
            }
            let sleep_for = poll_interval.min(d.saturating_duration_since(now));
            if !sleep_for.is_zero() {
                tokio::time::sleep(sleep_for).await;
            }
        } else if !poll_interval.is_zero() {
            tokio::time::sleep(poll_interval).await;
        }
        poll_interval = poll_interval.saturating_mul(2).min(max_poll);
    }
}

pub(crate) fn render_guest_wait_result(
    res: &GuestWaitResult,
    format: OutputFormat,
    out: &mut dyn Write,
) -> Result<()> {
    let styled_status = if format == OutputFormat::Table {
        style_status(&res.status)
    } else {
        res.status.clone()
    };
    let mut headers = vec!["NODE", "VMID", "NAME", "STATUS"];
    let mut row = vec![
        res.node.clone(),
        res.vmid.to_string(),
        res.name.clone(),
        styled_status,
    ];
    if let Some(ref ip) = res.ip {
        headers.push("IP");
        row.push(ip.clone());
    }
    if res.ready == Some(true) {
        headers.push("READY");
        let ready_str = if format == OutputFormat::Table {
            style_status("ready")
        } else {
            "ready".to_string()
        };
        row.push(ready_str);
    }
    if let Some(ref ports) = res.ports {
        headers.push("PORTS");
        row.push(
            ports
                .iter()
                .map(u16::to_string)
                .collect::<Vec<_>>()
                .join(","),
        );
    }
    write_output(out, format, &headers, vec![row], res)
}

/// Parse and validate `KEY=VALUE` configuration pairs (splitting on the first `=`).
pub fn parse_config_pairs(pairs: &[String]) -> Result<BTreeMap<String, String>> {
    if pairs.is_empty() {
        return Err(PvectlError::InvalidInput(
            "at least one key=value pair is required".to_string(),
        ));
    }
    let mut map = BTreeMap::new();
    for raw in pairs {
        let (key, val) = raw.split_once('=').ok_or_else(|| {
            PvectlError::InvalidInput(format!("invalid config pair '{raw}': expected KEY=VALUE"))
        })?;
        if key.is_empty()
            || !key
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-' | b'.'))
        {
            return Err(PvectlError::InvalidInput(format!(
                "invalid config key '{key}' in '{raw}'"
            )));
        }
        map.insert(key.to_string(), val.to_string());
    }
    Ok(map)
}

fn format_config_value(val: &Value) -> String {
    match val {
        Value::String(s) => s.clone(),
        Value::Number(n) => n.to_string(),
        Value::Bool(b) => b.to_string(),
        Value::Null => String::new(),
        other => other.to_string(),
    }
}

pub(crate) async fn run_guest_config(
    target: &str,
    expected_kind: GuestKind,
    cfg: &ResolvedConfig,
    out: &mut dyn Write,
) -> Result<()> {
    let coord = MultiNodeCoordinator::from_config(cfg);
    let (guest, _node, client) =
        resolve_expected_guest_fast_path(&coord, cfg, target, expected_kind).await?;

    let val = match client
        .get_guest_config(&guest.node, guest.kind, guest.vmid)
        .await
    {
        Ok(val) => val,
        Err(err) => {
            return Err(map_missing_guest_error(&client, &guest, expected_kind, err).await);
        }
    };

    let mut rows: Vec<Vec<String>> = match val.as_object() {
        Some(obj) => {
            let mut entries: Vec<(&String, &Value)> = obj.iter().collect();
            entries.sort_by(|a, b| a.0.cmp(b.0));
            entries
                .into_iter()
                .map(|(k, v)| vec![k.clone(), format_config_value(v)])
                .collect()
        }
        None => Vec::new(),
    };
    rows.shrink_to_fit();

    write_output(out, cfg.output, &["KEY", "VALUE"], rows, &val)
}

pub(crate) async fn run_guest_set(
    args: GuestSetArgs,
    expected_kind: GuestKind,
    cfg: &ResolvedConfig,
    out: &mut dyn Write,
) -> Result<()> {
    let params = parse_config_pairs(&args.pairs)?;

    let coord = MultiNodeCoordinator::from_config(cfg);
    let (guest, _node, client) =
        resolve_expected_guest_fast_path(&coord, cfg, &args.target, expected_kind).await?;

    if let Err(err) = client
        .set_guest_config(&guest.node, guest.kind, guest.vmid, &params)
        .await
    {
        return Err(map_missing_guest_error(&client, &guest, expected_kind, err).await);
    }

    #[derive(Serialize)]
    struct ConfigSetResult {
        node: String,
        vmid: u64,
        name: String,
        updated: BTreeMap<String, String>,
    }

    let res = ConfigSetResult {
        node: guest.node,
        vmid: guest.vmid,
        name: guest.name,
        updated: params,
    };

    let rows: Vec<Vec<String>> = res
        .updated
        .iter()
        .map(|(k, v)| {
            vec![
                res.node.clone(),
                res.vmid.to_string(),
                res.name.clone(),
                k.clone(),
                v.clone(),
            ]
        })
        .collect();

    write_output(
        out,
        cfg.output,
        &["NODE", "VMID", "NAME", "KEY", "VALUE"],
        rows,
        &res,
    )
}

#[derive(Debug, Clone, Serialize)]
struct GuestBackupResult {
    node: String,
    vmid: u64,
    name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    storage: Option<String>,
    compress: ExportCompress,
    mode: BackupMode,
    upid: Value,
    #[serde(skip_serializing_if = "Option::is_none")]
    task_status: Option<String>,
}

pub(crate) async fn run_guest_backup(
    args: GuestBackupArgs,
    expected_kind: GuestKind,
    cfg: &ResolvedConfig,
    out: &mut dyn Write,
) -> Result<()> {
    let coord = MultiNodeCoordinator::from_config(cfg);
    let (mut guest, _node_cfg, client) =
        resolve_expected_guest_fast_path(&coord, cfg, &args.target, expected_kind).await?;
    verify_fast_path_guest_status(&client, &mut guest, expected_kind).await?;

    ensure_no_conflicting_backup_tasks(&client, &guest.node, guest.vmid).await?;

    let upid = match client
        .backup_guest(
            &guest.node,
            &VzdumpOptions {
                vmid: guest.vmid,
                storage: args.storage.as_deref(),
                compress: args.compress.vzdump_arg(),
                mode: args.mode.as_str(),
            },
        )
        .await
    {
        Ok(upid) => upid,
        Err(err) => {
            return Err(map_missing_guest_error(&client, &guest, expected_kind, err).await);
        }
    };

    let task_status = if args.wait {
        let st = client
            .wait_for_upid_value(&guest.node, &upid, cfg.timeout_secs)
            .await?;
        Some(st.exitstatus.unwrap_or_else(|| "OK".to_string()))
    } else {
        None
    };

    let res = GuestBackupResult {
        node: guest.node,
        vmid: guest.vmid,
        name: guest.name,
        storage: args.storage,
        compress: args.compress,
        mode: args.mode,
        upid,
        task_status: task_status.clone(),
    };

    let storage_col = res.storage.as_deref().unwrap_or("-").to_string();
    if let Some(status) = task_status {
        let styled = if cfg.output == OutputFormat::Table {
            style_status(&status)
        } else {
            status
        };
        let rows = vec![vec![
            res.node.clone(),
            res.vmid.to_string(),
            res.name.clone(),
            storage_col,
            res.mode.as_str().to_string(),
            styled,
        ]];
        write_output(
            out,
            cfg.output,
            &["NODE", "VMID", "NAME", "STORAGE", "MODE", "STATUS"],
            rows,
            &res,
        )
    } else {
        let upid_col = res.upid.as_str().unwrap_or("-").to_string();
        let rows = vec![vec![
            res.node.clone(),
            res.vmid.to_string(),
            res.name.clone(),
            storage_col,
            res.mode.as_str().to_string(),
            upid_col,
        ]];
        write_output(
            out,
            cfg.output,
            &["NODE", "VMID", "NAME", "STORAGE", "MODE", "UPID"],
            rows,
            &res,
        )
    }
}

#[derive(Debug, Clone, Serialize)]
struct CtRestoreResult {
    node: String,
    vmid: u64,
    archive: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    storage: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    unprivileged: Option<bool>,
    force: bool,
    upid: Value,
    #[serde(skip_serializing_if = "Option::is_none")]
    task_status: Option<String>,
}

async fn run_ct_restore(
    args: CtRestoreArgs,
    cfg: &ResolvedConfig,
    out: &mut dyn Write,
) -> Result<()> {
    let target_node = cfg.default_node.as_deref().ok_or_else(|| {
        PvectlError::InvalidInput("ct restore requires --node <NODE>".to_string())
    })?;

    let archive = args.archive.trim();
    if archive.is_empty() {
        return Err(PvectlError::InvalidInput(
            "restore archive must not be empty".to_string(),
        ));
    }

    let node_cfg = cfg
        .nodes
        .iter()
        .find(|n| n.name == target_node)
        .cloned()
        .ok_or_else(|| PvectlError::NotFound {
            target: format!("node '{target_node}' in config"),
        })?;

    let coord = MultiNodeCoordinator::from_config(cfg);
    let client = coord.client_for_node(&node_cfg)?;

    ensure_no_conflicting_backup_tasks(&client, target_node, args.vmid).await?;

    let unprivileged = if args.privileged {
        Some(false)
    } else if args.unprivileged {
        Some(true)
    } else {
        None
    };

    let upid = client
        .restore_lxc(
            target_node,
            &RestoreLxcOptions {
                vmid: args.vmid,
                archive,
                storage: args.storage.as_deref(),
                unprivileged,
                force: args.force,
            },
        )
        .await?;

    let task_status = if args.wait {
        let st = client
            .wait_for_upid_value(target_node, &upid, cfg.timeout_secs)
            .await?;
        Some(st.exitstatus.unwrap_or_else(|| "OK".to_string()))
    } else {
        None
    };
    crate::pve::invalidate_guest_cache(&node_cfg);

    let res = CtRestoreResult {
        node: target_node.to_string(),
        vmid: args.vmid,
        archive: archive.to_string(),
        storage: args.storage,
        unprivileged,
        force: args.force,
        upid,
        task_status: task_status.clone(),
    };

    let storage_col = res.storage.as_deref().unwrap_or("-").to_string();
    let mode_col = match res.unprivileged {
        Some(true) => "unprivileged",
        Some(false) => "privileged",
        None => "archive",
    }
    .to_string();

    if let Some(status) = task_status {
        let styled = if cfg.output == OutputFormat::Table {
            style_status(&status)
        } else {
            status
        };
        let rows = vec![vec![
            res.node.clone(),
            res.vmid.to_string(),
            res.archive.clone(),
            storage_col,
            mode_col,
            styled,
        ]];
        write_output(
            out,
            cfg.output,
            &["NODE", "VMID", "ARCHIVE", "STORAGE", "MODE", "STATUS"],
            rows,
            &res,
        )
    } else {
        let upid_col = res.upid.as_str().unwrap_or("-").to_string();
        let rows = vec![vec![
            res.node.clone(),
            res.vmid.to_string(),
            res.archive.clone(),
            storage_col,
            mode_col,
            upid_col,
        ]];
        write_output(
            out,
            cfg.output,
            &["NODE", "VMID", "ARCHIVE", "STORAGE", "MODE", "UPID"],
            rows,
            &res,
        )
    }
}

/// Inspect Proxmox LXC config JSON for `unprivileged` (`1`/`true` -> `true`).
pub fn config_is_unprivileged(config: &Value) -> bool {
    match config.get("unprivileged") {
        Some(Value::Bool(b)) => *b,
        Some(Value::Number(n)) => n.as_u64() == Some(1) || n.as_i64() == Some(1),
        Some(Value::String(s)) => {
            matches!(s.trim().to_ascii_lowercase().as_str(), "1" | "true" | "yes")
        }
        _ => false,
    }
}

/// Extract the generated archive path from `vzdump` output (`creating vzdump archive '...'`).
pub fn parse_vzdump_archive_path(stdout: &str, stderr: &str) -> Option<String> {
    for line in stdout.lines().chain(stderr.lines()) {
        for marker in ["creating vzdump archive '", "creating archive '"] {
            if let Some(rest) = line.split_once(marker).map(|(_, after)| after) {
                if let Some((path, _)) = rest.split_once('\'') {
                    let trimmed = path.trim();
                    if !trimmed.is_empty() {
                        return Some(trimmed.to_string());
                    }
                }
            }
        }
    }
    None
}

/// Build `vzdump` command arguments for `ct convert`.
pub fn build_ct_convert_vzdump_cmd(vmid: u64, backup_storage: &str) -> Vec<String> {
    vec![
        "vzdump".to_string(),
        vmid.to_string(),
        "--storage".to_string(),
        backup_storage.to_string(),
        "--mode".to_string(),
        "stop".to_string(),
        "--compress".to_string(),
        "zstd".to_string(),
    ]
}

/// Build `pct restore` command arguments for `ct convert`.
pub fn build_ct_convert_restore_cmd(
    vmid: u64,
    archive: &str,
    target_storage: &str,
    target_unprivileged: bool,
) -> Vec<String> {
    vec![
        "pct".to_string(),
        "restore".to_string(),
        vmid.to_string(),
        archive.to_string(),
        "--storage".to_string(),
        target_storage.to_string(),
        "--unprivileged".to_string(),
        if target_unprivileged { "1" } else { "0" }.to_string(),
    ]
}

/// Build `rm -f` cleanup command for a temporary `vzdump` archive and its `.log`/`.notes` sidecars.
pub fn build_ct_convert_cleanup_cmd(archive: &str) -> Vec<String> {
    let mut cmd = vec![
        "rm".to_string(),
        "-f".to_string(),
        "--".to_string(),
        archive.to_string(),
    ];
    for ext in [
        ".tar.zst", ".tar.xz", ".tar.gz", ".tar.lzo", ".tar.bz2", ".tar",
    ] {
        if let Some(stem) = archive.strip_suffix(ext) {
            cmd.push(format!("{stem}.log"));
            cmd.push(format!("{stem}.notes"));
            break;
        }
    }
    cmd
}

/// Build ordered human-readable command preview lines for `ct convert --dry-run`.
pub fn build_ct_convert_dry_run_commands(
    vmid: u64,
    was_running: bool,
    backup_storage: &str,
    target_storage: &str,
    target_unprivileged: bool,
) -> Vec<String> {
    let mut cmds = Vec::new();
    if was_running {
        cmds.push(format!("pct stop {vmid}"));
    }
    cmds.push(
        build_ct_convert_vzdump_cmd(vmid, backup_storage)
            .into_iter()
            .map(|a| shell_escape(&a))
            .collect::<Vec<_>>()
            .join(" "),
    );
    cmds.push(format!("pct destroy {vmid}"));
    cmds.push(
        build_ct_convert_restore_cmd(
            vmid,
            "<vzdump-archive>",
            target_storage,
            target_unprivileged,
        )
        .into_iter()
        .map(|a| shell_escape(&a))
        .collect::<Vec<_>>()
        .join(" "),
    );
    if was_running {
        cmds.push(format!("pct start {vmid}"));
    }
    cmds.push(
        "rm -f -- '<vzdump-archive>' '<vzdump-archive-stem>.log' '<vzdump-archive-stem>.notes'"
            .to_string(),
    );
    cmds
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct CtConvertLifecycleOutcome {
    pub backup_archive: String,
    pub temp_backup_cleaned: bool,
}

#[allow(clippy::too_many_arguments)]
pub(crate) async fn execute_ct_convert_lifecycle<R: RemoteRunner>(
    runner: &R,
    ssh_host: &str,
    opts: &SshOptions,
    vmid: u64,
    was_running: bool,
    backup_storage: &str,
    target_storage: &str,
    target_unprivileged: bool,
) -> Result<CtConvertLifecycleOutcome> {
    let vmid_str = vmid.to_string();
    let orig_unprivileged_flag = if target_unprivileged { "0" } else { "1" };

    if was_running {
        let stop_cmd = vec!["pct".to_string(), "stop".to_string(), vmid_str.clone()];
        let stop_out = runner.exec(ssh_host, &stop_cmd, None, opts).await?;
        if stop_out.exit_code != 0 {
            return Err(PvectlError::ExecFailed {
                exit_code: stop_out.exit_code,
                message: non_empty_ssh_err(&stop_out, "pct stop"),
            });
        }
    }

    let vzdump_cmd = build_ct_convert_vzdump_cmd(vmid, backup_storage);
    let vzdump_out = runner.exec(ssh_host, &vzdump_cmd, None, opts).await?;
    if vzdump_out.exit_code != 0 {
        return Err(PvectlError::ExecFailed {
            exit_code: vzdump_out.exit_code,
            message: non_empty_ssh_err(&vzdump_out, "vzdump"),
        });
    }

    let archive =
        parse_vzdump_archive_path(&vzdump_out.stdout, &vzdump_out.stderr).ok_or_else(|| {
            PvectlError::Other(format!(
                "vzdump completed for CT {vmid} but archive path could not be parsed from output"
            ))
        })?;

    let destroy_cmd = vec!["pct".to_string(), "destroy".to_string(), vmid_str.clone()];
    match runner.exec(ssh_host, &destroy_cmd, None, opts).await {
        Ok(out) if out.exit_code == 0 => {}
        Ok(out) => {
            return Err(PvectlError::ExecFailed {
                exit_code: out.exit_code,
                message: format!(
                    "{}; temporary backup archive preserved at '{archive}'",
                    non_empty_ssh_err(&out, "pct destroy")
                ),
            });
        }
        Err(err) => {
            return Err(PvectlError::Other(format!(
                "pct destroy failed ({err}); temporary backup archive preserved at '{archive}'"
            )));
        }
    }

    let restore_cmd =
        build_ct_convert_restore_cmd(vmid, &archive, target_storage, target_unprivileged);
    match runner.exec(ssh_host, &restore_cmd, None, opts).await {
        Ok(out) if out.exit_code == 0 => {}
        Ok(out) => {
            return Err(PvectlError::ExecFailed {
                exit_code: out.exit_code,
                message: format!(
                    "{}; temporary backup archive preserved at '{archive}' (recover with: pct restore {vmid} {archive} --storage {target_storage} --unprivileged {orig_unprivileged_flag})",
                    non_empty_ssh_err(&out, "pct restore")
                ),
            });
        }
        Err(err) => {
            return Err(PvectlError::Other(format!(
                "pct restore failed ({err}); temporary backup archive preserved at '{archive}' (recover with: pct restore {vmid} {archive} --storage {target_storage} --unprivileged {orig_unprivileged_flag})"
            )));
        }
    }

    if was_running {
        let start_cmd = vec!["pct".to_string(), "start".to_string(), vmid_str];
        match runner.exec(ssh_host, &start_cmd, None, opts).await {
            Ok(out) if out.exit_code == 0 => {}
            Ok(out) => {
                return Err(PvectlError::ExecFailed {
                    exit_code: out.exit_code,
                    message: format!(
                        "container restored but failed to start ({}); temporary backup archive preserved at '{archive}'",
                        non_empty_ssh_err(&out, "pct start")
                    ),
                });
            }
            Err(err) => {
                return Err(PvectlError::Other(format!(
                    "container restored but pct start failed ({err}); temporary backup archive preserved at '{archive}'"
                )));
            }
        }
    }

    let cleanup_cmd = build_ct_convert_cleanup_cmd(&archive);
    let temp_backup_cleaned = match runner.exec(ssh_host, &cleanup_cmd, None, opts).await {
        Ok(out) if out.exit_code == 0 => true,
        Ok(out) => {
            eprintln!(
                "warning: converted CT {vmid} successfully, but failed removing temporary backup '{archive}': {}",
                non_empty_ssh_err(&out, "rm")
            );
            false
        }
        Err(err) => {
            eprintln!(
                "warning: converted CT {vmid} successfully, but failed removing temporary backup '{archive}': {err}"
            );
            false
        }
    };

    Ok(CtConvertLifecycleOutcome {
        backup_archive: archive,
        temp_backup_cleaned,
    })
}

#[derive(Debug, Clone, Serialize)]
struct CtConvertResult {
    node: String,
    vmid: u64,
    name: String,
    from_mode: String,
    to_mode: String,
    backup_storage: String,
    target_storage: String,
    status: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    backup_archive: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    temp_backup_cleaned: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    commands: Option<Vec<String>>,
}

fn mode_label(unprivileged: bool) -> &'static str {
    if unprivileged {
        "unprivileged"
    } else {
        "privileged"
    }
}

async fn run_ct_convert(
    args: CtConvertArgs,
    cfg: &ResolvedConfig,
    out: &mut dyn Write,
) -> Result<()> {
    let target_unprivileged = args.unprivileged;
    let coord = MultiNodeCoordinator::from_config(cfg);
    let (mut guest, node_cfg, client) =
        resolve_expected_guest_fast_path(&coord, cfg, &args.target, GuestKind::Lxc).await?;

    let config = match client
        .get_guest_config(&guest.node, GuestKind::Lxc, guest.vmid)
        .await
    {
        Ok(config) => config,
        Err(err) => {
            return Err(map_missing_guest_error(&client, &guest, GuestKind::Lxc, err).await);
        }
    };
    if guest.status.eq_ignore_ascii_case("unknown") {
        if let Some(name) = config
            .get("hostname")
            .and_then(|v| v.as_str())
            .filter(|s| !s.is_empty())
        {
            guest.name = name.to_string();
        }
    }
    let current_unprivileged = config_is_unprivileged(&config);
    let target_storage = args
        .target_storage
        .as_deref()
        .unwrap_or(&cfg.lxc_defaults.storage)
        .to_string();

    if current_unprivileged == target_unprivileged {
        let mode = mode_label(target_unprivileged).to_string();
        let res = CtConvertResult {
            node: guest.node,
            vmid: guest.vmid,
            name: guest.name,
            from_mode: mode.clone(),
            to_mode: mode,
            backup_storage: args.backup_storage,
            target_storage,
            status: "unchanged".to_string(),
            backup_archive: None,
            temp_backup_cleaned: None,
            commands: None,
        };
        let rows = vec![vec![
            res.node.clone(),
            res.vmid.to_string(),
            res.name.clone(),
            res.from_mode.clone(),
            res.to_mode.clone(),
            res.status.clone(),
        ]];
        return write_output(
            out,
            cfg.output,
            &["NODE", "VMID", "NAME", "FROM", "TO", "STATUS"],
            rows,
            &res,
        );
    }

    verify_fast_path_guest_status(&client, &mut guest, GuestKind::Lxc).await?;
    let was_running = guest.status.eq_ignore_ascii_case("running");

    if args.dry_run {
        if let Ok(active) = tokio::time::timeout(
            Duration::from_secs(2),
            client.get_tasks(&guest.node, 100, false, None, Some("active")),
        )
        .await
        .unwrap_or_else(|_| Ok(Vec::new()))
        {
            let vzdump = filter_active_vzdump_tasks(&active);
            if !vzdump.is_empty() {
                eprintln!(
                    "warning: {}",
                    format_active_vzdump_warning(&guest.node, &vzdump)
                );
            } else if let Some(first) = filter_active_vmid_tasks(&active, guest.vmid).first() {
                eprintln!(
                    "warning: active task '{}' ({}) running for VMID {} on node '{}'",
                    first.upid, first.task_type, guest.vmid, guest.node
                );
            }
        }

        let cmds = build_ct_convert_dry_run_commands(
            guest.vmid,
            was_running,
            &args.backup_storage,
            &target_storage,
            target_unprivileged,
        );
        let res = CtConvertResult {
            node: guest.node,
            vmid: guest.vmid,
            name: guest.name,
            from_mode: mode_label(current_unprivileged).to_string(),
            to_mode: mode_label(target_unprivileged).to_string(),
            backup_storage: args.backup_storage,
            target_storage,
            status: "dry-run".to_string(),
            backup_archive: None,
            temp_backup_cleaned: None,
            commands: Some(cmds.clone()),
        };

        if cfg.output == OutputFormat::Json {
            serde_json::to_writer_pretty(&mut *out, &res)?;
            writeln!(out)?;
        } else {
            for cmd in cmds {
                writeln!(out, "[dry-run node={} vmid={}] {cmd}", res.node, res.vmid)?;
            }
        }
        return Ok(());
    }

    ensure_no_conflicting_backup_tasks(&client, &guest.node, guest.vmid).await?;

    let ssh_timeout = if cfg.timeout_secs == 0 {
        0
    } else {
        cfg.timeout_secs.max(600)
    };
    let ssh_opts = SshOptions::from_config(cfg, ssh_timeout, false);
    let runner = SshRunner;

    let convert_res = execute_ct_convert_lifecycle(
        &runner,
        node_cfg.effective_ssh_host(),
        &ssh_opts,
        guest.vmid,
        was_running,
        &args.backup_storage,
        &target_storage,
        target_unprivileged,
    )
    .await;
    crate::pve::invalidate_guest_cache(&node_cfg);
    let outcome = convert_res?;

    let res = CtConvertResult {
        node: guest.node,
        vmid: guest.vmid,
        name: guest.name,
        from_mode: mode_label(current_unprivileged).to_string(),
        to_mode: mode_label(target_unprivileged).to_string(),
        backup_storage: args.backup_storage,
        target_storage,
        status: "converted".to_string(),
        backup_archive: Some(outcome.backup_archive),
        temp_backup_cleaned: Some(outcome.temp_backup_cleaned),
        commands: None,
    };

    let styled_status = if cfg.output == OutputFormat::Table {
        style_status("running").replace("running", &res.status)
    } else {
        res.status.clone()
    };
    let rows = vec![vec![
        res.node.clone(),
        res.vmid.to_string(),
        res.name.clone(),
        res.from_mode.clone(),
        res.to_mode.clone(),
        styled_status,
    ]];
    write_output(
        out,
        cfg.output,
        &["NODE", "VMID", "NAME", "FROM", "TO", "STATUS"],
        rows,
        &res,
    )
}

/// Render `pct create` arguments from CLI overrides and `lxc_defaults`.
///
/// Secrets from `--password-cmd` are rendered as `<redacted>` for safe display/dry-run output.
pub fn build_pct_create_args(
    vmid: &str,
    template: &str,
    args: &CtCreateArgs,
    defaults: &ResolvedLxcDefaults,
) -> Vec<String> {
    let has_password_cmd = args
        .password_cmd
        .as_deref()
        .or(defaults.password_cmd.as_deref())
        .is_some();
    let redacted = if has_password_cmd {
        Some("<redacted>")
    } else {
        None
    };
    let pubkey_path = effective_ssh_public_keys_path(args, defaults);
    let pubkey_str = pubkey_path
        .as_ref()
        .map(|p| p.to_string_lossy().into_owned());
    build_pct_create_args_with_auth(
        vmid,
        template,
        args,
        defaults,
        redacted,
        pubkey_str.as_deref(),
    )
}

fn build_pct_create_args_with_auth(
    vmid: &str,
    template: &str,
    args: &CtCreateArgs,
    defaults: &ResolvedLxcDefaults,
    password: Option<&str>,
    ssh_public_keys_path: Option<&str>,
) -> Vec<String> {
    let storage = args.storage.as_deref().unwrap_or(&defaults.storage);
    let memory = args.memory.unwrap_or(defaults.memory);
    let cores = args.cores.unwrap_or(defaults.cores);
    let rootfs_gb = args.rootfs_gb.unwrap_or(defaults.rootfs_gb);
    let bridge = args.bridge.as_deref().unwrap_or(&defaults.bridge);

    let (net_ip, net_gw) = if args.pin_dhcp {
        ("dhcp", None)
    } else {
        (
            args.ip.as_deref().unwrap_or(&defaults.ip),
            args.gw.as_deref(),
        )
    };
    let net0 = build_net0_value(bridge, net_ip, net_gw, &defaults.ip6);

    let mut out = vec![
        "create".to_string(),
        vmid.to_string(),
        template.to_string(),
        "--hostname".to_string(),
        args.hostname.clone(),
        "--storage".to_string(),
        storage.to_string(),
        "--rootfs".to_string(),
        format!("{storage}:{rootfs_gb}"),
        "--memory".to_string(),
        memory.to_string(),
        "--cores".to_string(),
        cores.to_string(),
        "--net0".to_string(),
        net0,
        "--unprivileged".to_string(),
        if defaults.unprivileged { "1" } else { "0" }.to_string(),
    ];

    if let Some(ns) = args
        .nameserver
        .as_deref()
        .or(defaults.nameserver.as_deref())
    {
        if !ns.trim().is_empty() {
            out.push("--nameserver".to_string());
            out.push(ns.trim().to_string());
        }
    }

    if let Some(pw) = password {
        out.push("--password".to_string());
        out.push(pw.to_string());
    }

    if let Some(keys) = ssh_public_keys_path {
        out.push("--ssh-public-keys".to_string());
        out.push(keys.to_string());
    }

    if defaults.nesting {
        out.push("--features".to_string());
        out.push("nesting=1".to_string());
    }
    out
}

/// Idempotent post-create container bootstrap script using default packages.
pub fn render_bootstrap_script() -> String {
    let defaults = ResolvedLxcDefaults::default();
    render_bootstrap_script_with_packages(&defaults.packages)
}

/// Idempotent post-create container bootstrap script installing `packages`.
pub fn render_bootstrap_script_with_packages(packages: &[String]) -> String {
    let pkg_list = packages.join(" ");
    format!(
        "apt-get update -y && \
         DEBIAN_FRONTEND=noninteractive apt-get install -y {pkg_list} && \
         (dpkg -s cloud-init >/dev/null 2>&1 && apt-get purge -y cloud-init || true) && \
         if [ -f /etc/ssh/sshd_config ]; then \
           sed -i 's/^#\\?PermitRootLogin.*/PermitRootLogin yes/' /etc/ssh/sshd_config && \
           (grep -q '^PermitRootLogin yes' /etc/ssh/sshd_config || echo 'PermitRootLogin yes' >> /etc/ssh/sshd_config) && \
           sed -i 's/^#\\?PubkeyAuthentication.*/PubkeyAuthentication yes/' /etc/ssh/sshd_config && \
           (grep -q '^PubkeyAuthentication yes' /etc/ssh/sshd_config || echo 'PubkeyAuthentication yes' >> /etc/ssh/sshd_config) && \
           systemctl enable --now ssh && systemctl restart ssh; \
         fi"
    )
}

/// Parsed and formatted RRD metric cells shared between `node stats` and `ct|vm stats`.
pub(crate) struct RrdDisplayCells {
    pub cpu: String,
    pub cpu_avg_max: String,
    pub mem: String,
    pub disk_rw: String,
    pub net_io: String,
    pub load: String,
}

pub(crate) fn format_rrd_cells(s: &RrdSummary) -> RrdDisplayCells {
    let cpu = s
        .cpu_current_pct
        .map(|v| format!("{v:.1}%"))
        .unwrap_or_else(|| "-".to_string());
    let cpu_avg_max = match (s.cpu_avg_pct, s.cpu_max_pct) {
        (Some(avg), Some(max)) => format!("{avg:.1}%/{max:.1}%"),
        _ => "-".to_string(),
    };
    let mem = match (s.mem_used, s.mem_total) {
        (Some(used), Some(total)) if total > 0 => {
            let pct = s.mem_pct.unwrap_or(0.0);
            format!("{}/{} ({pct:.0}%)", format_bytes(used), format_bytes(total))
        }
        (Some(used), _) => format_bytes(used),
        _ => "-".to_string(),
    };
    let disk_rw = match (s.disk_read_bps, s.disk_write_bps) {
        (Some(r), Some(w)) => format!("{}/{}", format_rate(r), format_rate(w)),
        (Some(r), None) => format!("{}/-", format_rate(r)),
        (None, Some(w)) => format!("-/{}", format_rate(w)),
        (None, None) => "-".to_string(),
    };
    let net_io = match (s.net_in_bps, s.net_out_bps) {
        (Some(i), Some(o)) => format!("{}/{}", format_rate(i), format_rate(o)),
        (Some(i), None) => format!("{}/-", format_rate(i)),
        (None, Some(o)) => format!("-/{}", format_rate(o)),
        (None, None) => "-".to_string(),
    };
    let load = s
        .loadavg
        .map(|v| format!("{v:.2}"))
        .unwrap_or_else(|| "-".to_string());
    RrdDisplayCells {
        cpu,
        cpu_avg_max,
        mem,
        disk_rw,
        net_io,
        load,
    }
}

pub(crate) async fn run_guest_migrate(
    args: GuestMigrateArgs,
    expected_kind: GuestKind,
    cfg: &ResolvedConfig,
    out: &mut dyn Write,
) -> Result<()> {
    let target_node = args.to.trim();
    if target_node.is_empty() {
        return Err(PvectlError::InvalidInput(
            "--to <NODE> must not be empty".to_string(),
        ));
    }

    let coord = MultiNodeCoordinator::from_config(cfg);
    let (guest, node_cfg, client) =
        resolve_expected_guest_fast_path(&coord, cfg, &args.target, expected_kind).await?;

    if target_node == guest.node {
        return Err(PvectlError::InvalidInput(format!(
            "guest {}/{} is already on node '{}'",
            guest.node, guest.vmid, guest.node
        )));
    }

    let upid = match client
        .migrate_guest(
            &guest.node,
            guest.kind,
            guest.vmid,
            target_node,
            args.online,
        )
        .await
    {
        Ok(upid) => upid,
        Err(err) => {
            return Err(map_missing_guest_error(&client, &guest, expected_kind, err).await);
        }
    };

    let task_status = if args.wait {
        let st = client
            .wait_for_upid_value(&guest.node, &upid, cfg.timeout_secs)
            .await?;
        Some(st.exitstatus.unwrap_or_else(|| "OK".to_string()))
    } else {
        None
    };

    crate::pve::invalidate_guest_cache(&node_cfg);
    if let Some(dest_cfg) = cfg.nodes.iter().find(|n| n.name == target_node) {
        crate::pve::invalidate_guest_cache(dest_cfg);
    }

    #[derive(Serialize)]
    struct MigrateResult {
        node: String,
        vmid: u64,
        name: String,
        to: String,
        online: bool,
        upid: Value,
        #[serde(skip_serializing_if = "Option::is_none")]
        task_status: Option<String>,
    }

    let res = MigrateResult {
        node: guest.node,
        vmid: guest.vmid,
        name: guest.name,
        to: target_node.to_string(),
        online: args.online,
        upid,
        task_status: task_status.clone(),
    };
    let online_col = if res.online { "yes" } else { "no" }.to_string();

    if let Some(status) = task_status {
        let styled = if cfg.output == OutputFormat::Table {
            style_status(&status)
        } else {
            status
        };
        let rows = vec![vec![
            res.node.clone(),
            res.vmid.to_string(),
            res.name.clone(),
            res.to.clone(),
            online_col,
            styled,
        ]];
        write_output(
            out,
            cfg.output,
            &["NODE", "VMID", "NAME", "TARGET", "ONLINE", "STATUS"],
            rows,
            &res,
        )
    } else {
        let upid_col = res.upid.as_str().unwrap_or("-").to_string();
        let rows = vec![vec![
            res.node.clone(),
            res.vmid.to_string(),
            res.name.clone(),
            res.to.clone(),
            online_col,
            upid_col,
        ]];
        write_output(
            out,
            cfg.output,
            &["NODE", "VMID", "NAME", "TARGET", "ONLINE", "UPID"],
            rows,
            &res,
        )
    }
}

pub(crate) async fn run_guest_template(
    target: &str,
    expected_kind: GuestKind,
    cfg: &ResolvedConfig,
    out: &mut dyn Write,
) -> Result<()> {
    let coord = MultiNodeCoordinator::from_config(cfg);
    let (guest, node_cfg, client) =
        resolve_expected_guest_fast_path(&coord, cfg, target, expected_kind).await?;

    let result = match client
        .template_guest(&guest.node, guest.kind, guest.vmid)
        .await
    {
        Ok(val) => val,
        Err(err) => {
            return Err(map_missing_guest_error(&client, &guest, expected_kind, err).await);
        }
    };
    crate::pve::invalidate_guest_cache(&node_cfg);

    #[derive(Serialize)]
    struct TemplateResult {
        node: String,
        vmid: u64,
        name: String,
        status: String,
        result: Value,
    }

    let res = TemplateResult {
        node: guest.node,
        vmid: guest.vmid,
        name: guest.name,
        status: "templated".to_string(),
        result,
    };
    let rows = vec![vec![
        res.node.clone(),
        res.vmid.to_string(),
        res.name.clone(),
        res.status.clone(),
    ]];
    write_output(
        out,
        cfg.output,
        &["NODE", "VMID", "NAME", "STATUS"],
        rows,
        &res,
    )
}

pub(crate) async fn run_guest_resize(
    args: GuestResizeArgs,
    expected_kind: GuestKind,
    cfg: &ResolvedConfig,
    out: &mut dyn Write,
) -> Result<()> {
    let disk = args.disk.trim();
    if disk.is_empty()
        || !disk
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-'))
    {
        return Err(PvectlError::InvalidInput(format!(
            "invalid disk identifier '{}'",
            args.disk
        )));
    }
    let size = args.size.trim();
    if size.is_empty() || size.starts_with('-') || size.chars().any(char::is_whitespace) {
        return Err(PvectlError::InvalidInput(format!(
            "invalid disk size '{}': expected e.g. '+10G' or '32G'",
            args.size
        )));
    }

    let coord = MultiNodeCoordinator::from_config(cfg);
    let (guest, _node_cfg, client) =
        resolve_expected_guest_fast_path(&coord, cfg, &args.target, expected_kind).await?;

    let result = match client
        .resize_guest_disk(&guest.node, guest.kind, guest.vmid, disk, size)
        .await
    {
        Ok(val) => val,
        Err(err) => {
            return Err(map_missing_guest_error(&client, &guest, expected_kind, err).await);
        }
    };

    #[derive(Serialize)]
    struct ResizeResult {
        node: String,
        vmid: u64,
        name: String,
        disk: String,
        size: String,
        status: String,
        result: Value,
    }

    let res = ResizeResult {
        node: guest.node,
        vmid: guest.vmid,
        name: guest.name,
        disk: disk.to_string(),
        size: size.to_string(),
        status: "resized".to_string(),
        result,
    };
    let rows = vec![vec![
        res.node.clone(),
        res.vmid.to_string(),
        res.name.clone(),
        res.disk.clone(),
        res.size.clone(),
        res.status.clone(),
    ]];
    write_output(
        out,
        cfg.output,
        &["NODE", "VMID", "NAME", "DISK", "SIZE", "STATUS"],
        rows,
        &res,
    )
}

/// Parse semicolon/comma/whitespace-delimited Proxmox `tags` config string into deduplicated tags.
pub fn parse_tags_config(raw: Option<&str>) -> Vec<String> {
    let mut out = Vec::new();
    let Some(text) = raw else {
        return out;
    };
    for part in text.split([';', ',', ' ', '\t', '\n']) {
        let t = part.trim();
        if !t.is_empty() && !out.iter().any(|e: &String| e.eq_ignore_ascii_case(t)) {
            out.push(t.to_string());
        }
    }
    out
}

/// Normalize and validate CLI tag inputs (comma/semicolon-separated or repeated args).
pub fn normalize_input_tags(raw: &[String]) -> Result<Vec<String>> {
    let mut out = Vec::new();
    for item in raw {
        for part in item.split([';', ',']) {
            let t = part.trim();
            if t.is_empty() {
                continue;
            }
            if !t
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-' | b'.'))
            {
                return Err(PvectlError::InvalidInput(format!(
                    "invalid tag '{t}': expected [a-zA-Z0-9._-]"
                )));
            }
            if !out.iter().any(|e: &String| e.eq_ignore_ascii_case(t)) {
                out.push(t.to_string());
            }
        }
    }
    if out.is_empty() {
        return Err(PvectlError::InvalidInput(
            "at least one non-empty tag is required".to_string(),
        ));
    }
    Ok(out)
}

/// Merge `to_add` onto `existing` tags, preserving order and preventing duplicates (case-insensitive).
pub fn apply_tag_add(existing: &[String], to_add: &[String]) -> Vec<String> {
    let mut out = existing.to_vec();
    for tag in to_add {
        if !out.iter().any(|e| e.eq_ignore_ascii_case(tag)) {
            out.push(tag.clone());
        }
    }
    out
}

/// Remove `to_rm` from `existing` tags while preserving order of remaining tags (case-insensitive).
pub fn apply_tag_rm(existing: &[String], to_rm: &[String]) -> Vec<String> {
    existing
        .iter()
        .filter(|e| !to_rm.iter().any(|r| r.eq_ignore_ascii_case(e)))
        .cloned()
        .collect()
}

pub(crate) async fn run_guest_tag(
    args: GuestTagArgs,
    expected_kind: GuestKind,
    cfg: &ResolvedConfig,
    out: &mut dyn Write,
) -> Result<()> {
    enum TagOp {
        Add(Vec<String>),
        Rm(Vec<String>),
        Set(Vec<String>),
    }

    let (target, op) = match args.command {
        GuestTagCommands::Add { target, tags } => {
            (target, TagOp::Add(normalize_input_tags(&tags)?))
        }
        GuestTagCommands::Rm { target, tags } => (target, TagOp::Rm(normalize_input_tags(&tags)?)),
        GuestTagCommands::Set {
            target,
            tags,
            clear,
        } => {
            let next = if clear {
                Vec::new()
            } else {
                normalize_input_tags(&tags)?
            };
            (target, TagOp::Set(next))
        }
    };

    let coord = MultiNodeCoordinator::from_config(cfg);
    let (guest, _node_cfg, client) =
        resolve_expected_guest_fast_path(&coord, cfg, &target, expected_kind).await?;

    let final_tags = match op {
        TagOp::Set(next) => next,
        TagOp::Add(to_add) => {
            let config = match client
                .get_guest_config(&guest.node, guest.kind, guest.vmid)
                .await
            {
                Ok(val) => val,
                Err(err) => {
                    return Err(map_missing_guest_error(&client, &guest, expected_kind, err).await);
                }
            };
            let existing = parse_tags_config(config.get("tags").and_then(|v| v.as_str()));
            apply_tag_add(&existing, &to_add)
        }
        TagOp::Rm(to_rm) => {
            let config = match client
                .get_guest_config(&guest.node, guest.kind, guest.vmid)
                .await
            {
                Ok(val) => val,
                Err(err) => {
                    return Err(map_missing_guest_error(&client, &guest, expected_kind, err).await);
                }
            };
            let existing = parse_tags_config(config.get("tags").and_then(|v| v.as_str()));
            apply_tag_rm(&existing, &to_rm)
        }
    };

    let tags_raw = final_tags.join(";");
    let mut params = BTreeMap::new();
    params.insert("tags".to_string(), tags_raw.clone());
    if let Err(err) = client
        .set_guest_config(&guest.node, guest.kind, guest.vmid, &params)
        .await
    {
        return Err(map_missing_guest_error(&client, &guest, expected_kind, err).await);
    }

    #[derive(Serialize)]
    struct TagResult {
        node: String,
        vmid: u64,
        name: String,
        tags: Vec<String>,
        tags_raw: String,
    }

    let res = TagResult {
        node: guest.node,
        vmid: guest.vmid,
        name: guest.name,
        tags: final_tags,
        tags_raw: tags_raw.clone(),
    };
    let display_tags = if tags_raw.is_empty() {
        "-".to_string()
    } else {
        tags_raw
    };
    let rows = vec![vec![
        res.node.clone(),
        res.vmid.to_string(),
        res.name.clone(),
        display_tags,
    ]];
    write_output(
        out,
        cfg.output,
        &["NODE", "VMID", "NAME", "TAGS"],
        rows,
        &res,
    )
}

pub(crate) async fn run_guest_stats(
    args: GuestStatsArgs,
    expected_kind: GuestKind,
    cfg: &ResolvedConfig,
    out: &mut dyn Write,
) -> Result<()> {
    let coord = MultiNodeCoordinator::from_config(cfg);
    let (guest, _node_cfg, client) =
        resolve_expected_guest_fast_path(&coord, cfg, &args.target, expected_kind).await?;

    let points = match client
        .get_guest_rrddata(&guest.node, guest.kind, guest.vmid, args.timeframe.as_str())
        .await
    {
        Ok(pts) => pts,
        Err(err) => {
            return Err(map_missing_guest_error(&client, &guest, expected_kind, err).await);
        }
    };

    let summary = summarize_rrd(&points);
    let cells = format_rrd_cells(&summary);

    #[derive(Serialize)]
    struct GuestStatsResult {
        node: String,
        vmid: u64,
        name: String,
        kind: GuestKind,
        timeframe: RrdTimeframe,
        summary: RrdSummary,
        points: Vec<RrdDataPoint>,
    }

    let res = GuestStatsResult {
        node: guest.node,
        vmid: guest.vmid,
        name: guest.name,
        kind: guest.kind,
        timeframe: args.timeframe,
        summary,
        points,
    };

    let rows = vec![vec![
        res.node.clone(),
        res.vmid.to_string(),
        res.name.clone(),
        res.timeframe.as_str().to_string(),
        cells.cpu,
        cells.cpu_avg_max,
        cells.mem,
        cells.disk_rw,
        cells.net_io,
    ]];
    write_output(
        out,
        cfg.output,
        &[
            "NODE",
            "VMID",
            "NAME",
            "TIMEFRAME",
            "CPU%",
            "CPU AVG/MAX",
            "MEM",
            "DISK R/W",
            "NET IN/OUT",
        ],
        rows,
        &res,
    )
}

/// Normalize a Proxmox indexed device key (`0` or `mp0` -> `mp0`).
pub(crate) fn normalize_indexed_device(raw: &str, prefix: &str) -> Result<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(PvectlError::InvalidInput(format!(
            "device key for '{prefix}' must not be empty"
        )));
    }
    if trimmed.chars().all(|c| c.is_ascii_digit()) {
        return Ok(format!("{prefix}{trimmed}"));
    }
    if let Some(rest) = trimmed.strip_prefix(prefix) {
        if !rest.is_empty() && rest.chars().all(|c| c.is_ascii_digit()) {
            return Ok(trimmed.to_string());
        }
    }
    Err(PvectlError::InvalidInput(format!(
        "invalid {prefix} key '{raw}'; expected '{prefix}0' or '0'"
    )))
}

/// Build the Proxmox LXC mountpoint value string (`<volume>,mp=<path>[,ro=1][,backup=0|1][,<extra>]`).
pub(crate) fn build_ct_mount_value(args: &crate::cli::CtMountAddArgs) -> Result<String> {
    let volume = args.volume.trim();
    let mp = args.mp.trim();
    if volume.is_empty() {
        return Err(PvectlError::InvalidInput(
            "--volume must not be empty".to_string(),
        ));
    }
    if mp.is_empty() {
        return Err(PvectlError::InvalidInput(
            "--mp must not be empty".to_string(),
        ));
    }
    let mut val = format!("{volume},mp={mp}");
    if args.ro {
        val.push_str(",ro=1");
    }
    if let Some(backup) = args.backup {
        val.push_str(if backup { ",backup=1" } else { ",backup=0" });
    }
    if let Some(extra) = args
        .extra
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        val.push(',');
        val.push_str(extra);
    }
    Ok(val)
}

/// Build a Proxmox guest `net<N>` configuration string for LXC or QEMU.
pub(crate) fn build_guest_net_value(
    kind: GuestKind,
    device: &str,
    args: &GuestNetAddArgs,
) -> Result<String> {
    let bridge = args.bridge.trim();
    if bridge.is_empty() {
        return Err(PvectlError::InvalidInput(
            "--bridge must not be empty".to_string(),
        ));
    }
    let mut val = match kind {
        GuestKind::Qemu => {
            let model = args
                .model
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .unwrap_or("virtio");
            if let Some(mac) = args.mac.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
                format!("{model}={mac},bridge={bridge}")
            } else {
                format!("{model},bridge={bridge}")
            }
        }
        GuestKind::Lxc => {
            let idx = device.strip_prefix("net").unwrap_or("0");
            let name = args
                .name
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(ToString::to_string)
                .unwrap_or_else(|| format!("eth{idx}"));
            let mut s = format!("name={name},bridge={bridge}");
            if let Some(mac) = args.mac.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
                s.push_str(&format!(",hwaddr={mac}"));
            }
            if let Some(model) = args
                .model
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty() && *s != "virtio")
            {
                s.push_str(&format!(",type={model}"));
            }
            if let Some(ip) = args.ip.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
                s.push_str(&format!(",ip={ip}"));
            }
            if let Some(gw) = args.gw.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
                s.push_str(&format!(",gw={gw}"));
            }
            s
        }
    };
    if let Some(tag) = args.tag {
        val.push_str(&format!(",tag={tag}"));
    }
    if args.firewall {
        val.push_str(",firewall=1");
    }
    if let Some(extra) = args
        .extra
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        val.push(',');
        val.push_str(extra);
    }
    Ok(val)
}

/// Apply and render a guest configuration mutation (`add`, `remove`, `set`), redacting listed secret keys.
pub(crate) async fn apply_guest_config_mutation(
    target: &str,
    expected_kind: GuestKind,
    action: &str,
    params: BTreeMap<String, String>,
    redact_keys: &[&str],
    cfg: &ResolvedConfig,
    out: &mut dyn Write,
) -> Result<()> {
    let coord = MultiNodeCoordinator::from_config(cfg);
    let (guest, _node, client) =
        resolve_expected_guest_fast_path(&coord, cfg, target, expected_kind).await?;

    if let Err(err) = client
        .set_guest_config(&guest.node, guest.kind, guest.vmid, &params)
        .await
    {
        return Err(map_missing_guest_error(&client, &guest, expected_kind, err).await);
    }

    let redacted: BTreeMap<String, String> = params
        .into_iter()
        .map(|(k, v)| {
            if redact_keys.contains(&k.as_str()) {
                (k, "***".to_string())
            } else {
                (k, v)
            }
        })
        .collect();

    #[derive(Serialize)]
    struct GuestConfigMutationResult {
        node: String,
        vmid: u64,
        name: String,
        action: String,
        updated: BTreeMap<String, String>,
    }

    let res = GuestConfigMutationResult {
        node: guest.node,
        vmid: guest.vmid,
        name: guest.name,
        action: action.to_string(),
        updated: redacted,
    };

    let rows: Vec<Vec<String>> = res
        .updated
        .iter()
        .map(|(k, v)| {
            vec![
                res.node.clone(),
                res.vmid.to_string(),
                res.name.clone(),
                res.action.clone(),
                k.clone(),
                v.clone(),
            ]
        })
        .collect();

    write_output(
        out,
        cfg.output,
        &["NODE", "VMID", "NAME", "ACTION", "KEY", "VALUE"],
        rows,
        &res,
    )
}

async fn run_ct_mount(args: CtMountArgs, cfg: &ResolvedConfig, out: &mut dyn Write) -> Result<()> {
    match args.command {
        CtMountCommands::Add(add_args) => {
            let key = normalize_indexed_device(&add_args.id, "mp")?;
            let val = build_ct_mount_value(&add_args)?;
            let mut params = BTreeMap::new();
            params.insert(key, val);
            apply_guest_config_mutation(
                &add_args.target,
                GuestKind::Lxc,
                "set",
                params,
                &[],
                cfg,
                out,
            )
            .await
        }
        CtMountCommands::Rm { target, id, force } => {
            let key = normalize_indexed_device(&id, "mp")?;
            require_force(force, "ct mount rm")?;
            let mut params = BTreeMap::new();
            params.insert("delete".to_string(), key);
            apply_guest_config_mutation(&target, GuestKind::Lxc, "delete", params, &[], cfg, out)
                .await
        }
    }
}

/// Handle `pvectl ct net` and `pvectl vm net` subcommands.
pub(crate) async fn run_guest_net(
    args: GuestNetArgs,
    expected_kind: GuestKind,
    cfg: &ResolvedConfig,
    out: &mut dyn Write,
) -> Result<()> {
    match args.command {
        GuestNetCommands::Add(add_args) => {
            let key = normalize_indexed_device(&add_args.device, "net")?;
            let val = build_guest_net_value(expected_kind, &key, &add_args)?;
            let mut params = BTreeMap::new();
            params.insert(key, val);
            apply_guest_config_mutation(
                &add_args.target,
                expected_kind,
                "set",
                params,
                &[],
                cfg,
                out,
            )
            .await
        }
        GuestNetCommands::Rm {
            target,
            device,
            force,
        } => {
            let key = normalize_indexed_device(&device, "net")?;
            let kind_cmd = match expected_kind {
                GuestKind::Lxc => "ct",
                GuestKind::Qemu => "vm",
            };
            require_force(force, &format!("{kind_cmd} net rm"))?;
            let mut params = BTreeMap::new();
            params.insert("delete".to_string(), key);
            apply_guest_config_mutation(&target, expected_kind, "delete", params, &[], cfg, out)
                .await
        }
    }
}

pub(crate) async fn run_guest_pending(
    args: GuestPendingArgs,
    expected_kind: GuestKind,
    cfg: &ResolvedConfig,
    out: &mut dyn Write,
) -> Result<()> {
    let coord = MultiNodeCoordinator::from_config(cfg);
    let (guest, _node_cfg, client) =
        resolve_expected_guest_fast_path(&coord, cfg, &args.target, expected_kind).await?;

    let entries = match client
        .get_guest_pending(&guest.node, guest.kind, guest.vmid)
        .await
    {
        Ok(list) => list,
        Err(err) => return Err(map_missing_guest_error(&client, &guest, expected_kind, err).await),
    };

    let filtered: Vec<PendingConfigEntry> = entries
        .into_iter()
        .filter(|e| args.all || e.pending.is_some() || e.delete.unwrap_or(0) != 0)
        .collect();

    let format_val = |v: Option<&Value>| -> String {
        match v {
            None | Some(Value::Null) => "-".to_string(),
            Some(Value::String(s)) => s.clone(),
            Some(other) => other.to_string(),
        }
    };

    let rows: Vec<Vec<String>> = filtered
        .iter()
        .map(|e| {
            vec![
                e.key.clone(),
                format_val(e.value.as_ref()),
                format_val(e.pending.as_ref()),
                if e.delete.unwrap_or(0) != 0 {
                    "yes".to_string()
                } else {
                    "no".to_string()
                },
            ]
        })
        .collect();

    write_output(
        out,
        cfg.output,
        &["KEY", "CURRENT", "PENDING", "DELETE"],
        rows,
        &filtered,
    )
}

pub(crate) fn build_ct_move_volume_payload(args: &CtMoveVolumeArgs) -> Result<Value> {
    let volume = args.volume.trim();
    if volume.is_empty() {
        return Err(PvectlError::InvalidInput(
            "volume name must not be empty".to_string(),
        ));
    }
    if args.storage.is_none() && args.target_vmid.is_none() {
        return Err(PvectlError::InvalidInput(
            "ct move-volume requires --storage <STORAGE> or --target-vmid <VMID>".to_string(),
        ));
    }
    let mut map = serde_json::Map::new();
    map.insert("volume".to_string(), Value::String(volume.to_string()));
    if let Some(storage) = args
        .storage
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        map.insert("storage".to_string(), Value::String(storage.to_string()));
    }
    if args.delete {
        map.insert("delete".to_string(), Value::from(1));
    }
    if let Some(target_vmid) = args.target_vmid {
        map.insert("target-vmid".to_string(), Value::from(target_vmid));
    }
    if let Some(target_vol) = args
        .target_volume
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        map.insert(
            "target-volume".to_string(),
            Value::String(target_vol.to_string()),
        );
    }
    Ok(Value::Object(map))
}

async fn run_ct_move_volume(
    args: CtMoveVolumeArgs,
    cfg: &ResolvedConfig,
    out: &mut dyn Write,
) -> Result<()> {
    let payload = build_ct_move_volume_payload(&args)?;
    let coord = MultiNodeCoordinator::from_config(cfg);
    let (guest, _node_cfg, client) =
        resolve_expected_guest_fast_path(&coord, cfg, &args.target, GuestKind::Lxc).await?;

    let upid = match client
        .move_ct_volume(&guest.node, guest.vmid, &payload)
        .await
    {
        Ok(upid) => upid,
        Err(err) => {
            return Err(map_missing_guest_error(&client, &guest, GuestKind::Lxc, err).await)
        }
    };

    let task_status = if args.wait {
        let st = client
            .wait_for_upid_value(&guest.node, &upid, cfg.timeout_secs)
            .await?;
        Some(st.exitstatus.unwrap_or_else(|| "OK".to_string()))
    } else {
        None
    };

    #[derive(Serialize)]
    struct MoveVolumeResult {
        node: String,
        vmid: u64,
        volume: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        storage: Option<String>,
        delete: bool,
        upid: Value,
        #[serde(skip_serializing_if = "Option::is_none")]
        task_status: Option<String>,
    }

    let res = MoveVolumeResult {
        node: guest.node,
        vmid: guest.vmid,
        volume: args.volume.trim().to_string(),
        storage: args.storage,
        delete: args.delete,
        upid,
        task_status: task_status.clone(),
    };
    let status_col =
        task_status.unwrap_or_else(|| res.upid.as_str().unwrap_or("dispatched").to_string());
    write_output(
        out,
        cfg.output,
        &["NODE", "VMID", "VOLUME", "STORAGE", "STATUS"],
        vec![vec![
            res.node.clone(),
            res.vmid.to_string(),
            res.volume.clone(),
            res.storage.clone().unwrap_or_else(|| "-".to_string()),
            status_col,
        ]],
        &res,
    )
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex};

    use serde_json::json;

    use super::*;

    #[derive(Clone, Debug)]
    struct RecordedCall {
        host: String,
        cmd: Vec<String>,
        input: Option<Vec<u8>>,
    }

    type MockResponder = Arc<dyn Fn(&[String], Option<&[u8]>) -> Result<SshOutput> + Send + Sync>;
    type MockPortResponder = Arc<dyn Fn(&str, u16) -> bool + Send + Sync>;

    #[derive(Clone)]
    struct MockRunner {
        calls: Arc<Mutex<Vec<RecordedCall>>>,
        port_calls: Arc<Mutex<Vec<(String, u16)>>>,
        responder: MockResponder,
        port_responder: Option<MockPortResponder>,
    }

    impl MockRunner {
        fn new(
            responder: impl Fn(&[String], Option<&[u8]>) -> Result<SshOutput> + Send + Sync + 'static,
        ) -> Self {
            Self {
                calls: Arc::new(Mutex::new(Vec::new())),
                port_calls: Arc::new(Mutex::new(Vec::new())),
                responder: Arc::new(responder),
                port_responder: None,
            }
        }

        fn with_port_responder(
            mut self,
            responder: impl Fn(&str, u16) -> bool + Send + Sync + 'static,
        ) -> Self {
            self.port_responder = Some(Arc::new(responder));
            self
        }

        fn recorded(&self) -> Vec<RecordedCall> {
            self.calls.lock().unwrap().clone()
        }

        fn recorded_ports(&self) -> Vec<(String, u16)> {
            self.port_calls.lock().unwrap().clone()
        }
    }

    impl RemoteRunner for MockRunner {
        async fn exec<'a>(
            &'a self,
            host: &'a str,
            remote_cmd: &'a [String],
            input: Option<&'a [u8]>,
            _opts: &'a SshOptions,
        ) -> Result<SshOutput> {
            self.calls.lock().unwrap().push(RecordedCall {
                host: host.to_string(),
                cmd: remote_cmd.to_vec(),
                input: input.map(|b| b.to_vec()),
            });
            (self.responder)(remote_cmd, input)
        }

        async fn check_port<'a>(&'a self, host: &'a str, port: u16, timeout: Duration) -> bool {
            self.port_calls
                .lock()
                .unwrap()
                .push((host.to_string(), port));
            match &self.port_responder {
                Some(responder) => responder(host, port),
                None => crate::wol::check_tcp_port(host, port, timeout).await,
            }
        }
    }

    fn tpl(volid: &str) -> TemplateInfo {
        TemplateInfo {
            node: "pve04".to_string(),
            storage: "local".to_string(),
            volid: volid.to_string(),
            format: Some("tzst".to_string()),
            size: Some(100),
            ctime: None,
        }
    }

    #[test]
    fn test_render_pct_create_and_bootstrap() {
        let args = CtCreateArgs {
            hostname: "app01".to_string(),
            vmid: Some(210),
            template: Some("local:vztmpl/debian-13-standard_13.0-1_amd64.tar.zst".to_string()),
            memory: Some(2048),
            cores: Some(4),
            rootfs_gb: Some(16),
            nameserver: Some("192.168.1.88 192.168.1.250".to_string()),
            ip: Some("192.168.1.50/24".to_string()),
            gw: Some("192.168.1.1".to_string()),
            password_cmd: Some("pass show proxmox/lxc-default-password".to_string()),
            ssh_public_keys: Some(PathBuf::from("/tmp/id_ed25519.pub")),
            dry_run: true,
            bootstrap: true,
            ..Default::default()
        };
        let defaults = ResolvedLxcDefaults::default();
        let rendered = format_pct_display(&build_pct_create_args(
            "210",
            args.template.as_deref().unwrap(),
            &args,
            &defaults,
        ));
        assert!(
            rendered.contains("create 210 local:vztmpl/debian-13-standard_13.0-1_amd64.tar.zst")
        );
        assert!(rendered.contains("--hostname app01"));
        assert!(rendered.contains("--rootfs local-lvm:16"));
        assert!(rendered.contains("--memory 2048"));
        assert!(rendered.contains("--cores 4"));
        assert!(
            rendered.contains("name=eth0,bridge=vmbr0,ip=192.168.1.50/24,gw=192.168.1.1,ip6=slaac")
        );
        assert!(rendered.contains("--nameserver '192.168.1.88 192.168.1.250'"));
        assert!(rendered.contains("--password '<redacted>'"));
        assert!(rendered.contains("--ssh-public-keys /tmp/id_ed25519.pub"));
        assert!(rendered.contains("--features nesting=1"));

        let boot = render_bootstrap_script();
        assert!(boot.contains("openssh-server"));
        assert!(boot.contains("syncthing"));
        assert!(boot.contains("cloud-init"));
        assert!(boot.contains("PermitRootLogin yes"));
        assert!(boot.contains("PubkeyAuthentication yes"));

        let custom_boot =
            render_bootstrap_script_with_packages(&["openssh-server".into(), "micro".into()]);
        assert!(custom_boot.contains("apt-get install -y openssh-server micro"));
        assert!(!custom_boot.contains("syncthing"));
    }

    #[test]
    fn test_pin_dhcp_build_pct_create_args_forces_initial_dhcp() {
        let args = CtCreateArgs {
            hostname: "web01".to_string(),
            pin_dhcp: true,
            gw: Some("192.168.1.1".to_string()),
            ..Default::default()
        };
        let defaults = ResolvedLxcDefaults::default();
        let rendered =
            build_pct_create_args("107", "local:vztmpl/deb.tar.zst", &args, &defaults).join(" ");
        assert!(rendered.contains("name=eth0,bridge=vmbr0,ip=dhcp,ip6=slaac"));
        assert!(!rendered.contains("gw=192.168.1.1"));
    }

    #[test]
    fn test_select_newest_template_version_and_arch() {
        let templates = vec![
            tpl("local:vztmpl/debian-13-standard_13.0-1_amd64.tar.zst"),
            tpl("local:vztmpl/debian-13-standard_13.4-1_amd64.tar.zst"),
            tpl("local:vztmpl/debian-13-standard_13.10-1_amd64.tar.zst"),
            tpl("local:vztmpl/debian-13-standard_13.1-2_arm64.tar.zst"),
            tpl("local:vztmpl/debian-13-standard_13.4-1_arm64.tar.zst"),
            tpl("local:vztmpl/ubuntu-24.04-standard_24.04-2_amd64.tar.zst"),
        ];

        assert_eq!(
            select_newest_template(&templates, "debian-13-standard", Some("amd64")).unwrap(),
            "local:vztmpl/debian-13-standard_13.10-1_amd64.tar.zst"
        );
        assert_eq!(
            select_newest_template(&templates, "debian-13-standard", Some("arm64")).unwrap(),
            "local:vztmpl/debian-13-standard_13.4-1_arm64.tar.zst"
        );
        // Explicit arch in pattern overrides node_arch filter.
        assert_eq!(
            select_newest_template(&templates, "13.4-1_amd64", Some("arm64")).unwrap(),
            "local:vztmpl/debian-13-standard_13.4-1_amd64.tar.zst"
        );
        // Missing match errors cleanly.
        assert!(matches!(
            select_newest_template(&templates, "alpine", Some("amd64")).unwrap_err(),
            PvectlError::NotFound { .. }
        ));
        // Wrong arch when only amd64 exists fails.
        let amd_only = vec![tpl(
            "local:vztmpl/ubuntu-24.04-standard_24.04-2_amd64.tar.zst",
        )];
        assert!(matches!(
            select_newest_template(&amd_only, "ubuntu", Some("arm64")).unwrap_err(),
            PvectlError::NotFound { .. }
        ));
        // Arch-less template fallback succeeds when no candidate carries an arch token.
        let archless = vec![
            tpl("local:vztmpl/custom-rootfs-v1.tar.zst"),
            tpl("local:vztmpl/custom-rootfs-v2.tar.zst"),
        ];
        assert_eq!(
            select_newest_template(&archless, "custom-rootfs", Some("arm64")).unwrap(),
            "local:vztmpl/custom-rootfs-v2.tar.zst"
        );
    }

    #[test]
    fn test_normalize_and_detect_arch_from_node_status() {
        assert_eq!(normalize_arch("x86_64"), Some("amd64"));
        assert_eq!(normalize_arch("AMD64"), Some("amd64"));
        assert_eq!(normalize_arch("aarch64"), Some("arm64"));
        assert_eq!(normalize_arch("arm64"), Some("arm64"));
        assert_eq!(normalize_arch("armv7l"), Some("armhf"));
        assert_eq!(normalize_arch("sparc"), None);

        assert_eq!(
            detect_arch_from_node_status(&json!({
                "kversion": "Linux 6.8.12-8-pve #1 SMP PREEMPT_DYNAMIC aarch64 GNU/Linux"
            })),
            Some("arm64")
        );
        assert_eq!(
            detect_arch_from_node_status(&json!({
                "kversion": "Linux 6.8.12-8-pve #1 SMP x86_64 GNU/Linux"
            })),
            Some("amd64")
        );
        assert_eq!(
            detect_arch_from_node_status(&json!({
                "cpuinfo": {"model": "Intel(R) N100"}
            })),
            Some("amd64")
        );
        assert_eq!(
            detect_arch_from_node_status(&json!({
                "cpuinfo": {"model": "ARM Cortex-A72"}
            })),
            Some("arm64")
        );
    }

    #[test]
    fn test_validate_create_network_and_net0() {
        let defaults = ResolvedLxcDefaults::default();
        assert!(validate_create_network(&CtCreateArgs::default(), &defaults).is_ok());

        let static_ok = CtCreateArgs {
            ip: Some("192.168.1.50/24".into()),
            gw: Some("192.168.1.1".into()),
            ..Default::default()
        };
        assert!(validate_create_network(&static_ok, &defaults).is_ok());

        let pin_ok = CtCreateArgs {
            pin_dhcp: true,
            gw: Some("192.168.1.1".into()),
            ..Default::default()
        };
        assert!(validate_create_network(&pin_ok, &defaults).is_ok());

        let pin_with_static = CtCreateArgs {
            pin_dhcp: true,
            ip: Some("192.168.1.50/24".into()),
            ..Default::default()
        };
        assert!(matches!(
            validate_create_network(&pin_with_static, &defaults).unwrap_err(),
            PvectlError::InvalidInput(_)
        ));

        let gw_with_dhcp = CtCreateArgs {
            gw: Some("192.168.1.1".into()),
            ..Default::default()
        };
        assert!(matches!(
            validate_create_network(&gw_with_dhcp, &defaults).unwrap_err(),
            PvectlError::InvalidInput(_)
        ));

        let bad_ip = CtCreateArgs {
            ip: Some("192.168.1.50".into()),
            ..Default::default()
        };
        assert!(matches!(
            validate_create_network(&bad_ip, &defaults).unwrap_err(),
            PvectlError::InvalidInput(_)
        ));

        assert_eq!(
            build_net0_value("vmbr0", "192.168.1.50/24", Some("192.168.1.1"), "slaac"),
            "name=eth0,bridge=vmbr0,ip=192.168.1.50/24,gw=192.168.1.1,ip6=slaac"
        );
    }

    #[test]
    fn test_parse_packages_and_ip_parsers() {
        assert_eq!(
            parse_packages_list("openssh-server, micro python3").unwrap(),
            vec!["openssh-server", "micro", "python3"]
        );
        assert!(parse_packages_list("   ").is_err());
        assert!(parse_packages_list("curl; rm -rf /").is_err());

        let ip_out = "2: eth0    inet 127.0.0.1/8 scope host lo\\n2: eth0    inet 169.254.1.2/16 scope link eth0\n2: eth0    inet 192.168.1.77/24 brd 192.168.1.255 scope global dynamic eth0\\n";
        assert_eq!(
            parse_ipv4_cidr_from_ip_addr(ip_out).as_deref(),
            Some("192.168.1.77/24")
        );

        let route_out = "default via 192.168.1.1 dev eth0 proto dhcp src 192.168.1.77 metric 100\n";
        assert_eq!(
            parse_default_gw_from_ip_route(route_out).as_deref(),
            Some("192.168.1.1")
        );
    }

    #[tokio::test]
    async fn test_resolve_password_cmd() {
        #[cfg(unix)]
        let (ok_cmd, empty_cmd, fail_cmd) =
            ("printf 'topsecret\\nsecondline\\n'", "printf ''", "exit 2");
        #[cfg(windows)]
        let (ok_cmd, empty_cmd, fail_cmd) = ("echo topsecret& echo secondline", "rem", "exit /b 2");

        let pw = resolve_password_cmd(ok_cmd).await.unwrap();
        assert_eq!(pw, "topsecret");

        assert!(resolve_password_cmd("   ").await.is_err());
        assert!(resolve_password_cmd(empty_cmd).await.is_err());
        assert!(resolve_password_cmd(fail_cmd).await.is_err());
    }

    #[tokio::test]
    async fn test_execute_create_lifecycle_happy_path_and_rollback() {
        let defaults = ResolvedLxcDefaults::default();
        let args = CtCreateArgs {
            hostname: "web01".to_string(),
            pin_dhcp: true,
            bootstrap: true,
            ..Default::default()
        };
        let pct_args = build_pct_create_args_with_auth(
            "107",
            "local:vztmpl/deb.tar.zst",
            &args,
            &defaults,
            Some("pw"),
            None,
        );

        // 1. Happy path with ssh-public-keys stdin + pin-dhcp + bootstrap.
        let runner = MockRunner::new(|cmd, _input| {
            let joined = cmd.join(" ");
            if joined.contains("ip -4 -o addr") {
                return Ok(SshOutput {
                    exit_code: 0,
                    stdout: "2: eth0    inet 192.168.1.77/24 brd 192.168.1.255 scope global dynamic eth0\n".into(),
                    stderr: String::new(),
                });
            }
            if joined.contains("ip -4 route show default") {
                return Ok(SshOutput {
                    exit_code: 0,
                    stdout: "default via 192.168.1.1 dev eth0\n".into(),
                    stderr: String::new(),
                });
            }
            Ok(SshOutput {
                exit_code: 0,
                stdout: String::new(),
                stderr: String::new(),
            })
        });

        let pinned = execute_create_lifecycle(
            &runner,
            "pve04",
            &SshOptions::default(),
            107,
            &pct_args,
            Some(b"ssh-ed25519 AAAA test@host\n"),
            &args,
            &defaults,
            Some("apt-get update"),
            3,
            Duration::from_millis(0),
        )
        .await
        .unwrap();
        assert_eq!(pinned.as_deref(), Some("192.168.1.77/24"));

        let calls = runner.recorded();
        assert_eq!(
            calls[0].input.as_deref(),
            Some(&b"ssh-ed25519 AAAA test@host\n"[..])
        );
        assert!(calls[0]
            .cmd
            .join(" ")
            .contains("--ssh-public-keys \"$tmp\""));
        assert_eq!(calls[1].cmd, vec!["pct", "start", "107"]);
        assert!(calls.iter().any(|c| c.cmd
            == vec![
                "pct",
                "set",
                "107",
                "--net0",
                "name=eth0,bridge=vmbr0,ip=192.168.1.77/24,gw=192.168.1.1,ip6=slaac"
            ]));
        assert!(calls
            .iter()
            .any(|c| c.cmd == vec!["pct", "exec", "107", "--", "sh", "-c", "apt-get update"]));

        // 2. Bootstrap failure triggers rollback (status -> stop -> destroy --purge) and preserves original error.
        let rb_runner = MockRunner::new(|cmd, _| {
            let joined = cmd.join(" ");
            if joined.contains("apt-get update") {
                return Ok(SshOutput {
                    exit_code: 42,
                    stdout: String::new(),
                    stderr: "apt failed".into(),
                });
            }
            if joined == "pct destroy 107 --purge" {
                // Even if rollback destroy fails, original bootstrap error must surface.
                return Ok(SshOutput {
                    exit_code: 1,
                    stdout: String::new(),
                    stderr: "destroy warning".into(),
                });
            }
            Ok(SshOutput {
                exit_code: 0,
                stdout: String::new(),
                stderr: String::new(),
            })
        });
        let no_dhcp_args = CtCreateArgs {
            hostname: "web01".to_string(),
            bootstrap: true,
            ..Default::default()
        };
        let err = execute_create_lifecycle(
            &rb_runner,
            "pve04",
            &SshOptions::default(),
            107,
            &pct_args,
            None,
            &no_dhcp_args,
            &defaults,
            Some("apt-get update"),
            1,
            Duration::from_millis(0),
        )
        .await
        .unwrap_err();
        assert!(matches!(err, PvectlError::ExecFailed { exit_code: 42, .. }));
        let rb_cmds: Vec<Vec<String>> = rb_runner.recorded().into_iter().map(|c| c.cmd).collect();
        assert!(rb_cmds.contains(&vec!["pct".into(), "status".into(), "107".into()]));
        assert!(rb_cmds.contains(&vec!["pct".into(), "stop".into(), "107".into()]));
        assert!(rb_cmds.contains(&vec![
            "pct".into(),
            "destroy".into(),
            "107".into(),
            "--purge".into()
        ]));

        // 3. --no-rollback skips cleanup.
        let no_rb_runner = MockRunner::new(|cmd, _| {
            if cmd.join(" ").contains("apt-get update") {
                return Ok(SshOutput {
                    exit_code: 7,
                    stdout: String::new(),
                    stderr: "boom".into(),
                });
            }
            Ok(SshOutput {
                exit_code: 0,
                stdout: String::new(),
                stderr: String::new(),
            })
        });
        let no_rb_args = CtCreateArgs {
            hostname: "web01".to_string(),
            bootstrap: true,
            no_rollback: true,
            ..Default::default()
        };
        let err = execute_create_lifecycle(
            &no_rb_runner,
            "pve04",
            &SshOptions::default(),
            107,
            &pct_args,
            None,
            &no_rb_args,
            &defaults,
            Some("apt-get update"),
            1,
            Duration::from_millis(0),
        )
        .await
        .unwrap_err();
        assert!(matches!(err, PvectlError::ExecFailed { exit_code: 7, .. }));
        let no_rb_cmds: Vec<Vec<String>> =
            no_rb_runner.recorded().into_iter().map(|c| c.cmd).collect();
        assert!(!no_rb_cmds
            .iter()
            .any(|c| c.contains(&"destroy".to_string())));

        // 4. Rollback skips stop/destroy if pct status returns non-zero (CT was never created).
        let create_fail_runner = MockRunner::new(|cmd, _| {
            if cmd.starts_with(&["pct".into(), "create".into()]) || cmd == ["pct", "status", "107"]
            {
                return Ok(SshOutput {
                    exit_code: 1,
                    stdout: String::new(),
                    stderr: "create failed".into(),
                });
            }
            Ok(SshOutput {
                exit_code: 0,
                stdout: String::new(),
                stderr: String::new(),
            })
        });
        let err = execute_create_lifecycle(
            &create_fail_runner,
            "pve04",
            &SshOptions::default(),
            107,
            &pct_args,
            None,
            &no_dhcp_args,
            &defaults,
            None,
            1,
            Duration::from_millis(0),
        )
        .await
        .unwrap_err();
        assert!(matches!(err, PvectlError::ExecFailed { exit_code: 1, .. }));
        let cf_cmds: Vec<Vec<String>> = create_fail_runner
            .recorded()
            .into_iter()
            .map(|c| c.cmd)
            .collect();
        assert!(cf_cmds.contains(&vec!["pct".into(), "status".into(), "107".into()]));
        assert!(!cf_cmds.iter().any(|c| c.contains(&"stop".to_string())));
        assert!(!cf_cmds.iter().any(|c| c.contains(&"destroy".to_string())));
    }

    #[test]
    fn test_parse_config_pairs_and_format_config_value() {
        let parsed = parse_config_pairs(&[
            "usb0=host=0bc2:ab31".to_string(),
            "memory=4096".to_string(),
            "description=".to_string(),
            "lxc.apparmor.profile=unconfined".to_string(),
        ])
        .unwrap();
        assert_eq!(
            parsed.get("usb0").map(String::as_str),
            Some("host=0bc2:ab31")
        );
        assert_eq!(parsed.get("memory").map(String::as_str), Some("4096"));
        assert_eq!(parsed.get("description").map(String::as_str), Some(""));
        assert_eq!(
            parsed.get("lxc.apparmor.profile").map(String::as_str),
            Some("unconfined")
        );

        assert!(parse_config_pairs(&[]).is_err());
        assert!(parse_config_pairs(&["usb0".to_string()]).is_err());
        assert!(parse_config_pairs(&["=value".to_string()]).is_err());
        assert!(parse_config_pairs(&["bad key=value".to_string()]).is_err());
        assert!(parse_config_pairs(&["bad/key=value".to_string()]).is_err());

        assert_eq!(
            format_config_value(&json!("host=0bc2:ab31")),
            "host=0bc2:ab31"
        );
        assert_eq!(format_config_value(&json!(4096)), "4096");
        assert_eq!(format_config_value(&json!(true)), "true");
        assert_eq!(format_config_value(&Value::Null), "");
        assert_eq!(format_config_value(&json!(["a", 1])), "[\"a\",1]");
    }

    #[test]
    fn test_config_is_unprivileged() {
        assert!(!config_is_unprivileged(&json!({})));
        assert!(!config_is_unprivileged(&json!({"unprivileged": 0})));
        assert!(!config_is_unprivileged(&json!({"unprivileged": "0"})));
        assert!(!config_is_unprivileged(&json!({"unprivileged": false})));
        assert!(config_is_unprivileged(&json!({"unprivileged": 1})));
        assert!(config_is_unprivileged(&json!({"unprivileged": "1"})));
        assert!(config_is_unprivileged(&json!({"unprivileged": true})));
        assert!(config_is_unprivileged(&json!({"unprivileged": "true"})));
    }

    #[test]
    fn test_parse_vzdump_archive_path() {
        let out = "INFO: starting new backup job\nINFO: creating vzdump archive '/var/lib/vz/dump/vzdump-lxc-101-2026_12_06-21_00_00.tar.zst'\nINFO: Finished Backup\n";
        assert_eq!(
            parse_vzdump_archive_path(out, ""),
            Some("/var/lib/vz/dump/vzdump-lxc-101-2026_12_06-21_00_00.tar.zst".to_string())
        );
        assert_eq!(
            parse_vzdump_archive_path(
                "",
                "creating archive '/mnt/pve/nas/dump/vzdump-lxc-102.tar.zst'"
            ),
            Some("/mnt/pve/nas/dump/vzdump-lxc-102.tar.zst".to_string())
        );
        assert_eq!(parse_vzdump_archive_path("nothing here", ""), None);
    }

    #[test]
    fn test_ct_convert_command_generation() {
        assert_eq!(
            build_ct_convert_vzdump_cmd(101, "local"),
            vec![
                "vzdump",
                "101",
                "--storage",
                "local",
                "--mode",
                "stop",
                "--compress",
                "zstd"
            ]
        );
        assert_eq!(
            build_ct_convert_restore_cmd(
                101,
                "/var/lib/vz/dump/vzdump-lxc-101.tar.zst",
                "local-lvm",
                false
            ),
            vec![
                "pct",
                "restore",
                "101",
                "/var/lib/vz/dump/vzdump-lxc-101.tar.zst",
                "--storage",
                "local-lvm",
                "--unprivileged",
                "0"
            ]
        );
        assert_eq!(
            build_ct_convert_restore_cmd(
                101,
                "/var/lib/vz/dump/vzdump-lxc-101.tar.zst",
                "local-lvm",
                true
            ),
            vec![
                "pct",
                "restore",
                "101",
                "/var/lib/vz/dump/vzdump-lxc-101.tar.zst",
                "--storage",
                "local-lvm",
                "--unprivileged",
                "1"
            ]
        );
        assert_eq!(
            build_ct_convert_cleanup_cmd("/var/lib/vz/dump/vzdump-lxc-101.tar.zst"),
            vec![
                "rm",
                "-f",
                "--",
                "/var/lib/vz/dump/vzdump-lxc-101.tar.zst",
                "/var/lib/vz/dump/vzdump-lxc-101.log",
                "/var/lib/vz/dump/vzdump-lxc-101.notes"
            ]
        );
        assert_eq!(
            build_ct_convert_cleanup_cmd("/tmp/custom-archive"),
            vec!["rm", "-f", "--", "/tmp/custom-archive"]
        );

        let dry_running = build_ct_convert_dry_run_commands(101, true, "local", "local-lvm", false);
        assert_eq!(dry_running[0], "pct stop 101");
        assert!(dry_running[1].contains("vzdump"));
        assert_eq!(dry_running[2], "pct destroy 101");
        assert!(!dry_running[2].contains("--purge"));
        assert!(dry_running[3].contains("pct"));
        assert!(dry_running[3].contains("--unprivileged"));
        assert_eq!(dry_running[4], "pct start 101");
        assert!(dry_running[5].starts_with("rm -f"));

        let dry_stopped = build_ct_convert_dry_run_commands(101, false, "local", "local-lvm", true);
        assert_eq!(dry_stopped.len(), 4);
        assert!(!dry_stopped.iter().any(|c| c.starts_with("pct stop")));
        assert!(!dry_stopped.iter().any(|c| c.starts_with("pct start")));
    }

    #[tokio::test]
    async fn test_execute_ct_convert_lifecycle_happy_path_running_and_stopped() {
        let archive = "/var/lib/vz/dump/vzdump-lxc-101-test.tar.zst";
        let runner_running = MockRunner::new(move |cmd, _| {
            if cmd.first().map(String::as_str) == Some("vzdump") {
                return Ok(SshOutput {
                    exit_code: 0,
                    stdout: format!("INFO: creating vzdump archive '{archive}'\n"),
                    stderr: String::new(),
                });
            }
            Ok(SshOutput {
                exit_code: 0,
                stdout: String::new(),
                stderr: String::new(),
            })
        });

        let outcome = execute_ct_convert_lifecycle(
            &runner_running,
            "pve04",
            &SshOptions::default(),
            101,
            true,
            "local",
            "local-lvm",
            false,
        )
        .await
        .unwrap();
        assert_eq!(outcome.backup_archive, archive);
        assert!(outcome.temp_backup_cleaned);
        let cmds: Vec<Vec<String>> = runner_running
            .recorded()
            .into_iter()
            .map(|c| c.cmd)
            .collect();
        assert_eq!(cmds[0], vec!["pct", "stop", "101"]);
        assert_eq!(cmds[1][0], "vzdump");
        assert_eq!(cmds[2], vec!["pct", "destroy", "101"]);
        assert_eq!(
            cmds[3],
            vec![
                "pct",
                "restore",
                "101",
                archive,
                "--storage",
                "local-lvm",
                "--unprivileged",
                "0"
            ]
        );
        assert_eq!(cmds[4], vec!["pct", "start", "101"]);
        assert_eq!(cmds[5][0], "rm");

        let runner_stopped = MockRunner::new(move |cmd, _| {
            if cmd.first().map(String::as_str) == Some("vzdump") {
                return Ok(SshOutput {
                    exit_code: 0,
                    stdout: format!("INFO: creating vzdump archive '{archive}'\n"),
                    stderr: String::new(),
                });
            }
            Ok(SshOutput {
                exit_code: 0,
                stdout: String::new(),
                stderr: String::new(),
            })
        });
        let outcome_stopped = execute_ct_convert_lifecycle(
            &runner_stopped,
            "pve04",
            &SshOptions::default(),
            101,
            false,
            "local",
            "local-lvm",
            true,
        )
        .await
        .unwrap();
        assert!(outcome_stopped.temp_backup_cleaned);
        let stopped_cmds: Vec<Vec<String>> = runner_stopped
            .recorded()
            .into_iter()
            .map(|c| c.cmd)
            .collect();
        assert!(!stopped_cmds.iter().any(|c| c == &["pct", "stop", "101"]));
        assert!(!stopped_cmds.iter().any(|c| c == &["pct", "start", "101"]));
    }

    #[tokio::test]
    async fn test_execute_ct_convert_lifecycle_preserves_backup_on_restore_failure() {
        let archive = "/var/lib/vz/dump/vzdump-lxc-101-preserve.tar.zst";
        let runner = MockRunner::new(move |cmd, _| {
            if cmd.first().map(String::as_str) == Some("vzdump") {
                return Ok(SshOutput {
                    exit_code: 0,
                    stdout: format!("INFO: creating vzdump archive '{archive}'\n"),
                    stderr: String::new(),
                });
            }
            if cmd.first().map(String::as_str) == Some("pct")
                && cmd.get(1).map(String::as_str) == Some("restore")
            {
                return Ok(SshOutput {
                    exit_code: 25,
                    stdout: String::new(),
                    stderr: "unable to restore rootfs: storage full".to_string(),
                });
            }
            Ok(SshOutput {
                exit_code: 0,
                stdout: String::new(),
                stderr: String::new(),
            })
        });

        let err = execute_ct_convert_lifecycle(
            &runner,
            "pve04",
            &SshOptions::default(),
            101,
            true,
            "local",
            "local-lvm",
            false,
        )
        .await
        .unwrap_err();
        let msg = err.to_string();
        assert!(msg.contains("storage full"));
        assert!(msg.contains(archive));
        assert!(msg.contains("preserved"));
        assert!(msg.contains("pct restore 101"));

        let cmds: Vec<Vec<String>> = runner.recorded().into_iter().map(|c| c.cmd).collect();
        assert!(!cmds
            .iter()
            .any(|c| c.first().map(String::as_str) == Some("rm")));
        assert!(!cmds
            .iter()
            .any(|c| c.first().map(String::as_str) == Some("pct")
                && c.get(1).map(String::as_str) == Some("start")));
    }

    #[tokio::test]
    async fn test_execute_ct_convert_lifecycle_preserves_backup_on_destroy_start_and_handles_cleanup_failure(
    ) {
        let archive = "/var/lib/vz/dump/vzdump-lxc-101-edge.tar.zst";

        // 1. Destroy failure preserves archive
        let runner_destroy_fail = MockRunner::new(move |cmd, _| {
            if cmd.first().map(String::as_str) == Some("vzdump") {
                return Ok(SshOutput {
                    exit_code: 0,
                    stdout: format!("INFO: creating vzdump archive '{archive}'\n"),
                    stderr: String::new(),
                });
            }
            if cmd.first().map(String::as_str) == Some("pct")
                && cmd.get(1).map(String::as_str) == Some("destroy")
            {
                return Ok(SshOutput {
                    exit_code: 1,
                    stdout: String::new(),
                    stderr: "lock timeout".to_string(),
                });
            }
            Ok(SshOutput {
                exit_code: 0,
                stdout: String::new(),
                stderr: String::new(),
            })
        });
        let err = execute_ct_convert_lifecycle(
            &runner_destroy_fail,
            "pve04",
            &SshOptions::default(),
            101,
            false,
            "local",
            "local-lvm",
            false,
        )
        .await
        .unwrap_err();
        assert!(err.to_string().contains(archive));
        assert!(!runner_destroy_fail
            .recorded()
            .iter()
            .any(|c| c.cmd.first().map(String::as_str) == Some("rm")));

        // 2. Start failure after restore preserves archive
        let runner_start_fail = MockRunner::new(move |cmd, _| {
            if cmd.first().map(String::as_str) == Some("vzdump") {
                return Ok(SshOutput {
                    exit_code: 0,
                    stdout: format!("INFO: creating vzdump archive '{archive}'\n"),
                    stderr: String::new(),
                });
            }
            if cmd.first().map(String::as_str) == Some("pct")
                && cmd.get(1).map(String::as_str) == Some("start")
            {
                return Ok(SshOutput {
                    exit_code: 1,
                    stdout: String::new(),
                    stderr: "apparmor denied".to_string(),
                });
            }
            Ok(SshOutput {
                exit_code: 0,
                stdout: String::new(),
                stderr: String::new(),
            })
        });
        let err = execute_ct_convert_lifecycle(
            &runner_start_fail,
            "pve04",
            &SshOptions::default(),
            101,
            true,
            "local",
            "local-lvm",
            false,
        )
        .await
        .unwrap_err();
        assert!(err.to_string().contains("apparmor denied"));
        assert!(err.to_string().contains(archive));
        assert!(!runner_start_fail
            .recorded()
            .iter()
            .any(|c| c.cmd.first().map(String::as_str) == Some("rm")));

        // 3. Cleanup failure warns but still succeeds with temp_backup_cleaned=false
        let runner_rm_fail = MockRunner::new(move |cmd, _| {
            if cmd.first().map(String::as_str) == Some("vzdump") {
                return Ok(SshOutput {
                    exit_code: 0,
                    stdout: format!("INFO: creating vzdump archive '{archive}'\n"),
                    stderr: String::new(),
                });
            }
            if cmd.first().map(String::as_str) == Some("rm") {
                return Ok(SshOutput {
                    exit_code: 1,
                    stdout: String::new(),
                    stderr: "permission denied".to_string(),
                });
            }
            Ok(SshOutput {
                exit_code: 0,
                stdout: String::new(),
                stderr: String::new(),
            })
        });
        let outcome = execute_ct_convert_lifecycle(
            &runner_rm_fail,
            "pve04",
            &SshOptions::default(),
            101,
            false,
            "local",
            "local-lvm",
            false,
        )
        .await
        .unwrap();
        assert!(!outcome.temp_backup_cleaned);
    }

    fn wait_test_node() -> NodeConfig {
        NodeConfig {
            name: "pve04".to_string(),
            api_url: "https://192.0.2.10:8006".to_string(),
            ssh_host: Some("pve04".to_string()),
            token_id: None,
            token_env: None,
            token_cmd: None,
            keyring_user: None,
            mac: None,
            broadcast: None,
            wol_relay: None,
            insecure: Some(true),
        }
    }

    fn wait_test_guest(kind: GuestKind, vmid: u64, name: &str) -> GuestInfo {
        GuestInfo {
            node: "pve04".to_string(),
            vmid,
            name: name.to_string(),
            kind,
            status: "stopped".to_string(),
            cpus: None,
            mem: None,
            maxmem: None,
            uptime: None,
        }
    }

    #[tokio::test]
    async fn test_wait_for_lxc_status_ip_and_ready() {
        use wiremock::matchers::{method, path};
        use wiremock::{Mock, MockServer, ResponseTemplate};

        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/api2/json/nodes/pve04/lxc/101/status/current"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "data": { "status": "stopped" }
            })))
            .up_to_n_times(1)
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/api2/json/nodes/pve04/lxc/101/status/current"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "data": { "status": "running" }
            })))
            .mount(&server)
            .await;

        // Interfaces: empty first, then IPv4 assigned
        Mock::given(method("GET"))
            .and(path("/api2/json/nodes/pve04/lxc/101/interfaces"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": [] })))
            .up_to_n_times(1)
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/api2/json/nodes/pve04/lxc/101/interfaces"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "data": [
                    { "name": "lo", "inet": "127.0.0.1/8" },
                    { "name": "eth0", "inet": "10.0.0.50/24" }
                ]
            })))
            .mount(&server)
            .await;

        let client = ProxmoxClient::new("pve04", &server.uri(), true, 5)
            .unwrap()
            .with_api_token("PVEAPIToken=root@pam!pvectl=tok");
        let node = wait_test_node();
        let guest = wait_test_guest(GuestKind::Lxc, 101, "caddy");

        // Runner fails first pct exec probe, succeeds second
        let attempts = Arc::new(Mutex::new(0usize));
        let attempts_ref = Arc::clone(&attempts);
        let runner = MockRunner::new(move |cmd, _| {
            assert_eq!(cmd, &["pct", "exec", "101", "--", "true"]);
            let mut n = attempts_ref.lock().unwrap();
            *n += 1;
            if *n == 1 {
                Ok(SshOutput {
                    exit_code: 1,
                    stdout: String::new(),
                    stderr: "not booted".to_string(),
                })
            } else {
                Ok(SshOutput {
                    exit_code: 0,
                    stdout: String::new(),
                    stderr: String::new(),
                })
            }
        });

        let res = wait_for_guest_with(
            &client,
            &guest,
            &node,
            &GuestWaitArgs {
                target: "101".to_string(),
                ip: true,
                ready: true,
                ..Default::default()
            },
            Some(Duration::from_secs(5)),
            &runner,
            Duration::from_millis(5),
            Duration::from_millis(20),
        )
        .await
        .unwrap();

        assert_eq!(res.status, "running");
        assert_eq!(res.ip.as_deref(), Some("10.0.0.50"));
        assert_eq!(res.ready, Some(true));
        assert_eq!(res.probe.as_deref(), Some("pct"));
        assert_eq!(runner.recorded().len(), 2);
    }

    #[tokio::test]
    async fn test_wait_for_lxc_ipv6_fallback() {
        use wiremock::matchers::{method, path};
        use wiremock::{Mock, MockServer, ResponseTemplate};

        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/api2/json/nodes/pve04/lxc/102/status/current"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "data": { "status": "running" }
            })))
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/api2/json/nodes/pve04/lxc/102/interfaces"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "data": [
                    { "name": "eth0", "inet6": "2001:db8::102/64" }
                ]
            })))
            .mount(&server)
            .await;

        let client = ProxmoxClient::new("pve04", &server.uri(), true, 5)
            .unwrap()
            .with_api_token("PVEAPIToken=root@pam!pvectl=tok");
        let runner = MockRunner::new(|_, _| unreachable!("ssh should not run"));
        let res = wait_for_guest_with(
            &client,
            &wait_test_guest(GuestKind::Lxc, 102, "v6box"),
            &wait_test_node(),
            &GuestWaitArgs {
                target: "102".to_string(),
                ip: true,
                ready: false,
                ..Default::default()
            },
            Some(Duration::from_secs(5)),
            &runner,
            Duration::from_millis(5),
            Duration::from_millis(20),
        )
        .await
        .unwrap();

        assert_eq!(res.ip.as_deref(), Some("2001:db8::102"));
        assert_eq!(res.ready, None);
        assert_eq!(res.probe, None);
    }

    #[tokio::test]
    async fn test_wait_for_qemu_agent_and_ssh_fallback() {
        use wiremock::matchers::{method, path};
        use wiremock::{Mock, MockServer, ResponseTemplate};

        // 1. QEMU --ip + --ready via agent_ping (500 once then 200)
        let srv_agent = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/api2/json/nodes/pve04/qemu/201/status/current"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "data": { "status": "running" }
            })))
            .mount(&srv_agent)
            .await;
        Mock::given(method("GET"))
            .and(path(
                "/api2/json/nodes/pve04/qemu/201/agent/network-get-interfaces",
            ))
            .respond_with(ResponseTemplate::new(500).set_body_string("agent not running"))
            .up_to_n_times(1)
            .mount(&srv_agent)
            .await;
        Mock::given(method("GET"))
            .and(path(
                "/api2/json/nodes/pve04/qemu/201/agent/network-get-interfaces",
            ))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "data": {
                    "result": [
                        {
                            "name": "ens18",
                            "ip-addresses": [
                                { "ip-address": "192.168.1.201", "ip-address-type": "ipv4" }
                            ]
                        }
                    ]
                }
            })))
            .mount(&srv_agent)
            .await;
        Mock::given(method("POST"))
            .and(path("/api2/json/nodes/pve04/qemu/201/agent/ping"))
            .respond_with(ResponseTemplate::new(500).set_body_string("agent starting"))
            .up_to_n_times(1)
            .mount(&srv_agent)
            .await;
        Mock::given(method("POST"))
            .and(path("/api2/json/nodes/pve04/qemu/201/agent/ping"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": {} })))
            .mount(&srv_agent)
            .await;

        let client_agent = ProxmoxClient::new("pve04", &srv_agent.uri(), true, 5)
            .unwrap()
            .with_api_token("PVEAPIToken=root@pam!pvectl=tok");
        let runner_fail = MockRunner::new(|_, _| {
            Ok(SshOutput {
                exit_code: 255,
                stdout: String::new(),
                stderr: "connection refused".to_string(),
            })
        });
        let res_agent = wait_for_guest_with(
            &client_agent,
            &wait_test_guest(GuestKind::Qemu, 201, "omv"),
            &wait_test_node(),
            &GuestWaitArgs {
                target: "201".to_string(),
                ip: true,
                ready: true,
                ..Default::default()
            },
            Some(Duration::from_secs(5)),
            &runner_fail,
            Duration::from_millis(5),
            Duration::from_millis(20),
        )
        .await
        .unwrap();
        assert_eq!(res_agent.ip.as_deref(), Some("192.168.1.201"));
        assert_eq!(res_agent.ready, Some(true));
        assert_eq!(res_agent.probe.as_deref(), Some("agent"));

        // 2. QEMU --ready SSH fallback when agent_ping always fails and interfaces unavailable -> targets guest.name
        let srv_ssh = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/api2/json/nodes/pve04/qemu/202/status/current"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "data": { "status": "running" }
            })))
            .mount(&srv_ssh)
            .await;
        Mock::given(method("POST"))
            .and(path("/api2/json/nodes/pve04/qemu/202/agent/ping"))
            .respond_with(ResponseTemplate::new(500).set_body_string("no guest agent"))
            .mount(&srv_ssh)
            .await;

        let client_ssh = ProxmoxClient::new("pve04", &srv_ssh.uri(), true, 5)
            .unwrap()
            .with_api_token("PVEAPIToken=root@pam!pvectl=tok");
        let runner_ok = MockRunner::new(|cmd, _| {
            assert_eq!(cmd, &["true"]);
            Ok(SshOutput {
                exit_code: 0,
                stdout: String::new(),
                stderr: String::new(),
            })
        });
        let res_ssh = wait_for_guest_with(
            &client_ssh,
            &wait_test_guest(GuestKind::Qemu, 202, "k3s-node"),
            &wait_test_node(),
            &GuestWaitArgs {
                target: "202".to_string(),
                ip: false,
                ready: true,
                ..Default::default()
            },
            Some(Duration::from_secs(5)),
            &runner_ok,
            Duration::from_millis(5),
            Duration::from_millis(20),
        )
        .await
        .unwrap();
        assert_eq!(res_ssh.ready, Some(true));
        assert_eq!(res_ssh.probe.as_deref(), Some("ssh"));
        assert_eq!(runner_ok.recorded()[0].host, "k3s-node");

        // 3. QEMU --ready SSH fallback without --ip resolves guest-agent IP before falling back to guest.name
        let srv_ssh_ip = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/api2/json/nodes/pve04/qemu/202/status/current"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "data": { "status": "running" }
            })))
            .mount(&srv_ssh_ip)
            .await;
        Mock::given(method("POST"))
            .and(path("/api2/json/nodes/pve04/qemu/202/agent/ping"))
            .respond_with(ResponseTemplate::new(500).set_body_string("no guest agent"))
            .mount(&srv_ssh_ip)
            .await;
        Mock::given(method("GET"))
            .and(path(
                "/api2/json/nodes/pve04/qemu/202/agent/network-get-interfaces",
            ))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "data": {
                    "result": [
                        {
                            "name": "eth0",
                            "ip-addresses": [
                                { "ip-address": "192.168.1.202", "ip-address-type": "ipv4", "prefix": 24 }
                            ]
                        }
                    ]
                }
            })))
            .mount(&srv_ssh_ip)
            .await;

        let client_ssh_ip = ProxmoxClient::new("pve04", &srv_ssh_ip.uri(), true, 5)
            .unwrap()
            .with_api_token("PVEAPIToken=root@pam!pvectl=tok");
        let runner_ip = MockRunner::new(|cmd, _| {
            assert_eq!(cmd, &["true"]);
            Ok(SshOutput {
                exit_code: 0,
                stdout: String::new(),
                stderr: String::new(),
            })
        });
        let res_ssh_ip = wait_for_guest_with(
            &client_ssh_ip,
            &wait_test_guest(GuestKind::Qemu, 202, "k3s-node"),
            &wait_test_node(),
            &GuestWaitArgs {
                target: "202".to_string(),
                ip: false,
                ready: true,
                ..Default::default()
            },
            Some(Duration::from_secs(5)),
            &runner_ip,
            Duration::from_millis(5),
            Duration::from_millis(20),
        )
        .await
        .unwrap();
        assert_eq!(res_ssh_ip.ready, Some(true));
        assert_eq!(res_ssh_ip.probe.as_deref(), Some("ssh"));
        assert_eq!(runner_ip.recorded()[0].host, "192.168.1.202");
    }

    #[tokio::test]
    async fn test_wait_for_guest_timeout_and_auth_fail_fast() {
        use wiremock::matchers::{method, path};
        use wiremock::{Mock, MockServer, ResponseTemplate};

        let srv_timeout = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/api2/json/nodes/pve04/lxc/101/status/current"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "data": { "status": "stopped" }
            })))
            .mount(&srv_timeout)
            .await;

        let client_timeout = ProxmoxClient::new("pve04", &srv_timeout.uri(), true, 5)
            .unwrap()
            .with_api_token("PVEAPIToken=root@pam!pvectl=tok");
        let runner = MockRunner::new(|_, _| unreachable!());
        let err = wait_for_guest_with(
            &client_timeout,
            &wait_test_guest(GuestKind::Lxc, 101, "caddy"),
            &wait_test_node(),
            &GuestWaitArgs {
                target: "101".to_string(),
                ip: false,
                ready: false,
                ..Default::default()
            },
            Some(Duration::from_millis(60)),
            &runner,
            Duration::from_millis(10),
            Duration::from_millis(20),
        )
        .await
        .unwrap_err();
        assert!(matches!(err, PvectlError::Timeout { .. }), "{err:?}");
        assert!(err.to_string().contains("current status: stopped"));

        let srv_auth = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/api2/json/nodes/pve04/lxc/101/status/current"))
            .respond_with(ResponseTemplate::new(401).set_body_string("bad token"))
            .expect(1)
            .mount(&srv_auth)
            .await;
        let client_auth = ProxmoxClient::new("pve04", &srv_auth.uri(), true, 5)
            .unwrap()
            .with_api_token("PVEAPIToken=root@pam!pvectl=tok");
        let auth_err = wait_for_guest_with(
            &client_auth,
            &wait_test_guest(GuestKind::Lxc, 101, "caddy"),
            &wait_test_node(),
            &GuestWaitArgs {
                target: "101".to_string(),
                ip: false,
                ready: false,
                ..Default::default()
            },
            Some(Duration::from_secs(10)),
            &runner,
            Duration::from_millis(5),
            Duration::from_millis(20),
        )
        .await
        .unwrap_err();
        assert!(matches!(auth_err, PvectlError::Auth { .. }), "{auth_err:?}");
    }

    #[tokio::test]
    async fn test_wait_for_guest_status_stopped() {
        use wiremock::matchers::{method, path};
        use wiremock::{Mock, MockServer, ResponseTemplate};

        // LXC transitions running -> stopped
        let srv_lxc = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/api2/json/nodes/pve04/lxc/101/status/current"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "data": { "status": "running", "name": "caddy" }
            })))
            .up_to_n_times(1)
            .mount(&srv_lxc)
            .await;
        Mock::given(method("GET"))
            .and(path("/api2/json/nodes/pve04/lxc/101/status/current"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "data": { "status": "stopped", "name": "caddy" }
            })))
            .mount(&srv_lxc)
            .await;

        let client_lxc = ProxmoxClient::new("pve04", &srv_lxc.uri(), true, 5)
            .unwrap()
            .with_api_token("PVEAPIToken=root@pam!pvectl=tok");
        let runner = MockRunner::new(|_, _| unreachable!("ssh should not run"));
        let res_lxc = wait_for_guest_with(
            &client_lxc,
            &wait_test_guest(GuestKind::Lxc, 101, "caddy"),
            &wait_test_node(),
            &GuestWaitArgs {
                target: "101".to_string(),
                status: StatusFilter::Stopped,
                ..Default::default()
            },
            Some(Duration::from_secs(5)),
            &runner,
            Duration::from_millis(5),
            Duration::from_millis(20),
        )
        .await
        .unwrap();
        assert_eq!(res_lxc.status, "stopped");
        assert_eq!(res_lxc.ip, None);
        assert_eq!(res_lxc.ready, None);
        assert_eq!(res_lxc.ports, None);

        // QEMU already stopped returns immediately
        let srv_vm = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/api2/json/nodes/pve04/qemu/201/status/current"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "data": { "status": "stopped", "name": "omv" }
            })))
            .mount(&srv_vm)
            .await;
        let client_vm = ProxmoxClient::new("pve04", &srv_vm.uri(), true, 5)
            .unwrap()
            .with_api_token("PVEAPIToken=root@pam!pvectl=tok");
        let res_vm = wait_for_guest_with(
            &client_vm,
            &wait_test_guest(GuestKind::Qemu, 201, "omv"),
            &wait_test_node(),
            &GuestWaitArgs {
                target: "201".to_string(),
                status: StatusFilter::Stopped,
                ..Default::default()
            },
            Some(Duration::from_secs(5)),
            &runner,
            Duration::from_millis(5),
            Duration::from_millis(20),
        )
        .await
        .unwrap();
        assert_eq!(res_vm.status, "stopped");

        // Timeout when stuck running
        let srv_timeout = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/api2/json/nodes/pve04/qemu/201/status/current"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "data": { "status": "running" }
            })))
            .mount(&srv_timeout)
            .await;
        let client_timeout = ProxmoxClient::new("pve04", &srv_timeout.uri(), true, 5)
            .unwrap()
            .with_api_token("PVEAPIToken=root@pam!pvectl=tok");
        let err = wait_for_guest_with(
            &client_timeout,
            &wait_test_guest(GuestKind::Qemu, 201, "omv"),
            &wait_test_node(),
            &GuestWaitArgs {
                target: "201".to_string(),
                status: StatusFilter::Stopped,
                ..Default::default()
            },
            Some(Duration::from_millis(60)),
            &runner,
            Duration::from_millis(10),
            Duration::from_millis(20),
        )
        .await
        .unwrap_err();
        assert!(matches!(err, PvectlError::Timeout { .. }), "{err:?}");
        assert!(err
            .to_string()
            .contains("stopped (current status: running)"));
    }

    #[tokio::test]
    async fn test_wait_for_guest_stopped_rejects_incompatible_flags() {
        let client = ProxmoxClient::new("pve04", "http://127.0.0.1:1", true, 5)
            .unwrap()
            .with_api_token("PVEAPIToken=root@pam!pvectl=tok");
        let runner = MockRunner::new(|_, _| unreachable!());

        for bad_args in [
            GuestWaitArgs {
                target: "101".to_string(),
                status: StatusFilter::Stopped,
                ip: true,
                ..Default::default()
            },
            GuestWaitArgs {
                target: "101".to_string(),
                status: StatusFilter::Stopped,
                ready: true,
                ..Default::default()
            },
            GuestWaitArgs {
                target: "101".to_string(),
                status: StatusFilter::Stopped,
                ports: vec![9000],
                ..Default::default()
            },
            GuestWaitArgs {
                target: "101".to_string(),
                ports: vec![0],
                ..Default::default()
            },
        ] {
            let err = wait_for_guest_with(
                &client,
                &wait_test_guest(GuestKind::Lxc, 101, "caddy"),
                &wait_test_node(),
                &bad_args,
                Some(Duration::from_secs(1)),
                &runner,
                Duration::from_millis(5),
                Duration::from_millis(20),
            )
            .await
            .unwrap_err();
            assert!(matches!(err, PvectlError::InvalidInput(_)), "{err:?}");
        }
    }

    #[tokio::test]
    async fn test_wait_for_guest_ports_single_multi_dedup_retry_and_timeout() {
        use wiremock::matchers::{method, path};
        use wiremock::{Mock, MockServer, ResponseTemplate};

        // 1. LXC with IPv6 discovered IP, multiple ports with duplicate, port 9000 opens on 2nd poll
        let srv_lxc = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/api2/json/nodes/pve04/lxc/101/status/current"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "data": { "status": "running" }
            })))
            .mount(&srv_lxc)
            .await;
        Mock::given(method("GET"))
            .and(path("/api2/json/nodes/pve04/lxc/101/interfaces"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "data": [
                    { "name": "eth0", "inet6": "2001:db8::101/64" }
                ]
            })))
            .mount(&srv_lxc)
            .await;

        let client_lxc = ProxmoxClient::new("pve04", &srv_lxc.uri(), true, 5)
            .unwrap()
            .with_api_token("PVEAPIToken=root@pam!pvectl=tok");
        let port_9000_calls = Arc::new(Mutex::new(0usize));
        let port_9000_calls_ref = Arc::clone(&port_9000_calls);
        let runner_lxc = MockRunner::new(|_, _| unreachable!("ssh should not run"))
            .with_port_responder(move |host, port| {
                assert_eq!(host, "2001:db8::101");
                if port == 9000 {
                    let mut n = port_9000_calls_ref.lock().unwrap();
                    *n += 1;
                    *n >= 2
                } else {
                    port == 80
                }
            });

        let res_lxc = wait_for_guest_with(
            &client_lxc,
            &wait_test_guest(GuestKind::Lxc, 101, "caddy"),
            &wait_test_node(),
            &GuestWaitArgs {
                target: "101".to_string(),
                ports: vec![80, 9000, 80],
                ..Default::default()
            },
            Some(Duration::from_secs(5)),
            &runner_lxc,
            Duration::from_millis(5),
            Duration::from_millis(20),
        )
        .await
        .unwrap();
        assert_eq!(res_lxc.status, "running");
        assert_eq!(res_lxc.ip.as_deref(), Some("2001:db8::101"));
        assert_eq!(res_lxc.ports, Some(vec![80, 9000]));
        assert_eq!(runner_lxc.recorded_ports().len(), 4);

        // 2. QEMU without guest agent (interfaces 500) falls back to resolved_name for port probe
        let srv_vm = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/api2/json/nodes/pve04/qemu/202/status/current"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "data": { "status": "running", "name": "webhook-vm" }
            })))
            .mount(&srv_vm)
            .await;
        Mock::given(method("GET"))
            .and(path(
                "/api2/json/nodes/pve04/qemu/202/agent/network-get-interfaces",
            ))
            .respond_with(ResponseTemplate::new(500).set_body_string("no agent"))
            .mount(&srv_vm)
            .await;
        let client_vm = ProxmoxClient::new("pve04", &srv_vm.uri(), true, 5)
            .unwrap()
            .with_api_token("PVEAPIToken=root@pam!pvectl=tok");
        let runner_vm = MockRunner::new(|_, _| unreachable!("ssh should not run"))
            .with_port_responder(|host, port| host == "webhook-vm" && port == 9000);

        let res_vm = wait_for_guest_with(
            &client_vm,
            &wait_test_guest(GuestKind::Qemu, 202, "fallback"),
            &wait_test_node(),
            &GuestWaitArgs {
                target: "202".to_string(),
                ports: vec![9000],
                ..Default::default()
            },
            Some(Duration::from_secs(5)),
            &runner_vm,
            Duration::from_millis(5),
            Duration::from_millis(20),
        )
        .await
        .unwrap();
        assert_eq!(res_vm.name, "webhook-vm");
        assert_eq!(res_vm.ip, None);
        assert_eq!(res_vm.ports, Some(vec![9000]));
        assert_eq!(
            runner_vm.recorded_ports(),
            vec![("webhook-vm".to_string(), 9000)]
        );

        // 3. Timeout reports only the still-closed port(s) and host
        let runner_timeout =
            MockRunner::new(|_, _| unreachable!()).with_port_responder(|_, port| port == 80);
        let err = wait_for_guest_with(
            &client_vm,
            &wait_test_guest(GuestKind::Qemu, 202, "webhook-vm"),
            &wait_test_node(),
            &GuestWaitArgs {
                target: "202".to_string(),
                ports: vec![80, 9000],
                ..Default::default()
            },
            Some(Duration::from_millis(700)),
            &runner_timeout,
            Duration::from_millis(20),
            Duration::from_millis(50),
        )
        .await
        .unwrap_err();
        assert!(matches!(err, PvectlError::Timeout { .. }), "{err:?}");
        let msg = err.to_string();
        assert!(
            msg.contains("reachable on TCP port(s) 9000 (webhook-vm)"),
            "{msg}"
        );
        assert!(!msg.contains("80,9000"), "{msg}");
    }

    #[test]
    fn test_render_guest_wait_result_formats() {
        let base = GuestWaitResult {
            node: "pve04".to_string(),
            vmid: 101,
            name: "caddy".to_string(),
            kind: "lxc".to_string(),
            status: "running".to_string(),
            ip: None,
            ready: None,
            probe: None,
            ports: None,
            elapsed_ms: 42,
        };
        let mut plain_base = Vec::new();
        render_guest_wait_result(&base, OutputFormat::Plain, &mut plain_base).unwrap();
        assert_eq!(
            String::from_utf8(plain_base).unwrap().trim(),
            "pve04\t101\tcaddy\trunning"
        );

        let stopped = GuestWaitResult {
            status: "stopped".to_string(),
            ..base.clone()
        };
        let mut plain_stopped = Vec::new();
        render_guest_wait_result(&stopped, OutputFormat::Plain, &mut plain_stopped).unwrap();
        assert_eq!(
            String::from_utf8(plain_stopped).unwrap().trim(),
            "pve04\t101\tcaddy\tstopped"
        );

        let full = GuestWaitResult {
            ip: Some("10.0.0.50".to_string()),
            ready: Some(true),
            probe: Some("pct".to_string()),
            ports: Some(vec![80, 9000]),
            ..base
        };
        let mut plain_full = Vec::new();
        render_guest_wait_result(&full, OutputFormat::Plain, &mut plain_full).unwrap();
        assert_eq!(
            String::from_utf8(plain_full).unwrap().trim(),
            "pve04\t101\tcaddy\trunning\t10.0.0.50\tready\t80,9000"
        );

        let mut table_full = Vec::new();
        render_guest_wait_result(&full, OutputFormat::Table, &mut table_full).unwrap();
        let table_str = String::from_utf8(table_full).unwrap();
        assert!(table_str.contains("IP"));
        assert!(table_str.contains("READY"));
        assert!(table_str.contains("PORTS"));
        assert!(table_str.contains("10.0.0.50"));
        assert!(table_str.contains("ready"));
        assert!(table_str.contains("80,9000"));

        let mut json_full = Vec::new();
        render_guest_wait_result(&full, OutputFormat::Json, &mut json_full).unwrap();
        let parsed: serde_json::Value = serde_json::from_slice(&json_full).unwrap();
        assert_eq!(parsed["ip"], "10.0.0.50");
        assert_eq!(parsed["ready"], true);
        assert_eq!(parsed["probe"], "pct");
        assert_eq!(parsed["ports"], json!([80, 9000]));
        assert_eq!(parsed["elapsed_ms"], 42);
    }

    #[tokio::test]
    async fn test_wait_for_guest_fails_fast_on_missing_or_wrong_kind_and_uses_resolved_name() {
        use wiremock::matchers::{method, path};
        use wiremock::{Mock, MockServer, ResponseTemplate};

        // 1. Wrong-kind VMID (100 is a QEMU VM 'omv', called via LXC wait) fails fast with InvalidInput
        let srv_wrong = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/api2/json/nodes/pve01/lxc/100/status/current"))
            .respond_with(ResponseTemplate::new(500).set_body_json(json!({
                "data": null,
                "message": "Configuration file 'nodes/pve01/lxc/100.conf' does not exist\n"
            })))
            .expect(1)
            .mount(&srv_wrong)
            .await;
        Mock::given(method("GET"))
            .and(path("/api2/json/nodes/pve01/qemu/100/status/current"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "data": { "status": "running", "name": "omv" }
            })))
            .expect(1)
            .mount(&srv_wrong)
            .await;

        let client_wrong = ProxmoxClient::new("pve01", &srv_wrong.uri(), true, 5)
            .unwrap()
            .with_api_token("PVEAPIToken=root@pam!pvectl=tok");
        let runner = MockRunner::new(|_, _| unreachable!());
        let wrong_guest = GuestInfo {
            node: "pve01".to_string(),
            vmid: 100,
            name: "ct-100".to_string(),
            kind: GuestKind::Lxc,
            status: "unknown".to_string(),
            cpus: None,
            mem: None,
            maxmem: None,
            uptime: None,
        };
        let started = Instant::now();
        let err = wait_for_guest_with(
            &client_wrong,
            &wrong_guest,
            &wait_test_node(),
            &GuestWaitArgs {
                target: "100".to_string(),
                ..Default::default()
            },
            Some(Duration::from_secs(10)),
            &runner,
            Duration::from_millis(20),
            Duration::from_millis(50),
        )
        .await
        .unwrap_err();
        assert!(started.elapsed() < Duration::from_secs(2));
        assert!(matches!(err, PvectlError::InvalidInput(_)), "{err:?}");
        assert!(err.to_string().contains("omv"), "{err}");

        // 2. Missing VMID (99999) fails fast with NotFound
        let srv_missing = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/api2/json/nodes/pve03/lxc/99999/status/current"))
            .respond_with(ResponseTemplate::new(500).set_body_json(json!({
                "data": null,
                "message": "Configuration file 'nodes/pve03/lxc/99999.conf' does not exist\n"
            })))
            .expect(1)
            .mount(&srv_missing)
            .await;
        Mock::given(method("GET"))
            .and(path("/api2/json/nodes/pve03/qemu/99999/status/current"))
            .respond_with(ResponseTemplate::new(500).set_body_json(json!({
                "data": null,
                "message": "Configuration file 'nodes/pve03/qemu-server/99999.conf' does not exist\n"
            })))
            .expect(1)
            .mount(&srv_missing)
            .await;

        let client_missing = ProxmoxClient::new("pve03", &srv_missing.uri(), true, 5)
            .unwrap()
            .with_api_token("PVEAPIToken=root@pam!pvectl=tok");
        let missing_guest = GuestInfo {
            node: "pve03".to_string(),
            vmid: 99999,
            name: "ct-99999".to_string(),
            kind: GuestKind::Lxc,
            status: "unknown".to_string(),
            cpus: None,
            mem: None,
            maxmem: None,
            uptime: None,
        };
        let started = Instant::now();
        let err = wait_for_guest_with(
            &client_missing,
            &missing_guest,
            &wait_test_node(),
            &GuestWaitArgs {
                target: "99999".to_string(),
                ..Default::default()
            },
            Some(Duration::from_secs(10)),
            &runner,
            Duration::from_millis(20),
            Duration::from_millis(50),
        )
        .await
        .unwrap_err();
        assert!(started.elapsed() < Duration::from_secs(2));
        assert!(matches!(err, PvectlError::NotFound { .. }), "{err:?}");
        assert!(err.to_string().contains("pve03/99999"), "{err}");

        // 3. Timeout uses resolved guest name from /status/current instead of synthetic ct-108
        let srv_name = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/api2/json/nodes/pve03/lxc/108/status/current"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "data": { "status": "stopped", "name": "gitea" }
            })))
            .mount(&srv_name)
            .await;

        let client_name = ProxmoxClient::new("pve03", &srv_name.uri(), true, 5)
            .unwrap()
            .with_api_token("PVEAPIToken=root@pam!pvectl=tok");
        let fast_path_guest = GuestInfo {
            node: "pve03".to_string(),
            vmid: 108,
            name: "ct-108".to_string(),
            kind: GuestKind::Lxc,
            status: "unknown".to_string(),
            cpus: None,
            mem: None,
            maxmem: None,
            uptime: None,
        };
        let err = wait_for_guest_with(
            &client_name,
            &fast_path_guest,
            &wait_test_node(),
            &GuestWaitArgs {
                target: "108".to_string(),
                ..Default::default()
            },
            Some(Duration::from_millis(60)),
            &runner,
            Duration::from_millis(10),
            Duration::from_millis(20),
        )
        .await
        .unwrap_err();
        let msg = err.to_string();
        assert!(msg.contains("pve03/108 (gitea)"), "{msg}");
        assert!(!msg.contains("(ct-108)"), "{msg}");
    }

    #[test]
    fn test_tag_helpers_and_validation() {
        assert_eq!(parse_tags_config(None), Vec::<String>::new());
        assert_eq!(
            parse_tags_config(Some("prod;web;PROD; db ,infra")),
            vec!["prod", "web", "db", "infra"]
        );

        assert_eq!(
            normalize_input_tags(&["prod,web".to_string(), "WEB;db".to_string()]).unwrap(),
            vec!["prod", "web", "db"]
        );
        assert!(normalize_input_tags(&[" , ; ".to_string()]).is_err());
        assert!(normalize_input_tags(&["bad tag".to_string()]).is_err());

        let existing = vec!["prod".to_string(), "web".to_string()];
        assert_eq!(
            apply_tag_add(&existing, &["WEB".to_string(), "canary".to_string()]),
            vec!["prod", "web", "canary"]
        );
        assert_eq!(
            apply_tag_rm(&existing, &["PROD".to_string(), "missing".to_string()]),
            vec!["web"]
        );
    }

    #[test]
    fn test_format_rrd_cells() {
        let summary = RrdSummary {
            samples: 2,
            latest_time: Some(1000),
            cpu_current_pct: Some(12.34),
            cpu_avg_pct: Some(10.0),
            cpu_max_pct: Some(25.5),
            mem_used: Some(1024 * 1024 * 1024),
            mem_total: Some(4 * 1024 * 1024 * 1024),
            mem_pct: Some(25.0),
            loadavg: Some(0.42),
            disk_read_bps: Some(2048.0),
            disk_write_bps: Some(1024.0 * 1024.0 * 2.5),
            net_in_bps: Some(512.0),
            net_out_bps: None,
        };
        let cells = format_rrd_cells(&summary);
        assert_eq!(cells.cpu, "12.3%");
        assert_eq!(cells.cpu_avg_max, "10.0%/25.5%");
        assert_eq!(cells.mem, "1.0G/4.0G (25%)");
        assert_eq!(cells.disk_rw, "2K/s/2.5M/s");
        assert_eq!(cells.net_io, "512B/s/-");
        assert_eq!(cells.load, "0.42");
    }

    #[test]
    fn test_tier2_guest_device_and_net_builders() {
        assert_eq!(normalize_indexed_device("0", "mp").unwrap(), "mp0");
        assert_eq!(normalize_indexed_device("mp2", "mp").unwrap(), "mp2");
        assert!(normalize_indexed_device("eth0", "net").is_err());

        let mp = build_ct_mount_value(&crate::cli::CtMountAddArgs {
            target: "101".into(),
            id: "0".into(),
            volume: "local-lvm:16".into(),
            mp: "/mnt/data".into(),
            ro: true,
            backup: Some(false),
            extra: Some("acl=1".into()),
        })
        .unwrap();
        assert_eq!(mp, "local-lvm:16,mp=/mnt/data,ro=1,backup=0,acl=1");

        let lxc_net = build_guest_net_value(
            GuestKind::Lxc,
            "net1",
            &GuestNetAddArgs {
                target: "101".into(),
                device: "net1".into(),
                bridge: "vmbr0".into(),
                model: None,
                name: None,
                mac: Some("AA:BB:CC:DD:EE:FF".into()),
                ip: Some("dhcp".into()),
                gw: None,
                tag: Some(20),
                firewall: true,
                extra: None,
            },
        )
        .unwrap();
        assert_eq!(
            lxc_net,
            "name=eth1,bridge=vmbr0,hwaddr=AA:BB:CC:DD:EE:FF,ip=dhcp,tag=20,firewall=1"
        );

        let qemu_net = build_guest_net_value(
            GuestKind::Qemu,
            "net0",
            &GuestNetAddArgs {
                target: "201".into(),
                device: "0".into(),
                bridge: "vmbr1".into(),
                model: Some("e1000".into()),
                name: None,
                mac: Some("02:11:22:33:44:55".into()),
                ip: None,
                gw: None,
                tag: None,
                firewall: false,
                extra: Some("queues=4".into()),
            },
        )
        .unwrap();
        assert_eq!(qemu_net, "e1000=02:11:22:33:44:55,bridge=vmbr1,queues=4");
    }

    #[test]
    fn test_build_console_url() {
        let lxc = build_console_url(
            "https://pve04.example.com:8006/api2/json",
            "pve04",
            101,
            GuestKind::Lxc,
            ConsoleType::Novnc,
        )
        .unwrap();
        assert_eq!(
            lxc,
            "https://pve04.example.com:8006/?console=lxc&novnc=1&vmid=101&node=pve04"
        );

        let vm_xterm = build_console_url(
            "https://pve04.example.com:8006",
            "pve04",
            201,
            GuestKind::Qemu,
            ConsoleType::Xtermjs,
        )
        .unwrap();
        assert_eq!(
            vm_xterm,
            "https://pve04.example.com:8006/?console=kvm&xtermjs=1&vmid=201&node=pve04"
        );

        let vm_spice = build_console_url(
            "https://pve04.example.com:8006/",
            "pve04",
            202,
            GuestKind::Qemu,
            ConsoleType::Spice,
        )
        .unwrap();
        assert_eq!(
            vm_spice,
            "https://pve04.example.com:8006/?console=kvm&spice=1&vmid=202&node=pve04"
        );
    }

    #[test]
    fn test_tier4_ct_move_volume_payload() {
        let payload = build_ct_move_volume_payload(&CtMoveVolumeArgs {
            target: "101".into(),
            volume: "rootfs".into(),
            storage: Some("ceph".into()),
            delete: true,
            target_vmid: None,
            target_volume: None,
            wait: false,
        })
        .unwrap();
        assert_eq!(payload["volume"], "rootfs");
        assert_eq!(payload["storage"], "ceph");
        assert_eq!(payload["delete"], 1);

        let no_delete = build_ct_move_volume_payload(&CtMoveVolumeArgs {
            target: "101".into(),
            volume: "rootfs".into(),
            storage: Some("ceph".into()),
            delete: false,
            target_vmid: None,
            target_volume: None,
            wait: false,
        })
        .unwrap();
        assert!(no_delete.get("delete").is_none());

        assert!(build_ct_move_volume_payload(&CtMoveVolumeArgs {
            target: "101".into(),
            volume: "rootfs".into(),
            storage: None,
            delete: false,
            target_vmid: None,
            target_volume: None,
            wait: false,
        })
        .is_err());
    }
}
