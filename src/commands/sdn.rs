use std::io::Write;

use serde::Serialize;
use serde_json::{Map, Value};

use crate::cli::{
    SdnArgs, SdnCommands, SdnVnetCreateArgs, SdnVnetsCommands, SdnZoneCreateArgs, SdnZonesCommands,
};
use crate::commands::node::{insert_extra_json_pairs, opt_text};
use crate::commands::tasks::parse_upid_node;
use crate::config::{select_nodes, OutputFormat, ResolvedConfig};
use crate::error::{PvectlError, Result};
use crate::output::write_output;
use crate::pve::MultiNodeCoordinator;

/// Dispatch `pvectl sdn` subcommands.
pub async fn run(args: SdnArgs, cfg: &ResolvedConfig, out: &mut dyn Write) -> Result<()> {
    match args.command {
        SdnCommands::Zones(z_args) => match z_args.command.unwrap_or(SdnZonesCommands::Ls) {
            SdnZonesCommands::Ls => run_zones_ls(cfg, out).await,
            SdnZonesCommands::Create(create_args) => run_zones_create(create_args, cfg, out).await,
            SdnZonesCommands::Rm { zone } => run_zones_rm(&zone, cfg, out).await,
        },
        SdnCommands::Vnets(v_args) => match v_args.command.unwrap_or(SdnVnetsCommands::Ls) {
            SdnVnetsCommands::Ls => run_vnets_ls(cfg, out).await,
            SdnVnetsCommands::Create(create_args) => run_vnets_create(create_args, cfg, out).await,
            SdnVnetsCommands::Rm { vnet } => run_vnets_rm(&vnet, cfg, out).await,
        },
        SdnCommands::Apply { wait } => run_apply(wait, cfg, out).await,
    }
}

fn render_sdn_action(
    resource: &str,
    id: &str,
    action: &str,
    detail: Option<&str>,
    format: OutputFormat,
    out: &mut dyn Write,
) -> Result<()> {
    #[derive(Serialize)]
    struct SdnActionResult {
        resource: String,
        id: String,
        action: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        detail: Option<String>,
    }
    let res = SdnActionResult {
        resource: resource.to_string(),
        id: id.to_string(),
        action: action.to_string(),
        detail: detail.map(ToString::to_string),
    };
    let rows = vec![vec![
        res.resource.clone(),
        res.id.clone(),
        res.action.clone(),
        detail.unwrap_or("-").to_string(),
    ]];
    write_output(
        out,
        format,
        &["RESOURCE", "ID", "ACTION", "DETAIL"],
        rows,
        &res,
    )
}

async fn run_zones_ls(cfg: &ResolvedConfig, out: &mut dyn Write) -> Result<()> {
    let nodes = select_nodes(cfg, cfg.default_node.as_deref())?;
    let coord = MultiNodeCoordinator::from_config(cfg);
    let client = coord.client_for_node(nodes[0])?;
    let mut zones = client.get_sdn_zones().await?;
    zones.sort_by(|a, b| a.zone.cmp(&b.zone));
    let rows: Vec<Vec<String>> = zones
        .iter()
        .map(|z| {
            vec![
                z.zone.clone(),
                opt_text(z.zone_type.as_deref()),
                opt_text(z.bridge.as_deref()),
                z.mtu
                    .map(|m| m.to_string())
                    .unwrap_or_else(|| "-".to_string()),
                opt_text(z.nodes.as_deref()),
                opt_text(z.state.as_deref()),
            ]
        })
        .collect();
    write_output(
        out,
        cfg.output,
        &["ZONE", "TYPE", "BRIDGE", "MTU", "NODES", "STATE"],
        rows,
        &zones,
    )
}

