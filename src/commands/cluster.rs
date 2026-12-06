use std::io::Write;

use crate::cli::{ClusterArgs, ClusterCommands};
use crate::config::{OutputFormat, ResolvedConfig};
use crate::error::Result;
use crate::output::{style_status, write_output};
use crate::pve::models::ClusterStatus;
use crate::pve::MultiNodeCoordinator;

/// Dispatch `pvectl cluster` subcommands.
pub async fn run(args: ClusterArgs, cfg: &ResolvedConfig, out: &mut dyn Write) -> Result<()> {
    match args.command {
        ClusterCommands::Status => run_status(cfg, out).await,
    }
}

async fn run_status(cfg: &ResolvedConfig, out: &mut dyn Write) -> Result<()> {
    let coord = MultiNodeCoordinator::from_config(cfg);
    let (status, warnings) = coord
        .get_cluster_status(cfg, cfg.default_node.as_deref())
        .await?;
    for warn in warnings {
        eprintln!("warning: {warn}");
    }
    render_cluster_status(&status, cfg.output, out)
}

/// Render cluster quorum and member status in table, plain, or JSON format.
pub fn render_cluster_status(
    status: &ClusterStatus,
    format: OutputFormat,
    out: &mut dyn Write,
) -> Result<()> {
    match format {
        OutputFormat::Json => {
            serde_json::to_writer_pretty(&mut *out, status)?;
            writeln!(out)?;
            Ok(())
        }
        OutputFormat::Plain => {
            let cluster_label = status
                .cluster_name
                .as_deref()
                .unwrap_or("standalone")
                .to_string();
            let quorum = status.quorum_label().to_string();
            let rows: Vec<Vec<String>> = if status.members.is_empty() {
                vec![vec![
                    cluster_label,
                    quorum,
                    "-".to_string(),
                    "-".to_string(),
                    "-".to_string(),
                    "-".to_string(),
                    "-".to_string(),
                    "-".to_string(),
                ]]
            } else {
                status
                    .members
                    .iter()
                    .map(|m| {
                        vec![
                            cluster_label.clone(),
                            quorum.clone(),
                            m.name.clone(),
                            m.nodeid
                                .map(|id| id.to_string())
                                .unwrap_or_else(|| "-".to_string()),
                            if m.online { "online" } else { "offline" }.to_string(),
                            m.votes.to_string(),
                            if m.local { "yes" } else { "no" }.to_string(),
                            m.ip.clone().unwrap_or_else(|| "-".to_string()),
                        ]
                    })
                    .collect()
            };
            write_output(
                out,
                OutputFormat::Plain,
                &[
                    "CLUSTER", "QUORUM", "NODE", "ID", "STATUS", "VOTES", "LOCAL", "IP",
                ],
                rows,
                status,
            )
        }
        OutputFormat::Table => {
            let cluster_label = status.cluster_name.as_deref().unwrap_or("standalone");
            let quorum_styled = style_status(status.quorum_label());
            let version_part = status
                .version
                .map(|v| format!("  Version: {v}"))
                .unwrap_or_default();
            writeln!(
                out,
                "Cluster: {cluster_label}  Quorum: {quorum_styled}  Nodes: {}/{}  Votes: {}/{}{version_part}",
                status.nodes_online, status.nodes_total, status.online_votes, status.total_votes,
            )?;

            let rows: Vec<Vec<String>> = status
                .members
                .iter()
                .map(|m| {
                    let node_status = style_status(if m.online { "online" } else { "offline" });
                    vec![
                        m.name.clone(),
                        m.nodeid
                            .map(|id| id.to_string())
                            .unwrap_or_else(|| "-".to_string()),
                        node_status,
                        m.votes.to_string(),
                        if m.local { "yes" } else { "no" }.to_string(),
                        m.ip.clone().unwrap_or_else(|| "-".to_string()),
                    ]
                })
                .collect();
            write_output(
                out,
                OutputFormat::Table,
                &["NODE", "ID", "STATUS", "VOTES", "LOCAL", "IP"],
                rows,
                status,
            )
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pve::models::ClusterMember;

    fn sample_clustered(quorate: bool) -> ClusterStatus {
        ClusterStatus {
            cluster_name: Some("homelab".to_string()),
            clustered: true,
            quorate: Some(quorate),
            version: Some(5),
            nodes_total: 3,
            nodes_online: if quorate { 2 } else { 1 },
            total_votes: 3,
            online_votes: if quorate { 2 } else { 1 },
            members: vec![
                ClusterMember {
                    name: "pve01".to_string(),
                    nodeid: Some(1),
                    ip: Some("192.0.2.11".to_string()),
                    online: true,
                    local: true,
                    votes: 1,
                },
                ClusterMember {
                    name: "pve02".to_string(),
                    nodeid: Some(2),
                    ip: Some("192.0.2.12".to_string()),
                    online: quorate,
                    local: false,
                    votes: 1,
                },
                ClusterMember {
                    name: "pve03".to_string(),
                    nodeid: Some(3),
                    ip: Some("192.0.2.13".to_string()),
                    online: false,
                    local: false,
                    votes: 1,
                },
            ],
        }
    }

    #[test]
    fn test_render_cluster_status_table_plain_json() {
        let quorate = sample_clustered(true);

        let mut table_out = Vec::new();
        render_cluster_status(&quorate, OutputFormat::Table, &mut table_out).unwrap();
        let table_str = String::from_utf8(table_out).unwrap();
        assert!(table_str.contains("Cluster: homelab"));
        assert!(table_str.contains("quorate"));
        assert!(table_str.contains("Nodes: 2/3"));
        assert!(table_str.contains("Votes: 2/3"));
        assert!(table_str.contains("Version: 5"));
        assert!(table_str.contains("pve01"));
        assert!(table_str.contains("192.0.2.13"));

        let mut plain_out = Vec::new();
        render_cluster_status(&quorate, OutputFormat::Plain, &mut plain_out).unwrap();
        let plain_str = String::from_utf8(plain_out).unwrap();
        assert!(plain_str.contains("homelab\tquorate\tpve01\t1\tonline\t1\tyes\t192.0.2.11"));
        assert!(plain_str.contains("homelab\tquorate\tpve03\t3\toffline\t1\tno\t192.0.2.13"));

        let mut json_out = Vec::new();
        render_cluster_status(&quorate, OutputFormat::Json, &mut json_out).unwrap();
        let parsed: serde_json::Value = serde_json::from_slice(&json_out).unwrap();
        assert_eq!(parsed["cluster_name"], "homelab");
        assert_eq!(parsed["quorate"], true);
        assert_eq!(parsed["online_votes"], 2);
        assert_eq!(parsed["total_votes"], 3);
        assert_eq!(parsed["members"].as_array().unwrap().len(), 3);
    }

    #[test]
    fn test_render_cluster_status_degraded_and_standalone() {
        let degraded = sample_clustered(false);
        let mut out = Vec::new();
        render_cluster_status(&degraded, OutputFormat::Table, &mut out).unwrap();
        let s = String::from_utf8(out).unwrap();
        assert!(s.contains("no-quorum"));
        assert!(s.contains("Votes: 1/3"));

        let standalone = ClusterStatus {
            cluster_name: None,
            clustered: false,
            quorate: None,
            version: None,
            nodes_total: 0,
            nodes_online: 0,
            total_votes: 0,
            online_votes: 0,
            members: vec![],
        };
        let mut plain_out = Vec::new();
        render_cluster_status(&standalone, OutputFormat::Plain, &mut plain_out).unwrap();
        assert_eq!(
            String::from_utf8(plain_out).unwrap().trim(),
            "standalone\tstandalone\t-\t-\t-\t-\t-\t-"
        );
    }
}
