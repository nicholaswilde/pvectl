pub mod client;
pub mod models;

use std::collections::{HashMap, HashSet};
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
        let mut succeeded = 0usize;
        let mut items = Vec::new();
        let mut errors = Vec::new();
        for res in results {
            match res {
                Ok(v) => {
                    succeeded += 1;
                    items.push(v);
                }
                Err(e) => errors.push(e),
            }
        }
        if succeeded == 0 && !errors.is_empty() {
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
        let mut succeeded = 0usize;
        let mut seen: HashSet<(String, u64)> = HashSet::new();
        let mut guests = Vec::new();
        let mut errors = Vec::new();
        let mut any_from_cache = false;

        for res in results {
            match res {
                Ok((list, used_cache)) => {
                    succeeded += 1;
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

        if succeeded == 0 && !errors.is_empty() {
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
        let (statuses, mut warnings) = self
            .query_nodes_with(cfg, node_filter, |client, _| async move {
                let entries = client.get_cluster_status().await?;
                Ok(ClusterStatus::from_entries(&entries))
            })
            .await?;

        let (merged, omit_warnings) = merge_cluster_statuses_with_warnings(statuses);
        warnings.extend(omit_warnings);
        Ok((merged, warnings))
    }

    async fn run_targets_with_failover<T, F, Fut>(
        &self,
        targets: &[&NodeConfig],
        mut warnings: Vec<String>,
        mut op: F,
    ) -> Result<(T, NodeConfig, ProxmoxClient, Vec<String>)>
    where
        F: FnMut(ProxmoxClient, NodeConfig) -> Fut,
        Fut: std::future::Future<Output = Result<T>>,
    {
        let total = targets.len();
        let mut last_err: Option<PvectlError> = None;

        for (idx, &node_cfg) in targets.iter().enumerate() {
            let client = self.client_for_node(node_cfg)?;
            match op(client.clone(), node_cfg.clone()).await {
                Ok(val) => return Ok((val, node_cfg.clone(), client, warnings)),
                Err(err) if idx + 1 < total && is_failover_error(&err) => {
                    warnings.push(err.to_string());
                    last_err = Some(err);
                }
                Err(err) => return Err(err),
            }
        }

        Err(last_err.unwrap_or_else(|| PvectlError::Other("no target nodes available".to_string())))
    }

    /// Execute an operation sequentially across selected nodes, failing over only on reachability errors.
    ///
    /// When `node_filter` (or `cfg.default_node`) pins a single node, no failover occurs.
    pub async fn run_with_failover<T, F, Fut>(
        &self,
        cfg: &ResolvedConfig,
        node_filter: Option<&str>,
        op: F,
    ) -> Result<(T, NodeConfig, ProxmoxClient, Vec<String>)>
    where
        F: FnMut(ProxmoxClient, NodeConfig) -> Fut,
        Fut: std::future::Future<Output = Result<T>>,
    {
        let targets = select_nodes(cfg, node_filter)?;
        self.run_targets_with_failover(&targets, Vec::new(), op)
            .await
    }

    /// Execute a mutating cluster-scoped operation with cluster-boundary-safe failover.
    ///
    /// Single-node configs and explicit `-n/--node` pins run directly without `/cluster/status` probes.
    /// Unpinned multi-node configs fail over only when every configured node is a verified member of
    /// the same Proxmox cluster; otherwise an `InvalidInput` error is returned.
    pub async fn run_write_with_failover<T, F, Fut>(
        &self,
        cfg: &ResolvedConfig,
        node_filter: Option<&str>,
        op: F,
    ) -> Result<(T, NodeConfig, ProxmoxClient, Vec<String>)>
    where
        F: FnMut(ProxmoxClient, NodeConfig) -> Fut,
        Fut: std::future::Future<Output = Result<T>>,
    {
        let targets = select_nodes(cfg, node_filter)?;
        if targets.len() == 1 {
            return self
                .run_targets_with_failover(&targets, Vec::new(), op)
                .await;
        }

        let (clusters, warnings) = self.discover_clusters(cfg).await?;
        if clusters.len() != 1 {
            let labels: Vec<&str> = clusters.iter().map(|c| c.label.as_str()).collect();
            return Err(PvectlError::InvalidInput(format!(
                "multiple independent clusters or standalone nodes configured ({}); specify -n/--node for mutating cluster operations",
                labels.join(", ")
            )));
        }

        let cluster = &clusters[0];
        if !cluster.clustered {
            return Err(PvectlError::InvalidInput(format!(
                "cannot safely run unpinned mutating cluster operation without verified single-cluster membership (reachable target '{}'); specify -n/--node",
                cluster.label
            )));
        }

        let outside: Vec<&str> = targets
            .iter()
            .map(|n| n.name.as_str())
            .filter(|name| !cluster.members.iter().any(|m| m == name))
            .collect();
        if !outside.is_empty() {
            return Err(PvectlError::InvalidInput(format!(
                "configured node(s) {} do not belong to cluster '{}'; specify -n/--node for mutating cluster operations",
                outside.join(", "),
                cluster.label
            )));
        }

        let cluster_refs: Vec<&NodeConfig> = cluster.nodes.iter().collect();
        self.run_targets_with_failover(&cluster_refs, warnings, op)
            .await
    }

    /// Discover independent clusters and standalone nodes across all configured nodes.
    ///
    /// Nodes belonging to the same Proxmox cluster are grouped into one [`ClusterTarget`]
    /// so read-only inventory fanouts query each cluster once (with failover to sibling members).
    pub async fn discover_clusters(
        &self,
        cfg: &ResolvedConfig,
    ) -> Result<(Vec<ClusterTarget>, Vec<String>)> {
        let targets = select_nodes(cfg, None)?;
        let node_list: Vec<NodeConfig> = targets.into_iter().cloned().collect();
        let tasks = node_list.iter().map(|node_cfg| {
            let sem = Arc::clone(&self.semaphore);
            let node_cfg = node_cfg.clone();
            async move {
                let _permit = sem
                    .acquire()
                    .await
                    .map_err(|e| PvectlError::Other(e.to_string()))?;
                let client = self.client_for_node(&node_cfg)?;
                client.get_cluster_status().await
            }
        });

        let results = join_all(tasks).await;
        let mut succeeded = 0usize;
        let mut clusters: Vec<ClusterTarget> = Vec::new();
        let mut key_to_idx: HashMap<String, usize> = HashMap::new();
        let mut warnings = Vec::new();
        let mut errors = Vec::new();

        for (node_cfg, res) in node_list.into_iter().zip(results) {
            match res {
                Ok(entries) => {
                    succeeded += 1;
                    let status = ClusterStatus::from_entries(&entries);
                    let (label, key, clustered, members) = if status.clustered {
                        let label = status
                            .cluster_name
                            .as_deref()
                            .map(str::trim)
                            .filter(|s| !s.is_empty())
                            .unwrap_or(&node_cfg.name)
                            .to_string();
                        let mut members: Vec<String> =
                            status.members.iter().map(|m| m.name.clone()).collect();
                        members.sort();
                        members.dedup();
                        let key = format!("cluster:{label}:{}", members.join(","));
                        (label, key, true, members)
                    } else {
                        let label = node_cfg.name.clone();
                        let key = format!("node:{label}");
                        (label, key, false, vec![node_cfg.name.clone()])
                    };

                    if let Some(&idx) = key_to_idx.get(&key) {
                        clusters[idx].nodes.push(node_cfg);
                    } else {
                        let idx = clusters.len();
                        key_to_idx.insert(key.clone(), idx);
                        clusters.push(ClusterTarget {
                            label,
                            key,
                            clustered,
                            members,
                            nodes: vec![node_cfg],
                        });
                    }
                }
                Err(err) if is_failover_error(&err) => {
                    warnings.push(err.to_string());
                    errors.push(err);
                }
                Err(_) => {
                    succeeded += 1;
                    // Non-reachability errors (e.g. narrow token lacking /cluster/status permission)
                    // fall back to treating the node as a singleton target so the requested endpoint
                    // is still attempted.
                    let label = node_cfg.name.clone();
                    let key = format!("node:{label}");
                    if let Some(&idx) = key_to_idx.get(&key) {
                        clusters[idx].nodes.push(node_cfg);
                    } else {
                        let idx = clusters.len();
                        key_to_idx.insert(key.clone(), idx);
                        clusters.push(ClusterTarget {
                            label,
                            key,
                            clustered: false,
                            members: vec![node_cfg.name.clone()],
                            nodes: vec![node_cfg],
                        });
                    }
                }
            }
        }

        if succeeded == 0 && !errors.is_empty() {
            return Err(errors.remove(0));
        }
        Ok((clusters, warnings))
    }

    /// Execute a read-only operation once per discovered cluster or standalone node concurrently,
    /// with sequential intra-cluster failover on reachability errors.
    pub async fn fanout_clusters<T, F, Fut>(
        &self,
        cfg: &ResolvedConfig,
        op: F,
    ) -> Result<(Vec<(ClusterTarget, T)>, Vec<String>)>
    where
        F: Fn(ProxmoxClient, NodeConfig) -> Fut,
        Fut: std::future::Future<Output = Result<T>>,
    {
        let (clusters, mut warnings) = self.discover_clusters(cfg).await?;
        let tasks = clusters.into_iter().map(|cluster| {
            let sem = Arc::clone(&self.semaphore);
            let op = &op;
            async move {
                let _permit = sem
                    .acquire()
                    .await
                    .map_err(|e| (PvectlError::Other(e.to_string()), Vec::new()))?;
                let total = cluster.nodes.len();
                let mut local_warnings = Vec::new();
                let mut last_err: Option<PvectlError> = None;

                for (idx, node_cfg) in cluster.nodes.iter().enumerate() {
                    let client = match self.client_for_node(node_cfg) {
                        Ok(c) => c,
                        Err(err) => return Err((err, local_warnings)),
                    };
                    match op(client, node_cfg.clone()).await {
                        Ok(val) => return Ok(((cluster, val), local_warnings)),
                        Err(err) if idx + 1 < total && is_failover_error(&err) => {
                            local_warnings.push(err.to_string());
                            last_err = Some(err);
                        }
                        Err(err) => return Err((err, local_warnings)),
                    }
                }

                Err((
                    last_err.unwrap_or_else(|| {
                        PvectlError::Other(format!("cluster '{}' has no nodes", cluster.label))
                    }),
                    local_warnings,
                ))
            }
        });

        let results = join_all(tasks).await;
        let mut succeeded = 0usize;
        let mut items = Vec::new();
        let mut errors = Vec::new();

        for res in results {
            match res {
                Ok((pair, local_warnings)) => {
                    succeeded += 1;
                    warnings.extend(local_warnings);
                    items.push(pair);
                }
                Err((err, local_warnings)) => {
                    warnings.extend(local_warnings);
                    errors.push(err);
                }
            }
        }

        if succeeded == 0 && !errors.is_empty() {
            return Err(errors.remove(0));
        }
        warnings.extend(errors.into_iter().map(|e| e.to_string()));
        Ok((items, warnings))
    }
}

/// Logical Proxmox cluster or standalone node discovered from `/cluster/status`.
#[derive(Debug, Clone)]
pub struct ClusterTarget {
    pub label: String,
    pub key: String,
    pub clustered: bool,
    pub members: Vec<String>,
    pub nodes: Vec<NodeConfig>,
}

/// Return `true` when an error indicates a node is unreachable or transiently unavailable
/// and a cluster-scoped operation should fail over to another configured node.
pub(crate) fn is_failover_error(err: &PvectlError) -> bool {
    match err {
        PvectlError::Network { .. } | PvectlError::Timeout { .. } => true,
        PvectlError::Api { status, .. } => matches!(*status, 502 | 503 | 504 | 595 | 596),
        _ => false,
    }
}

fn is_same_cluster(best: &ClusterStatus, other: &ClusterStatus) -> bool {
    if !other.clustered {
        return false;
    }
    let b_name = best
        .cluster_name
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());
    let o_name = other
        .cluster_name
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());
    let shares_member = !best.members.is_empty()
        && !other.members.is_empty()
        && best
            .members
            .iter()
            .any(|bm| other.members.iter().any(|om| om.name == bm.name));
    match (b_name, o_name) {
        (Some(a), Some(b)) if a != b => false,
        (Some(_), Some(_)) => best.members.is_empty() || other.members.is_empty() || shares_member,
        _ => (best.members.is_empty() && other.members.is_empty()) || shares_member,
    }
}

/// Select the authoritative clustered status or merge standalone node statuses,
/// returning warnings when standalone nodes or additional clusters are omitted.
pub fn merge_cluster_statuses_with_warnings(
    statuses: Vec<ClusterStatus>,
) -> (ClusterStatus, Vec<String>) {
    if let Some(best_clustered) = statuses
        .iter()
        .filter(|s| s.clustered)
        .max_by_key(|s| (s.quorate == Some(true), s.nodes_online, s.total_votes))
        .cloned()
    {
        let selected_label = best_clustered
            .cluster_name
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .unwrap_or("cluster");
        let best_member_names: HashSet<&str> = best_clustered
            .members
            .iter()
            .map(|m| m.name.as_str())
            .collect();

        let mut omitted_clusters: Vec<String> = Vec::new();
        let mut omitted_standalone: Vec<String> = Vec::new();

        for status in &statuses {
            if is_same_cluster(&best_clustered, status) {
                continue;
            }
            if status.clustered {
                let name = status
                    .cluster_name
                    .as_deref()
                    .map(str::trim)
                    .filter(|s| !s.is_empty());
                let mut member_names: Vec<&str> =
                    status.members.iter().map(|m| m.name.as_str()).collect();
                member_names.sort();
                member_names.dedup();
                let label = match name {
                    Some(n) if n == selected_label && !member_names.is_empty() => {
                        format!("{n} ({})", member_names.join(","))
                    }
                    Some(n) => n.to_string(),
                    None if !member_names.is_empty() => member_names.join(","),
                    None => "cluster".to_string(),
                };
                omitted_clusters.push(label);
            } else if status.members.is_empty() {
                omitted_standalone.push("standalone".to_string());
            } else {
                for m in &status.members {
                    if !best_member_names.contains(m.name.as_str()) {
                        omitted_standalone.push(m.name.clone());
                    }
                }
            }
        }

        omitted_clusters.sort();
        omitted_clusters.dedup();
        omitted_standalone.sort();
        omitted_standalone.dedup();

        let mut warnings = Vec::new();
        if !omitted_clusters.is_empty() || !omitted_standalone.is_empty() {
            let mut parts = Vec::new();
            if !omitted_clusters.is_empty() {
                parts.push(format!("cluster(s): {}", omitted_clusters.join(", ")));
            }
            if !omitted_standalone.is_empty() {
                parts.push(format!(
                    "standalone node(s): {}",
                    omitted_standalone.join(", ")
                ));
            }
            warnings.push(format!(
                "cluster status showing '{selected_label}' only; omitted {} (use --all to view all clusters/nodes or -n/--node <NODE> to inspect individually)",
                parts.join(" and ")
            ));
        }

        return (best_clustered, warnings);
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

    (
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
        },
        Vec::new(),
    )
}

/// Select the authoritative clustered status or merge standalone node statuses.
pub fn merge_cluster_statuses(statuses: Vec<ClusterStatus>) -> ClusterStatus {
    merge_cluster_statuses_with_warnings(statuses).0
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

    #[test]
    fn test_merge_cluster_statuses_with_warnings() {
        let member = |name: &str, online: bool| ClusterMember {
            name: name.to_string(),
            nodeid: None,
            ip: None,
            online,
            local: false,
            votes: 1,
        };
        let pxe01_degraded = ClusterStatus {
            cluster_name: Some("pxe01".to_string()),
            clustered: true,
            quorate: Some(false),
            version: Some(5),
            nodes_total: 2,
            nodes_online: 1,
            total_votes: 2,
            online_votes: 1,
            members: vec![member("pve01", true), member("pve03", false)],
        };
        let pxe01_healthy = ClusterStatus {
            cluster_name: Some("pxe01".to_string()),
            clustered: true,
            quorate: Some(true),
            version: Some(5),
            nodes_total: 2,
            nodes_online: 2,
            total_votes: 2,
            online_votes: 2,
            members: vec![member("pve01", true), member("pve03", true)],
        };
        let pxe02 = ClusterStatus {
            cluster_name: Some("pxe02".to_string()),
            clustered: true,
            quorate: Some(true),
            version: Some(3),
            nodes_total: 1,
            nodes_online: 1,
            total_votes: 1,
            online_votes: 1,
            members: vec![member("pve05", true)],
        };
        let solo_pve04 = ClusterStatus {
            cluster_name: None,
            clustered: false,
            quorate: None,
            version: None,
            nodes_total: 1,
            nodes_online: 1,
            total_votes: 1,
            online_votes: 1,
            members: vec![member("pve04", true)],
        };
        let solo_pve06 = ClusterStatus {
            cluster_name: None,
            clustered: false,
            quorate: None,
            version: None,
            nodes_total: 1,
            nodes_online: 1,
            total_votes: 1,
            online_votes: 1,
            members: vec![member("pve06", true)],
        };

        // Same cluster (degraded + healthy) -> no warnings.
        let (same, same_warn) =
            merge_cluster_statuses_with_warnings(vec![pxe01_degraded, pxe01_healthy.clone()]);
        assert_eq!(same.cluster_name.as_deref(), Some("pxe01"));
        assert_eq!(same.quorate, Some(true));
        assert!(same_warn.is_empty());

        // Mixed cluster + standalone -> warning mentions selected cluster and omitted node.
        let (mixed, mixed_warn) =
            merge_cluster_statuses_with_warnings(vec![pxe01_healthy.clone(), solo_pve04.clone()]);
        assert_eq!(mixed.cluster_name.as_deref(), Some("pxe01"));
        assert_eq!(mixed_warn.len(), 1);
        assert!(mixed_warn[0].contains("pxe01"));
        assert!(mixed_warn[0].contains("pve04"));
        assert!(mixed_warn[0].contains("--all"));
        assert!(mixed_warn[0].contains("-n/--node"));
        assert!(!mixed_warn[0].contains("cluster(s):"));

        // Two independent clusters + standalone -> warning mentions omitted cluster and standalone.
        let (multi, multi_warn) =
            merge_cluster_statuses_with_warnings(vec![pxe01_healthy, pxe02, solo_pve04]);
        assert_eq!(multi.cluster_name.as_deref(), Some("pxe01"));
        assert_eq!(multi_warn.len(), 1);
        assert!(multi_warn[0].contains("pxe02"));
        assert!(multi_warn[0].contains("pve04"));
        assert!(multi_warn[0].contains("--all"));
        assert!(multi_warn[0].contains("-n/--node"));

        // All standalone -> no warnings.
        let (all_solo, solo_warn) = merge_cluster_statuses_with_warnings(vec![
            solo_pve06,
            ClusterStatus {
                cluster_name: None,
                clustered: false,
                quorate: None,
                version: None,
                nodes_total: 1,
                nodes_online: 1,
                total_votes: 1,
                online_votes: 1,
                members: vec![member("pve04", true)],
            },
        ]);
        assert!(!all_solo.clustered);
        assert_eq!(all_solo.nodes_total, 2);
        assert!(solo_warn.is_empty());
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

    fn closed_loopback_uri() -> String {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        drop(listener);
        format!("http://{addr}")
    }

    fn multi_node_test_cfg(nodes: Vec<(&str, &str)>, env_name: &str) -> ResolvedConfig {
        let mut cfg = test_resolved_cfg(nodes[0].0, nodes[0].1, 0);
        cfg.nodes = nodes
            .into_iter()
            .map(|(name, uri)| NodeConfig {
                name: name.to_string(),
                api_url: uri.to_string(),
                ssh_host: None,
                token_id: Some("root@pam!test".to_string()),
                token_env: Some(env_name.to_string()),
                token_cmd: None,
                keyring_user: None,
                mac: None,
                broadcast: None,
                wol_relay: None,
                insecure: None,
            })
            .collect();
        cfg
    }

    #[test]
    fn test_is_failover_error_classification() {
        assert!(is_failover_error(&PvectlError::Timeout {
            secs: 5,
            context: "timeout".to_string(),
        }));
        for status in [502, 503, 504, 595, 596] {
            assert!(is_failover_error(&PvectlError::Api {
                node: "pve01".to_string(),
                status,
                message: "unavailable".to_string(),
            }));
        }
        for status in [400, 401, 403, 404, 500, 501] {
            assert!(!is_failover_error(&PvectlError::Api {
                node: "pve01".to_string(),
                status,
                message: "err".to_string(),
            }));
        }
        assert!(!is_failover_error(&PvectlError::Auth {
            node: "pve01".to_string(),
            message: "401".to_string(),
        }));
        assert!(!is_failover_error(&PvectlError::MissingToken {
            node: "pve01".to_string(),
            reason: "unset".to_string(),
        }));
        assert!(!is_failover_error(&PvectlError::InvalidInput(
            "bad".to_string()
        )));
        assert!(!is_failover_error(&PvectlError::NotFound {
            target: "x".to_string(),
        }));
    }

    #[tokio::test]
    async fn test_run_with_failover_behavior() {
        use serde_json::json;
        use std::sync::atomic::{AtomicUsize, Ordering};
        use wiremock::matchers::{method, path};
        use wiremock::{Mock, MockServer, ResponseTemplate};

        let env_name = "PVECTL_TEST_FAILOVER_MOD_TOK";
        unsafe { std::env::set_var(env_name, "secret") };

        let dead_uri = closed_loopback_uri();
        let live = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/api2/json/cluster/options"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "data": { "keyboard": "en-us" }
            })))
            .mount(&live)
            .await;

        let cfg = multi_node_test_cfg(vec![("pve01", &dead_uri), ("pve03", &live.uri())], env_name);
        let coord = MultiNodeCoordinator::from_config(&cfg);

        // Unreachable nodes[0] fails over to nodes[1] with warning.
        let (opts, used, _, warnings) = coord
            .run_with_failover(&cfg, None, |client, _| async move {
                client.get_cluster_options().await
            })
            .await
            .unwrap();
        assert_eq!(used.name, "pve03");
        assert_eq!(opts["keyboard"], "en-us");
        assert_eq!(warnings.len(), 1);
        assert!(warnings[0].contains("pve01"));

        // Pinned node_filter does not fail over.
        let pinned_err = match coord
            .run_with_failover(&cfg, Some("pve01"), |client, _| async move {
                client.get_cluster_options().await
            })
            .await
        {
            Ok(_) => panic!("expected pinned node error"),
            Err(e) => e,
        };
        assert!(matches!(pinned_err, PvectlError::Network { .. }));

        // Non-failover HTTP errors (404, 403, 500) abort immediately without hitting nodes[1].
        for status in [404u16, 403, 500] {
            let first = MockServer::start().await;
            Mock::given(method("GET"))
                .and(path("/api2/json/cluster/options"))
                .respond_with(ResponseTemplate::new(status).set_body_string("err"))
                .mount(&first)
                .await;
            let cfg2 = multi_node_test_cfg(
                vec![("pve01", &first.uri()), ("pve03", &live.uri())],
                env_name,
            );
            let hits = Arc::new(AtomicUsize::new(0));
            let err = match coord
                .run_with_failover(&cfg2, None, |client, _| {
                    let hits = Arc::clone(&hits);
                    async move {
                        hits.fetch_add(1, Ordering::SeqCst);
                        client.get_cluster_options().await
                    }
                })
                .await
            {
                Ok(_) => panic!("expected error for status {status}"),
                Err(e) => e,
            };
            assert_eq!(
                hits.load(Ordering::SeqCst),
                1,
                "status {status} must not fail over"
            );
            if status == 403 {
                assert!(matches!(err, PvectlError::Auth { .. }));
            } else {
                assert!(matches!(err, PvectlError::Api { status: s, .. } if s == status));
            }
        }

        // All unreachable returns error.
        let cfg_all_dead =
            multi_node_test_cfg(vec![("pve01", &dead_uri), ("pve03", &dead_uri)], env_name);
        let all_err = match coord
            .run_with_failover(&cfg_all_dead, None, |client, _| async move {
                client.get_cluster_options().await
            })
            .await
        {
            Ok(_) => panic!("expected error when all nodes unreachable"),
            Err(e) => e,
        };
        assert!(matches!(all_err, PvectlError::Network { .. }));
    }

    #[tokio::test]
    async fn test_discover_and_fanout_clusters() {
        use serde_json::json;
        use wiremock::matchers::{method, path};
        use wiremock::{Mock, MockServer, ResponseTemplate};

        let env_name = "PVECTL_TEST_FANOUT_MOD_TOK";
        unsafe { std::env::set_var(env_name, "secret") };

        let cluster_status_body = json!({
            "data": [
                { "id": "cluster", "type": "cluster", "name": "homelab", "quorate": 1, "nodes": 2 },
                { "id": "node/pve01", "type": "node", "name": "pve01", "nodeid": 1, "online": 1 },
                { "id": "node/pve03", "type": "node", "name": "pve03", "nodeid": 2, "online": 1 }
            ]
        });
        let standalone_status_body = json!({
            "data": [
                { "id": "node/pve04", "type": "node", "name": "pve04", "online": 1 }
            ]
        });

        let pve01 = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/api2/json/cluster/status"))
            .respond_with(ResponseTemplate::new(200).set_body_json(&cluster_status_body))
            .mount(&pve01)
            .await;
        Mock::given(method("GET"))
            .and(path("/api2/json/cluster/options"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "data": { "source": "pve01" }
            })))
            .expect(1)
            .mount(&pve01)
            .await;

        let pve03 = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/api2/json/cluster/status"))
            .respond_with(ResponseTemplate::new(200).set_body_json(&cluster_status_body))
            .mount(&pve03)
            .await;
        Mock::given(method("GET"))
            .and(path("/api2/json/cluster/options"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "data": { "source": "pve03" }
            })))
            .expect(0)
            .mount(&pve03)
            .await;

        let pve04 = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/api2/json/cluster/status"))
            .respond_with(ResponseTemplate::new(200).set_body_json(&standalone_status_body))
            .mount(&pve04)
            .await;
        Mock::given(method("GET"))
            .and(path("/api2/json/cluster/options"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "data": { "source": "pve04" }
            })))
            .expect(1)
            .mount(&pve04)
            .await;

        let cfg = multi_node_test_cfg(
            vec![
                ("pve01", &pve01.uri()),
                ("pve03", &pve03.uri()),
                ("pve04", &pve04.uri()),
            ],
            env_name,
        );
        let coord = MultiNodeCoordinator::from_config(&cfg);
        let (clusters, warnings) = coord.discover_clusters(&cfg).await.unwrap();
        assert!(warnings.is_empty());
        assert_eq!(clusters.len(), 2);
        assert_eq!(clusters[0].label, "homelab");
        assert!(clusters[0].clustered);
        assert_eq!(clusters[0].nodes.len(), 2);
        assert_eq!(clusters[1].label, "pve04");
        assert!(!clusters[1].clustered);

        let (results, fan_warnings) = coord
            .fanout_clusters(&cfg, |client, _| async move {
                client.get_cluster_options().await
            })
            .await
            .unwrap();
        assert!(fan_warnings.is_empty());
        assert_eq!(results.len(), 2);
        assert_eq!(results[0].1["source"], "pve01");
        assert_eq!(results[1].1["source"], "pve04");

        // Offline primary cluster node still discovers cluster via secondary.
        let dead_uri = closed_loopback_uri();
        let pve03_alt = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/api2/json/cluster/status"))
            .respond_with(ResponseTemplate::new(200).set_body_json(&cluster_status_body))
            .mount(&pve03_alt)
            .await;
        let cfg_offline = multi_node_test_cfg(
            vec![
                ("pve01", &dead_uri),
                ("pve03", &pve03_alt.uri()),
                ("pve04", &pve04.uri()),
            ],
            env_name,
        );
        let (off_clusters, off_warnings) = coord.discover_clusters(&cfg_offline).await.unwrap();
        assert_eq!(off_clusters.len(), 2);
        assert_eq!(off_clusters[0].label, "homelab");
        assert_eq!(off_clusters[0].nodes[0].name, "pve03");
        assert_eq!(off_warnings.len(), 1);

        // HTTP 403 on /cluster/status falls back to singleton target.
        let pve_403 = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/api2/json/cluster/status"))
            .respond_with(ResponseTemplate::new(403).set_body_string("forbidden"))
            .mount(&pve_403)
            .await;
        let cfg_403 = multi_node_test_cfg(vec![("pve09", &pve_403.uri())], env_name);
        let (c403, w403) = coord.discover_clusters(&cfg_403).await.unwrap();
        assert!(w403.is_empty());
        assert_eq!(c403.len(), 1);
        assert_eq!(c403[0].label, "pve09");
        assert!(!c403[0].clustered);
    }

    #[tokio::test]
    async fn test_run_write_with_failover_cluster_boundaries() {
        use serde_json::json;
        use wiremock::matchers::{method, path};
        use wiremock::{Mock, MockServer, ResponseTemplate};

        let env_name = "PVECTL_TEST_WRITE_FAILOVER_MOD_TOK";
        unsafe { std::env::set_var(env_name, "secret") };

        let dead_uri = closed_loopback_uri();
        let cluster_a_status = json!({
            "data": [
                { "id": "cluster", "type": "cluster", "name": "homelab", "quorate": 1, "nodes": 2 },
                { "id": "node/pve01", "type": "node", "name": "pve01", "nodeid": 1, "online": 1 },
                { "id": "node/pve03", "type": "node", "name": "pve03", "nodeid": 2, "online": 1 }
            ]
        });
        let cluster_b_status = json!({
            "data": [
                { "id": "cluster", "type": "cluster", "name": "lab-b", "quorate": 1, "nodes": 2 },
                { "id": "node/pve05", "type": "node", "name": "pve05", "nodeid": 1, "online": 1 },
                { "id": "node/pve06", "type": "node", "name": "pve06", "nodeid": 2, "online": 1 }
            ]
        });
        let standalone_status = json!({
            "data": [
                { "id": "node/pve04", "type": "node", "name": "pve04", "online": 1 }
            ]
        });

        let pve01_live = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/api2/json/cluster/status"))
            .respond_with(ResponseTemplate::new(200).set_body_json(&cluster_a_status))
            .mount(&pve01_live)
            .await;
        Mock::given(method("PUT"))
            .and(path("/api2/json/cluster/options"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
            .expect(0)
            .mount(&pve01_live)
            .await;

        let pve03_live = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/api2/json/cluster/status"))
            .respond_with(ResponseTemplate::new(200).set_body_json(&cluster_a_status))
            .mount(&pve03_live)
            .await;
        Mock::given(method("PUT"))
            .and(path("/api2/json/cluster/options"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
            .expect(1)
            .mount(&pve03_live)
            .await;

        let pve04_live = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/api2/json/cluster/status"))
            .respond_with(ResponseTemplate::new(200).set_body_json(&standalone_status))
            .mount(&pve04_live)
            .await;
        // Standalone pve04 receives exactly 1 write: the pinned Some("pve04") call below.
        Mock::given(method("PUT"))
            .and(path("/api2/json/cluster/options"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
            .expect(1)
            .mount(&pve04_live)
            .await;

        let pve06_live = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/api2/json/cluster/status"))
            .respond_with(ResponseTemplate::new(200).set_body_json(&cluster_b_status))
            .mount(&pve06_live)
            .await;
        Mock::given(method("PUT"))
            .and(path("/api2/json/cluster/options"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
            .expect(0)
            .mount(&pve06_live)
            .await;

        let pve_403 = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/api2/json/cluster/status"))
            .respond_with(ResponseTemplate::new(403).set_body_string("forbidden"))
            .mount(&pve_403)
            .await;
        Mock::given(method("PUT"))
            .and(path("/api2/json/cluster/options"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
            .expect(0)
            .mount(&pve_403)
            .await;

        let payload = json!({ "keyboard": "en-us" });

        // Pure 2-node cluster (pve01 offline, pve03 online): intra-cluster failover succeeds.
        let cfg_pure = multi_node_test_cfg(
            vec![("pve01", &dead_uri), ("pve03", &pve03_live.uri())],
            env_name,
        );
        let coord = MultiNodeCoordinator::from_config(&cfg_pure);
        let (_, used, _, warnings) = coord
            .run_write_with_failover(&cfg_pure, None, |client, _| {
                let payload = payload.clone();
                async move { client.set_cluster_options(&payload).await }
            })
            .await
            .unwrap();
        assert_eq!(used.name, "pve03");
        assert_eq!(warnings.len(), 1);

        // Mixed cluster + standalone with cluster offline: must reject, never write pve04.
        let cfg_mixed_cluster_down = multi_node_test_cfg(
            vec![
                ("pve01", &dead_uri),
                ("pve03", &dead_uri),
                ("pve04", &pve04_live.uri()),
            ],
            env_name,
        );
        let err = match coord
            .run_write_with_failover(&cfg_mixed_cluster_down, None, |client, _| {
                let payload = payload.clone();
                async move { client.set_cluster_options(&payload).await }
            })
            .await
        {
            Ok(_) => panic!("expected InvalidInput for mixed config with cluster down"),
            Err(e) => e,
        };
        assert!(matches!(err, PvectlError::InvalidInput(_)));

        // Mixed cluster + standalone with all online: must reject.
        let cfg_mixed_all_up = multi_node_test_cfg(
            vec![
                ("pve01", &pve01_live.uri()),
                ("pve03", &pve03_live.uri()),
                ("pve04", &pve04_live.uri()),
            ],
            env_name,
        );
        let err = match coord
            .run_write_with_failover(&cfg_mixed_all_up, None, |client, _| {
                let payload = payload.clone();
                async move { client.set_cluster_options(&payload).await }
            })
            .await
        {
            Ok(_) => panic!("expected InvalidInput for mixed config with all up"),
            Err(e) => e,
        };
        assert!(matches!(err, PvectlError::InvalidInput(_)));

        // Mixed cluster + standalone with standalone offline: pve04 is outside cluster members -> reject.
        let cfg_mixed_standalone_down = multi_node_test_cfg(
            vec![
                ("pve01", &pve01_live.uri()),
                ("pve03", &pve03_live.uri()),
                ("pve04", &dead_uri),
            ],
            env_name,
        );
        let err = match coord
            .run_write_with_failover(&cfg_mixed_standalone_down, None, |client, _| {
                let payload = payload.clone();
                async move { client.set_cluster_options(&payload).await }
            })
            .await
        {
            Ok(_) => panic!("expected InvalidInput for mixed config with standalone down"),
            Err(e) => e,
        };
        assert!(matches!(err, PvectlError::InvalidInput(_)));

        // Two independent clusters (cluster A offline, cluster B online): must reject.
        let cfg_two_clusters = multi_node_test_cfg(
            vec![
                ("pve01", &dead_uri),
                ("pve03", &dead_uri),
                ("pve05", &dead_uri),
                ("pve06", &pve06_live.uri()),
            ],
            env_name,
        );
        let err = match coord
            .run_write_with_failover(&cfg_two_clusters, None, |client, _| {
                let payload = payload.clone();
                async move { client.set_cluster_options(&payload).await }
            })
            .await
        {
            Ok(_) => panic!("expected InvalidInput for two independent clusters"),
            Err(e) => e,
        };
        assert!(matches!(err, PvectlError::InvalidInput(_)));

        // Multi-node unpinned config where /cluster/status returns 403 (unverified): must reject.
        let cfg_403 = multi_node_test_cfg(
            vec![("pve09", &pve_403.uri()), ("pve10", &dead_uri)],
            env_name,
        );
        let err = match coord
            .run_write_with_failover(&cfg_403, None, |client, _| {
                let payload = payload.clone();
                async move { client.set_cluster_options(&payload).await }
            })
            .await
        {
            Ok(_) => panic!("expected InvalidInput for unverified /cluster/status"),
            Err(e) => e,
        };
        assert!(matches!(err, PvectlError::InvalidInput(_)));

        // Pinned Some("pve04") in mixed config runs directly on pve04 without /cluster/status.
        let (_, used_pinned, _, w_pinned) = coord
            .run_write_with_failover(&cfg_mixed_cluster_down, Some("pve04"), |client, _| {
                let payload = payload.clone();
                async move { client.set_cluster_options(&payload).await }
            })
            .await
            .unwrap();
        assert_eq!(used_pinned.name, "pve04");
        assert!(w_pinned.is_empty());

        unsafe { std::env::remove_var(env_name) };
    }
}
