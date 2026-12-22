use std::future::Future;
use std::io::Write;

use chrono::{DateTime, Utc};
use serde::Serialize;

use crate::cli::{SnapArgs, SnapCommands};
use crate::commands::{require_force, require_force_action};
use crate::config::{resolve_alias, OutputFormat, ResolvedConfig};
use crate::error::{PvectlError, Result};
use crate::output::{style_status, write_output};
use crate::pve::client::{is_missing_guest_error, ProxmoxClient};
use crate::pve::models::{GuestInfo, GuestKind};
use crate::pve::{try_fast_path_guest, MultiNodeCoordinator};

async fn run_with_snap_target<T, F, Fut>(
    coord: &MultiNodeCoordinator,
    cfg: &ResolvedConfig,
    target: &str,
    preferred_kind: GuestKind,
    mut op: F,
) -> Result<(GuestInfo, ProxmoxClient, T)>
where
    F: FnMut(ProxmoxClient, String, GuestKind, u64) -> Fut,
    Fut: Future<Output = Result<T>>,
{
    let (effective_node, effective_target) =
        resolve_alias(&cfg.aliases, target, cfg.default_node.as_deref())?;
    if let Some((mut guest, node_cfg)) =
        try_fast_path_guest(cfg, effective_node, effective_target, preferred_kind)?
    {
        let client = coord.client_for_node(node_cfg)?;
        match op(client.clone(), guest.node.clone(), guest.kind, guest.vmid).await {
            Ok(val) => return Ok((guest, client, val)),
            Err(err) if is_missing_guest_error(&err) => {
                let other_kind = match guest.kind {
                    GuestKind::Lxc => GuestKind::Qemu,
                    GuestKind::Qemu => GuestKind::Lxc,
                };
                guest.kind = other_kind;
                guest.name = match other_kind {
                    GuestKind::Lxc => format!("ct-{}", guest.vmid),
                    GuestKind::Qemu => format!("vm-{}", guest.vmid),
                };
                return match op(client.clone(), guest.node.clone(), guest.kind, guest.vmid).await {
                    Ok(val) => Ok((guest, client, val)),
                    Err(err2) if is_missing_guest_error(&err2) => Err(PvectlError::NotFound {
                        target: format!("{}/{}", guest.node, guest.vmid),
                    }),
                    Err(err2) => Err(err2),
                };
            }
            Err(err) => return Err(err),
        }
    }

    let (guest, _node, client) = coord
        .resolve_guest(cfg, target, cfg.default_node.as_deref())
        .await?;
    let val = op(client.clone(), guest.node.clone(), guest.kind, guest.vmid).await?;
    Ok((guest, client, val))
}

#[derive(Debug, Serialize)]
struct SnapActionResult {
    node: String,
    vmid: u64,
    name: String,
    snapshot: String,
    action: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    upid: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    task_status: Option<String>,
}

pub async fn run(args: SnapArgs, cfg: &ResolvedConfig, out: &mut dyn Write) -> Result<()> {
    let coord = MultiNodeCoordinator::from_config(cfg);

    match args.command {
        SnapCommands::Ls { target } => {
            let (_guest, _client, snaps) = run_with_snap_target(
                &coord,
                cfg,
                &target,
                GuestKind::Lxc,
                |c, n, k, id| async move { c.get_snapshots(&n, k, id).await },
            )
            .await?;
            let rows: Vec<Vec<String>> = snaps
                .iter()
                .map(|s| {
                    let ts = s
                        .snaptime
                        .and_then(|t| DateTime::<Utc>::from_timestamp(t, 0))
                        .map(|dt| dt.format("%Y-%m-%d %H:%M:%S UTC").to_string())
                        .unwrap_or_else(|| "-".to_string());
                    vec![
                        s.name.clone(),
                        ts,
                        s.parent.clone().unwrap_or_else(|| "-".to_string()),
                        s.description.clone().unwrap_or_else(|| "-".to_string()),
                    ]
                })
                .collect();
            write_output(
                out,
                cfg.output,
                &["NAME", "TIME", "PARENT", "DESCRIPTION"],
                rows,
                &snaps,
            )
        }
        SnapCommands::Create {
            target,
            name,
            description,
            vmstate,
            wait,
        } => {
            let preferred = if vmstate {
                GuestKind::Qemu
            } else {
                GuestKind::Lxc
            };
            let (guest, client, upid) =
                run_with_snap_target(&coord, cfg, &target, preferred, |c, n, k, id| {
                    let name = name.clone();
                    let description = description.clone();
                    async move {
                        c.create_snapshot(&n, k, id, &name, description.as_deref(), vmstate)
                            .await
                    }
                })
                .await?;
            finish_snap_action(&client, guest, name, "created", upid, wait, cfg, out).await
        }
        SnapCommands::Rollback {
            target,
            name,
            wait,
            force,
        } => {
            require_force_action(force, "snap rollback", "rollback")?;
            let (guest, client, upid) =
                run_with_snap_target(&coord, cfg, &target, GuestKind::Lxc, |c, n, k, id| {
                    let name = name.clone();
                    async move { c.rollback_snapshot(&n, k, id, &name).await }
                })
                .await?;
            finish_snap_action(&client, guest, name, "rolled back", upid, wait, cfg, out).await
        }
        SnapCommands::Del {
            target,
            name,
            wait,
            force,
        } => {
            require_force(force, "snap del")?;
            let (guest, client, upid) =
                run_with_snap_target(&coord, cfg, &target, GuestKind::Lxc, |c, n, k, id| {
                    let name = name.clone();
                    async move { c.delete_snapshot(&n, k, id, &name).await }
                })
                .await?;
            finish_snap_action(&client, guest, name, "deleted", upid, wait, cfg, out).await
        }
    }
}

#[allow(clippy::too_many_arguments)]
async fn finish_snap_action(
    client: &ProxmoxClient,
    guest: GuestInfo,
    snapshot: String,
    action: &str,
    upid_value: serde_json::Value,
    wait: bool,
    cfg: &ResolvedConfig,
    out: &mut dyn Write,
) -> Result<()> {
    let task_status = if wait {
        let st = client
            .wait_for_upid_value(&guest.node, &upid_value, cfg.timeout_secs)
            .await?;
        Some(st.exitstatus.unwrap_or_else(|| "OK".to_string()))
    } else {
        None
    };

    let res = SnapActionResult {
        node: guest.node,
        vmid: guest.vmid,
        name: guest.name,
        snapshot,
        action: action.to_string(),
        upid: upid_value.as_str().map(ToString::to_string),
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
            res.snapshot.clone(),
            res.action.clone(),
            styled,
        ]];
        write_output(
            out,
            cfg.output,
            &["NODE", "VMID", "SNAPSHOT", "ACTION", "STATUS"],
            rows,
            &res,
        )
    } else {
        let rows = vec![vec![
            res.node.clone(),
            res.vmid.to_string(),
            res.snapshot.clone(),
            res.action.clone(),
        ]];
        write_output(
            out,
            cfg.output,
            &["NODE", "VMID", "SNAPSHOT", "ACTION"],
            rows,
            &res,
        )
    }
}
