use std::collections::BTreeMap;
use std::io::Write;
use std::path::Path;
use std::time::Duration;

use serde::Serialize;
use serde_json::Value;

use crate::cli::{
    VmAgentArgs, VmAgentCommands, VmArgs, VmCloudinitArgs, VmCloudinitCommands, VmCloudinitSetArgs,
    VmCommands, VmCreateArgs, VmDiskAddArgs, VmDiskArgs, VmDiskCommands, VmMoveDiskArgs,
    VmPciAddArgs, VmPciArgs, VmPciCommands, VmRestoreArgs, VmUsbAddArgs, VmUsbArgs, VmUsbCommands,
};
use crate::commands::ct::{
    apply_guest_config_mutation, map_missing_guest_error, normalize_indexed_device,
    parse_config_pairs, resolve_expected_guest_fast_path, run_guest_backup, run_guest_clone,
    run_guest_config, run_guest_console, run_guest_migrate, run_guest_net, run_guest_pending,
    run_guest_power, run_guest_power_args, run_guest_resize, run_guest_rm, run_guest_set,
    run_guest_stats, run_guest_status, run_guest_tag, run_guest_template, run_guest_wait,
};
use crate::commands::templates::ensure_no_conflicting_backup_tasks;
use crate::commands::{require_force, require_force_action, resolve_secret_input};
use crate::config::{OutputFormat, ResolvedConfig};
use crate::error::{PvectlError, Result};
use crate::output::{style_status, write_output};
use crate::pve::client::{CreateVmOptions, ProxmoxClient, RestoreVmOptions};
use crate::pve::models::GuestKind;
use crate::pve::MultiNodeCoordinator;

/// Dispatch `pvectl vm` subcommands to QEMU and shared guest lifecycle handlers.
pub async fn run(args: VmArgs, cfg: &ResolvedConfig, out: &mut dyn Write) -> Result<()> {
    match args.command {
        VmCommands::Create(create_args) => run_vm_create(create_args, cfg, out).await,
        VmCommands::Start(power_args) => {
            run_guest_power_args(power_args, GuestKind::Qemu, "start", cfg, out).await
        }
        VmCommands::Stop(power_args) => {
            run_guest_power_args(power_args, GuestKind::Qemu, "stop", cfg, out).await
        }
        VmCommands::Shutdown(power_args) => {
            run_guest_power_args(power_args, GuestKind::Qemu, "shutdown", cfg, out).await
        }
        VmCommands::Restart(power_args) => {
            run_guest_power_args(power_args, GuestKind::Qemu, "reboot", cfg, out).await
        }
        VmCommands::Suspend { target, wait } => {
            run_guest_power(&target, GuestKind::Qemu, "suspend", wait, cfg, out).await
        }
        VmCommands::Resume { target, wait } => {
            run_guest_power(&target, GuestKind::Qemu, "resume", wait, cfg, out).await
        }
        VmCommands::Reset {
            target,
            wait,
            force,
        } => {
            require_force_action(force, "vm reset", "hard reset")?;
            run_guest_power(&target, GuestKind::Qemu, "reset", wait, cfg, out).await
        }
        VmCommands::Status { target } => run_guest_status(&target, GuestKind::Qemu, cfg, out).await,
        VmCommands::Config { target } => run_guest_config(&target, GuestKind::Qemu, cfg, out).await,
        VmCommands::Set(set_args) => run_guest_set(set_args, GuestKind::Qemu, cfg, out).await,
        VmCommands::Clone(clone_args) => {
            run_guest_clone(clone_args, GuestKind::Qemu, cfg, out).await
        }
        VmCommands::Backup(backup_args) => {
            run_guest_backup(backup_args, GuestKind::Qemu, cfg, out).await
        }
        VmCommands::Restore(restore_args) => run_vm_restore(restore_args, cfg, out).await,
        VmCommands::Migrate(migrate_args) => {
            run_guest_migrate(migrate_args, GuestKind::Qemu, cfg, out).await
        }
        VmCommands::Template { target } => {
            run_guest_template(&target, GuestKind::Qemu, cfg, out).await
        }
        VmCommands::Resize(resize_args) => {
            run_guest_resize(resize_args, GuestKind::Qemu, cfg, out).await
        }
        VmCommands::Tag(tag_args) => run_guest_tag(tag_args, GuestKind::Qemu, cfg, out).await,
        VmCommands::Disk(disk_args) => run_vm_disk(disk_args, cfg, out).await,
        VmCommands::Net(net_args) => run_guest_net(net_args, GuestKind::Qemu, cfg, out).await,
        VmCommands::Cloudinit(ci_args) => run_vm_cloudinit(ci_args, cfg, out).await,
        VmCommands::Pci(pci_args) => run_vm_pci(pci_args, cfg, out).await,
        VmCommands::Usb(usb_args) => run_vm_usb(usb_args, cfg, out).await,
        VmCommands::Stats(stats_args) => {
            run_guest_stats(stats_args, GuestKind::Qemu, cfg, out).await
        }
        VmCommands::Wait(wait_args) => run_guest_wait(wait_args, GuestKind::Qemu, cfg, out).await,
        VmCommands::Console(console_args) => {
            run_guest_console(console_args, GuestKind::Qemu, cfg, out).await
        }
        VmCommands::MoveDisk(move_args) => run_vm_move_disk(move_args, cfg, out).await,
        VmCommands::Pending(pending_args) => {
            run_guest_pending(pending_args, GuestKind::Qemu, cfg, out).await
        }
        VmCommands::Agent(agent_args) => run_vm_agent(agent_args, cfg, out).await,
        VmCommands::Rm(rm_args) => run_guest_rm(rm_args, GuestKind::Qemu, cfg, out).await,
    }
}

