pub mod client;
pub mod models;

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use directories::ProjectDirs;
use futures::future::join_all;
use serde::{Deserialize, Serialize};
use tokio::sync::Semaphore;

use crate::config::{resolve_alias, resolve_node_token, select_nodes, NodeConfig, ResolvedConfig};
use crate::error::{PvectlError, Result};
use client::ProxmoxClient;
use models::{ClusterMember, ClusterStatus, GuestInfo, GuestKind, GuestSummary, NodeInfo};

static CACHE_TMP_SEQ: AtomicU64 = AtomicU64::new(0);

#[derive(Debug, Serialize, Deserialize)]
struct GuestCacheFile {
    fetched_at_unix_secs: u64,
    guests: Vec<GuestInfo>,
}

/// Return the directory used for short-TTL guest metadata cache files.
pub fn guest_cache_dir() -> PathBuf {
    if let Ok(xdg) = std::env::var("XDG_CACHE_HOME") {
        if !xdg.trim().is_empty() {
            return PathBuf::from(xdg).join("pvectl");
        }
    }
    if let Some(dirs) = ProjectDirs::from("", "", "pvectl") {
        return dirs.cache_dir().to_path_buf();
    }
    let user: String = std::env::var("USER")
        .ok()
        .map(|u| {
            u.chars()
                .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'))
                .take(24)
                .collect::<String>()
        })
        .filter(|u| !u.is_empty())
        .unwrap_or_else(|| "user".to_string());
    std::env::temp_dir().join(format!("pvectl-cache-{user}"))
}

fn guest_cache_key_hash(node: &NodeConfig, kind: GuestKind) -> u64 {
    let mut hash: u64 = 0xcbf29ce484222325;
    for part in [
        node.name.as_bytes(),
        b"\0",
        node.api_url.as_bytes(),
        b"\0",
        kind.api_segment().as_bytes(),
    ] {
        for &b in part {
            hash ^= b as u64;
            hash = hash.wrapping_mul(0x100000001b3);
        }
    }
    hash
}

fn guest_cache_file_path(dir: &Path, node: &NodeConfig, kind: GuestKind) -> PathBuf {
    dir.join(format!(
        "guests-{:016x}.json",
        guest_cache_key_hash(node, kind)
    ))
}

fn now_unix_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn read_guest_cache(
    dir: &Path,
    node: &NodeConfig,
    kind: GuestKind,
    ttl_secs: u64,
) -> Option<Vec<GuestInfo>> {
    if ttl_secs == 0 {
        return None;
    }
    let path = guest_cache_file_path(dir, node, kind);
    let raw = std::fs::read_to_string(&path).ok()?;
    let parsed: GuestCacheFile = serde_json::from_str(&raw).ok()?;
    let now = now_unix_secs();
    if parsed.fetched_at_unix_secs > now || now - parsed.fetched_at_unix_secs > ttl_secs {
        return None;
    }
    Some(parsed.guests)
}

fn write_guest_cache(dir: &Path, node: &NodeConfig, kind: GuestKind, guests: &[GuestInfo]) {
    if std::fs::create_dir_all(dir).is_err() {
        return;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(dir, std::fs::Permissions::from_mode(0o700));
    }
    let payload = GuestCacheFile {
        fetched_at_unix_secs: now_unix_secs(),
        guests: guests.to_vec(),
    };
    let Ok(bytes) = serde_json::to_vec(&payload) else {
        return;
    };
    let path = guest_cache_file_path(dir, node, kind);
    let seq = CACHE_TMP_SEQ.fetch_add(1, Ordering::Relaxed);
    let tmp = dir.join(format!(
        "guests-{:016x}.{}.{}.tmp",
        guest_cache_key_hash(node, kind),
        std::process::id(),
        seq
    ));
    if std::fs::write(&tmp, &bytes).is_err() {
        let _ = std::fs::remove_file(&tmp);
        return;
    }
    #[cfg(windows)]
    if path.exists() {
        let _ = std::fs::remove_file(&path);
    }
    if std::fs::rename(&tmp, &path).is_err() {
        let _ = std::fs::remove_file(&tmp);
    }
}

