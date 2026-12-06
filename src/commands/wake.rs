use std::io::Write;
use std::time::Duration;

use serde::Serialize;
use url::Url;

use crate::cli::WakeArgs;
use crate::config::{OutputFormat, ResolvedConfig};
use crate::error::{PvectlError, Result};
use crate::output::write_output;
use crate::wol::{check_tcp_port, send_magic_packet, send_via_ssh_relay, wait_for_node_ready};

#[derive(Debug, Serialize)]
struct WakeReport {
    node: String,
    host: String,
    already_online: bool,
    packet_sent: bool,
    ready: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    via: Option<String>,
}

pub async fn run(args: WakeArgs, cfg: &ResolvedConfig, out: &mut dyn Write) -> Result<()> {
    let node_cfg = cfg
        .nodes
        .iter()
        .find(|n| n.name == args.node)
        .ok_or_else(|| PvectlError::NotFound {
            target: format!("node '{}' in config", args.node),
        })?;

    let host = extract_host(&node_cfg.api_url)?;
    let ssh_ok = check_tcp_port(&host, 22, Duration::from_secs(2)).await;
    let api_ok = check_tcp_port(&host, 8006, Duration::from_secs(2)).await;
    let already_online = ssh_ok && api_ok;

    if args.check_only {
        let report = WakeReport {
            node: node_cfg.name.clone(),
            host,
            already_online,
            packet_sent: false,
            ready: already_online,
            via: None,
        };
        let rows = vec![vec![
            report.node.clone(),
            report.host.clone(),
            if already_online { "online" } else { "offline" }.to_string(),
            "no".to_string(),
        ]];
        return write_output(
            out,
            cfg.output,
            &["NODE", "HOST", "STATUS", "PACKET_SENT"],
            rows,
            &report,
        );
    }

    if already_online && !args.force {
        let report = WakeReport {
            node: node_cfg.name.clone(),
            host,
            already_online: true,
            packet_sent: false,
            ready: true,
            via: None,
        };
        if cfg.output == OutputFormat::Json {
            serde_json::to_writer_pretty(&mut *out, &report)?;
            writeln!(out)?;
        } else {
            writeln!(
                out,
                "Node '{}' ({}) is already reachable (use --force to send anyway).",
                report.node, report.host
            )?;
        }
        return Ok(());
    }

    let mac = node_cfg.mac.as_deref().ok_or_else(|| {
        PvectlError::Config(format!(
            "node '{}' has no `mac` configured for Wake-on-LAN",
            node_cfg.name
        ))
    })?;

    let relay = args.via.as_deref().or(node_cfg.wol_relay.as_deref());
    if let Some(relay_host) = relay {
        send_via_ssh_relay(
            relay_host,
            mac,
            node_cfg.broadcast.as_deref(),
            cfg.timeout_secs,
        )
        .await?;
    } else {
        send_magic_packet(mac, node_cfg.broadcast.as_deref())?;
    }

    let mut ready = already_online;
    if args.wait {
        wait_for_node_ready(&host, cfg.timeout_secs).await?;
        ready = true;
    }

    let report = WakeReport {
        node: node_cfg.name.clone(),
        host,
        already_online,
        packet_sent: true,
        ready,
        via: relay.map(str::to_string),
    };
    let rows = vec![vec![
        report.node.clone(),
        report.host.clone(),
        "sent".to_string(),
        if report.ready { "ready" } else { "pending" }.to_string(),
    ]];
    write_output(
        out,
        cfg.output,
        &["NODE", "HOST", "PACKET", "READY"],
        rows,
        &report,
    )
}

fn extract_host(api_url: &str) -> Result<String> {
    let url = Url::parse(api_url).map_err(|e| PvectlError::InvalidUrl {
        url: api_url.to_string(),
        reason: e.to_string(),
    })?;
    url.host_str()
        .map(str::to_string)
        .ok_or_else(|| PvectlError::InvalidUrl {
            url: api_url.to_string(),
            reason: "missing host".to_string(),
        })
}
