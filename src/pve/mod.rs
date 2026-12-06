pub mod client;
pub mod models;

use std::collections::HashSet;
use std::sync::Arc;

use futures::future::join_all;
use tokio::sync::Semaphore;

use crate::config::{resolve_node_token, select_nodes, NodeConfig, ResolvedConfig};
use crate::error::{PvectlError, Result};
use client::ProxmoxClient;
use models::{GuestInfo, GuestKind, NodeInfo};

/// Coordinates concurrent Proxmox VE API queries across standalone or clustered nodes.
pub struct MultiNodeCoordinator {
    semaphore: Arc<Semaphore>,
    timeout_secs: u64,
    global_insecure: bool,
}

impl MultiNodeCoordinator {
    pub fn from_config(cfg: &ResolvedConfig) -> Self {
        Self {
            semaphore: Arc::new(Semaphore::new(cfg.concurrency.max(1))),
            timeout_secs: cfg.timeout_secs,
            global_insecure: cfg.insecure,
        }
    }

    pub fn client_for_node(&self, node: &NodeConfig) -> Result<ProxmoxClient> {
        let token = resolve_node_token(node)?;
        let client = ProxmoxClient::new(
            &node.name,
            &node.api_url,
            node.is_insecure(self.global_insecure),
            self.timeout_secs,
        )?
        .with_api_token(token);
        Ok(client)
    }

    /// Fetch node statuses across selected configured nodes concurrently.
    /// Returns `(nodes, warnings)` where unreachable nodes are surfaced as warnings unless all fail.
    pub async fn list_nodes(
        &self,
        cfg: &ResolvedConfig,
        node_filter: Option<&str>,
    ) -> Result<(Vec<NodeInfo>, Vec<String>)> {
        let targets = select_nodes(cfg, node_filter)?;
        let tasks = targets.into_iter().map(|node_cfg| {
            let sem = Arc::clone(&self.semaphore);
            let node_cfg = node_cfg.clone();
            async move {
                let _permit = sem
                    .acquire()
                    .await
                    .map_err(|e| PvectlError::Other(e.to_string()))?;
                let client = self.client_for_node(&node_cfg)?;
                client.get_nodes().await
            }
        });

        let results = join_all(tasks).await;
        let mut seen = HashSet::new();
        let mut nodes = Vec::new();
        let mut errors = Vec::new();

        for res in results {
            match res {
                Ok(list) => {
                    for item in list {
                        if seen.insert(item.node.clone()) {
                            nodes.push(item);
                        }
                    }
                }
                Err(e) => errors.push(e),
            }
        }

        if nodes.is_empty() && !errors.is_empty() {
            return Err(errors.remove(0));
        }

        nodes.sort_by(|a, b| a.node.cmp(&b.node));
        let warnings = errors.into_iter().map(|e| e.to_string()).collect();
        Ok((nodes, warnings))
    }

    /// Fetch all LXC and QEMU guests across configured nodes concurrently.
    pub async fn list_guests(
        &self,
        cfg: &ResolvedConfig,
        node_filter: Option<&str>,
    ) -> Result<(Vec<GuestInfo>, Vec<String>)> {
        let targets = select_nodes(cfg, node_filter)?;
        let tasks = targets.into_iter().map(|node_cfg| {
            let sem = Arc::clone(&self.semaphore);
            let node_cfg = node_cfg.clone();
            async move {
                let _permit = sem
                    .acquire()
                    .await
                    .map_err(|e| PvectlError::Other(e.to_string()))?;
                let client = self.client_for_node(&node_cfg)?;
                let lxc_fut = client.get_lxc_list(&node_cfg.name);
                let qemu_fut = client.get_qemu_list(&node_cfg.name);
                let (lxc_res, qemu_res) = tokio::join!(lxc_fut, qemu_fut);

                let mut guests = Vec::new();
                for item in lxc_res? {
                    guests.push(GuestInfo {
                        node: node_cfg.name.clone(),
                        vmid: item.vmid,
                        name: item.name.unwrap_or_else(|| format!("ct-{}", item.vmid)),
                        kind: GuestKind::Lxc,
                        status: item.status,
                        cpus: item.cpus,
                        mem: item.mem,
                        maxmem: item.maxmem,
                        uptime: item.uptime,
                    });
                }
                for item in qemu_res? {
                    guests.push(GuestInfo {
                        node: node_cfg.name.clone(),
                        vmid: item.vmid,
                        name: item.name.unwrap_or_else(|| format!("vm-{}", item.vmid)),
                        kind: GuestKind::Qemu,
                        status: item.status,
                        cpus: item.cpus,
                        mem: item.mem,
                        maxmem: item.maxmem,
                        uptime: item.uptime,
                    });
                }
                Ok::<Vec<GuestInfo>, PvectlError>(guests)
            }
        });

        let results = join_all(tasks).await;
        let mut seen: HashSet<(String, u64)> = HashSet::new();
        let mut guests = Vec::new();
        let mut errors = Vec::new();

        for res in results {
            match res {
                Ok(list) => {
                    for g in list {
                        if seen.insert((g.node.clone(), g.vmid)) {
                            guests.push(g);
                        }
                    }
                }
                Err(e) => errors.push(e),
            }
        }

        if guests.is_empty() && !errors.is_empty() {
            return Err(errors.remove(0));
        }

        guests.sort_by(|a, b| a.node.cmp(&b.node).then_with(|| a.vmid.cmp(&b.vmid)));
        let warnings = errors.into_iter().map(|e| e.to_string()).collect();
        Ok((guests, warnings))
    }