/// Best-effort removal of cached guest metadata files for `node` in `dir`.
pub fn invalidate_guest_cache_in(dir: &Path, node: &NodeConfig) {
    for kind in [GuestKind::Lxc, GuestKind::Qemu] {
        let _ = std::fs::remove_file(guest_cache_file_path(dir, node, kind));
    }
}

/// Best-effort removal of cached guest metadata files for `node` in the default cache directory.
pub fn invalidate_guest_cache(node: &NodeConfig) {
    invalidate_guest_cache_in(&guest_cache_dir(), node);
}

pub(crate) fn summaries_to_guest_info(
    node_name: &str,
    kind: GuestKind,
    items: Vec<GuestSummary>,
) -> Vec<GuestInfo> {
    let prefix = match kind {
        GuestKind::Lxc => "ct",
        GuestKind::Qemu => "vm",
    };
    items
        .into_iter()
        .map(|item| GuestInfo {
            node: node_name.to_string(),
            vmid: item.vmid,
            name: item
                .name
                .unwrap_or_else(|| format!("{prefix}-{}", item.vmid)),
            kind,
            status: item.status,
            cpus: item.cpus,
            mem: item.mem,
            maxmem: item.maxmem,
            uptime: item.uptime,
        })
        .collect()
}

/// Zero-API guest fast-path when an explicit or aliased node, numeric `<vmid>`, and known
/// `GuestKind` are available.
pub fn try_fast_path_guest<'a>(
    cfg: &'a ResolvedConfig,
    effective_node: Option<&str>,
    effective_target: &str,
    kind: GuestKind,
) -> Result<Option<(GuestInfo, &'a NodeConfig)>> {
    let Some(node_name) = effective_node else {
        return Ok(None);
    };
    let Ok(vmid) = effective_target.trim().parse::<u64>() else {
        return Ok(None);
    };
    let node_cfg = cfg
        .nodes
        .iter()
        .find(|n| n.name == node_name)
        .ok_or_else(|| PvectlError::NotFound {
            target: format!("node '{node_name}' in config"),
        })?;
    let prefix = match kind {
        GuestKind::Lxc => "ct",
        GuestKind::Qemu => "vm",
    };
    let guest = GuestInfo {
        node: node_cfg.name.clone(),
        vmid,
        name: format!("{prefix}-{vmid}"),
        kind,
        status: "unknown".to_string(),
        cpus: None,
        mem: None,
        maxmem: None,
        uptime: None,
    };
    Ok(Some((guest, node_cfg)))
}

/// Zero-API LXC fast-path when `--type lxc`, an explicit or aliased node, numeric `<vmid>`,
/// and `!running_only` are all satisfied.
pub fn try_fast_path_lxc<'a>(
    cfg: &'a ResolvedConfig,
    effective_node: Option<&str>,
    effective_target: &str,
    kind: Option<GuestKind>,
    running_only: bool,
) -> Result<Option<(GuestInfo, &'a NodeConfig)>> {
    if kind != Some(GuestKind::Lxc) || running_only {
        return Ok(None);
    }
    try_fast_path_guest(cfg, effective_node, effective_target, GuestKind::Lxc)
}

/// Coordinates concurrent Proxmox VE API queries across standalone or clustered nodes.
pub struct MultiNodeCoordinator {
    semaphore: Arc<Semaphore>,
    timeout_secs: u64,
    global_insecure: bool,
    guest_cache_ttl: u64,
    cache_dir: Option<PathBuf>,
}

impl MultiNodeCoordinator {
    pub fn from_config(cfg: &ResolvedConfig) -> Self {
        Self {
            semaphore: Arc::new(Semaphore::new(cfg.concurrency.max(1))),
            timeout_secs: cfg.timeout_secs,
            global_insecure: cfg.insecure,
            guest_cache_ttl: cfg.guest_cache_ttl,
            cache_dir: None,
        }
    }

