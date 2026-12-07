pub mod client;
pub mod models;

use std::collections::HashSet;
use std::sync::Arc;

use futures::future::join_all;
use tokio::sync::Semaphore;

use crate::config::{resolve_alias, resolve_node_token, select_nodes, NodeConfig, ResolvedConfig};
use crate::error::{PvectlError, Result};
use client::ProxmoxClient;
use models::{ClusterMember, ClusterStatus, GuestInfo, GuestKind, NodeInfo};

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

    async fn query_nodes_with<T, F, Fut>(
        &self,
        cfg: &ResolvedConfig,
        node_filter: Option<&str>,
        op: F,
    ) -> Result<(Vec<T>, Vec<String>)>
    where
        F: Fn(ProxmoxClient, NodeConfig) -> Fut,
        Fut: std::future::Future<Output = Result<T>>,
    {
        let targets = select_nodes(cfg, node_filter)?;
        let tasks = targets.into_iter().map(|node_cfg| {
            let sem = Arc::clone(&self.semaphore);
            let node_cfg = node_cfg.clone();
            let op = &op;
            async move {
                let _permit = sem
                    .acquire()
                    .await
                    .map_err(|e| PvectlError::Other(e.to_string()))?;
                let client = self.client_for_node(&node_cfg)?;
                op(client, node_cfg).await
            }
        });

        let results = join_all(tasks).await;
        let mut items = Vec::new();
        let mut errors = Vec::new();
        for res in results {
            match res {
                Ok(v) => items.push(v),
                Err(e) => errors.push(e),
            }
        }
        if items.is_empty() && !errors.is_empty() {
            return Err(errors.remove(0));
        }
        let warnings = errors.into_iter().map(|e| e.to_string()).collect();
        Ok((items, warnings))
    }

    /// Fetch node statuses across selected configured nodes concurrently.
    /// Returns `(nodes, warnings)` where unreachable nodes are surfaced as warnings unless all fail.
    pub async fn list_nodes(
        &self,
        cfg: &ResolvedConfig,
        node_filter: Option<&str>,
    ) -> Result<(Vec<NodeInfo>, Vec<String>)> {
        let (lists, warnings) = self
            .query_nodes_with(cfg, node_filter, |client, _| async move {
                client.get_nodes().await
            })
            .await?;

        let mut seen = HashSet::new();
        let mut nodes = Vec::new();
        for list in lists {
            for item in list {
                if seen.insert(item.node.clone()) {
                    nodes.push(item);
                }
            }
        }
        nodes.sort_by(|a, b| a.node.cmp(&b.node));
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
        self.resolve_guest_with(cfg, target, node_filter, TargetResolveOptions::default())
            .await
    }

    /// Resolve a guest (`vmid` or `name`) across nodes with explicit resolution options.
    pub async fn resolve_guest_with(
        &self,
        cfg: &ResolvedConfig,
        target: &str,
        node_filter: Option<&str>,
        opts: TargetResolveOptions,
    ) -> Result<(GuestInfo, NodeConfig, ProxmoxClient)> {
        let explicit_node = node_filter.or(cfg.default_node.as_deref());
        let (effective_node, effective_target) =
            resolve_alias(&cfg.aliases, target, explicit_node)?;
        let (guests, _) = self.list_guests(cfg, effective_node).await?;
        let guest = resolve_target_with(effective_target, effective_node, &guests, opts)?;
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

    /// Fetch cluster quorum and membership status across selected configured nodes concurrently.
    pub async fn get_cluster_status(
        &self,
        cfg: &ResolvedConfig,
        node_filter: Option<&str>,
    ) -> Result<(ClusterStatus, Vec<String>)> {
        let (statuses, warnings) = self
            .query_nodes_with(cfg, node_filter, |client, _| async move {
                let entries = client.get_cluster_status().await?;
                Ok(ClusterStatus::from_entries(&entries))
            })
            .await?;

        Ok((merge_cluster_statuses(statuses), warnings))
    }
}