async fn run_vm_create(
    args: VmCreateArgs,
    cfg: &ResolvedConfig,
    out: &mut dyn Write,
) -> Result<()> {
    let target_node = cfg
        .default_node
        .as_deref()
        .ok_or_else(|| PvectlError::InvalidInput("vm create requires --node <NODE>".to_string()))?;

    let node_cfg = cfg
        .nodes
        .iter()
        .find(|n| n.name == target_node)
        .cloned()
        .ok_or_else(|| PvectlError::NotFound {
            target: format!("node '{target_node}' in config"),
        })?;

    let name = args.name.trim();
    if name.is_empty() {
        return Err(PvectlError::InvalidInput(
            "VM name must not be empty".to_string(),
        ));
    }
    if args.memory == 0 {
        return Err(PvectlError::InvalidInput(
            "--memory must be greater than 0".to_string(),
        ));
    }
    if args.cores == 0 {
        return Err(PvectlError::InvalidInput(
            "--cores must be greater than 0".to_string(),
        ));
    }
    if args.sockets == 0 {
        return Err(PvectlError::InvalidInput(
            "--sockets must be greater than 0".to_string(),
        ));
    }

    let extra = if args.set.is_empty() {
        BTreeMap::new()
    } else {
        parse_config_pairs(&args.set)?
    };

    let disk = args
        .storage
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .filter(|_| args.disk_gb > 0)
        .map(|st| format!("{st}:{}", args.disk_gb));
    let net0 = args
        .bridge
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|br| format!("virtio,bridge={br}"));
    let iso = args
        .iso
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|val| {
            if val.contains("media=") {
                val.to_string()
            } else {
                format!("{val},media=cdrom")
            }
        });
    let agent = !args.no_agent;

    if args.dry_run {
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

        let vmid_str = match args.vmid {
            Some(id) => id.to_string(),
            None => match dry_client {
                Some(ref client) => tokio::time::timeout(Duration::from_secs(2), async {
                    client
                        .get_next_vmid()
                        .await
                        .map(|id| id.to_string())
                        .unwrap_or_else(|_| "<next-vmid>".to_string())
                })
                .await
                .unwrap_or_else(|_| "<next-vmid>".to_string()),
                None => "<next-vmid>".to_string(),
            },
        };

        #[derive(Serialize)]
        struct VmCreatePlan {
            node: String,
            vmid: String,
            name: String,
            memory: u64,
            cores: u32,
            sockets: u32,
            ostype: String,
            scsihw: String,
            #[serde(skip_serializing_if = "Option::is_none")]
            scsi0: Option<String>,
            #[serde(skip_serializing_if = "Option::is_none")]
            net0: Option<String>,
            #[serde(skip_serializing_if = "Option::is_none")]
            ide2: Option<String>,
            agent: bool,
            start: bool,
            #[serde(skip_serializing_if = "BTreeMap::is_empty")]
            extra: BTreeMap<String, String>,
            status: String,
        }

        let plan = VmCreatePlan {
            node: node_cfg.name.clone(),
            vmid: vmid_str,
            name: name.to_string(),
            memory: args.memory,
            cores: args.cores,
            sockets: args.sockets,
            ostype: args.ostype,
            scsihw: args.scsihw,
            scsi0: disk,
            net0,
            ide2: iso,
            agent,
            start: args.start,
            extra,
            status: "dry-run".to_string(),
        };
        let rows = vec![vec![
            plan.node.clone(),
            plan.vmid.clone(),
            plan.name.clone(),
            plan.memory.to_string(),
            plan.cores.to_string(),
            plan.status.clone(),
        ]];
        return write_output(
            out,
            cfg.output,
            &["NODE", "VMID", "NAME", "MEM(M)", "CORES", "STATUS"],
            rows,
            &plan,
        );
    }

    let coord = MultiNodeCoordinator::from_config(cfg);
    let client = coord.client_for_node(&node_cfg)?;
    let vmid = match args.vmid {
        Some(id) => id,
        None => client.get_next_vmid().await?,
    };

    let upid = client
        .create_vm(
            &node_cfg.name,
            &CreateVmOptions {
                vmid,
                name,
                memory: args.memory,
                cores: args.cores,
                sockets: args.sockets,
                ostype: &args.ostype,
                scsihw: &args.scsihw,
                disk: disk.as_deref(),
                net0: net0.as_deref(),
                iso: iso.as_deref(),
                agent,
                start: args.start,
                extra: &extra,
            },
        )
        .await?;

    let task_status = if args.wait {
        let st = client
            .wait_for_upid_value(&node_cfg.name, &upid, cfg.timeout_secs)
            .await?;
        Some(st.exitstatus.unwrap_or_else(|| "OK".to_string()))
    } else {
        None
    };
    crate::pve::invalidate_guest_cache(&node_cfg);

    #[derive(Serialize)]
    struct VmCreateResult {
        node: String,
        vmid: u64,
        name: String,
        memory: u64,
        cores: u32,
        sockets: u32,
        upid: Value,
        #[serde(skip_serializing_if = "Option::is_none")]
        task_status: Option<String>,
    }

    let res = VmCreateResult {
        node: node_cfg.name,
        vmid,
        name: name.to_string(),
        memory: args.memory,
        cores: args.cores,
        sockets: args.sockets,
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
            styled,
        ]];
        write_output(
            out,
            cfg.output,
            &["NODE", "VMID", "NAME", "STATUS"],
            rows,
            &res,
        )
    } else {
        let upid_col = res.upid.as_str().unwrap_or("-").to_string();
        let rows = vec![vec![
            res.node.clone(),
            res.vmid.to_string(),
            res.name.clone(),
            upid_col,
        ]];
        write_output(
            out,
            cfg.output,
            &["NODE", "VMID", "NAME", "UPID"],
            rows,
            &res,
        )
    }
}