    /// Override the directory used for guest metadata caching (primarily for tests).
    pub fn with_cache_dir(mut self, dir: PathBuf) -> Self {
        self.cache_dir = Some(dir);
        self
    }

    fn effective_cache_dir(&self) -> PathBuf {
        self.cache_dir.clone().unwrap_or_else(guest_cache_dir)
    }

    /// Construct a `ProxmoxClient` for `node` using an already-resolved API token.
    pub fn client_for_node_with_token(
        &self,
        node: &NodeConfig,
        token: String,
    ) -> Result<ProxmoxClient> {
        let client = ProxmoxClient::new(
            &node.name,
            &node.api_url,
            node.is_insecure(self.global_insecure),
            self.timeout_secs,
        )?
        .with_api_token(token);
        Ok(client)
    }

    pub fn client_for_node(&self, node: &NodeConfig) -> Result<ProxmoxClient> {
        let token = resolve_node_token(node)?;
        self.client_for_node_with_token(node, token)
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

        let effective_filter = node_filter.or(cfg.default_node.as_deref());
        let mut seen = HashSet::new();
        let mut nodes = Vec::new();
        for list in lists {
            for item in list {
                if effective_filter.is_some_and(|target| item.node != target) {
                    continue;
                }
                if seen.insert(item.node.clone()) {
                    nodes.push(item);
                }
            }
        }
        nodes.sort_by(|a, b| a.node.cmp(&b.node));
        Ok((nodes, warnings))
    }

