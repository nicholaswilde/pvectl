use std::io::Write;

use chrono::{DateTime, Utc};
use serde::Serialize;

use crate::cli::{SnapArgs, SnapCommands};
use crate::config::ResolvedConfig;
use crate::error::Result;
use crate::output::write_output;
use crate::pve::MultiNodeCoordinator;

#[derive(Debug, Serialize)]
struct SnapActionResult {
    node: String,
    vmid: u64,
    name: String,
    snapshot: String,
    action: String,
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
        } => {
            let (guest, _node, client) = coord.resolve_guest(cfg, &target, node_filter).await?;
            client
                .create_snapshot(
                    &guest.node,
                    guest.kind,
                    guest.vmid,
                    &name,
                    description.as_deref(),
                    vmstate,
                )
                .await?;
            let res = SnapActionResult {
                node: guest.node,
                vmid: guest.vmid,
                name: guest.name,
                snapshot: name,
                action: "created".to_string(),
            };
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
        SnapCommands::Rollback { target, name } => {
            let (guest, _node, client) = coord.resolve_guest(cfg, &target, node_filter).await?;
            client
                .rollback_snapshot(&guest.node, guest.kind, guest.vmid, &name)
                .await?;
            let res = SnapActionResult {
                node: guest.node,
                vmid: guest.vmid,
                name: guest.name,
                snapshot: name,
                action: "rolled back".to_string(),
            };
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
        SnapCommands::Del { target, name } => {
            let (guest, _node, client) = coord.resolve_guest(cfg, &target, node_filter).await?;
            client
                .delete_snapshot(&guest.node, guest.kind, guest.vmid, &name)
                .await?;
            let res = SnapActionResult {
                node: guest.node,
                vmid: guest.vmid,
                name: guest.name,
                snapshot: name,
                action: "deleted".to_string(),
            };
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
}