/// Select the authoritative clustered status or merge standalone node statuses.
pub fn merge_cluster_statuses(statuses: Vec<ClusterStatus>) -> ClusterStatus {
    if let Some(best_clustered) = statuses
        .iter()
        .filter(|s| s.clustered)
        .max_by_key(|s| (s.quorate == Some(true), s.nodes_online, s.total_votes))
        .cloned()
    {
        return best_clustered;
    }

    let mut seen = HashSet::new();
    let mut members: Vec<ClusterMember> = Vec::new();
    for status in statuses {
        for member in status.members {
            if seen.insert(member.name.clone()) {
                members.push(member);
            }
        }
    }
    members.sort_by(|a, b| {
        a.nodeid
            .unwrap_or(u64::MAX)
            .cmp(&b.nodeid.unwrap_or(u64::MAX))
            .then_with(|| a.name.cmp(&b.name))
    });

    let nodes_total = members.len() as u64;
    let nodes_online = members.iter().filter(|m| m.online).count() as u64;
    let total_votes = members.iter().map(|m| m.votes).sum();
    let online_votes = members.iter().filter(|m| m.online).map(|m| m.votes).sum();

    ClusterStatus {
        cluster_name: None,
        clustered: false,
        quorate: None,
        version: None,
        nodes_total,
        nodes_online,
        total_votes,
        online_votes,
        members,
    }
}

/// Options controlling guest target resolution.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TargetResolveOptions {
    pub running_only: bool,
    pub fuzzy: bool,
    pub kind: Option<GuestKind>,
}

/// Normalize a guest name for fuzzy comparison (lowercase, strip `-` and `_`).
pub fn normalize_target_name(s: &str) -> String {
    s.chars()
        .filter(|c| *c != '-' && *c != '_')
        .flat_map(|c| c.to_lowercase())
        .collect()
}

/// Pure multi-node guest target resolver (supports numeric VMID or hostname).
pub fn resolve_target(
    target: &str,
    node_filter: Option<&str>,
    guests: &[GuestInfo],
) -> Result<GuestInfo> {
    resolve_target_with(target, node_filter, guests, TargetResolveOptions::default())
}

fn match_hostname_targets<'a>(
    scoped: &[&'a GuestInfo],
    query: &str,
    fuzzy: bool,
) -> Vec<&'a GuestInfo> {
    let exact: Vec<&GuestInfo> = scoped
        .iter()
        .copied()
        .filter(|g| g.name.eq_ignore_ascii_case(query))
        .collect();
    if !exact.is_empty() || !fuzzy {
        return exact;
    }

    let norm_query = normalize_target_name(query);
    if norm_query.is_empty() {
        return Vec::new();
    }

    let norm_exact: Vec<&GuestInfo> = scoped
        .iter()
        .copied()
        .filter(|g| normalize_target_name(&g.name) == norm_query)
        .collect();
    if !norm_exact.is_empty() {
        return norm_exact;
    }

    scoped
        .iter()
        .copied()
        .filter(|g| normalize_target_name(&g.name).contains(&norm_query))
        .collect()
}