    /// Resolve a guest (`vmid` or `name`) across nodes and return `(GuestInfo, NodeConfig, ProxmoxClient)`.
    pub async fn resolve_guest(
        &self,
        cfg: &ResolvedConfig,
        target: &str,
        node_filter: Option<&str>,
    ) -> Result<(GuestInfo, NodeConfig, ProxmoxClient)> {
        let effective_node = node_filter.or(cfg.default_node.as_deref());
        let (guests, _) = self.list_guests(cfg, effective_node).await?;
        let guest = resolve_target(target, effective_node, &guests)?;
        let node_cfg = cfg
            .nodes
            .iter()
            .find(|n| n.name == guest.node)
            .cloned()
            .ok_or_else(|| PvectlError::NotFound {
                target: guest.node.clone(),
            })?;
        let client = self.client_for_node(&node_cfg)?;
        Ok((guest, node_cfg, client))
    }
}

/// Pure multi-node guest target resolver (supports numeric VMID or hostname).
pub fn resolve_target(
    target: &str,
    node_filter: Option<&str>,
    guests: &[GuestInfo],
) -> Result<GuestInfo> {
    let trimmed = target.trim();
    if trimmed.is_empty() {
        return Err(PvectlError::InvalidInput(
            "target cannot be empty".to_string(),
        ));
    }

    let scoped: Vec<&GuestInfo> = guests
        .iter()
        .filter(|g| node_filter.is_none_or(|n| g.node == n))
        .collect();

    let matches: Vec<&GuestInfo> = if let Ok(vmid) = trimmed.parse::<u64>() {
        scoped.into_iter().filter(|g| g.vmid == vmid).collect()
    } else {
        scoped
            .into_iter()
            .filter(|g| g.name.eq_ignore_ascii_case(trimmed))
            .collect()
    };

    match matches.len() {
        0 => Err(PvectlError::NotFound {
            target: trimmed.to_string(),
        }),
        1 => Ok(matches[0].clone()),
        _ => {
            let desc = matches
                .iter()
                .map(|g| format!("{}/{} ({})", g.node, g.vmid, g.name))
                .collect::<Vec<_>>()
                .join(", ");
            Err(PvectlError::AmbiguousTarget {
                target: trimmed.to_string(),
                matches: desc,
            })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn guest(node: &str, vmid: u64, name: &str, kind: GuestKind) -> GuestInfo {
        GuestInfo {
            node: node.to_string(),
            vmid,
            name: name.to_string(),
            kind,
            status: "running".to_string(),
            cpus: Some(2),
            mem: None,
            maxmem: None,
            uptime: None,
        }
    }

    #[test]
    fn test_resolve_target_by_vmid_and_hostname() {
        let guests = vec![
            guest("pve04", 101, "caddy", GuestKind::Lxc),
            guest("pve03", 202, "media", GuestKind::Qemu),
        ];

        let by_id = resolve_target("202", None, &guests).unwrap();
        assert_eq!(by_id.node, "pve03");
        assert_eq!(by_id.name, "media");

        let by_name = resolve_target("Caddy", None, &guests).unwrap();
        assert_eq!(by_name.vmid, 101);
        assert_eq!(by_name.node, "pve04");
    }

    #[test]
    fn test_resolve_target_ambiguous_disambiguation() {
        let guests = vec![
            guest("pve04", 101, "web", GuestKind::Lxc),
            guest("pve03", 102, "web", GuestKind::Lxc),
        ];

        let err = resolve_target("web", None, &guests).unwrap_err();
        assert!(matches!(err, PvectlError::AmbiguousTarget { .. }));
        assert!(err.to_string().contains("--node"));

        let scoped = resolve_target("web", Some("pve03"), &guests).unwrap();
        assert_eq!(scoped.vmid, 102);
        assert_eq!(scoped.node, "pve03");
    }

    #[test]
    fn test_resolve_target_not_found() {
        let guests = vec![guest("pve04", 101, "caddy", GuestKind::Lxc)];
        let err = resolve_target("missing", None, &guests).unwrap_err();
        assert!(matches!(err, PvectlError::NotFound { .. }));
    }
}