async fn run_vm_restore(
    args: VmRestoreArgs,
    cfg: &ResolvedConfig,
    out: &mut dyn Write,
) -> Result<()> {
    let target_node = cfg.default_node.as_deref().ok_or_else(|| {
        PvectlError::InvalidInput("vm restore requires --node <NODE>".to_string())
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

    let upid = client
        .restore_vm(
            target_node,
            &RestoreVmOptions {
                vmid: args.vmid,
                archive,
                storage: args.storage.as_deref(),
                force: args.force,
                start: args.start,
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

    #[derive(Serialize)]
    struct VmRestoreResult {
        node: String,
        vmid: u64,
        archive: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        storage: Option<String>,
        force: bool,
        start: bool,
        upid: Value,
        #[serde(skip_serializing_if = "Option::is_none")]
        task_status: Option<String>,
    }

    let res = VmRestoreResult {
        node: target_node.to_string(),
        vmid: args.vmid,
        archive: archive.to_string(),
        storage: args.storage,
        force: args.force,
        start: args.start,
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
            res.archive.clone(),
            storage_col,
            styled,
        ]];
        write_output(
            out,
            cfg.output,
            &["NODE", "VMID", "ARCHIVE", "STORAGE", "STATUS"],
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
            upid_col,
        ]];
        write_output(
            out,
            cfg.output,
            &["NODE", "VMID", "ARCHIVE", "STORAGE", "UPID"],
            rows,
            &res,
        )
    }
}

pub(crate) fn build_vm_disk_value(args: &VmDiskAddArgs) -> Result<String> {
    let storage = args.storage.trim();
    if storage.is_empty() {
        return Err(PvectlError::InvalidInput(
            "--storage must not be empty".to_string(),
        ));
    }
    if args.size == 0 {
        return Err(PvectlError::InvalidInput(
            "--size must be greater than 0".to_string(),
        ));
    }
    let mut val = format!("{storage}:{}", args.size);
    if let Some(fmt) = args
        .format
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        val.push_str(&format!(",format={fmt}"));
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

pub(crate) fn build_vm_pci_value(args: &VmPciAddArgs) -> Result<String> {
    let mut val = match (
        args.host
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty()),
        args.mapping
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty()),
    ) {
        (Some(host), None) => host.to_string(),
        (None, Some(mapping)) => format!("mapping={mapping}"),
        (None, None) => {
            return Err(PvectlError::InvalidInput(
                "vm pci add requires --host or --mapping".to_string(),
            ))
        }
        (Some(_), Some(_)) => {
            return Err(PvectlError::InvalidInput(
                "--host and --mapping are mutually exclusive".to_string(),
            ))
        }
    };
    if args.pcie {
        val.push_str(",pcie=1");
    }
    if let Some(rombar) = args.rombar {
        val.push_str(if rombar { ",rombar=1" } else { ",rombar=0" });
    }
    if args.xvga {
        val.push_str(",x-vga=1");
    }
    if let Some(mdev) = args
        .mdev
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        val.push_str(&format!(",mdev={mdev}"));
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

pub(crate) fn build_vm_usb_value(args: &VmUsbAddArgs) -> Result<String> {
    let host = args
        .host
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());
    let mapping = args
        .mapping
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());
    let mut val = match (host, mapping, args.spice) {
        (Some(h), None, false) => {
            if h.starts_with("host=") || h.starts_with("mapping=") || h.starts_with("spice") {
                h.to_string()
            } else {
                format!("host={h}")
            }
        }
        (None, Some(m), false) => format!("mapping={m}"),
        (None, None, true) => "spice".to_string(),
        (None, None, false) => {
            return Err(PvectlError::InvalidInput(
                "vm usb add requires --host, --mapping, or --spice".to_string(),
            ))
        }
        _ => {
            return Err(PvectlError::InvalidInput(
                "--host, --mapping, and --spice are mutually exclusive".to_string(),
            ))
        }
    };
    if args.usb3 {
        val.push_str(",usb3=1");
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

pub(crate) fn encode_cloudinit_sshkeys(raw_or_path: &str) -> Result<String> {
    let content = if Path::new(raw_or_path).is_file() {
        std::fs::read_to_string(raw_or_path)?
    } else {
        raw_or_path.to_string()
    };
    let trimmed = content.trim();
    if trimmed.is_empty() {
        return Err(PvectlError::InvalidInput(
            "--sshkeys must not be empty".to_string(),
        ));
    }
    let encoded: String = url::form_urlencoded::byte_serialize(trimmed.as_bytes()).collect();
    Ok(encoded.replace('+', "%20"))
}

pub(crate) fn build_vm_cloudinit_params(
    args: &VmCloudinitSetArgs,
) -> Result<BTreeMap<String, String>> {
    let mut params = BTreeMap::new();
    if let Some(v) = &args.ciuser {
        params.insert("ciuser".to_string(), v.clone());
    }
    if let Some(v) = &args.cipassword {
        params.insert("cipassword".to_string(), v.clone());
    }
    if let Some(v) = &args.sshkeys {
        params.insert("sshkeys".to_string(), encode_cloudinit_sshkeys(v)?);
    }
    if let Some(v) = &args.ipconfig0 {
        params.insert("ipconfig0".to_string(), v.clone());
    }
    for entry in &args.ipconfig {
        let Some((idx, cfg_val)) = entry.split_once('=') else {
            return Err(PvectlError::InvalidInput(format!(
                "invalid --ipconfig '{entry}'; expected IDX=CFG (e.g. '1=ip=dhcp')"
            )));
        };
        let key = normalize_indexed_device(idx, "ipconfig")?;
        params.insert(key, cfg_val.trim().to_string());
    }
    if let Some(v) = &args.nameserver {
        params.insert("nameserver".to_string(), v.clone());
    }
    if let Some(v) = &args.searchdomain {
        params.insert("searchdomain".to_string(), v.clone());
    }
    if let Some(v) = &args.cicustom {
        params.insert("cicustom".to_string(), v.clone());
    }
    if !args.extra.is_empty() {
        for (k, v) in parse_config_pairs(&args.extra)? {
            params.insert(k, v);
        }
    }
    if params.is_empty() {
        return Err(PvectlError::InvalidInput(
            "vm cloudinit set requires at least one parameter".to_string(),
        ));
    }
    Ok(params)
}

async fn run_vm_disk(args: VmDiskArgs, cfg: &ResolvedConfig, out: &mut dyn Write) -> Result<()> {
    match args.command {
        VmDiskCommands::Add(add_args) => {
            let device = add_args.device.trim();
            if device.is_empty()
                || device == "delete"
                || !device.chars().all(|c| c.is_ascii_alphanumeric())
            {
                return Err(PvectlError::InvalidInput(format!(
                    "invalid disk device '{}'; expected e.g. 'scsi1' or 'virtio0'",
                    add_args.device
                )));
            }
            let val = build_vm_disk_value(&add_args)?;
            let mut params = BTreeMap::new();
            params.insert(device.to_string(), val);
            apply_guest_config_mutation(
                &add_args.target,
                GuestKind::Qemu,
                "set",
                params,
                &[],
                cfg,
                out,
            )
            .await
        }
        VmDiskCommands::Rm {
            target,
            device,
            force,
        } => {
            let trimmed = device.trim();
            if trimmed.is_empty() {
                return Err(PvectlError::InvalidInput(
                    "disk device must not be empty".to_string(),
                ));
            }
            require_force(force, "vm disk rm")?;
            let mut params = BTreeMap::new();
            params.insert("delete".to_string(), trimmed.to_string());
            apply_guest_config_mutation(&target, GuestKind::Qemu, "delete", params, &[], cfg, out)
                .await
        }
    }
}

async fn run_vm_cloudinit(
    args: VmCloudinitArgs,
    cfg: &ResolvedConfig,
    out: &mut dyn Write,
) -> Result<()> {
    match args.command {
        VmCloudinitCommands::Set(set_args) => {
            let params = build_vm_cloudinit_params(&set_args)?;
            apply_guest_config_mutation(
                &set_args.target,
                GuestKind::Qemu,
                "set",
                params,
                &["cipassword"],
                cfg,
                out,
            )
            .await
        }
        VmCloudinitCommands::Dump { target, dump_type } => {
            let coord = MultiNodeCoordinator::from_config(cfg);
            let (guest, _node_cfg, client) =
                resolve_expected_guest_fast_path(&coord, cfg, &target, GuestKind::Qemu).await?;
            let content = match client
                .get_vm_cloudinit_dump(&guest.node, guest.vmid, dump_type.as_str())
                .await
            {
                Ok(c) => c,
                Err(err) => {
                    return Err(
                        map_missing_guest_error(&client, &guest, GuestKind::Qemu, err).await,
                    );
                }
            };
            if cfg.output == OutputFormat::Plain {
                write!(out, "{content}")?;
                if !content.ends_with('\n') {
                    writeln!(out)?;
                }
                return Ok(());
            }
            #[derive(Serialize)]
            struct CloudinitDumpResult {
                node: String,
                vmid: u64,
                #[serde(rename = "type")]
                dump_type: String,
                content: String,
            }
            let res = CloudinitDumpResult {
                node: guest.node,
                vmid: guest.vmid,
                dump_type: dump_type.as_str().to_string(),
                content: content.clone(),
            };
            let rows: Vec<Vec<String>> = content
                .lines()
                .enumerate()
                .map(|(i, l)| vec![(i + 1).to_string(), l.to_string()])
                .collect();
            write_output(out, cfg.output, &["LINE", "CONTENT"], rows, &res)
        }
        VmCloudinitCommands::Regenerate { target } => {
            let coord = MultiNodeCoordinator::from_config(cfg);
            let (guest, _node_cfg, client) =
                resolve_expected_guest_fast_path(&coord, cfg, &target, GuestKind::Qemu).await?;
            match client
                .regenerate_vm_cloudinit(&guest.node, guest.vmid)
                .await
            {
                Ok(_) => {}
                Err(err) => {
                    return Err(
                        map_missing_guest_error(&client, &guest, GuestKind::Qemu, err).await,
                    );
                }
            }
            #[derive(Serialize)]
            struct CloudinitRegenResult {
                node: String,
                vmid: u64,
                action: String,
            }
            let res = CloudinitRegenResult {
                node: guest.node,
                vmid: guest.vmid,
                action: "regenerated".to_string(),
            };
            write_output(
                out,
                cfg.output,
                &["NODE", "VMID", "ACTION"],
                vec![vec![
                    res.node.clone(),
                    res.vmid.to_string(),
                    res.action.clone(),
                ]],
                &res,
            )
        }
    }
}

async fn run_vm_pci(args: VmPciArgs, cfg: &ResolvedConfig, out: &mut dyn Write) -> Result<()> {
    match args.command {
        VmPciCommands::Add(add_args) => {
            let key = normalize_indexed_device(&add_args.device, "hostpci")?;
            let val = build_vm_pci_value(&add_args)?;
            let mut params = BTreeMap::new();
            params.insert(key, val);
            apply_guest_config_mutation(
                &add_args.target,
                GuestKind::Qemu,
                "set",
                params,
                &[],
                cfg,
                out,
            )
            .await
        }
        VmPciCommands::Rm {
            target,
            device,
            force,
        } => {
            let key = normalize_indexed_device(&device, "hostpci")?;
            require_force(force, "vm pci rm")?;
            let mut params = BTreeMap::new();
            params.insert("delete".to_string(), key);
            apply_guest_config_mutation(&target, GuestKind::Qemu, "delete", params, &[], cfg, out)
                .await
        }
    }
}

async fn run_vm_usb(args: VmUsbArgs, cfg: &ResolvedConfig, out: &mut dyn Write) -> Result<()> {
    match args.command {
        VmUsbCommands::Add(add_args) => {
            let key = normalize_indexed_device(&add_args.device, "usb")?;
            let val = build_vm_usb_value(&add_args)?;
            let mut params = BTreeMap::new();
            params.insert(key, val);
            apply_guest_config_mutation(
                &add_args.target,
                GuestKind::Qemu,
                "set",
                params,
                &[],
                cfg,
                out,
            )
            .await
        }
        VmUsbCommands::Rm {
            target,
            device,
            force,
        } => {
            let key = normalize_indexed_device(&device, "usb")?;
            require_force(force, "vm usb rm")?;
            let mut params = BTreeMap::new();
            params.insert("delete".to_string(), key);
            apply_guest_config_mutation(&target, GuestKind::Qemu, "delete", params, &[], cfg, out)
                .await
        }
    }
}

pub(crate) fn build_vm_move_disk_payload(args: &VmMoveDiskArgs) -> Result<Value> {
    let disk = args.disk.trim();
    if disk.is_empty() {
        return Err(PvectlError::InvalidInput(
            "disk name must not be empty".to_string(),
        ));
    }
    if args.storage.is_none() && args.target_vmid.is_none() {
        return Err(PvectlError::InvalidInput(
            "vm move-disk requires --storage <STORAGE> or --target-vmid <VMID>".to_string(),
        ));
    }
    let mut map = serde_json::Map::new();
    map.insert("disk".to_string(), Value::String(disk.to_string()));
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
    if let Some(fmt) = args
        .format
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        map.insert("format".to_string(), Value::String(fmt.to_string()));
    }
    if let Some(target_vmid) = args.target_vmid {
        map.insert("target-vmid".to_string(), Value::from(target_vmid));
    }
    if let Some(target_disk) = args
        .target_disk
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        map.insert(
            "target-disk".to_string(),
            Value::String(target_disk.to_string()),
        );
    }
    Ok(Value::Object(map))
}

