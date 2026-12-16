use std::collections::BTreeMap;
use std::io::Write;
use std::time::Duration;

use serde::Serialize;
use serde_json::Value;

use crate::cli::{VmArgs, VmCommands, VmCreateArgs, VmRestoreArgs};
use crate::commands::ct::{
    parse_config_pairs, run_guest_backup, run_guest_clone, run_guest_config, run_guest_migrate,
    run_guest_power, run_guest_power_args, run_guest_resize, run_guest_rm, run_guest_set,
    run_guest_stats, run_guest_status, run_guest_tag, run_guest_template, run_guest_wait,
};
use crate::commands::templates::ensure_no_conflicting_backup_tasks;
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
        VmCommands::Reset { target, wait } => {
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
        VmCommands::Stats(stats_args) => {
            run_guest_stats(stats_args, GuestKind::Qemu, cfg, out).await
        }
        VmCommands::Wait(wait_args) => run_guest_wait(wait_args, GuestKind::Qemu, cfg, out).await,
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