pub(crate) fn build_sdn_zone_create_payload(args: &SdnZoneCreateArgs) -> Result<Value> {
    let zone = args.zone.trim();
    let zone_type = args.zone_type.trim();
    if zone.is_empty() || zone_type.is_empty() {
        return Err(PvectlError::InvalidInput(
            "zone ID and --type must not be empty".to_string(),
        ));
    }
    let mut map = Map::new();
    map.insert("zone".to_string(), Value::String(zone.to_string()));
    map.insert("type".to_string(), Value::String(zone_type.to_string()));
    if let Some(v) = &args.bridge {
        map.insert("bridge".to_string(), Value::String(v.clone()));
    }
    if let Some(mtu) = args.mtu {
        map.insert("mtu".to_string(), Value::from(mtu));
    }
    if let Some(v) = &args.nodes {
        map.insert("nodes".to_string(), Value::String(v.clone()));
    }
    if let Some(tag) = args.tag {
        map.insert("tag".to_string(), Value::from(tag));
    }
    if let Some(v) = &args.ipam {
        map.insert("ipam".to_string(), Value::String(v.clone()));
    }
    if let Some(v) = &args.dns {
        map.insert("dns".to_string(), Value::String(v.clone()));
    }
    if let Some(v) = &args.dnszone {
        map.insert("dnszone".to_string(), Value::String(v.clone()));
    }
    insert_extra_json_pairs(&args.extra, &mut map)?;
    Ok(Value::Object(map))
}

async fn run_zones_create(
    args: SdnZoneCreateArgs,
    cfg: &ResolvedConfig,
    out: &mut dyn Write,
) -> Result<()> {
    let payload = build_sdn_zone_create_payload(&args)?;
    let nodes = select_nodes(cfg, cfg.default_node.as_deref())?;
    let coord = MultiNodeCoordinator::from_config(cfg);
    let client = coord.client_for_node(nodes[0])?;
    client.create_sdn_zone(&payload).await?;
    render_sdn_action(
        "sdn/zone",
        args.zone.trim(),
        "created",
        Some(args.zone_type.trim()),
        cfg.output,
        out,
    )
}

async fn run_zones_rm(zone: &str, cfg: &ResolvedConfig, out: &mut dyn Write) -> Result<()> {
    let trimmed = zone.trim();
    if trimmed.is_empty() {
        return Err(PvectlError::InvalidInput(
            "zone ID must not be empty".to_string(),
        ));
    }
    let nodes = select_nodes(cfg, cfg.default_node.as_deref())?;
    let coord = MultiNodeCoordinator::from_config(cfg);
    let client = coord.client_for_node(nodes[0])?;
    client.delete_sdn_zone(trimmed).await?;
    render_sdn_action("sdn/zone", trimmed, "deleted", None, cfg.output, out)
}

async fn run_vnets_ls(cfg: &ResolvedConfig, out: &mut dyn Write) -> Result<()> {
    let nodes = select_nodes(cfg, cfg.default_node.as_deref())?;
    let coord = MultiNodeCoordinator::from_config(cfg);
    let client = coord.client_for_node(nodes[0])?;
    let mut vnets = client.get_sdn_vnets().await?;
    vnets.sort_by(|a, b| a.vnet.cmp(&b.vnet));
    let rows: Vec<Vec<String>> = vnets
        .iter()
        .map(|v| {
            let vlanaware = match v.vlanaware {
                Some(true) => "yes".to_string(),
                Some(false) => "no".to_string(),
                None => "-".to_string(),
            };
            vec![
                v.vnet.clone(),
                opt_text(v.zone.as_deref()),
                opt_text(v.alias.as_deref()),
                v.tag
                    .map(|t| t.to_string())
                    .unwrap_or_else(|| "-".to_string()),
                vlanaware,
                opt_text(v.state.as_deref()),
            ]
        })
        .collect();
    write_output(
        out,
        cfg.output,
        &["VNET", "ZONE", "ALIAS", "TAG", "VLANAWARE", "STATE"],
        rows,
        &vnets,
    )
}

pub(crate) fn build_sdn_vnet_create_payload(args: &SdnVnetCreateArgs) -> Result<Value> {
    let vnet = args.vnet.trim();
    let zone = args.zone.trim();
    if vnet.is_empty() || zone.is_empty() {
        return Err(PvectlError::InvalidInput(
            "vnet ID and --zone must not be empty".to_string(),
        ));
    }
    let mut map = Map::new();
    map.insert("vnet".to_string(), Value::String(vnet.to_string()));
    map.insert("zone".to_string(), Value::String(zone.to_string()));
    if let Some(v) = &args.alias {
        map.insert("alias".to_string(), Value::String(v.clone()));
    }
    if let Some(tag) = args.tag {
        map.insert("tag".to_string(), Value::from(tag));
    }
    if let Some(va) = args.vlanaware {
        map.insert("vlanaware".to_string(), Value::from(u8::from(va)));
    }
    insert_extra_json_pairs(&args.extra, &mut map)?;
    Ok(Value::Object(map))
}