async fn run_vm_move_disk(
    args: VmMoveDiskArgs,
    cfg: &ResolvedConfig,
    out: &mut dyn Write,
) -> Result<()> {
    let payload = build_vm_move_disk_payload(&args)?;
    let coord = MultiNodeCoordinator::from_config(cfg);
    let (guest, _node_cfg, client) =
        resolve_expected_guest_fast_path(&coord, cfg, &args.target, GuestKind::Qemu).await?;

    let upid = match client.move_vm_disk(&guest.node, guest.vmid, &payload).await {
        Ok(upid) => upid,
        Err(err) => {
            return Err(map_missing_guest_error(&client, &guest, GuestKind::Qemu, err).await);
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
    struct MoveDiskResult {
        node: String,
        vmid: u64,
        disk: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        storage: Option<String>,
        delete: bool,
        upid: Value,
        #[serde(skip_serializing_if = "Option::is_none")]
        task_status: Option<String>,
    }

    let res = MoveDiskResult {
        node: guest.node,
        vmid: guest.vmid,
        disk: args.disk.trim().to_string(),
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
        &["NODE", "VMID", "DISK", "STORAGE", "STATUS"],
        vec![vec![
            res.node.clone(),
            res.vmid.to_string(),
            res.disk.clone(),
            res.storage.clone().unwrap_or_else(|| "-".to_string()),
            status_col,
        ]],
        &res,
    )
}

async fn run_vm_agent(args: VmAgentArgs, cfg: &ResolvedConfig, out: &mut dyn Write) -> Result<()> {
    let coord = MultiNodeCoordinator::from_config(cfg);
    match args.command {
        VmAgentCommands::Ping { target } => {
            let (guest, _node_cfg, client) =
                resolve_expected_guest_fast_path(&coord, cfg, &target, GuestKind::Qemu).await?;
            if let Err(err) = client.agent_ping(&guest.node, guest.vmid).await {
                return Err(map_missing_guest_error(&client, &guest, GuestKind::Qemu, err).await);
            }
            #[derive(Serialize)]
            struct AgentPingResult {
                node: String,
                vmid: u64,
                status: String,
            }
            let res = AgentPingResult {
                node: guest.node,
                vmid: guest.vmid,
                status: "ok".to_string(),
            };
            let st = if cfg.output == OutputFormat::Table {
                style_status(&res.status)
            } else {
                res.status.clone()
            };
            write_output(
                out,
                cfg.output,
                &["NODE", "VMID", "STATUS"],
                vec![vec![res.node.clone(), res.vmid.to_string(), st]],
                &res,
            )
        }
        VmAgentCommands::Info { target } => {
            let (guest, _node_cfg, client) =
                resolve_expected_guest_fast_path(&coord, cfg, &target, GuestKind::Qemu).await?;
            let val = match client.agent_info(&guest.node, guest.vmid).await {
                Ok(v) => v,
                Err(err) => {
                    return Err(
                        map_missing_guest_error(&client, &guest, GuestKind::Qemu, err).await,
                    );
                }
            };
            let inner = val.get("result").unwrap_or(&val);
            let version = inner
                .get("version")
                .and_then(|v| v.as_str())
                .unwrap_or("-")
                .to_string();
            let cmds = inner
                .get("supported_commands")
                .and_then(|v| v.as_array())
                .map(|a| a.len().to_string())
                .unwrap_or_else(|| "0".to_string());
            write_output(
                out,
                cfg.output,
                &["NODE", "VMID", "VERSION", "SUPPORTED_COMMANDS"],
                vec![vec![guest.node, guest.vmid.to_string(), version, cmds]],
                &val,
            )
        }
        VmAgentCommands::Osinfo { target } => {
            let (guest, _node_cfg, client) =
                resolve_expected_guest_fast_path(&coord, cfg, &target, GuestKind::Qemu).await?;
            let val = match client.agent_get_osinfo(&guest.node, guest.vmid).await {
                Ok(v) => v,
                Err(err) => {
                    return Err(
                        map_missing_guest_error(&client, &guest, GuestKind::Qemu, err).await,
                    );
                }
            };
            let inner = val.get("result").unwrap_or(&val);
            let mut rows = Vec::new();
            if let Some(obj) = inner.as_object() {
                let mut keys: Vec<&String> = obj.keys().collect();
                keys.sort();
                for k in keys {
                    let v = match &obj[k] {
                        Value::Null => "-".to_string(),
                        Value::String(s) => s.clone(),
                        other => other.to_string(),
                    };
                    rows.push(vec![k.clone(), v]);
                }
            }
            write_output(out, cfg.output, &["KEY", "VALUE"], rows, &val)
        }
        VmAgentCommands::Fsinfo { target } => {
            let (guest, _node_cfg, client) =
                resolve_expected_guest_fast_path(&coord, cfg, &target, GuestKind::Qemu).await?;
            let val = match client.agent_get_fsinfo(&guest.node, guest.vmid).await {
                Ok(v) => v,
                Err(err) => {
                    return Err(
                        map_missing_guest_error(&client, &guest, GuestKind::Qemu, err).await,
                    );
                }
            };
            let inner = val.get("result").unwrap_or(&val);
            let rows: Vec<Vec<String>> = inner
                .as_array()
                .map(|arr| {
                    arr.iter()
                        .map(|fs| {
                            vec![
                                fs.get("mountpoint")
                                    .and_then(|v| v.as_str())
                                    .unwrap_or("-")
                                    .to_string(),
                                fs.get("name")
                                    .and_then(|v| v.as_str())
                                    .unwrap_or("-")
                                    .to_string(),
                                fs.get("type")
                                    .and_then(|v| v.as_str())
                                    .unwrap_or("-")
                                    .to_string(),
                                fs.get("used-bytes")
                                    .and_then(|v| v.as_u64())
                                    .map(crate::output::format_bytes)
                                    .unwrap_or_else(|| "-".to_string()),
                                fs.get("total-bytes")
                                    .and_then(|v| v.as_u64())
                                    .map(crate::output::format_bytes)
                                    .unwrap_or_else(|| "-".to_string()),
                            ]
                        })
                        .collect()
                })
                .unwrap_or_default();
            write_output(
                out,
                cfg.output,
                &["MOUNTPOINT", "DEVICE", "TYPE", "USED", "TOTAL"],
                rows,
                &val,
            )
        }
        VmAgentCommands::Network { target } => {
            let (guest, _node_cfg, client) =
                resolve_expected_guest_fast_path(&coord, cfg, &target, GuestKind::Qemu).await?;
            let val = match client
                .agent_network_get_interfaces(&guest.node, guest.vmid)
                .await
            {
                Ok(v) => v,
                Err(err) => {
                    return Err(
                        map_missing_guest_error(&client, &guest, GuestKind::Qemu, err).await,
                    );
                }
            };
            let inner = val.get("result").unwrap_or(&val);
            let rows: Vec<Vec<String>> = inner
                .as_array()
                .map(|arr| {
                    arr.iter()
                        .map(|iface| {
                            let addrs = iface
                                .get("ip-addresses")
                                .and_then(|v| v.as_array())
                                .map(|ips| {
                                    ips.iter()
                                        .filter_map(|ip| {
                                            ip.get("ip-address").and_then(|a| a.as_str()).map(|a| {
                                                if let Some(p) =
                                                    ip.get("prefix").and_then(|x| x.as_u64())
                                                {
                                                    format!("{a}/{p}")
                                                } else {
                                                    a.to_string()
                                                }
                                            })
                                        })
                                        .collect::<Vec<_>>()
                                        .join(", ")
                                })
                                .filter(|s| !s.is_empty())
                                .unwrap_or_else(|| "-".to_string());
                            vec![
                                iface
                                    .get("name")
                                    .and_then(|v| v.as_str())
                                    .unwrap_or("-")
                                    .to_string(),
                                iface
                                    .get("hardware-address")
                                    .and_then(|v| v.as_str())
                                    .unwrap_or("-")
                                    .to_string(),
                                addrs,
                            ]
                        })
                        .collect()
                })
                .unwrap_or_default();
            write_output(
                out,
                cfg.output,
                &["INTERFACE", "MAC", "IP ADDRESSES"],
                rows,
                &val,
            )
        }
        VmAgentCommands::Shutdown { target } => {
            let (guest, _node_cfg, client) =
                resolve_expected_guest_fast_path(&coord, cfg, &target, GuestKind::Qemu).await?;
            if let Err(err) = client.agent_shutdown(&guest.node, guest.vmid).await {
                return Err(map_missing_guest_error(&client, &guest, GuestKind::Qemu, err).await);
            }
            #[derive(Serialize)]
            struct AgentShutdownResult {
                node: String,
                vmid: u64,
                action: String,
            }
            let res = AgentShutdownResult {
                node: guest.node,
                vmid: guest.vmid,
                action: "shutdown-requested".to_string(),
            };
            write_output(
                out,
                cfg.output,
                &["NODE", "VMID", "ACTION"],
                vec![vec![
                    res.node.clone(),
                    res.vmid.to_string(),
                    res.action.clone(),
                ]],
                &res,
            )
        }
        VmAgentCommands::SetPassword(pw_args) => {
            let username = pw_args.username.trim();
            if username.is_empty() {
                return Err(PvectlError::InvalidInput(
                    "--username must not be empty".to_string(),
                ));
            }
            let password = resolve_secret_input(
                pw_args.password.as_deref(),
                pw_args.password_env.as_deref(),
                pw_args.password_cmd.as_deref(),
                "password",
            )?
            .ok_or_else(|| {
                PvectlError::InvalidInput(
                    "vm agent set-password requires --password, --password-env, or --password-cmd"
                        .to_string(),
                )
            })?;

            let (guest, _node_cfg, client) =
                resolve_expected_guest_fast_path(&coord, cfg, &pw_args.target, GuestKind::Qemu)
                    .await?;
            if let Err(err) = client
                .agent_set_user_password(
                    &guest.node,
                    guest.vmid,
                    username,
                    &password,
                    pw_args.crypted,
                )
                .await
            {
                return Err(map_missing_guest_error(&client, &guest, GuestKind::Qemu, err).await);
            }
            #[derive(Serialize)]
            struct AgentSetPasswordResult {
                node: String,
                vmid: u64,
                username: String,
                action: String,
            }
            let res = AgentSetPasswordResult {
                node: guest.node,
                vmid: guest.vmid,
                username: username.to_string(),
                action: "password-updated".to_string(),
            };
            write_output(
                out,
                cfg.output,
                &["NODE", "VMID", "USERNAME", "ACTION"],
                vec![vec![
                    res.node.clone(),
                    res.vmid.to_string(),
                    res.username.clone(),
                    res.action.clone(),
                ]],
                &res,
            )
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_vm_tier2_builders_and_validation() {
        assert_eq!(
            build_vm_disk_value(&VmDiskAddArgs {
                target: "201".into(),
                device: "scsi1".into(),
                storage: "local-lvm".into(),
                size: 32,
                format: Some("raw".into()),
                extra: Some("ssd=1".into()),
            })
            .unwrap(),
            "local-lvm:32,format=raw,ssd=1"
        );

        assert_eq!(
            build_vm_pci_value(&VmPciAddArgs {
                target: "201".into(),
                device: "0".into(),
                host: Some("0000:01:00.0".into()),
                mapping: None,
                pcie: true,
                rombar: Some(false),
                xvga: true,
                mdev: Some("nvidia-1".into()),
                extra: None,
            })
            .unwrap(),
            "0000:01:00.0,pcie=1,rombar=0,x-vga=1,mdev=nvidia-1"
        );
        assert_eq!(
            build_vm_pci_value(&VmPciAddArgs {
                target: "201".into(),
                device: "0".into(),
                host: None,
                mapping: Some("gpu-pool".into()),
                pcie: false,
                rombar: None,
                xvga: false,
                mdev: None,
                extra: None,
            })
            .unwrap(),
            "mapping=gpu-pool"
        );
        assert!(build_vm_pci_value(&VmPciAddArgs {
            target: "201".into(),
            device: "0".into(),
            host: None,
            mapping: None,
            pcie: false,
            rombar: None,
            xvga: false,
            mdev: None,
            extra: None,
        })
        .is_err());

        assert_eq!(
            build_vm_usb_value(&VmUsbAddArgs {
                target: "201".into(),
                device: "0".into(),
                host: Some("1d6b:0002".into()),
                mapping: None,
                spice: false,
                usb3: true,
                extra: None,
            })
            .unwrap(),
            "host=1d6b:0002,usb3=1"
        );
        assert_eq!(
            build_vm_usb_value(&VmUsbAddArgs {
                target: "201".into(),
                device: "0".into(),
                host: None,
                mapping: None,
                spice: true,
                usb3: false,
                extra: None,
            })
            .unwrap(),
            "spice"
        );

        let dir = tempfile::tempdir().unwrap();
        let key_path = dir.path().join("id_ed25519.pub");
        std::fs::write(&key_path, "ssh-ed25519 AAAATEST user@host\n").unwrap();
        let ci = build_vm_cloudinit_params(&VmCloudinitSetArgs {
            target: "201".into(),
            ciuser: Some("ubuntu".into()),
            cipassword: Some("s3cr3t".into()),
            sshkeys: Some(key_path.display().to_string()),
            ipconfig0: Some("ip=dhcp".into()),
            ipconfig: vec!["1=ip=10.0.0.2/24".into()],
            nameserver: Some("1.1.1.1".into()),
            searchdomain: None,
            cicustom: None,
            extra: vec![],
        })
        .unwrap();
        assert_eq!(ci["ciuser"], "ubuntu");
        assert_eq!(ci["cipassword"], "s3cr3t");
        assert_eq!(ci["ipconfig0"], "ip=dhcp");
        assert_eq!(ci["ipconfig1"], "ip=10.0.0.2/24");
        assert!(ci["sshkeys"].contains("ssh-ed25519%20AAAATEST%20user%40host"));
    }

    #[test]
    fn test_tier4_vm_move_disk_payload() {
        let payload = build_vm_move_disk_payload(&VmMoveDiskArgs {
            target: "201".into(),
            disk: "scsi0".into(),
            storage: Some("ceph".into()),
            delete: true,
            format: Some("raw".into()),
            target_vmid: None,
            target_disk: None,
            wait: false,
        })
        .unwrap();
        assert_eq!(payload["disk"], "scsi0");
        assert_eq!(payload["storage"], "ceph");
        assert_eq!(payload["delete"], 1);
        assert_eq!(payload["format"], "raw");

        assert!(build_vm_move_disk_payload(&VmMoveDiskArgs {
            target: "201".into(),
            disk: "scsi0".into(),
            storage: None,
            delete: false,
            format: None,
            target_vmid: None,
            target_disk: None,
            wait: false,
        })
        .is_err());
    }
}