/// Pure multi-node guest target resolver with running-only and fuzzy matching options.
pub fn resolve_target_with(
    target: &str,
    node_filter: Option<&str>,
    guests: &[GuestInfo],
    opts: TargetResolveOptions,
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
        .filter(|g| opts.kind.is_none_or(|k| g.kind == k))
        .filter(|g| !opts.running_only || g.status.eq_ignore_ascii_case("running"))
        .collect();

    let matches: Vec<&GuestInfo> = if let Ok(vmid) = trimmed.parse::<u64>() {
        scoped.into_iter().filter(|g| g.vmid == vmid).collect()
    } else {
        match_hostname_targets(&scoped, trimmed, opts.fuzzy)
    };

    match matches.len() {
        0 => Err(PvectlError::NotFound {
            target: match (opts.running_only, opts.kind) {
                (true, Some(kind)) => format!("{trimmed} (running {})", kind.label()),
                (true, None) => format!("{trimmed} (running)"),
                (false, Some(kind)) => format!("{trimmed} ({})", kind.label()),
                (false, None) => trimmed.to_string(),
            },
        }),
        1 => Ok(matches[0].clone()),
        _ => {
            let desc = matches
                .iter()
                .map(|g| format!("{}/{} ({}, {})", g.node, g.vmid, g.name, g.status))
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
        guest_with_status(node, vmid, name, kind, "running")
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

    fn guest_with_status(
        node: &str,
        vmid: u64,
        name: &str,
        kind: GuestKind,
        status: &str,
    ) -> GuestInfo {
        GuestInfo {
            node: node.to_string(),
            vmid,
            name: name.to_string(),
            kind,
            status: status.to_string(),
            cpus: Some(2),
            mem: None,
            maxmem: None,
            uptime: None,
        }
    }

    #[test]
    fn test_resolve_target_not_found() {
        let guests = vec![guest("pve04", 101, "caddy", GuestKind::Lxc)];
        let err = resolve_target("missing", None, &guests).unwrap_err();
        assert!(matches!(err, PvectlError::NotFound { .. }));
    }

    #[test]
    fn test_resolve_target_running_disambiguation() {
        let guests = vec![
            guest_with_status("pve03", 117, "homepage", GuestKind::Lxc, "stopped"),
            guest_with_status("pve04", 110, "homepage", GuestKind::Lxc, "running"),
        ];

        let err = resolve_target("homepage", None, &guests).unwrap_err();
        assert!(matches!(err, PvectlError::AmbiguousTarget { .. }));

        let resolved = resolve_target_with(
            "homepage",
            None,
            &guests,
            TargetResolveOptions {
                running_only: true,
                fuzzy: false,
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(resolved.node, "pve04");
        assert_eq!(resolved.vmid, 110);
    }

    #[test]
    fn test_resolve_target_running_not_found_and_still_ambiguous() {
        let stopped_only = vec![guest_with_status(
            "pve03",
            117,
            "homepage",
            GuestKind::Lxc,
            "stopped",
        )];
        let err = resolve_target_with(
            "homepage",
            None,
            &stopped_only,
            TargetResolveOptions {
                running_only: true,
                fuzzy: false,
                ..Default::default()
            },
        )
        .unwrap_err();
        assert!(matches!(err, PvectlError::NotFound { .. }));
        assert!(err.to_string().contains("running"));

        let both_running = vec![
            guest_with_status("pve03", 117, "homepage", GuestKind::Lxc, "running"),
            guest_with_status("pve04", 110, "homepage", GuestKind::Lxc, "running"),
        ];
        let err = resolve_target_with(
            "homepage",
            None,
            &both_running,
            TargetResolveOptions {
                running_only: true,
                fuzzy: false,
                ..Default::default()
            },
        )
        .unwrap_err();
        assert!(matches!(err, PvectlError::AmbiguousTarget { .. }));
    }

    #[test]
    fn test_resolve_target_running_vmid_disambiguation() {
        let guests = vec![
            guest_with_status("pve03", 110, "old-hp", GuestKind::Lxc, "stopped"),
            guest_with_status("pve04", 110, "homepage", GuestKind::Lxc, "running"),
        ];

        let resolved = resolve_target_with(
            "110",
            None,
            &guests,
            TargetResolveOptions {
                running_only: true,
                fuzzy: false,
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(resolved.node, "pve04");
        assert_eq!(resolved.name, "homepage");
    }

    #[test]
    fn test_resolve_target_fuzzy_normalization_and_tiers() {
        let guests = vec![
            guest("pve04", 101, "home-assistant", GuestKind::Lxc),
            guest("pve04", 102, "web", GuestKind::Lxc),
            guest("pve04", 103, "web-proxy", GuestKind::Lxc),
            guest("pve04", 104, "my-app", GuestKind::Lxc),
            guest("pve04", 105, "my-app-staging", GuestKind::Lxc),
        ];

        let opts = TargetResolveOptions {
            running_only: false,
            fuzzy: true,
            ..Default::default()
        };

        // Hyphen/underscore insensitive exact normalized match
        assert_eq!(
            resolve_target_with("home_assistant", None, &guests, opts)
                .unwrap()
                .vmid,
            101
        );
        assert_eq!(
            resolve_target_with("homeassistant", None, &guests, opts)
                .unwrap()
                .vmid,
            101
        );
        // Substring fallback
        assert_eq!(
            resolve_target_with("assist", None, &guests, opts)
                .unwrap()
                .vmid,
            101
        );

        // Tier 1 exact beats Tier 3 substring
        assert_eq!(
            resolve_target_with("web", None, &guests, opts)
                .unwrap()
                .vmid,
            102
        );

        // Tier 2 normalized exact beats Tier 3 normalized substring
        assert_eq!(
            resolve_target_with("my_app", None, &guests, opts)
                .unwrap()
                .vmid,
            104
        );

        // Substring ambiguity
        let err = resolve_target_with("proxy", None, &guests, opts);
        assert_eq!(err.unwrap().vmid, 103);
        let amb = resolve_target_with("app", None, &guests, opts).unwrap_err();
        assert!(matches!(amb, PvectlError::AmbiguousTarget { .. }));

        // Punctuation-only query -> NotFound
        let empty_norm = resolve_target_with("---", None, &guests, opts).unwrap_err();
        assert!(matches!(empty_norm, PvectlError::NotFound { .. }));
    }

    #[test]
    fn test_resolve_target_fuzzy_and_running_combined() {
        let guests = vec![
            guest_with_status("pve03", 101, "home-assistant", GuestKind::Lxc, "stopped"),
            guest_with_status("pve04", 102, "home-assistant", GuestKind::Lxc, "running"),
        ];

        let resolved = resolve_target_with(
            "home_assistant",
            None,
            &guests,
            TargetResolveOptions {
                running_only: true,
                fuzzy: true,
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(resolved.node, "pve04");
        assert_eq!(resolved.vmid, 102);
    }

    #[test]
    fn test_resolve_target_kind_disambiguation_and_filters() {
        let guests = vec![
            guest_with_status("pve03", 101, "app", GuestKind::Lxc, "stopped"),
            guest_with_status("pve04", 201, "app", GuestKind::Qemu, "running"),
            guest_with_status("pve04", 102, "home-assistant", GuestKind::Lxc, "running"),
        ];

        // Ambiguous without kind filter
        let err = resolve_target("app", None, &guests).unwrap_err();
        assert!(matches!(err, PvectlError::AmbiguousTarget { .. }));

        // Kind filter disambiguates LXC vs QEMU
        let lxc = resolve_target_with(
            "app",
            None,
            &guests,
            TargetResolveOptions {
                kind: Some(GuestKind::Lxc),
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(lxc.vmid, 101);
        assert_eq!(lxc.kind, GuestKind::Lxc);

        let vm = resolve_target_with(
            "app",
            None,
            &guests,
            TargetResolveOptions {
                kind: Some(GuestKind::Qemu),
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(vm.vmid, 201);
        assert_eq!(vm.kind, GuestKind::Qemu);

        // Kind + running_only NotFound includes both qualifiers
        let err = resolve_target_with(
            "app",
            None,
            &guests,
            TargetResolveOptions {
                running_only: true,
                fuzzy: false,
                kind: Some(GuestKind::Lxc),
            },
        )
        .unwrap_err();
        assert!(matches!(err, PvectlError::NotFound { .. }));
        assert!(err.to_string().contains("running lxc"));

        // Kind only NotFound includes kind label
        let err = resolve_target_with(
            "home-assistant",
            None,
            &guests,
            TargetResolveOptions {
                kind: Some(GuestKind::Qemu),
                ..Default::default()
            },
        )
        .unwrap_err();
        assert!(matches!(err, PvectlError::NotFound { .. }));
        assert!(err.to_string().contains("(vm)"));

        // Combined kind + running_only + fuzzy
        let resolved = resolve_target_with(
            "home_assistant",
            None,
            &guests,
            TargetResolveOptions {
                running_only: true,
                fuzzy: true,
                kind: Some(GuestKind::Lxc),
            },
        )
        .unwrap();
        assert_eq!(resolved.vmid, 102);
        assert_eq!(resolved.node, "pve04");
    }

    #[test]
    fn test_merge_cluster_statuses_clustered_and_standalone() {
        let degraded = ClusterStatus {
            cluster_name: Some("homelab".to_string()),
            clustered: true,
            quorate: Some(false),
            version: Some(5),
            nodes_total: 3,
            nodes_online: 1,
            total_votes: 3,
            online_votes: 1,
            members: vec![],
        };
        let healthy = ClusterStatus {
            cluster_name: Some("homelab".to_string()),
            clustered: true,
            quorate: Some(true),
            version: Some(5),
            nodes_total: 3,
            nodes_online: 3,
            total_votes: 3,
            online_votes: 3,
            members: vec![],
        };
        let picked = merge_cluster_statuses(vec![degraded, healthy]);
        assert_eq!(picked.quorate, Some(true));
        assert_eq!(picked.nodes_online, 3);

        let solo_a = ClusterStatus {
            cluster_name: None,
            clustered: false,
            quorate: None,
            version: None,
            nodes_total: 1,
            nodes_online: 1,
            total_votes: 1,
            online_votes: 1,
            members: vec![ClusterMember {
                name: "pve04".to_string(),
                nodeid: None,
                ip: Some("192.0.2.14".to_string()),
                online: true,
                local: true,
                votes: 1,
            }],
        };
        let solo_b = ClusterStatus {
            cluster_name: None,
            clustered: false,
            quorate: None,
            version: None,
            nodes_total: 1,
            nodes_online: 0,
            total_votes: 1,
            online_votes: 0,
            members: vec![ClusterMember {
                name: "pve03".to_string(),
                nodeid: None,
                ip: Some("192.0.2.13".to_string()),
                online: false,
                local: false,
                votes: 1,
            }],
        };
        let merged = merge_cluster_statuses(vec![solo_a, solo_b]);
        assert!(!merged.clustered);
        assert_eq!(merged.nodes_total, 2);
        assert_eq!(merged.nodes_online, 1);
        assert_eq!(merged.total_votes, 2);
        assert_eq!(merged.online_votes, 1);
        assert_eq!(
            merged
                .members
                .iter()
                .map(|m| m.name.as_str())
                .collect::<Vec<_>>(),
            vec!["pve03", "pve04"]
        );
    }
}