async fn run_vnets_create(
    args: SdnVnetCreateArgs,
    cfg: &ResolvedConfig,
    out: &mut dyn Write,
) -> Result<()> {
    let payload = build_sdn_vnet_create_payload(&args)?;
    let nodes = select_nodes(cfg, cfg.default_node.as_deref())?;
    let coord = MultiNodeCoordinator::from_config(cfg);
    let client = coord.client_for_node(nodes[0])?;
    client.create_sdn_vnet(&payload).await?;
    render_sdn_action(
        "sdn/vnet",
        args.vnet.trim(),
        "created",
        Some(args.zone.trim()),
        cfg.output,
        out,
    )
}

async fn run_vnets_rm(vnet: &str, cfg: &ResolvedConfig, out: &mut dyn Write) -> Result<()> {
    let trimmed = vnet.trim();
    if trimmed.is_empty() {
        return Err(PvectlError::InvalidInput(
            "vnet ID must not be empty".to_string(),
        ));
    }
    let nodes = select_nodes(cfg, cfg.default_node.as_deref())?;
    let coord = MultiNodeCoordinator::from_config(cfg);
    let client = coord.client_for_node(nodes[0])?;
    client.delete_sdn_vnet(trimmed).await?;
    render_sdn_action("sdn/vnet", trimmed, "deleted", None, cfg.output, out)
}

async fn run_apply(wait: bool, cfg: &ResolvedConfig, out: &mut dyn Write) -> Result<()> {
    let nodes = select_nodes(cfg, cfg.default_node.as_deref())?;
    let coord = MultiNodeCoordinator::from_config(cfg);
    let client = coord.client_for_node(nodes[0])?;
    let result = client.apply_sdn().await?;

    let task_status = if wait {
        if let Some(upid) = result.as_str().filter(|s| s.trim().starts_with("UPID:")) {
            let poll_node = parse_upid_node(upid).unwrap_or(&nodes[0].name);
            let poll_client = match cfg.nodes.iter().find(|n| n.name == poll_node) {
                Some(nc) => coord.client_for_node(nc)?,
                None => client.clone(),
            };
            let st = poll_client
                .wait_for_upid_value(poll_node, &result, cfg.timeout_secs)
                .await?;
            Some(st.exitstatus.unwrap_or_else(|| "OK".to_string()))
        } else {
            Some("applied".to_string())
        }
    } else {
        None
    };

    #[derive(Serialize)]
    struct SdnApplyResult {
        action: String,
        result: Value,
        #[serde(skip_serializing_if = "Option::is_none")]
        task_status: Option<String>,
    }

    let res = SdnApplyResult {
        action: "applied".to_string(),
        result: result.clone(),
        task_status: task_status.clone(),
    };
    let detail = task_status
        .as_deref()
        .or_else(|| result.as_str())
        .unwrap_or("applied");
    let rows = vec![vec![
        "sdn".to_string(),
        "cluster".to_string(),
        "applied".to_string(),
        detail.to_string(),
    ]];
    write_output(
        out,
        cfg.output,
        &["RESOURCE", "ID", "ACTION", "DETAIL"],
        rows,
        &res,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_build_sdn_zone_and_vnet_payloads() {
        let zone = build_sdn_zone_create_payload(&SdnZoneCreateArgs {
            zone: "z1".to_string(),
            zone_type: "vlan".to_string(),
            bridge: Some("vmbr0".to_string()),
            mtu: Some(1500),
            nodes: Some("pve01,pve02".to_string()),
            tag: Some(100),
            ipam: Some("pve".to_string()),
            dns: None,
            dnszone: None,
            extra: vec![],
        })
        .unwrap();
        assert_eq!(zone["zone"], "z1");
        assert_eq!(zone["type"], "vlan");
        assert_eq!(zone["bridge"], "vmbr0");
        assert_eq!(zone["mtu"], 1500);

        let vnet = build_sdn_vnet_create_payload(&SdnVnetCreateArgs {
            vnet: "vn100".to_string(),
            zone: "z1".to_string(),
            alias: Some("prod".to_string()),
            tag: Some(100),
            vlanaware: Some(true),
            extra: vec![],
        })
        .unwrap();
        assert_eq!(vnet["vnet"], "vn100");
        assert_eq!(vnet["zone"], "z1");
        assert_eq!(vnet["vlanaware"], 1);
    }
}
