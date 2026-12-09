use std::io::Write;

use serde::Serialize;

use crate::cli::{LsArgs, ResourceTypeFilter, StatusFilter};
use crate::config::{aliases_for_guest, ResolvedConfig};
use crate::error::Result;
use crate::output::{format_bytes, format_uptime, style_status, write_output};
use crate::pve::models::GuestKind;
use crate::pve::MultiNodeCoordinator;

#[derive(Debug, Serialize)]
struct LsRow {
    kind: String,
    node: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    vmid: Option<u64>,
    name: String,
    status: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    cpus: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    mem: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    maxmem: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    uptime: Option<u64>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    aliases: Vec<String>,
}

pub async fn run(args: LsArgs, cfg: &ResolvedConfig, out: &mut dyn Write) -> Result<()> {
    let coord = MultiNodeCoordinator::from_config(cfg);
    let node_filter = cfg.default_node.as_deref();

    let include_nodes = matches!(args.resource_type, None | Some(ResourceTypeFilter::Node));
    let include_guests = matches!(
        args.resource_type,
        None | Some(ResourceTypeFilter::Lxc | ResourceTypeFilter::Vm)
    );

    let mut items = Vec::new();
    let mut warnings = Vec::new();

    if include_nodes {
        let (nodes, node_warnings) = coord.list_nodes(cfg, node_filter).await?;
        warnings.extend(node_warnings);
        for n in nodes {
            if let Some(status_filter) = args.status {
                let is_running = n.status.eq_ignore_ascii_case("online");
                match status_filter {
                    StatusFilter::Running if !is_running => continue,
                    StatusFilter::Stopped if is_running => continue,
                    _ => {}
                }
            }
            items.push(LsRow {
                kind: "node".to_string(),
                node: n.node.clone(),
                vmid: None,
                name: n.node,
                status: n.status,
                cpus: n.maxcpu,
                mem: n.mem,
                maxmem: n.maxmem,
                uptime: n.uptime,
                aliases: Vec::new(),
            });
        }
    }

    if include_guests {
        let guest_kind = match args.resource_type {
            Some(ResourceTypeFilter::Lxc) => Some(GuestKind::Lxc),
            Some(ResourceTypeFilter::Vm) => Some(GuestKind::Qemu),
            _ => None,
        };
        let (guests, guest_warnings) = coord
            .list_guests_by_kind(cfg, node_filter, guest_kind)
            .await?;
        warnings.extend(guest_warnings);
        for g in guests {
            if let Some(status_filter) = args.status {
                let is_running = g.status.eq_ignore_ascii_case("running");
                match status_filter {
                    StatusFilter::Running if !is_running => continue,
                    StatusFilter::Stopped if is_running => continue,
                    _ => {}
                }
            }
            let aliases = aliases_for_guest(&cfg.aliases, &g.node, g.vmid, &g.name);
            items.push(LsRow {
                kind: g.kind.label().to_string(),
                node: g.node,
                vmid: Some(g.vmid),
                name: g.name,
                status: g.status,
                cpus: g.cpus,
                mem: g.mem,
                maxmem: g.maxmem,
                uptime: g.uptime,
                aliases,
            });
        }
    }

    for warn in warnings {
        eprintln!("warning: {warn}");
    }

    let show_aliases = items.iter().any(|item| !item.aliases.is_empty());
    let use_color = cfg.output == crate::config::OutputFormat::Table;
    let rows: Vec<Vec<String>> = items
        .iter()
        .map(|item| {
            let status = if use_color {
                style_status(&item.status)
            } else {
                item.status.clone()
            };
            let mem_str = match (item.mem, item.maxmem) {
                (Some(used), Some(max)) if max > 0 => {
                    format!("{}/{}", format_bytes(used), format_bytes(max))
                }
                _ => "-".to_string(),
            };
            let mut row = vec![
                item.kind.clone(),
                item.node.clone(),
                item.vmid
                    .map(|id| id.to_string())
                    .unwrap_or_else(|| "-".to_string()),
                item.name.clone(),
                status,
                item.cpus
                    .map(|c| c.to_string())
                    .unwrap_or_else(|| "-".to_string()),
                mem_str,
                item.uptime.map(format_uptime).unwrap_or_else(|| "-".into()),
            ];
            if show_aliases {
                row.push(if item.aliases.is_empty() {
                    "-".to_string()
                } else {
                    item.aliases.join(",")
                });
            }
            row
        })
        .collect();

    let headers: &[&str] = if show_aliases {
        &[
            "TYPE", "NODE", "VMID", "NAME", "STATUS", "CPUS", "MEM", "UPTIME", "ALIASES",
        ]
    } else {
        &[
            "TYPE", "NODE", "VMID", "NAME", "STATUS", "CPUS", "MEM", "UPTIME",
        ]
    };

    write_output(out, cfg.output, headers, rows, &items)
}