    async fn fetch_guests_internal(
        &self,
        cfg: &ResolvedConfig,
        node_filter: Option<&str>,
        kind: Option<GuestKind>,
        use_cache: bool,
    ) -> Result<(Vec<GuestInfo>, Vec<String>, bool)> {
        let targets = select_nodes(cfg, node_filter)?;
        let need_lxc = kind != Some(GuestKind::Qemu);
        let need_qemu = kind != Some(GuestKind::Lxc);
        let ttl = self.guest_cache_ttl;
        let cache_dir = self.effective_cache_dir();

        let tasks = targets.into_iter().map(|node_cfg| {
            let sem = Arc::clone(&self.semaphore);
            let node_cfg = node_cfg.clone();
            let cache_dir = cache_dir.clone();
            async move {
                let cached_lxc = if use_cache && need_lxc {
                    read_guest_cache(&cache_dir, &node_cfg, GuestKind::Lxc, ttl)
                } else {
                    None
                };
                let cached_qemu = if use_cache && need_qemu {
                    read_guest_cache(&cache_dir, &node_cfg, GuestKind::Qemu, ttl)
                } else {
                    None
                };

                let fetch_lxc = need_lxc && cached_lxc.is_none();
                let fetch_qemu = need_qemu && cached_qemu.is_none();
                let used_cache = cached_lxc.is_some() || cached_qemu.is_some();

                let mut guests = Vec::new();
                if let Some(list) = cached_lxc {
                    guests.extend(list);
                }
                if let Some(list) = cached_qemu {
                    guests.extend(list);
                }

                if fetch_lxc || fetch_qemu {
                    let _permit = sem
                        .acquire()
                        .await
                        .map_err(|e| PvectlError::Other(e.to_string()))?;
                    let client = self.client_for_node(&node_cfg)?;

                    let (lxc_res, qemu_res) = match (fetch_lxc, fetch_qemu) {
                        (true, true) => {
                            let (l, q) = tokio::join!(
                                client.get_lxc_list(&node_cfg.name),
                                client.get_qemu_list(&node_cfg.name)
                            );
                            (Some(l), Some(q))
                        }
                        (true, false) => (Some(client.get_lxc_list(&node_cfg.name).await), None),
                        (false, true) => (None, Some(client.get_qemu_list(&node_cfg.name).await)),
                        (false, false) => (None, None),
                    };

                    if let Some(res) = lxc_res {
                        let items = summaries_to_guest_info(&node_cfg.name, GuestKind::Lxc, res?);
                        if ttl > 0 {
                            write_guest_cache(&cache_dir, &node_cfg, GuestKind::Lxc, &items);
                        }
                        guests.extend(items);
                    }
                    if let Some(res) = qemu_res {
                        let items = summaries_to_guest_info(&node_cfg.name, GuestKind::Qemu, res?);
                        if ttl > 0 {
                            write_guest_cache(&cache_dir, &node_cfg, GuestKind::Qemu, &items);
                        }
                        guests.extend(items);
                    }
                }

                Ok::<(Vec<GuestInfo>, bool), PvectlError>((guests, used_cache))
            }
        });

        let results = join_all(tasks).await;
        let mut seen: HashSet<(String, u64)> = HashSet::new();
        let mut guests = Vec::new();
        let mut errors = Vec::new();
        let mut any_from_cache = false;

        for res in results {
            match res {
                Ok((list, used_cache)) => {
                    any_from_cache |= used_cache;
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
        Ok((guests, warnings, any_from_cache))
    }

    /// Fetch all LXC and QEMU guests across configured nodes concurrently (live API, write-through cache).
    pub async fn list_guests(
        &self,
        cfg: &ResolvedConfig,
        node_filter: Option<&str>,
    ) -> Result<(Vec<GuestInfo>, Vec<String>)> {
        let (guests, warnings, _) = self
            .fetch_guests_internal(cfg, node_filter, None, false)
            .await?;
        Ok((guests, warnings))
    }

    /// Fetch guests filtered by optional `GuestKind` from live API (write-through cache).
    pub async fn list_guests_by_kind(
        &self,
        cfg: &ResolvedConfig,
        node_filter: Option<&str>,
        kind: Option<GuestKind>,
    ) -> Result<(Vec<GuestInfo>, Vec<String>)> {
        let (guests, warnings, _) = self
            .fetch_guests_internal(cfg, node_filter, kind, false)
            .await?;
        Ok((guests, warnings))
    }

    /// Fetch guests filtered by optional `GuestKind`, reading from short-TTL local cache when fresh.
    pub async fn list_guests_cached(
        &self,
        cfg: &ResolvedConfig,
        node_filter: Option<&str>,
        kind: Option<GuestKind>,
    ) -> Result<(Vec<GuestInfo>, Vec<String>, bool)> {
        self.fetch_guests_internal(cfg, node_filter, kind, true)
            .await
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
        let (guests, _, from_cache) = self
            .list_guests_cached(cfg, effective_node, opts.kind)
            .await?;
        let guest = match resolve_target_with(effective_target, effective_node, &guests, opts) {
            Ok(g) => g,
            Err(PvectlError::NotFound { .. }) if from_cache => {
                let (fresh_guests, _) = self
                    .list_guests_by_kind(cfg, effective_node, opts.kind)
                    .await?;
                resolve_target_with(effective_target, effective_node, &fresh_guests, opts)?
            }
            Err(err) => return Err(err),
        };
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

    fn test_resolved_cfg(node_name: &str, api_url: &str, ttl: u64) -> ResolvedConfig {
        ResolvedConfig {
            output: crate::config::OutputFormat::Json,
            concurrency: 4,
            timeout_secs: 5,
            insecure: true,
            logs_since: crate::config::DEFAULT_LOGS_SINCE.to_string(),
            ssh_control_master: crate::config::DEFAULT_SSH_CONTROL_MASTER,
            ssh_control_persist: crate::config::DEFAULT_SSH_CONTROL_PERSIST_SECS,
            guest_cache_ttl: ttl,
            default_node: None,
            default_token_id: None,
            lxc_defaults: crate::config::ResolvedLxcDefaults::default(),
            nodes: vec![NodeConfig {
                name: node_name.to_string(),
                api_url: api_url.to_string(),
                ssh_host: Some(node_name.to_string()),
                token_id: None,
                token_env: Some("PVECTL_PVE_MOD_TEST_TOK".to_string()),
                token_cmd: None,
                keyring_user: None,
                mac: None,
                broadcast: None,
                wol_relay: None,
                insecure: Some(true),
            }],
            aliases: Default::default(),
            loaded_paths: vec![],
        }
    }

    #[test]
    fn test_try_fast_path_lxc() {
        let cfg = test_resolved_cfg("pve04", "https://192.0.2.10:8006", 0);

        let hit = try_fast_path_lxc(&cfg, Some("pve04"), " 101 ", Some(GuestKind::Lxc), false)
            .unwrap()
            .expect("expected fast-path hit");
        assert_eq!(hit.0.node, "pve04");
        assert_eq!(hit.0.vmid, 101);
        assert_eq!(hit.0.name, "ct-101");
        assert_eq!(hit.0.kind, GuestKind::Lxc);
        assert_eq!(hit.1.name, "pve04");

        // Misses fall back to discovery
        assert!(
            try_fast_path_lxc(&cfg, None, "101", Some(GuestKind::Lxc), false)
                .unwrap()
                .is_none()
        );
        assert!(
            try_fast_path_lxc(&cfg, Some("pve04"), "caddy", Some(GuestKind::Lxc), false)
                .unwrap()
                .is_none()
        );
        assert!(
            try_fast_path_lxc(&cfg, Some("pve04"), "101", Some(GuestKind::Qemu), false)
                .unwrap()
                .is_none()
        );
        assert!(try_fast_path_lxc(&cfg, Some("pve04"), "101", None, false)
            .unwrap()
            .is_none());
        assert!(
            try_fast_path_lxc(&cfg, Some("pve04"), "101", Some(GuestKind::Lxc), true)
                .unwrap()
                .is_none()
        );

        // Unknown node errors cleanly
        let err = try_fast_path_lxc(&cfg, Some("missing"), "101", Some(GuestKind::Lxc), false)
            .unwrap_err();
        assert!(matches!(err, PvectlError::NotFound { .. }));
    }

    #[test]
    fn test_try_fast_path_guest() {
        let cfg = test_resolved_cfg("pve04", "https://192.0.2.10:8006", 0);

        for (kind, target, vmid, expected_name) in [
            (GuestKind::Lxc, " 101 ", 101, "ct-101"),
            (GuestKind::Qemu, "201", 201, "vm-201"),
        ] {
            let (guest, node) = try_fast_path_guest(&cfg, Some("pve04"), target, kind)
                .unwrap()
                .expect("expected fast-path hit");
            assert_eq!(guest.node, "pve04");
            assert_eq!(guest.vmid, vmid);
            assert_eq!(guest.name, expected_name);
            assert_eq!(guest.kind, kind);
            assert_eq!(guest.status, "unknown");
            assert_eq!(node.name, "pve04");
        }

        assert!(try_fast_path_guest(&cfg, None, "101", GuestKind::Lxc)
            .unwrap()
            .is_none());
        assert!(
            try_fast_path_guest(&cfg, Some("pve04"), "caddy", GuestKind::Qemu)
                .unwrap()
                .is_none()
        );

        let err = try_fast_path_guest(&cfg, Some("missing"), "101", GuestKind::Qemu).unwrap_err();
        assert!(matches!(err, PvectlError::NotFound { .. }));
    }

    #[tokio::test]
    async fn test_guest_metadata_cache_hit_kind_filter_miss_retry_and_invalidation() {
        use serde_json::json;
        use wiremock::matchers::{method, path};
        use wiremock::{Mock, MockServer, ResponseTemplate};

        let env_name = "PVECTL_TEST_PVE_CACHE_TOK";
        std::env::set_var(env_name, "root@pam!pvectl=secret");

        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/api2/json/nodes/pve04/lxc"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "data": [{ "vmid": 101, "name": "caddy", "status": "running" }]
            })))
            .expect(1)
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/api2/json/nodes/pve04/qemu"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "data": [{ "vmid": 201, "name": "omv", "status": "running" }]
            })))
            .expect(0)
            .mount(&server)
            .await;

        let dir = tempfile::tempdir().unwrap();
        let mut cfg = test_resolved_cfg("pve04", &server.uri(), 30);
        cfg.nodes[0].token_env = Some(env_name.to_string());

        let coord =
            MultiNodeCoordinator::from_config(&cfg).with_cache_dir(dir.path().to_path_buf());

        // 1. First cached LXC query fetches /lxc once and skips /qemu
        let (first, _, from_cache_1) = coord
            .list_guests_cached(&cfg, Some("pve04"), Some(GuestKind::Lxc))
            .await
            .unwrap();
        assert!(!from_cache_1);
        assert_eq!(first.len(), 1);
        assert_eq!(first[0].name, "caddy");

        // 2. Second cached LXC query hits cache with zero HTTP calls (even without API token!)
        let mut no_tok_cfg = cfg.clone();
        no_tok_cfg.nodes[0].token_env = Some("PVECTL_UNSET_CACHE_HIT_TOK".to_string());
        let coord_no_tok =
            MultiNodeCoordinator::from_config(&no_tok_cfg).with_cache_dir(dir.path().to_path_buf());
        let (second, _, from_cache_2) = coord_no_tok
            .list_guests_cached(&no_tok_cfg, Some("pve04"), Some(GuestKind::Lxc))
            .await
            .unwrap();
        assert!(from_cache_2);
        assert_eq!(second.len(), 1);
        assert_eq!(second[0].vmid, 101);

        // Verify wiremock expect(1) on /lxc and expect(0) on /qemu
        drop(server);

        // 3. TTL=0 bypasses cache and hits live API; resolve_guest_with retries on stale cache miss;
        //    invalidate_guest_cache_in clears cached files.
        let srv2 = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/api2/json/nodes/pve04/lxc"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "data": [{ "vmid": 101, "name": "caddy", "status": "running" }]
            })))
            .up_to_n_times(1)
            .mount(&srv2)
            .await;
        Mock::given(method("GET"))
            .and(path("/api2/json/nodes/pve04/lxc"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "data": [
                    { "vmid": 101, "name": "caddy", "status": "running" },
                    { "vmid": 102, "name": "new-ct", "status": "running" }
                ]
            })))
            .mount(&srv2)
            .await;

        let dir2 = tempfile::tempdir().unwrap();
        let mut cfg2 = test_resolved_cfg("pve04", &srv2.uri(), 30);
        cfg2.nodes[0].token_env = Some(env_name.to_string());
        let coord2 =
            MultiNodeCoordinator::from_config(&cfg2).with_cache_dir(dir2.path().to_path_buf());

        // Populate stale cache (only 101)
        let _ = coord2
            .list_guests_cached(&cfg2, Some("pve04"), Some(GuestKind::Lxc))
            .await
            .unwrap();

        // Resolving 102 hits stale cache -> NotFound -> refreshes live API -> finds 102
        let (found, _, _) = coord2
            .resolve_guest_with(
                &cfg2,
                "new-ct",
                Some("pve04"),
                TargetResolveOptions {
                    kind: Some(GuestKind::Lxc),
                    ..Default::default()
                },
            )
            .await
            .unwrap();
        assert_eq!(found.vmid, 102);

        // Invalidate cache and verify next cached call goes to live API (from_cache == false)
        invalidate_guest_cache_in(dir2.path(), &cfg2.nodes[0]);
        let (after_inv, _, from_cache_after_inv) = coord2
            .list_guests_cached(&cfg2, Some("pve04"), Some(GuestKind::Lxc))
            .await
            .unwrap();
        assert!(!from_cache_after_inv);
        assert_eq!(after_inv.len(), 2);

        // TTL = 0 bypasses cache even though cache files exist on disk
        let mut zero_cfg = cfg2.clone();
        zero_cfg.guest_cache_ttl = 0;
        let coord_zero =
            MultiNodeCoordinator::from_config(&zero_cfg).with_cache_dir(dir2.path().to_path_buf());
        let (_, _, from_cache_zero) = coord_zero
            .list_guests_cached(&zero_cfg, Some("pve04"), Some(GuestKind::Lxc))
            .await
            .unwrap();
        assert!(!from_cache_zero);
    }
}
