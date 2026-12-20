use std::io::Write;
use std::time::Duration;

use serde::Serialize;
use url::Url;

use crate::cli::WakeArgs;
use crate::commands::node::resolve_node_filter;
use crate::config::{NodeConfig, OutputFormat, ResolvedConfig};
use crate::error::{PvectlError, Result};
use crate::output::write_output;
use crate::pve::models::ClusterStatus;
use crate::pve::MultiNodeCoordinator;
use crate::wol::{check_tcp_port, send_magic_packet, send_via_ssh_relay, wait_for_node_ready};

#[derive(Debug, Clone, Serialize)]
struct WakeReport {
    node: String,
    host: String,
    already_online: bool,
    packet_sent: bool,
    ready: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    via: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    quorate: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    cluster_name: Option<String>,
}

pub async fn run(args: WakeArgs, cfg: &ResolvedConfig, out: &mut dyn Write) -> Result<()> {
    if args.check_only && (args.force || args.wait) {
        return Err(PvectlError::InvalidInput(
            "--check-only cannot be combined with --force or --wait".to_string(),
        ));
    }
    let target_node = resolve_node_filter(cfg, Some(&args.node))?.unwrap_or(&args.node);
    let node_cfg = cfg
        .nodes
        .iter()
        .find(|n| n.name == target_node)
        .ok_or_else(|| PvectlError::NotFound {
            target: format!("node '{target_node}' in config"),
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
            quorate: None,
            cluster_name: None,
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
        let (quorate, cluster_name) = maybe_fetch_wake_quorum(args.wait, cfg, node_cfg).await;
        let report = WakeReport {
            node: node_cfg.name.clone(),
            host,
            already_online: true,
            packet_sent: false,
            ready: true,
            via: None,
            quorate,
            cluster_name,
        };
        return render_already_online(&report, cfg.output, out);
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
    let (quorate, cluster_name) = maybe_fetch_wake_quorum(args.wait, cfg, node_cfg).await;

    let report = WakeReport {
        node: node_cfg.name.clone(),
        host,
        already_online,
        packet_sent: true,
        ready,
        via: relay.map(str::to_string),
        quorate,
        cluster_name,
    };
    render_wake_report(&report, cfg.output, out)
}

fn render_already_online(
    report: &WakeReport,
    format: OutputFormat,
    out: &mut dyn Write,
) -> Result<()> {
    if format == OutputFormat::Json {
        serde_json::to_writer_pretty(&mut *out, report)?;
        writeln!(out)?;
        return Ok(());
    }
    let quorum_note = report
        .quorate
        .map(|q| {
            if q {
                " (quorum: quorate)"
            } else {
                " (quorum: no-quorum)"
            }
        })
        .unwrap_or("");
    writeln!(
        out,
        "Node '{}' ({}) is already reachable (use --force to send anyway){}.",
        report.node, report.host, quorum_note
    )?;
    Ok(())
}

async fn maybe_fetch_wake_quorum(
    wait: bool,
    cfg: &ResolvedConfig,
    node_cfg: &NodeConfig,
) -> (Option<bool>, Option<String>) {
    if !wait {
        return (None, None);
    }
    match fetch_wake_quorum(cfg, node_cfg).await {
        Some(cluster) => (cluster.quorate, cluster.cluster_name),
        None => (None, None),
    }
}

fn render_wake_report(
    report: &WakeReport,
    format: OutputFormat,
    out: &mut dyn Write,
) -> Result<()> {
    let ready_str = if report.ready { "ready" } else { "pending" }.to_string();
    if let Some(q) = report.quorate {
        let quorum_str = if q { "quorate" } else { "no-quorum" }.to_string();
        let rows = vec![vec![
            report.node.clone(),
            report.host.clone(),
            "sent".to_string(),
            ready_str,
            quorum_str,
        ]];
        write_output(
            out,
            format,
            &["NODE", "HOST", "PACKET", "READY", "QUORUM"],
            rows,
            report,
        )
    } else {
        let rows = vec![vec![
            report.node.clone(),
            report.host.clone(),
            "sent".to_string(),
            ready_str,
        ]];
        write_output(
            out,
            format,
            &["NODE", "HOST", "PACKET", "READY"],
            rows,
            report,
        )
    }
}

async fn fetch_wake_quorum(cfg: &ResolvedConfig, node_cfg: &NodeConfig) -> Option<ClusterStatus> {
    let coord = MultiNodeCoordinator::from_config(cfg);
    let client = match coord.client_for_node(node_cfg) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("warning: could not fetch cluster quorum status: {e}");
            return None;
        }
    };
    match client.get_cluster_status().await {
        Ok(entries) => Some(ClusterStatus::from_entries(&entries)),
        Err(e) => {
            eprintln!("warning: could not fetch cluster quorum status: {e}");
            None
        }
    }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_render_wake_report_with_and_without_quorum() {
        let without_quorum = WakeReport {
            node: "pve03".to_string(),
            host: "192.0.2.13".to_string(),
            already_online: false,
            packet_sent: true,
            ready: true,
            via: Some("pve04".to_string()),
            quorate: None,
            cluster_name: None,
        };
        let mut json_out = Vec::new();
        render_wake_report(&without_quorum, OutputFormat::Json, &mut json_out).unwrap();
        let parsed: serde_json::Value = serde_json::from_slice(&json_out).unwrap();
        assert!(parsed.get("quorate").is_none());
        assert!(parsed.get("cluster_name").is_none());

        let mut plain_out = Vec::new();
        render_wake_report(&without_quorum, OutputFormat::Plain, &mut plain_out).unwrap();
        assert_eq!(
            String::from_utf8(plain_out).unwrap().trim(),
            "pve03\t192.0.2.13\tsent\tready"
        );

        let with_quorum = WakeReport {
            quorate: Some(true),
            cluster_name: Some("homelab".to_string()),
            ..without_quorum
        };
        let mut json_q = Vec::new();
        render_wake_report(&with_quorum, OutputFormat::Json, &mut json_q).unwrap();
        let parsed_q: serde_json::Value = serde_json::from_slice(&json_q).unwrap();
        assert_eq!(parsed_q["quorate"], true);
        assert_eq!(parsed_q["cluster_name"], "homelab");

        let mut table_q = Vec::new();
        render_wake_report(&with_quorum, OutputFormat::Table, &mut table_q).unwrap();
        let table_str = String::from_utf8(table_q).unwrap();
        assert!(table_str.contains("QUORUM"));
        assert!(table_str.contains("quorate"));
    }
}
