use std::io::Write;

use chrono::{DateTime, Utc};
use serde::Serialize;

use crate::cli::{SnapArgs, SnapCommands};
use crate::config::{OutputFormat, ResolvedConfig};
use crate::error::Result;
use crate::output::{style_status, write_output};
use crate::pve::client::ProxmoxClient;
use crate::pve::models::GuestInfo;
use crate::pve::MultiNodeCoordinator;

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
    let node_filter = cfg.default_node.as_deref();

    match args.command {
        SnapCommands::Ls { target } => {
            let (guest, _node, client) = coord.resolve_guest(cfg, &target, node_filter).await?;
            let snaps = client
                .get_snapshots(&guest.node, guest.kind, guest.vmid)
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
            let (guest, _node, client) = coord.resolve_guest(cfg, &target, node_filter).await?;
            let upid = client
                .create_snapshot(
                    &guest.node,
                    guest.kind,
                    guest.vmid,
                    &name,
                    description.as_deref(),
                    vmstate,
                )
                .await?;
            finish_snap_action(&client, guest, name, "created", upid, wait, cfg, out).await
        }
        SnapCommands::Rollback { target, name, wait } => {
            let (guest, _node, client) = coord.resolve_guest(cfg, &target, node_filter).await?;
            let upid = client
                .rollback_snapshot(&guest.node, guest.kind, guest.vmid, &name)
                .await?;
            finish_snap_action(&client, guest, name, "rolled back", upid, wait, cfg, out).await
        }
        SnapCommands::Del { target, name, wait } => {
            let (guest, _node, client) = coord.resolve_guest(cfg, &target, node_filter).await?;
            let upid = client
                .delete_snapshot(&guest.node, guest.kind, guest.vmid, &name)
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
