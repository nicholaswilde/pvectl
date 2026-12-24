use std::collections::BTreeMap;
use std::path::Path;
use std::time::{Duration, Instant};

use reqwest::{multipart, Body, Client, Method, RequestBuilder, StatusCode};
use serde::de::DeserializeOwned;
use serde::Deserialize;
use serde_json::{json, Value};
use url::Url;

use crate::error::{PvectlError, Result};
use crate::pve::models::{
    AccessAcl, AccessDomain, AccessGroup, AccessRole, AccessToken, AccessTokenCreateResponse,
    AccessUser, AgentExecStart, AgentExecStatus, AgentFileReadResponse, AptRepositoriesResponse,
    AptUpdate, AptVersion, BackupSchedule, CephMonitor, CephPool, ClusterLogEntry, ClusterMapping,
    ClusterResource, ClusterStatusEntry, DirectoryStorage, DiskSmart, FirewallAlias, FirewallIpSet,
    FirewallIpSetEntry, FirewallRule, FirewallSecurityGroup, GuestKind, GuestSummary, HaGroup,
    HaResource, HaRule, InterfaceInfo, LogEntry, LvmThinPool, LvmVolumeGroup, MetricServer,
    NodeCertificate, NodeDisk, NodeDns, NodeHosts, NodeInfo, NodeNetworkInterface, NodeService,
    NodeSubscription, NodeTime, NotificationMatcher, NotificationTarget, PciDevice,
    PendingConfigEntry, PoolDetails, PoolSummary, PruneBackupEntry, QemuAgentNetworksResponse,
    RawLxcInterface, ReplicationJob, RrdDataPoint, SdnVnet, SdnZone, SnapshotInfo,
    StorageContentEntry, StorageDefinition, StorageEntry, TaskEntry, TaskStatus, TemplateInfo,
    UsbDevice, VersionInfo, ZfsPool,
};

#[derive(Deserialize)]
struct TicketResponse {
    data: TicketData,
}

#[derive(Deserialize)]
struct TicketData {
    ticket: String,
    #[serde(rename = "CSRFPreventionToken")]
    csrf_token: String,
}

/// Optional parameters for cloning an LXC container or QEMU VM.
#[derive(Debug, Clone, Default)]
pub struct CloneOptions<'a> {
    pub newid: u64,
    pub name: Option<&'a str>,
    pub target: Option<&'a str>,
    pub storage: Option<&'a str>,
    pub full: bool,
}

/// Parameters for `POST /nodes/{node}/vzdump`.
#[derive(Debug, Clone)]
pub struct VzdumpOptions<'a> {
    pub vmid: u64,
    pub storage: Option<&'a str>,
    pub compress: &'a str,
    pub mode: &'a str,
}

/// Parameters for `POST /nodes/{node}/lxc` with `restore=1`.
#[derive(Debug, Clone)]
pub struct RestoreLxcOptions<'a> {
    pub vmid: u64,
    pub archive: &'a str,
    pub storage: Option<&'a str>,
    pub unprivileged: Option<bool>,
    pub force: bool,
}

/// Parameters for `POST /nodes/{node}/qemu` (create VM).
#[derive(Debug, Clone)]
pub struct CreateVmOptions<'a> {
    pub vmid: u64,
    pub name: &'a str,
    pub memory: u64,
    pub cores: u32,
    pub sockets: u32,
    pub ostype: &'a str,
    pub scsihw: &'a str,
    pub disk: Option<&'a str>,
    pub net0: Option<&'a str>,
    pub iso: Option<&'a str>,
    pub agent: bool,
    pub start: bool,
    pub extra: &'a BTreeMap<String, String>,
}

/// Parameters for `POST /nodes/{node}/qemu` with `archive` (restore VM).
#[derive(Debug, Clone)]
pub struct RestoreVmOptions<'a> {
    pub vmid: u64,
    pub archive: &'a str,
    pub storage: Option<&'a str>,
    pub force: bool,
    pub start: bool,
}

/// Parameters for `POST /nodes/{node}/storage/{storage}/download-url`.
#[derive(Debug, Clone)]
pub struct DownloadUrlOptions<'a> {
    pub url: &'a str,
    pub filename: &'a str,
    pub content: &'a str,
    pub checksum: Option<&'a str>,
    pub checksum_algorithm: Option<&'a str>,
}

/// Query parameters for `GET /nodes/{node}/tasks`.
#[derive(Debug, Clone, Default)]
pub struct TaskListParams<'a> {
    pub limit: usize,
    pub start: Option<u64>,
    pub errors: bool,
    pub status_filter: Option<&'a str>,
    pub source: Option<&'a str>,
    pub since: Option<i64>,
    pub until: Option<i64>,
    pub type_filter: Option<&'a str>,
    pub vmid: Option<u64>,
    pub user_filter: Option<&'a str>,
}

/// Async Proxmox VE `/api2/json` REST API client.
#[derive(Clone)]
pub struct ProxmoxClient {
    node_name: String,
    client: Client,
    base_url: Url,
    api_token: Option<String>,
    ticket: Option<String>,
    csrf_token: Option<String>,
}

impl ProxmoxClient {
    /// Construct a new Proxmox VE client for `api_url` (e.g. `https://192.0.2.10:8006`).
    pub fn new(
        node_name: impl Into<String>,
        api_url: &str,
        insecure: bool,
        timeout_secs: u64,
    ) -> Result<Self> {
        let node_name = node_name.into();
        let trimmed = api_url.trim().trim_end_matches('/');
        let normalized = if trimmed.ends_with("/api2/json") {
            format!("{trimmed}/")
        } else {
            format!("{trimmed}/api2/json/")
        };
        let base_url = Url::parse(&normalized).map_err(|e| PvectlError::InvalidUrl {
            url: api_url.to_string(),
            reason: e.to_string(),
        })?;

        let mut builder = Client::builder()
            .danger_accept_invalid_certs(insecure)
            .cookie_store(true);
        if timeout_secs > 0 {
            builder = builder.timeout(Duration::from_secs(timeout_secs));
        }
        let client = builder
            .build()
            .map_err(|e| PvectlError::Config(format!("failed building HTTP client: {e}")))?;

        Ok(Self {
            node_name,
            client,
            base_url,
            api_token: None,
            ticket: None,
            csrf_token: None,
        })
    }

    /// Set a `PVEAPIToken=...` authorization header value.
    pub fn with_api_token(mut self, token: impl Into<String>) -> Self {
        self.api_token = Some(token.into());
        self
    }

    /// Authenticate via `/access/ticket` username & password when not using an API token.
    pub async fn login(&mut self, username: &str, password: &str) -> Result<()> {
        let url = self
            .base_url
            .join("access/ticket")
            .map_err(|e| PvectlError::InvalidUrl {
                url: self.base_url.to_string(),
                reason: e.to_string(),
            })?;
        let resp = self
            .client
            .post(url)
            .form(&[("username", username), ("password", password)])
            .send()
            .await
            .map_err(|e| PvectlError::Network {
                node: self.node_name.clone(),
                source: e,
            })?;

        let status = resp.status();
        if status == StatusCode::UNAUTHORIZED || status == StatusCode::FORBIDDEN {
            let body = resp.text().await.unwrap_or_default();
            return Err(PvectlError::Auth {
                node: self.node_name.clone(),
                message: format!("HTTP {}: {}", status.as_u16(), body),
            });
        }
        if !status.is_success() {
            let body = resp.text().await.unwrap_or_default();
            return Err(PvectlError::Api {
                node: self.node_name.clone(),
                status: status.as_u16(),
                message: body,
            });
        }

        let body: TicketResponse = resp.json().await.map_err(|e| PvectlError::Network {
            node: self.node_name.clone(),
            source: e,
        })?;
        self.ticket = Some(body.data.ticket);
        self.csrf_token = Some(body.data.csrf_token);
        Ok(())
    }

    fn apply_auth(&self, mut req: RequestBuilder) -> RequestBuilder {
        if let Some(token) = &self.api_token {
            req = req.header("Authorization", token);
        } else {
            if let Some(csrf) = &self.csrf_token {
                req = req.header("CSRFPreventionToken", csrf);
            }
            if let Some(ticket) = &self.ticket {
                req = req.header("Cookie", format!("PVEAuthCookie={ticket}"));
            }
        }
        req
    }

    async fn request_text(
        &self,
        method: Method,
        path: &str,
        body: Option<&Value>,
    ) -> Result<String> {
        let url = self
            .base_url
            .join(path.trim_start_matches('/'))
            .map_err(|e| PvectlError::InvalidUrl {
                url: path.to_string(),
                reason: e.to_string(),
            })?;

        // Bounded retries for idempotent GET requests on 5xx/transport errors.
        let max_attempts = if method == Method::GET { 3 } else { 1 };
        let mut last_err: Option<PvectlError> = None;

        for attempt in 1..=max_attempts {
            let mut req = self.apply_auth(self.client.request(method.clone(), url.clone()));
            if let Some(payload) = body {
                req = req.json(payload);
            }

            let resp = match req.send().await {
                Ok(r) => r,
                Err(e) => {
                    let err = PvectlError::Network {
                        node: self.node_name.clone(),
                        source: e,
                    };
                    if attempt < max_attempts {
                        last_err = Some(err);
                        tokio::time::sleep(Duration::from_millis(150 * attempt as u64)).await;
                        continue;
                    }
                    return Err(err);
                }
            };

            let status = resp.status();
            if status == StatusCode::UNAUTHORIZED || status == StatusCode::FORBIDDEN {
                let text = resp.text().await.unwrap_or_default();
                return Err(PvectlError::Auth {
                    node: self.node_name.clone(),
                    message: format!("HTTP {}: {}", status.as_u16(), text),
                });
            }
            if status.is_server_error() && attempt < max_attempts {
                let text = resp.text().await.unwrap_or_default();
                if status == StatusCode::NOT_IMPLEMENTED || is_permanent_server_error_message(&text)
                {
                    return Err(PvectlError::Api {
                        node: self.node_name.clone(),
                        status: status.as_u16(),
                        message: text,
                    });
                }
                last_err = Some(PvectlError::Api {
                    node: self.node_name.clone(),
                    status: status.as_u16(),
                    message: text,
                });
                tokio::time::sleep(Duration::from_millis(150 * attempt as u64)).await;
                continue;
            }
            if !status.is_success() {
                let text = resp.text().await.unwrap_or_default();
                return Err(PvectlError::Api {
                    node: self.node_name.clone(),
                    status: status.as_u16(),
                    message: text,
                });
            }

            return resp.text().await.map_err(|e| PvectlError::Network {
                node: self.node_name.clone(),
                source: e,
            });
        }

        Err(last_err.unwrap_or_else(|| {
            PvectlError::Other(format!("request to '{}' failed", self.node_name))
        }))
    }

    async fn request_raw(&self, method: Method, path: &str, body: Option<&Value>) -> Result<Value> {
        let text = self.request_text(method, path, body).await?;
        serde_json::from_str(&text).map_err(PvectlError::Json)
    }

    async fn request<T: DeserializeOwned>(
        &self,
        method: Method,
        path: &str,
        body: Option<&Value>,
    ) -> Result<T> {
        let val = self.request_raw(method, path, body).await?;
        let inner = val.get("data").cloned().unwrap_or(val);
        serde_json::from_value(inner).map_err(PvectlError::Json)
    }

    pub async fn get_version(&self) -> Result<VersionInfo> {
        self.request(Method::GET, "version", None).await
    }

    pub async fn get_nodes(&self) -> Result<Vec<NodeInfo>> {
        self.request(Method::GET, "nodes", None).await
    }

    /// Fetch node runtime status metadata from `/nodes/{node}/status` (kversion, cpuinfo, etc.).
    pub async fn get_node_status(&self, node: &str) -> Result<Value> {
        let path = format!("nodes/{node}/status");
        self.request(Method::GET, &path, None).await
    }

    /// Fetch cluster quorum and membership status from `/cluster/status`.
    pub async fn get_cluster_status(&self) -> Result<Vec<ClusterStatusEntry>> {
        self.request(Method::GET, "cluster/status", None).await
    }

    pub async fn get_lxc_list(&self, node: &str) -> Result<Vec<GuestSummary>> {
        self.request(Method::GET, &format!("nodes/{node}/lxc"), None)
            .await
    }

    pub async fn get_qemu_list(&self, node: &str) -> Result<Vec<GuestSummary>> {
        self.request(Method::GET, &format!("nodes/{node}/qemu"), None)
            .await
    }

    pub async fn get_lxc_interfaces(&self, node: &str, vmid: u64) -> Result<Vec<InterfaceInfo>> {
        let raw: Vec<RawLxcInterface> = self
            .request(
                Method::GET,
                &format!("nodes/{node}/lxc/{vmid}/interfaces"),
                None,
            )
            .await?;

        Ok(raw
            .into_iter()
            .map(|iface| {
                let mut ipv4 = Vec::new();
                let mut ipv6 = Vec::new();
                let mut push_unique = |is_v6: bool, raw_addr: &str| {
                    let clean = strip_cidr(raw_addr);
                    if clean.is_empty() {
                        return;
                    }
                    let target = if is_v6 { &mut ipv6 } else { &mut ipv4 };
                    if !target.contains(&clean) {
                        target.push(clean);
                    }
                };

                if let Some(inet) = iface.inet {
                    push_unique(false, &inet);
                }
                if let Some(inet6) = iface.inet6 {
                    push_unique(true, &inet6);
                }
                if let Some(ips) = iface.ips {
                    for ip in ips {
                        if let Some(addr) = ip.inet {
                            let is_v6 = addr.contains(':');
                            push_unique(is_v6, &addr);
                        }
                    }
                }
                if let Some(ip_addresses) = iface.ip_addresses {
                    for addr in ip_addresses {
                        let is_v6 = matches!(addr.ip_address_type.as_str(), "inet6" | "ipv6")
                            || addr.ip_address.contains(':');
                        push_unique(is_v6, &addr.ip_address);
                    }
                }
                InterfaceInfo {
                    name: iface.name,
                    ipv4,
                    ipv6,
                    hwaddr: iface.hwaddr,
                }
            })
            .collect())
    }

    pub async fn get_qemu_interfaces(&self, node: &str, vmid: u64) -> Result<Vec<InterfaceInfo>> {
        let raw: QemuAgentNetworksResponse = self
            .request(
                Method::GET,
                &format!("nodes/{node}/qemu/{vmid}/agent/network-get-interfaces"),
                None,
            )
            .await?;

        Ok(raw
            .result
            .into_iter()
            .map(|iface| {
                let mut ipv4 = Vec::new();
                let mut ipv6 = Vec::new();
                for addr in iface.ip_addresses {
                    let clean = strip_cidr(&addr.ip_address);
                    if addr.ip_address_type == "ipv6" {
                        ipv6.push(clean);
                    } else {
                        ipv4.push(clean);
                    }
                }
                InterfaceInfo {
                    name: iface.name,
                    ipv4,
                    ipv6,
                    hwaddr: iface.hardware_address,
                }
            })
            .collect())
    }

    pub async fn guest_power_action(
        &self,
        node: &str,
        kind: GuestKind,
        vmid: u64,
        action: &str,
    ) -> Result<Value> {
        let path = format!("nodes/{node}/{}/{vmid}/status/{action}", kind.api_segment());
        self.request(Method::POST, &path, None).await
    }

    pub async fn get_guest_status(&self, node: &str, kind: GuestKind, vmid: u64) -> Result<Value> {
        let path = format!("nodes/{node}/{}/{vmid}/status/current", kind.api_segment());
        self.request(Method::GET, &path, None).await
    }

    /// Fetch guest configuration from `/nodes/{node}/{type}/{vmid}/config`.
    pub async fn get_guest_config(&self, node: &str, kind: GuestKind, vmid: u64) -> Result<Value> {
        let path = format!("nodes/{node}/{}/{vmid}/config", kind.api_segment());
        self.request(Method::GET, &path, None).await
    }

    /// Update guest configuration via `PUT /nodes/{node}/{type}/{vmid}/config`.
    pub async fn set_guest_config(
        &self,
        node: &str,
        kind: GuestKind,
        vmid: u64,
        params: &BTreeMap<String, String>,
    ) -> Result<Value> {
        let path = format!("nodes/{node}/{}/{vmid}/config", kind.api_segment());
        let mut map = serde_json::Map::with_capacity(params.len());
        for (k, v) in params {
            map.insert(k.clone(), Value::String(v.clone()));
        }
        let payload = Value::Object(map);
        self.request(Method::PUT, &path, Some(&payload)).await
    }

    /// Allocate the next available VMID from `/cluster/nextid`.
    pub async fn get_next_vmid(&self) -> Result<u64> {
        let val: Value = self.request(Method::GET, "cluster/nextid", None).await?;
        val.as_u64()
            .or_else(|| val.as_str().and_then(|s| s.trim().parse::<u64>().ok()))
            .ok_or_else(|| {
                PvectlError::Other(format!(
                    "expected numeric VMID from cluster/nextid on node '{}', got: {val}",
                    self.node_name
                ))
            })
    }

    /// Clone an LXC container or QEMU VM (returns the Proxmox task UPID).
    pub async fn clone_guest(
        &self,
        node: &str,
        kind: GuestKind,
        vmid: u64,
        opts: &CloneOptions<'_>,
    ) -> Result<Value> {
        let path = format!("nodes/{node}/{}/{vmid}/clone", kind.api_segment());
        let mut payload = json!({ "newid": opts.newid });
        if let Some(name) = opts.name {
            match kind {
                GuestKind::Lxc => payload["hostname"] = json!(name),
                GuestKind::Qemu => payload["name"] = json!(name),
            }
        }
        if let Some(target) = opts.target {
            payload["target"] = json!(target);
        }
        if let Some(storage) = opts.storage {
            payload["storage"] = json!(storage);
        }
        if opts.full {
            payload["full"] = json!(1);
        }
        self.request(Method::POST, &path, Some(&payload)).await
    }

    /// Destroy (remove) an LXC container or QEMU VM (returns the Proxmox task UPID).
    pub async fn destroy_guest(
        &self,
        node: &str,
        kind: GuestKind,
        vmid: u64,
        purge: bool,
    ) -> Result<Value> {
        let mut path = format!("nodes/{node}/{}/{vmid}", kind.api_segment());
        if purge {
            path.push_str("?purge=1");
        }
        self.request(Method::DELETE, &path, None).await
    }

    pub async fn get_snapshots(
        &self,
        node: &str,
        kind: GuestKind,
        vmid: u64,
    ) -> Result<Vec<SnapshotInfo>> {
        let path = format!("nodes/{node}/{}/{vmid}/snapshot", kind.api_segment());
        self.request(Method::GET, &path, None).await
    }

    pub async fn create_snapshot(
        &self,
        node: &str,
        kind: GuestKind,
        vmid: u64,
        snapname: &str,
        description: Option<&str>,
        vmstate: bool,
    ) -> Result<Value> {
        let path = format!("nodes/{node}/{}/{vmid}/snapshot", kind.api_segment());
        let mut payload = json!({ "snapname": snapname });
        if let Some(desc) = description {
            payload["description"] = json!(desc);
        }
        if vmstate && kind == GuestKind::Qemu {
            payload["vmstate"] = json!(1);
        }
        self.request(Method::POST, &path, Some(&payload)).await
    }

    pub async fn rollback_snapshot(
        &self,
        node: &str,
        kind: GuestKind,
        vmid: u64,
        snapname: &str,
    ) -> Result<Value> {
        let path = format!(
            "nodes/{node}/{}/{vmid}/snapshot/{snapname}/rollback",
            kind.api_segment()
        );
        self.request(Method::POST, &path, None).await
    }

    pub async fn delete_snapshot(
        &self,
        node: &str,
        kind: GuestKind,
        vmid: u64,
        snapname: &str,
    ) -> Result<Value> {
        let path = format!(
            "nodes/{node}/{}/{vmid}/snapshot/{snapname}",
            kind.api_segment()
        );
        self.request(Method::DELETE, &path, None).await
    }

    fn parse_log_page(val: Value) -> Result<(Vec<LogEntry>, Option<u64>)> {
        let total = val.get("total").and_then(|v| {
            v.as_u64()
                .or_else(|| v.as_str().and_then(|s| s.parse::<u64>().ok()))
        });
        let inner = val.get("data").cloned().unwrap_or(val);
        let mut entries: Vec<LogEntry> =
            serde_json::from_value(inner).map_err(PvectlError::Json)?;
        if total.unwrap_or(1) <= 1
            && matches!(entries.as_slice(), [e] if e.n == 1 && matches!(e.t.as_str(), "no content" | "-- No entries --"))
        {
            entries.clear();
            return Ok((entries, total.map(|_| 0)));
        }
        Ok((entries, total))
    }

    async fn get_syslog_page(
        &self,
        node: &str,
        start: Option<usize>,
        limit: usize,
        since: Option<&str>,
        until: Option<&str>,
        service: Option<&str>,
    ) -> Result<(Vec<LogEntry>, Option<usize>)> {
        let mut path = match start {
            Some(offset) => format!("nodes/{node}/syslog?start={offset}&limit={limit}"),
            None => format!("nodes/{node}/syslog?limit={limit}"),
        };
        if let Some(s) = since {
            path.push_str("&since=");
            path.push_str(&s.replace(' ', "%20"));
        }
        if let Some(u) = until {
            path.push_str("&until=");
            path.push_str(&u.replace(' ', "%20"));
        }
        if let Some(svc) = service {
            let encoded = url::form_urlencoded::Serializer::new(String::new())
                .append_pair("service", svc)
                .finish();
            path.push('&');
            path.push_str(&encoded);
        }
        let val = self.request_raw(Method::GET, &path, None).await?;
        let (entries, total) = Self::parse_log_page(val)?;
        Ok((entries, total.and_then(|n| usize::try_from(n).ok())))
    }

    /// Fetch node syslog entries, preferring tail-first pagination when Proxmox reports `total > limit`.
    pub async fn get_syslog(
        &self,
        node: &str,
        limit: usize,
        since: Option<&str>,
        until: Option<&str>,
        service: Option<&str>,
    ) -> Result<Vec<LogEntry>> {
        let (entries, total) = self
            .get_syslog_page(node, None, limit, since, until, service)
            .await?;
        if let Some(total) = total {
            if limit > 0 && total > limit {
                let tail_start = total - limit;
                let (tail, _) = self
                    .get_syslog_page(node, Some(tail_start), limit, since, until, service)
                    .await?;
                return Ok(tail);
            }
        }
        Ok(entries)
    }

    /// Fetch node syslog entries matching `predicate`, walking backward from the newest entries
    /// so client-side filtering happens before `--limit` truncation.
    pub async fn get_syslog_filtered<F>(
        &self,
        node: &str,
        limit: usize,
        since: Option<&str>,
        until: Option<&str>,
        service: Option<&str>,
        predicate: F,
    ) -> Result<Vec<LogEntry>>
    where
        F: Fn(&LogEntry) -> bool,
    {
        const SYSLOG_FILTER_PAGE_SIZE: usize = 1000;
        // ponytail: cap backward syslog filter scan at 20 tail pages (20k+ lines) to avoid unbounded API loops on huge journals -> lift or make configurable if deeper historical level scans are needed
        const SYSLOG_FILTER_MAX_TAIL_PAGES: usize = 20;

        if limit == 0 {
            return Ok(Vec::new());
        }

        let (head_entries, total) = self
            .get_syslog_page(node, None, limit, since, until, service)
            .await?;
        let head_covered = head_entries.len();

        let mut matched: Vec<LogEntry> = if total.is_none_or(|t| t <= head_covered) {
            head_entries.into_iter().filter(&predicate).collect()
        } else {
            let total = total.unwrap();
            let page_size = limit.max(SYSLOG_FILTER_PAGE_SIZE);
            let mut cursor = total;
            let mut matched_count = 0usize;
            let mut tail_pages = 0usize;
            let mut pages_newest_first: Vec<Vec<LogEntry>> = Vec::new();

            while cursor > head_covered
                && matched_count < limit
                && tail_pages < SYSLOG_FILTER_MAX_TAIL_PAGES
            {
                let chunk_start = cursor.saturating_sub(page_size).max(head_covered);
                let chunk_limit = cursor - chunk_start;
                let (page, _) = self
                    .get_syslog_page(node, Some(chunk_start), chunk_limit, since, until, service)
                    .await?;
                let page_matches: Vec<LogEntry> = page.into_iter().filter(&predicate).collect();
                matched_count += page_matches.len();
                pages_newest_first.push(page_matches);
                cursor = chunk_start;
                tail_pages += 1;
            }

            if cursor <= head_covered && matched_count < limit {
                let head_matches: Vec<LogEntry> =
                    head_entries.into_iter().filter(&predicate).collect();
                pages_newest_first.push(head_matches);
            }

            pages_newest_first.into_iter().rev().flatten().collect()
        };

        if matched.len() > limit {
            matched.drain(..matched.len() - limit);
        }
        Ok(matched)
    }

    pub async fn get_storages(&self, node: &str) -> Result<Vec<StorageEntry>> {
        let path = format!("nodes/{node}/storage");
        let mut items: Vec<StorageEntry> = self.request(Method::GET, &path, None).await?;
        for item in &mut items {
            if item.node.is_empty() {
                item.node = node.to_string();
            }
        }
        Ok(items)
    }

    /// Fetch host USB devices from `/nodes/{node}/hardware/usb`.
    pub async fn get_usb_devices(&self, node: &str) -> Result<Vec<UsbDevice>> {
        let path = format!("nodes/{node}/hardware/usb");
        let mut items: Vec<UsbDevice> = self.request(Method::GET, &path, None).await?;
        for item in &mut items {
            if item.node.is_empty() {
                item.node = node.to_string();
            }
        }
        Ok(items)
    }

    pub async fn get_templates(&self, node: &str, storage: &str) -> Result<Vec<TemplateInfo>> {
        let path = format!("nodes/{node}/storage/{storage}/content?content=vztmpl");
        let mut items: Vec<TemplateInfo> = self.request(Method::GET, &path, None).await?;
        for item in &mut items {
            if item.node.is_empty() {
                item.node = node.to_string();
            }
            if item.storage.is_empty() {
                item.storage = storage.to_string();
            }
        }
        Ok(items)
    }

    /// Upload a local LXC template archive via multipart `POST /nodes/{node}/storage/{storage}/upload`.
    pub async fn upload_template(
        &self,
        node: &str,
        storage: &str,
        file_path: &Path,
        filename: &str,
        timeout_secs: u64,
    ) -> Result<Value> {
        self.upload_storage_content(node, storage, "vztmpl", file_path, filename, timeout_secs)
            .await
    }

    /// Upload a local ISO or LXC template archive via multipart
    /// `POST /nodes/{node}/storage/{storage}/upload`.
    pub async fn upload_storage_content(
        &self,
        node: &str,
        storage: &str,
        content: &str,
        file_path: &Path,
        filename: &str,
        timeout_secs: u64,
    ) -> Result<Value> {
        let path = format!(
            "nodes/{}/storage/{}/upload",
            encode_path_segment(node),
            encode_path_segment(storage)
        );
        let url = self
            .base_url
            .join(&path)
            .map_err(|e| PvectlError::InvalidUrl {
                url: path,
                reason: e.to_string(),
            })?;

        let file = tokio::fs::File::open(file_path).await?;
        let len = file.metadata().await?.len();
        let part = multipart::Part::stream_with_length(Body::from(file), len)
            .file_name(filename.to_string())
            .mime_str("application/octet-stream")
            .map_err(|e| PvectlError::Other(format!("failed building multipart part: {e}")))?;
        let form = multipart::Form::new()
            .text("content", content.to_string())
            .part("filename", part);

        let mut req = self.apply_auth(self.client.post(url)).multipart(form);
        if timeout_secs > 0 {
            req = req.timeout(Duration::from_secs(timeout_secs));
        }

        let resp = req.send().await.map_err(|e| PvectlError::Network {
            node: self.node_name.clone(),
            source: e,
        })?;

        let status = resp.status();
        if status == StatusCode::UNAUTHORIZED || status == StatusCode::FORBIDDEN {
            let text = resp.text().await.unwrap_or_default();
            return Err(PvectlError::Auth {
                node: self.node_name.clone(),
                message: format!("HTTP {}: {}", status.as_u16(), text),
            });
        }
        if !status.is_success() {
            let text = resp.text().await.unwrap_or_default();
            return Err(PvectlError::Api {
                node: self.node_name.clone(),
                status: status.as_u16(),
                message: text,
            });
        }

        let val: Value = resp.json().await.map_err(|e| PvectlError::Network {
            node: self.node_name.clone(),
            source: e,
        })?;
        Ok(val.get("data").cloned().unwrap_or(val))
    }

    /// Delete a volume from Proxmox storage via `DELETE /nodes/{node}/storage/{storage}/content/{volid}`.
    pub async fn delete_storage_content(
        &self,
        node: &str,
        storage: &str,
        volid: &str,
    ) -> Result<Value> {
        let encoded = encode_path_segment(volid);
        let path = format!("nodes/{node}/storage/{storage}/content/{encoded}");
        self.request(Method::DELETE, &path, None).await
    }

    /// Create a vzdump backup via `POST /nodes/{node}/vzdump` (returns UPID).
    pub async fn backup_guest(&self, node: &str, opts: &VzdumpOptions<'_>) -> Result<Value> {
        let path = format!("nodes/{node}/vzdump");
        let mut payload = json!({
            "vmid": opts.vmid,
            "compress": opts.compress,
            "mode": opts.mode,
        });
        if let Some(storage) = opts.storage {
            payload["storage"] = json!(storage);
        }
        self.request(Method::POST, &path, Some(&payload)).await
    }

    /// Restore an LXC container from a backup archive via `POST /nodes/{node}/lxc` (`restore=1`).
    pub async fn restore_lxc(&self, node: &str, opts: &RestoreLxcOptions<'_>) -> Result<Value> {
        let path = format!("nodes/{node}/lxc");
        let mut payload = json!({
            "vmid": opts.vmid,
            "ostemplate": opts.archive,
            "restore": 1,
        });
        if let Some(storage) = opts.storage {
            payload["storage"] = json!(storage);
        }
        if let Some(unprivileged) = opts.unprivileged {
            payload["unprivileged"] = json!(if unprivileged { 1 } else { 0 });
        }
        if opts.force {
            payload["force"] = json!(1);
        }
        self.request(Method::POST, &path, Some(&payload)).await
    }

    /// Ping the QEMU guest agent (`POST /nodes/{node}/qemu/{vmid}/agent/ping`).
    pub async fn agent_ping(&self, node: &str, vmid: u64) -> Result<()> {
        let path = format!("nodes/{node}/qemu/{vmid}/agent/ping");
        let _: Value = self.request(Method::POST, &path, None).await?;
        Ok(())
    }

    pub async fn agent_exec(
        &self,
        node: &str,
        vmid: u64,
        command: &[String],
    ) -> Result<AgentExecStart> {
        self.agent_exec_with_input(node, vmid, command, None).await
    }

    pub async fn agent_exec_with_input(
        &self,
        node: &str,
        vmid: u64,
        command: &[String],
        input_data: Option<&str>,
    ) -> Result<AgentExecStart> {
        let path = format!("nodes/{node}/qemu/{vmid}/agent/exec");
        let payload = match input_data {
            Some(data) => json!({ "command": command, "input-data": data }),
            None => json!({ "command": command }),
        };
        self.request(Method::POST, &path, Some(&payload)).await
    }

    pub async fn agent_exec_status(
        &self,
        node: &str,
        vmid: u64,
        pid: i64,
    ) -> Result<AgentExecStatus> {
        let path = format!("nodes/{node}/qemu/{vmid}/agent/exec-status?pid={pid}");
        self.request(Method::GET, &path, None).await
    }

    pub async fn get_task_status(&self, node: &str, upid: &str) -> Result<TaskStatus> {
        let encoded_upid = encode_path_segment(upid);
        let path = format!("nodes/{node}/tasks/{encoded_upid}/status");
        self.request(Method::GET, &path, None).await
    }

    /// Query parameters for `GET /nodes/{node}/tasks`.
    pub async fn get_tasks_with_params(
        &self,
        node: &str,
        params: &TaskListParams<'_>,
    ) -> Result<Vec<TaskEntry>> {
        let mut path = format!("nodes/{node}/tasks?limit={}", params.limit);
        if let Some(start) = params.start {
            append_query_param(&mut path, "start", &start.to_string());
        }
        if params.errors {
            append_query_param(&mut path, "errors", "1");
        }
        if let Some(sf) = params.status_filter {
            append_query_param(&mut path, "statusfilter", sf);
        }
        if let Some(src) = params.source {
            append_query_param(&mut path, "source", src);
        }
        if let Some(since) = params.since {
            append_query_param(&mut path, "since", &since.to_string());
        }
        if let Some(until) = params.until {
            append_query_param(&mut path, "until", &until.to_string());
        }
        if let Some(tf) = params.type_filter {
            append_query_param(&mut path, "typefilter", tf);
        }
        if let Some(vmid) = params.vmid {
            append_query_param(&mut path, "vmid", &vmid.to_string());
        }
        if let Some(uf) = params.user_filter {
            append_query_param(&mut path, "userfilter", uf);
        }
        let mut items: Vec<TaskEntry> = self.request(Method::GET, &path, None).await?;
        for item in &mut items {
            if item.node.is_empty() {
                item.node = node.to_string();
            }
        }
        Ok(items)
    }

    pub async fn get_tasks(
        &self,
        node: &str,
        limit: usize,
        errors: bool,
        status_filter: Option<&str>,
        source: Option<&str>,
    ) -> Result<Vec<TaskEntry>> {
        self.get_tasks_with_params(
            node,
            &TaskListParams {
                limit,
                errors,
                status_filter,
                source,
                ..Default::default()
            },
        )
        .await
    }

    /// Poll `GET /nodes/{node}/tasks/{upid}/status` until stopped or `timeout_secs` elapses.
    pub async fn wait_for_task(
        &self,
        node: &str,
        upid: &str,
        timeout_secs: u64,
    ) -> Result<TaskStatus> {
        self.wait_for_task_with_interval(node, upid, timeout_secs, Duration::from_millis(200))
            .await
    }

    /// Poll task status with an explicit poll interval, failing on timeout or `exitstatus != "OK"`.
    pub async fn wait_for_task_with_interval(
        &self,
        node: &str,
        upid: &str,
        timeout_secs: u64,
        poll_interval: Duration,
    ) -> Result<TaskStatus> {
        let deadline =
            (timeout_secs > 0).then(|| Instant::now() + Duration::from_secs(timeout_secs));
        loop {
            let status = self.get_task_status(node, upid).await?;
            if status.is_stopped() {
                if status.is_ok() {
                    return Ok(status);
                }
                let exitstatus = status.exitstatus.unwrap_or_else(|| "unknown".to_string());
                return Err(PvectlError::TaskFailed {
                    node: node.to_string(),
                    upid: upid.to_string(),
                    exitstatus,
                });
            }
            let sleep_for = match deadline {
                Some(d) => {
                    let now = Instant::now();
                    if now >= d {
                        return Err(PvectlError::Timeout {
                            secs: timeout_secs,
                            context: format!("waiting for task '{upid}' on node '{node}'"),
                        });
                    }
                    poll_interval.min(d.saturating_duration_since(now))
                }
                None => poll_interval,
            };
            tokio::time::sleep(sleep_for).await;
        }
    }

    /// Extract a UPID string from a Proxmox API JSON response and poll it to completion.
    pub async fn wait_for_upid_value(
        &self,
        node: &str,
        upid_value: &Value,
        timeout_secs: u64,
    ) -> Result<TaskStatus> {
        let upid = upid_value
            .as_str()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .ok_or_else(|| {
                PvectlError::Other(format!(
                    "expected non-empty UPID string from node '{node}', got: {upid_value}"
                ))
            })?;
        self.wait_for_task(node, upid, timeout_secs).await
    }

    /// Create a QEMU VM via `POST /nodes/{node}/qemu` (returns task UPID).
    pub async fn create_vm(&self, node: &str, opts: &CreateVmOptions<'_>) -> Result<Value> {
        let path = format!("nodes/{node}/qemu");
        let mut payload = json!({
            "vmid": opts.vmid,
            "name": opts.name,
            "memory": opts.memory,
            "cores": opts.cores,
            "sockets": opts.sockets,
            "ostype": opts.ostype,
            "scsihw": opts.scsihw,
        });
        if let Some(disk) = opts.disk {
            payload["scsi0"] = json!(disk);
        }
        if let Some(net0) = opts.net0 {
            payload["net0"] = json!(net0);
        }
        if let Some(iso) = opts.iso {
            payload["ide2"] = json!(iso);
        }
        if opts.agent {
            payload["agent"] = json!("1");
        }
        if opts.start {
            payload["start"] = json!(1);
        }
        for (k, v) in opts.extra {
            payload[k] = json!(v);
        }
        self.request(Method::POST, &path, Some(&payload)).await
    }

    /// Restore a QEMU VM from a vzdump archive via `POST /nodes/{node}/qemu` (`archive=...`).
    pub async fn restore_vm(&self, node: &str, opts: &RestoreVmOptions<'_>) -> Result<Value> {
        let path = format!("nodes/{node}/qemu");
        let mut payload = json!({
            "vmid": opts.vmid,
            "archive": opts.archive,
        });
        if let Some(storage) = opts.storage {
            payload["storage"] = json!(storage);
        }
        if opts.force {
            payload["force"] = json!(1);
        }
        if opts.start {
            payload["start"] = json!(1);
        }
        self.request(Method::POST, &path, Some(&payload)).await
    }

    /// Migrate a guest to another cluster node (`POST /nodes/{node}/{kind}/{vmid}/migrate`).
    pub async fn migrate_guest(
        &self,
        node: &str,
        kind: GuestKind,
        vmid: u64,
        target: &str,
        online: bool,
    ) -> Result<Value> {
        let path = format!("nodes/{node}/{}/{vmid}/migrate", kind.api_segment());
        let mut payload = json!({ "target": target });
        if online {
            match kind {
                GuestKind::Qemu => payload["online"] = json!(1),
                GuestKind::Lxc => payload["restart"] = json!(1),
            }
        }
        self.request(Method::POST, &path, Some(&payload)).await
    }

    /// Convert a guest into a template (`POST /nodes/{node}/{kind}/{vmid}/template`).
    pub async fn template_guest(&self, node: &str, kind: GuestKind, vmid: u64) -> Result<Value> {
        let path = format!("nodes/{node}/{}/{vmid}/template", kind.api_segment());
        self.request(Method::POST, &path, None).await
    }

    /// Resize a guest disk (`PUT /nodes/{node}/{kind}/{vmid}/resize`).
    pub async fn resize_guest_disk(
        &self,
        node: &str,
        kind: GuestKind,
        vmid: u64,
        disk: &str,
        size: &str,
    ) -> Result<Value> {
        let path = format!("nodes/{node}/{}/{vmid}/resize", kind.api_segment());
        let payload = json!({ "disk": disk, "size": size });
        self.request(Method::PUT, &path, Some(&payload)).await
    }

    /// Fetch task log lines (`GET /nodes/{node}/tasks/{upid}/log`).
    pub async fn get_task_log(
        &self,
        node: &str,
        upid: &str,
        limit: Option<usize>,
    ) -> Result<Vec<LogEntry>> {
        let encoded_upid = encode_path_segment(upid);
        let mut path = format!("nodes/{node}/tasks/{encoded_upid}/log");
        if let Some(n) = limit {
            path.push_str(&format!("?limit={n}"));
        }
        self.request(Method::GET, &path, None).await
    }

    /// List volumes in a storage pool (`GET /nodes/{node}/storage/{storage}/content`).
    pub async fn get_storage_content(
        &self,
        node: &str,
        storage: &str,
        content: Option<&str>,
    ) -> Result<Vec<StorageContentEntry>> {
        let encoded_storage = encode_path_segment(storage);
        let mut path = format!("nodes/{node}/storage/{encoded_storage}/content");
        if let Some(ct) = content {
            let qs = url::form_urlencoded::Serializer::new(String::new())
                .append_pair("content", ct)
                .finish();
            path.push('?');
            path.push_str(&qs);
        }
        let mut items: Vec<StorageContentEntry> = self.request(Method::GET, &path, None).await?;
        for item in &mut items {
            if item.node.is_empty() {
                item.node = node.to_string();
            }
            if item.storage.is_empty() {
                item.storage = storage.to_string();
            }
        }
        Ok(items)
    }

    /// Download a remote file URL directly to node storage (`POST /nodes/{node}/storage/{storage}/download-url`).
    pub async fn download_storage_url(
        &self,
        node: &str,
        storage: &str,
        opts: &DownloadUrlOptions<'_>,
    ) -> Result<Value> {
        let encoded_storage = encode_path_segment(storage);
        let path = format!("nodes/{node}/storage/{encoded_storage}/download-url");
        let mut payload = json!({
            "url": opts.url,
            "filename": opts.filename,
            "content": opts.content,
        });
        if let Some(cs) = opts.checksum {
            payload["checksum"] = json!(cs);
        }
        if let Some(algo) = opts.checksum_algorithm {
            payload["checksum-algorithm"] = json!(algo);
        }
        self.request(Method::POST, &path, Some(&payload)).await
    }

    /// Read a file inside a QEMU VM via the Guest Agent (`GET /nodes/{node}/qemu/{vmid}/agent/file-read`).
    pub async fn agent_file_read(
        &self,
        node: &str,
        vmid: u64,
        file: &str,
    ) -> Result<AgentFileReadResponse> {
        let qs = url::form_urlencoded::Serializer::new(String::new())
            .append_pair("file", file)
            .finish();
        let path = format!("nodes/{node}/qemu/{vmid}/agent/file-read?{qs}");
        self.request(Method::GET, &path, None).await
    }

    /// Write a file inside a QEMU VM via the Guest Agent (`POST /nodes/{node}/qemu/{vmid}/agent/file-write`).
    pub async fn agent_file_write(
        &self,
        node: &str,
        vmid: u64,
        file: &str,
        content: &str,
        encode: Option<bool>,
    ) -> Result<()> {
        let path = format!("nodes/{node}/qemu/{vmid}/agent/file-write");
        let mut payload = json!({
            "file": file,
            "content": content,
        });
        if let Some(enc) = encode {
            payload["encode"] = json!(if enc { 1 } else { 0 });
        }
        let _: Value = self.request(Method::POST, &path, Some(&payload)).await?;
        Ok(())
    }

    /// Fetch RRD telemetry datapoints for a Proxmox node (`GET /nodes/{node}/rrddata`).
    pub async fn get_node_rrddata(&self, node: &str, timeframe: &str) -> Result<Vec<RrdDataPoint>> {
        let qs = url::form_urlencoded::Serializer::new(String::new())
            .append_pair("timeframe", timeframe)
            .finish();
        let path = format!("nodes/{node}/rrddata?{qs}");
        self.request(Method::GET, &path, None).await
    }

    /// Fetch RRD telemetry datapoints for a guest (`GET /nodes/{node}/{kind}/{vmid}/rrddata`).
    pub async fn get_guest_rrddata(
        &self,
        node: &str,
        kind: GuestKind,
        vmid: u64,
        timeframe: &str,
    ) -> Result<Vec<RrdDataPoint>> {
        let qs = url::form_urlencoded::Serializer::new(String::new())
            .append_pair("timeframe", timeframe)
            .finish();
        let path = format!("nodes/{node}/{}/{vmid}/rrddata?{qs}", kind.api_segment());
        self.request(Method::GET, &path, None).await
    }

    // --- Tier 2: Hardware & Cluster Mappings (#58) ---

    /// List host PCI devices (`GET /nodes/{node}/hardware/pci`).
    pub async fn get_pci_devices(&self, node: &str) -> Result<Vec<PciDevice>> {
        let path = format!("nodes/{node}/hardware/pci");
        let mut items: Vec<PciDevice> = self.request(Method::GET, &path, None).await?;
        for item in &mut items {
            if item.node.is_empty() {
                item.node = node.to_string();
            }
        }
        Ok(items)
    }

    /// List cluster hardware mappings (`GET /cluster/mapping/{pci,usb}`).
    pub async fn get_cluster_mappings(&self, kind: &str) -> Result<Vec<ClusterMapping>> {
        let path = format!("cluster/mapping/{kind}");
        self.request(Method::GET, &path, None).await
    }

    /// Create a cluster hardware mapping (`POST /cluster/mapping/{pci,usb}`).
    pub async fn create_cluster_mapping(&self, kind: &str, payload: &Value) -> Result<Value> {
        let path = format!("cluster/mapping/{kind}");
        self.request(Method::POST, &path, Some(payload)).await
    }

    /// Update a cluster hardware mapping (`PUT /cluster/mapping/{pci,usb}/{id}`).
    pub async fn update_cluster_mapping(
        &self,
        kind: &str,
        id: &str,
        payload: &Value,
    ) -> Result<Value> {
        let encoded_id = encode_path_segment(id);
        let path = format!("cluster/mapping/{kind}/{encoded_id}");
        self.request(Method::PUT, &path, Some(payload)).await
    }

    /// Delete a cluster hardware mapping (`DELETE /cluster/mapping/{pci,usb}/{id}`).
    pub async fn delete_cluster_mapping(&self, kind: &str, id: &str) -> Result<Value> {
        let encoded_id = encode_path_segment(id);
        let path = format!("cluster/mapping/{kind}/{encoded_id}");
        self.request(Method::DELETE, &path, None).await
    }

    // --- Tier 2: Node System (#59) ---

    /// List host systemd services (`GET /nodes/{node}/services`).
    pub async fn get_node_services(&self, node: &str) -> Result<Vec<NodeService>> {
        let path = format!("nodes/{node}/services");
        let mut items: Vec<NodeService> = self.request(Method::GET, &path, None).await?;
        for item in &mut items {
            if item.node.is_empty() {
                item.node = node.to_string();
            }
        }
        Ok(items)
    }

    /// Control a host systemd service (`POST /nodes/{node}/services/{service}/{action}`).
    pub async fn manage_node_service(
        &self,
        node: &str,
        service: &str,
        action: &str,
    ) -> Result<Value> {
        let encoded_service = encode_path_segment(service);
        let path = format!("nodes/{node}/services/{encoded_service}/{action}");
        self.request(Method::POST, &path, None).await
    }

    /// List available APT package updates (`GET /nodes/{node}/apt/update`).
    pub async fn get_apt_updates(&self, node: &str) -> Result<Vec<AptUpdate>> {
        let path = format!("nodes/{node}/apt/update");
        let mut items: Vec<AptUpdate> = self.request(Method::GET, &path, None).await?;
        for item in &mut items {
            if item.node.is_empty() {
                item.node = node.to_string();
            }
        }
        Ok(items)
    }

    /// Refresh APT package index (`POST /nodes/{node}/apt/update`, returns UPID).
    pub async fn run_apt_update(&self, node: &str, notify: bool) -> Result<Value> {
        let path = format!("nodes/{node}/apt/update");
        let payload = json!({ "notify": 1 });
        let body = notify.then_some(&payload);
        self.request(Method::POST, &path, body).await
    }

    /// List installed Proxmox package versions (`GET /nodes/{node}/apt/versions`).
    pub async fn get_apt_versions(&self, node: &str) -> Result<Vec<AptVersion>> {
        let path = format!("nodes/{node}/apt/versions");
        let mut items: Vec<AptVersion> = self.request(Method::GET, &path, None).await?;
        for item in &mut items {
            if item.node.is_empty() {
                item.node = node.to_string();
            }
        }
        Ok(items)
    }

    /// Inspect configured APT repositories (`GET /nodes/{node}/apt/repositories`).
    pub async fn get_apt_repositories(&self, node: &str) -> Result<AptRepositoriesResponse> {
        let path = format!("nodes/{node}/apt/repositories");
        let mut res: AptRepositoriesResponse = self.request(Method::GET, &path, None).await?;
        if res.node.is_empty() {
            res.node = node.to_string();
        }
        Ok(res)
    }

    /// Add a standard APT repository handle (`PUT /nodes/{node}/apt/repositories`).
    pub async fn add_apt_repository(&self, node: &str, handle: &str) -> Result<Value> {
        let path = format!("nodes/{node}/apt/repositories");
        let payload = json!({ "handle": handle });
        self.request(Method::PUT, &path, Some(&payload)).await
    }

    /// Enable or disable an APT repository entry (`POST /nodes/{node}/apt/repositories`).
    pub async fn change_apt_repository_state(
        &self,
        node: &str,
        repo_path: &str,
        index: usize,
        enabled: bool,
    ) -> Result<Value> {
        let path = format!("nodes/{node}/apt/repositories");
        let payload = json!({
            "path": repo_path,
            "index": index,
            "enabled": if enabled { 1 } else { 0 },
        });
        self.request(Method::POST, &path, Some(&payload)).await
    }

    /// List TLS certificates (`GET /nodes/{node}/certificates/info`).
    pub async fn get_node_certificates(&self, node: &str) -> Result<Vec<NodeCertificate>> {
        let path = format!("nodes/{node}/certificates/info");
        let mut items: Vec<NodeCertificate> = self.request(Method::GET, &path, None).await?;
        for item in &mut items {
            if item.node.is_empty() {
                item.node = node.to_string();
            }
        }
        Ok(items)
    }

    /// Renew (`PUT`) or order (`POST`) ACME certificate (`.../certificates/acme/certificate`).
    pub async fn renew_acme_certificate(
        &self,
        node: &str,
        force: bool,
        order: bool,
    ) -> Result<Value> {
        let path = format!("nodes/{node}/certificates/acme/certificate");
        let method = if order { Method::POST } else { Method::PUT };
        let payload = json!({ "force": 1 });
        let body = force.then_some(&payload);
        self.request(method, &path, body).await
    }

    /// Upload custom TLS certificate and private key (`POST /nodes/{node}/certificates/custom`).
    pub async fn upload_custom_certificate(
        &self,
        node: &str,
        certificates: &str,
        key: &str,
        force: bool,
        restart: bool,
    ) -> Result<Value> {
        let path = format!("nodes/{node}/certificates/custom");
        let payload = json!({
            "certificates": certificates,
            "key": key,
            "force": if force { 1 } else { 0 },
            "restart": if restart { 1 } else { 0 },
        });
        self.request(Method::POST, &path, Some(&payload)).await
    }

    /// Inspect node subscription status (`GET /nodes/{node}/subscription`).
    pub async fn get_node_subscription(&self, node: &str) -> Result<NodeSubscription> {
        let path = format!("nodes/{node}/subscription");
        let mut sub: NodeSubscription = self.request(Method::GET, &path, None).await?;
        if sub.node.is_empty() {
            sub.node = node.to_string();
        }
        Ok(sub)
    }

    /// Set node subscription key (`PUT /nodes/{node}/subscription`).
    pub async fn set_node_subscription(&self, node: &str, key: &str) -> Result<Value> {
        let path = format!("nodes/{node}/subscription");
        let payload = json!({ "key": key });
        self.request(Method::PUT, &path, Some(&payload)).await
    }

    // --- Tier 2: Node Networking (#60) ---

    /// List node network interfaces (`GET /nodes/{node}/network`).
    pub async fn get_node_network(
        &self,
        node: &str,
        iface_type: Option<&str>,
    ) -> Result<Vec<NodeNetworkInterface>> {
        let mut path = format!("nodes/{node}/network");
        if let Some(t) = iface_type {
            let qs = url::form_urlencoded::Serializer::new(String::new())
                .append_pair("type", t)
                .finish();
            path.push('?');
            path.push_str(&qs);
        }
        let mut items: Vec<NodeNetworkInterface> = self.request(Method::GET, &path, None).await?;
        for item in &mut items {
            if item.node.is_empty() {
                item.node = node.to_string();
            }
        }
        Ok(items)
    }

    /// Create a node network interface (`POST /nodes/{node}/network`).
    pub async fn create_node_network(&self, node: &str, payload: &Value) -> Result<Value> {
        let path = format!("nodes/{node}/network");
        self.request(Method::POST, &path, Some(payload)).await
    }

    /// Update a node network interface (`PUT /nodes/{node}/network/{iface}`).
    pub async fn update_node_network(
        &self,
        node: &str,
        iface: &str,
        payload: &Value,
    ) -> Result<Value> {
        let encoded_iface = encode_path_segment(iface);
        let path = format!("nodes/{node}/network/{encoded_iface}");
        self.request(Method::PUT, &path, Some(payload)).await
    }

    /// Delete a node network interface (`DELETE /nodes/{node}/network/{iface}`).
    pub async fn delete_node_network(&self, node: &str, iface: &str) -> Result<Value> {
        let encoded_iface = encode_path_segment(iface);
        let path = format!("nodes/{node}/network/{encoded_iface}");
        self.request(Method::DELETE, &path, None).await
    }

    /// Apply pending network configuration changes (`PUT /nodes/{node}/network`, returns UPID or null).
    pub async fn apply_node_network(&self, node: &str) -> Result<Value> {
        let path = format!("nodes/{node}/network");
        self.request(Method::PUT, &path, None).await
    }

    /// Revert pending network configuration changes (`DELETE /nodes/{node}/network`).
    pub async fn revert_node_network(&self, node: &str) -> Result<Value> {
        let path = format!("nodes/{node}/network");
        self.request(Method::DELETE, &path, None).await
    }

    // --- Tier 2: Cluster Day-2 (#61) ---

    /// Read cluster event log (`GET /cluster/log`).
    pub async fn get_cluster_log(&self, max: Option<usize>) -> Result<Vec<ClusterLogEntry>> {
        let mut path = "cluster/log".to_string();
        if let Some(n) = max {
            path.push_str(&format!("?max={n}"));
        }
        self.request(Method::GET, &path, None).await
    }

    /// List cluster backup schedules (`GET /cluster/backup`).
    pub async fn get_backup_schedules(&self) -> Result<Vec<BackupSchedule>> {
        self.request(Method::GET, "cluster/backup", None).await
    }

    /// Create a cluster backup schedule (`POST /cluster/backup`).
    pub async fn create_backup_schedule(&self, payload: &Value) -> Result<Value> {
        self.request(Method::POST, "cluster/backup", Some(payload))
            .await
    }

    /// Update a cluster backup schedule (`PUT /cluster/backup/{id}`).
    pub async fn update_backup_schedule(&self, id: &str, payload: &Value) -> Result<Value> {
        let encoded_id = encode_path_segment(id);
        let path = format!("cluster/backup/{encoded_id}");
        self.request(Method::PUT, &path, Some(payload)).await
    }

    /// Delete a cluster backup schedule (`DELETE /cluster/backup/{id}`).
    pub async fn delete_backup_schedule(&self, id: &str) -> Result<Value> {
        let encoded_id = encode_path_segment(id);
        let path = format!("cluster/backup/{encoded_id}");
        self.request(Method::DELETE, &path, None).await
    }

    /// List cluster HA resources (`GET /cluster/ha/resources`).
    pub async fn get_ha_resources(&self) -> Result<Vec<HaResource>> {
        self.request(Method::GET, "cluster/ha/resources", None)
            .await
    }

    /// List cluster HA groups (`GET /cluster/ha/groups`).
    pub async fn get_ha_groups(&self) -> Result<Vec<HaGroup>> {
        self.request(Method::GET, "cluster/ha/groups", None).await
    }

    /// List cluster HA rules (`GET /cluster/ha/rules`, Proxmox VE 9+).
    pub async fn get_ha_rules(&self) -> Result<Vec<HaRule>> {
        self.request(Method::GET, "cluster/ha/rules", None).await
    }

    /// Create a cluster HA affinity rule (`POST /cluster/ha/rules`, Proxmox VE 9+).
    pub async fn add_ha_rule(&self, payload: &Value) -> Result<Value> {
        self.request(Method::POST, "cluster/ha/rules", Some(payload))
            .await
    }

    /// Update a cluster HA affinity rule (`PUT /cluster/ha/rules/{rule}`, Proxmox VE 9+).
    pub async fn update_ha_rule(&self, rule: &str, payload: &Value) -> Result<Value> {
        let encoded_rule = encode_path_segment(rule);
        let path = format!("cluster/ha/rules/{encoded_rule}");
        self.request(Method::PUT, &path, Some(payload)).await
    }

    /// Delete a cluster HA affinity rule (`DELETE /cluster/ha/rules/{rule}`, Proxmox VE 9+).
    pub async fn delete_ha_rule(&self, rule: &str) -> Result<Value> {
        let encoded_rule = encode_path_segment(rule);
        let path = format!("cluster/ha/rules/{encoded_rule}");
        self.request(Method::DELETE, &path, None).await
    }

    /// Add a cluster HA resource (`POST /cluster/ha/resources`).
    pub async fn add_ha_resource(&self, payload: &Value) -> Result<Value> {
        self.request(Method::POST, "cluster/ha/resources", Some(payload))
            .await
    }

    /// Update a cluster HA resource (`PUT /cluster/ha/resources/{sid}`).
    pub async fn update_ha_resource(&self, sid: &str, payload: &Value) -> Result<Value> {
        let encoded_sid = encode_path_segment(sid);
        let path = format!("cluster/ha/resources/{encoded_sid}");
        self.request(Method::PUT, &path, Some(payload)).await
    }

    /// Delete a cluster HA resource (`DELETE /cluster/ha/resources/{sid}`).
    pub async fn delete_ha_resource(&self, sid: &str) -> Result<Value> {
        let encoded_sid = encode_path_segment(sid);
        let path = format!("cluster/ha/resources/{encoded_sid}");
        self.request(Method::DELETE, &path, None).await
    }

    /// List resource pools (`GET /pools`).
    pub async fn get_pools(&self) -> Result<Vec<PoolSummary>> {
        self.request(Method::GET, "pools", None).await
    }

    /// Fetch resource pool details (`GET /pools/{poolid}`).
    pub async fn get_pool(&self, poolid: &str) -> Result<PoolDetails> {
        let encoded_id = encode_path_segment(poolid);
        let path = format!("pools/{encoded_id}");
        let mut details: PoolDetails = self.request(Method::GET, &path, None).await?;
        if details.poolid.is_empty() {
            details.poolid = poolid.to_string();
        }
        Ok(details)
    }

    /// Create a resource pool (`POST /pools`).
    pub async fn create_pool(&self, poolid: &str, comment: Option<&str>) -> Result<Value> {
        let mut map = serde_json::Map::new();
        map.insert("poolid".to_string(), Value::String(poolid.to_string()));
        if let Some(c) = comment {
            map.insert("comment".to_string(), Value::String(c.to_string()));
        }
        self.request(Method::POST, "pools", Some(&Value::Object(map)))
            .await
    }

    /// Update a resource pool (`PUT /pools/{poolid}`).
    pub async fn update_pool(&self, poolid: &str, payload: &Value) -> Result<Value> {
        let encoded_id = encode_path_segment(poolid);
        let path = format!("pools/{encoded_id}");
        self.request(Method::PUT, &path, Some(payload)).await
    }

    /// Delete a resource pool (`DELETE /pools/{poolid}`).
    pub async fn delete_pool(&self, poolid: &str) -> Result<Value> {
        let encoded_id = encode_path_segment(poolid);
        let path = format!("pools/{encoded_id}");
        self.request(Method::DELETE, &path, None).await
    }

    /// List cluster replication jobs (`GET /cluster/replication`).
    pub async fn get_replication_jobs(&self) -> Result<Vec<ReplicationJob>> {
        self.request(Method::GET, "cluster/replication", None).await
    }

    /// Create a cluster replication job (`POST /cluster/replication`).
    pub async fn create_replication_job(&self, payload: &Value) -> Result<Value> {
        self.request(Method::POST, "cluster/replication", Some(payload))
            .await
    }

    /// Update a cluster replication job (`PUT /cluster/replication/{id}`).
    pub async fn update_replication_job(&self, id: &str, payload: &Value) -> Result<Value> {
        let encoded_id = encode_path_segment(id);
        let path = format!("cluster/replication/{encoded_id}");
        self.request(Method::PUT, &path, Some(payload)).await
    }

    /// Delete a cluster replication job (`DELETE /cluster/replication/{id}`).
    pub async fn delete_replication_job(&self, id: &str, force: bool, keep: bool) -> Result<Value> {
        let encoded_id = encode_path_segment(id);
        let mut path = format!("cluster/replication/{encoded_id}");
        let mut pairs: Vec<(&str, &str)> = Vec::new();
        if force {
            pairs.push(("force", "1"));
        }
        if keep {
            pairs.push(("keep", "1"));
        }
        if !pairs.is_empty() {
            let mut ser = url::form_urlencoded::Serializer::new(String::new());
            for (k, v) in pairs {
                ser.append_pair(k, v);
            }
            path.push('?');
            path.push_str(&ser.finish());
        }
        self.request(Method::DELETE, &path, None).await
    }

    // --- Tier 3: Ceph ---

    /// Fetch Ceph status for a node (`GET /nodes/{node}/ceph/status`).
    pub async fn get_ceph_status(&self, node: &str) -> Result<Value> {
        let encoded_node = encode_path_segment(node);
        let path = format!("nodes/{encoded_node}/ceph/status");
        self.request(Method::GET, &path, None).await
    }

    /// Fetch cluster-wide Ceph status (`GET /cluster/ceph/status`).
    pub async fn get_cluster_ceph_status(&self) -> Result<Value> {
        self.request(Method::GET, "cluster/ceph/status", None).await
    }

    /// List Ceph pools on a node (`GET /nodes/{node}/ceph/pool`).
    pub async fn get_ceph_pools(&self, node: &str) -> Result<Vec<CephPool>> {
        let encoded_node = encode_path_segment(node);
        let path = format!("nodes/{encoded_node}/ceph/pool");
        let mut pools: Vec<CephPool> = self.request(Method::GET, &path, None).await?;
        for pool in &mut pools {
            if pool.node.is_empty() {
                pool.node = node.to_string();
            }
        }
        Ok(pools)
    }

    /// Create a Ceph pool on a node (`POST /nodes/{node}/ceph/pool`).
    pub async fn create_ceph_pool(&self, node: &str, payload: &Value) -> Result<Value> {
        let encoded_node = encode_path_segment(node);
        let path = format!("nodes/{encoded_node}/ceph/pool");
        self.request(Method::POST, &path, Some(payload)).await
    }

    /// Delete a Ceph pool on a node (`DELETE /nodes/{node}/ceph/pool/{name}?remove_storages={1|0}`).
    pub async fn delete_ceph_pool(
        &self,
        node: &str,
        name: &str,
        remove_storages: bool,
    ) -> Result<Value> {
        let encoded_node = encode_path_segment(node);
        let encoded_name = encode_path_segment(name);
        let flag = if remove_storages { "1" } else { "0" };
        let path = format!("nodes/{encoded_node}/ceph/pool/{encoded_name}?remove_storages={flag}");
        self.request(Method::DELETE, &path, None).await
    }

    /// Fetch raw Ceph OSD tree/list for a node (`GET /nodes/{node}/ceph/osd`).
    pub async fn get_ceph_osds(&self, node: &str) -> Result<Value> {
        let encoded_node = encode_path_segment(node);
        let path = format!("nodes/{encoded_node}/ceph/osd");
        self.request(Method::GET, &path, None).await
    }

    /// List Ceph monitors on a node (`GET /nodes/{node}/ceph/mon`).
    pub async fn get_ceph_monitors(&self, node: &str) -> Result<Vec<CephMonitor>> {
        let encoded_node = encode_path_segment(node);
        let path = format!("nodes/{encoded_node}/ceph/mon");
        let mut mons: Vec<CephMonitor> = self.request(Method::GET, &path, None).await?;
        for mon in &mut mons {
            if mon.node.is_empty() {
                mon.node = node.to_string();
            }
        }
        Ok(mons)
    }

    // --- Tier 3: Firewall ---

    /// List firewall rules (`GET {base_path}/rules`).
    pub async fn get_firewall_rules(&self, base_path: &str) -> Result<Vec<FirewallRule>> {
        let path = format!("{}/rules", base_path.trim_end_matches('/'));
        self.request(Method::GET, &path, None).await
    }

    /// Add a firewall rule (`POST {base_path}/rules`).
    pub async fn add_firewall_rule(&self, base_path: &str, payload: &Value) -> Result<Value> {
        let path = format!("{}/rules", base_path.trim_end_matches('/'));
        self.request(Method::POST, &path, Some(payload)).await
    }

    /// Delete a firewall rule (`DELETE {base_path}/rules/{pos}`).
    pub async fn delete_firewall_rule(&self, base_path: &str, pos: u64) -> Result<Value> {
        let path = format!("{}/rules/{pos}", base_path.trim_end_matches('/'));
        self.request(Method::DELETE, &path, None).await
    }

    /// List firewall aliases (`GET {base_path}/aliases`).
    pub async fn get_firewall_aliases(&self, base_path: &str) -> Result<Vec<FirewallAlias>> {
        let path = format!("{}/aliases", base_path.trim_end_matches('/'));
        self.request(Method::GET, &path, None).await
    }

    /// Create a firewall alias (`POST {base_path}/aliases`).
    pub async fn create_firewall_alias(&self, base_path: &str, payload: &Value) -> Result<Value> {
        let path = format!("{}/aliases", base_path.trim_end_matches('/'));
        self.request(Method::POST, &path, Some(payload)).await
    }

    /// Update a firewall alias (`PUT {base_path}/aliases/{name}`).
    pub async fn update_firewall_alias(
        &self,
        base_path: &str,
        name: &str,
        payload: &Value,
    ) -> Result<Value> {
        let encoded_name = encode_path_segment(name);
        let path = format!("{}/aliases/{encoded_name}", base_path.trim_end_matches('/'));
        self.request(Method::PUT, &path, Some(payload)).await
    }

    /// Delete a firewall alias (`DELETE {base_path}/aliases/{name}`).
    pub async fn delete_firewall_alias(&self, base_path: &str, name: &str) -> Result<Value> {
        let encoded_name = encode_path_segment(name);
        let path = format!("{}/aliases/{encoded_name}", base_path.trim_end_matches('/'));
        self.request(Method::DELETE, &path, None).await
    }

    /// List cluster firewall security groups (`GET /cluster/firewall/groups`).
    pub async fn get_security_groups(&self) -> Result<Vec<FirewallSecurityGroup>> {
        self.request(Method::GET, "cluster/firewall/groups", None)
            .await
    }

    /// Create a cluster firewall security group (`POST /cluster/firewall/groups`).
    pub async fn create_security_group(&self, group: &str, comment: Option<&str>) -> Result<Value> {
        let mut map = serde_json::Map::new();
        map.insert("group".to_string(), Value::String(group.to_string()));
        if let Some(c) = comment {
            map.insert("comment".to_string(), Value::String(c.to_string()));
        }
        self.request(
            Method::POST,
            "cluster/firewall/groups",
            Some(&Value::Object(map)),
        )
        .await
    }

    /// Delete a cluster firewall security group (`DELETE /cluster/firewall/groups/{group}`).
    pub async fn delete_security_group(&self, group: &str) -> Result<Value> {
        let encoded_group = encode_path_segment(group);
        let path = format!("cluster/firewall/groups/{encoded_group}");
        self.request(Method::DELETE, &path, None).await
    }

    /// List rules inside a firewall security group (`GET /cluster/firewall/groups/{group}`).
    pub async fn get_security_group_rules(&self, group: &str) -> Result<Vec<FirewallRule>> {
        let encoded_group = encode_path_segment(group);
        let path = format!("cluster/firewall/groups/{encoded_group}");
        self.request(Method::GET, &path, None).await
    }

    /// Add a rule to a firewall security group (`POST /cluster/firewall/groups/{group}`).
    pub async fn add_security_group_rule(&self, group: &str, payload: &Value) -> Result<Value> {
        let encoded_group = encode_path_segment(group);
        let path = format!("cluster/firewall/groups/{encoded_group}");
        self.request(Method::POST, &path, Some(payload)).await
    }

    /// Delete a rule from a firewall security group (`DELETE /cluster/firewall/groups/{group}/{pos}`).
    pub async fn delete_security_group_rule(&self, group: &str, pos: u64) -> Result<Value> {
        let encoded_group = encode_path_segment(group);
        let path = format!("cluster/firewall/groups/{encoded_group}/{pos}");
        self.request(Method::DELETE, &path, None).await
    }

    // --- Tier 3: SDN ---

    /// List SDN zones (`GET /cluster/sdn/zones`).
    pub async fn get_sdn_zones(&self) -> Result<Vec<SdnZone>> {
        self.request(Method::GET, "cluster/sdn/zones", None).await
    }

    /// Create an SDN zone (`POST /cluster/sdn/zones`).
    pub async fn create_sdn_zone(&self, payload: &Value) -> Result<Value> {
        self.request(Method::POST, "cluster/sdn/zones", Some(payload))
            .await
    }

    /// Delete an SDN zone (`DELETE /cluster/sdn/zones/{zone}`).
    pub async fn delete_sdn_zone(&self, zone: &str) -> Result<Value> {
        let encoded_zone = encode_path_segment(zone);
        let path = format!("cluster/sdn/zones/{encoded_zone}");
        self.request(Method::DELETE, &path, None).await
    }

    /// List SDN vnets (`GET /cluster/sdn/vnets`).
    pub async fn get_sdn_vnets(&self) -> Result<Vec<SdnVnet>> {
        self.request(Method::GET, "cluster/sdn/vnets", None).await
    }

    /// Create an SDN vnet (`POST /cluster/sdn/vnets`).
    pub async fn create_sdn_vnet(&self, payload: &Value) -> Result<Value> {
        self.request(Method::POST, "cluster/sdn/vnets", Some(payload))
            .await
    }

    /// Delete an SDN vnet (`DELETE /cluster/sdn/vnets/{vnet}`).
    pub async fn delete_sdn_vnet(&self, vnet: &str) -> Result<Value> {
        let encoded_vnet = encode_path_segment(vnet);
        let path = format!("cluster/sdn/vnets/{encoded_vnet}");
        self.request(Method::DELETE, &path, None).await
    }

    /// Apply pending SDN changes across the cluster (`PUT /cluster/sdn`).
    pub async fn apply_sdn(&self) -> Result<Value> {
        self.request(Method::PUT, "cluster/sdn", None).await
    }

    // --- Tier 3: RBAC Access ---

    /// List RBAC users (`GET /access/users`).
    pub async fn get_users(&self) -> Result<Vec<AccessUser>> {
        self.request(Method::GET, "access/users", None).await
    }

    /// Create an RBAC user (`POST /access/users`).
    pub async fn create_user(&self, payload: &Value) -> Result<Value> {
        self.request(Method::POST, "access/users", Some(payload))
            .await
    }

    /// Delete an RBAC user (`DELETE /access/users/{userid}`).
    pub async fn delete_user(&self, userid: &str) -> Result<Value> {
        let encoded_id = encode_path_segment(userid);
        let path = format!("access/users/{encoded_id}");
        self.request(Method::DELETE, &path, None).await
    }

    /// List RBAC roles (`GET /access/roles`).
    pub async fn get_roles(&self) -> Result<Vec<AccessRole>> {
        self.request(Method::GET, "access/roles", None).await
    }

    /// Create an RBAC role (`POST /access/roles`).
    pub async fn create_role(&self, roleid: &str, privs: &str) -> Result<Value> {
        let payload = json!({ "roleid": roleid, "privs": privs });
        self.request(Method::POST, "access/roles", Some(&payload))
            .await
    }

    /// Update an RBAC role (`PUT /access/roles/{roleid}`).
    pub async fn update_role(&self, roleid: &str, privs: &str, append: bool) -> Result<Value> {
        let encoded_id = encode_path_segment(roleid);
        let path = format!("access/roles/{encoded_id}");
        let mut map = serde_json::Map::new();
        map.insert("privs".to_string(), Value::String(privs.to_string()));
        if append {
            map.insert("append".to_string(), Value::from(1));
        }
        self.request(Method::PUT, &path, Some(&Value::Object(map)))
            .await
    }

    /// Delete an RBAC role (`DELETE /access/roles/{roleid}`).
    pub async fn delete_role(&self, roleid: &str) -> Result<Value> {
        let encoded_id = encode_path_segment(roleid);
        let path = format!("access/roles/{encoded_id}");
        self.request(Method::DELETE, &path, None).await
    }

    /// List RBAC ACL entries (`GET /access/acl`).
    pub async fn get_acls(&self) -> Result<Vec<AccessAcl>> {
        self.request(Method::GET, "access/acl", None).await
    }

    /// Update an RBAC ACL (`PUT /access/acl`).
    pub async fn update_acl(&self, payload: &Value) -> Result<Value> {
        self.request(Method::PUT, "access/acl", Some(payload)).await
    }

    // --- Tier 3: Remaining Infrastructure Utilities ---

    /// List external metric servers (`GET /cluster/metrics/server`).
    pub async fn get_metric_servers(&self) -> Result<Vec<MetricServer>> {
        self.request(Method::GET, "cluster/metrics/server", None)
            .await
    }

    /// Fetch external metric server configuration (`GET /cluster/metrics/server/{id}`).
    pub async fn get_metric_server(&self, id: &str) -> Result<Value> {
        let encoded_id = encode_path_segment(id);
        let path = format!("cluster/metrics/server/{encoded_id}");
        self.request(Method::GET, &path, None).await
    }

    /// Create an external metric server (`POST /cluster/metrics/server`).
    pub async fn create_metric_server(&self, payload: &Value) -> Result<Value> {
        self.request(Method::POST, "cluster/metrics/server", Some(payload))
            .await
    }

    /// Update an external metric server (`PUT /cluster/metrics/server/{id}`).
    pub async fn update_metric_server(&self, id: &str, payload: &Value) -> Result<Value> {
        let encoded_id = encode_path_segment(id);
        let path = format!("cluster/metrics/server/{encoded_id}");
        self.request(Method::PUT, &path, Some(payload)).await
    }

    /// Delete an external metric server (`DELETE /cluster/metrics/server/{id}`).
    pub async fn delete_metric_server(&self, id: &str) -> Result<Value> {
        let encoded_id = encode_path_segment(id);
        let path = format!("cluster/metrics/server/{encoded_id}");
        self.request(Method::DELETE, &path, None).await
    }

    /// Add a cluster storage definition (`POST /storage`).
    pub async fn add_storage_definition(&self, payload: &Value) -> Result<Value> {
        self.request(Method::POST, "storage", Some(payload)).await
    }

    /// Update a cluster storage definition (`PUT /storage/{storage}`).
    pub async fn update_storage_definition(&self, storage: &str, payload: &Value) -> Result<Value> {
        let encoded_storage = encode_path_segment(storage);
        let path = format!("storage/{encoded_storage}");
        self.request(Method::PUT, &path, Some(payload)).await
    }

    /// Delete a cluster storage definition (`DELETE /storage/{storage}`).
    pub async fn delete_storage_definition(&self, storage: &str) -> Result<Value> {
        let encoded_storage = encode_path_segment(storage);
        let path = format!("storage/{encoded_storage}");
        self.request(Method::DELETE, &path, None).await
    }

    /// Create a new Proxmox VE cluster (`POST /cluster/config`).
    pub async fn create_cluster(&self, payload: &Value) -> Result<Value> {
        self.request(Method::POST, "cluster/config", Some(payload))
            .await
    }

    /// Fetch cluster join metadata and fingerprint (`GET /cluster/config/join`).
    pub async fn get_cluster_join_info(&self) -> Result<Value> {
        self.request(Method::GET, "cluster/config/join", None).await
    }

    /// Join an existing Proxmox VE cluster (`POST /cluster/config/join`).
    pub async fn join_cluster(&self, payload: &Value) -> Result<Value> {
        self.request(Method::POST, "cluster/config/join", Some(payload))
            .await
    }

    // --- Tier 4: Final Parity, Storage Discovery, Disks, Host Admin, Agent & RBAC (#67-#72) ---

    /// List cluster-wide storage definitions (`GET /storage`).
    pub async fn get_storage_definitions(&self) -> Result<Vec<StorageDefinition>> {
        self.request(Method::GET, "storage", None).await
    }

    /// Inspect single storage volume metadata (`GET /nodes/{node}/storage/{storage}/content/{volid}`).
    pub async fn get_storage_volume_info(
        &self,
        node: &str,
        storage: &str,
        volid: &str,
    ) -> Result<Value> {
        let path = format!(
            "nodes/{}/storage/{}/content/{}",
            encode_path_segment(node),
            encode_path_segment(storage),
            encode_path_segment(volid)
        );
        self.request(Method::GET, &path, None).await
    }

    /// Scan local/remote storage targets (`GET /nodes/{node}/scan/{type}`).
    pub async fn scan_storage(
        &self,
        node: &str,
        scan_type: &str,
        params: &[(&str, String)],
    ) -> Result<Vec<Value>> {
        let mut path = format!(
            "nodes/{}/scan/{}",
            encode_path_segment(node),
            encode_path_segment(scan_type)
        );
        for (k, v) in params {
            append_query_param(&mut path, k, v);
        }
        self.request(Method::GET, &path, None).await
    }

    /// Dry-run backup retention pruning (`GET /nodes/{node}/storage/{storage}/prunebackups`).
    pub async fn dry_run_prune_backups(
        &self,
        node: &str,
        storage: &str,
        params: &[(&str, String)],
    ) -> Result<Vec<PruneBackupEntry>> {
        let mut path = format!(
            "nodes/{}/storage/{}/prunebackups",
            encode_path_segment(node),
            encode_path_segment(storage)
        );
        for (k, v) in params {
            append_query_param(&mut path, k, v);
        }
        self.request(Method::GET, &path, None).await
    }

    /// Prune backups on a storage (`DELETE /nodes/{node}/storage/{storage}/prunebackups`).
    pub async fn prune_backups(
        &self,
        node: &str,
        storage: &str,
        params: &[(&str, String)],
    ) -> Result<Value> {
        let mut path = format!(
            "nodes/{}/storage/{}/prunebackups",
            encode_path_segment(node),
            encode_path_segment(storage)
        );
        for (k, v) in params {
            append_query_param(&mut path, k, v);
        }
        self.request(Method::DELETE, &path, None).await
    }

    /// Refresh node subscription status (`POST /nodes/{node}/subscription`).
    pub async fn update_node_subscription(&self, node: &str, force: bool) -> Result<Value> {
        let path = format!("nodes/{}/subscription", encode_path_segment(node));
        let payload = if force {
            Some(json!({ "force": 1 }))
        } else {
            None
        };
        self.request(Method::POST, &path, payload.as_ref()).await
    }

    /// Cancel a running node task (`DELETE /nodes/{node}/tasks/{upid}`).
    pub async fn stop_task(&self, node: &str, upid: &str) -> Result<Value> {
        let path = format!(
            "nodes/{}/tasks/{}",
            encode_path_segment(node),
            encode_path_segment(upid)
        );
        self.request(Method::DELETE, &path, None).await
    }

    /// List physical disks on a node (`GET /nodes/{node}/disks/list`).
    pub async fn get_node_disks(
        &self,
        node: &str,
        include_partitions: bool,
        skip_smart: bool,
        disk_type: Option<&str>,
    ) -> Result<Vec<NodeDisk>> {
        let mut path = format!("nodes/{}/disks/list", encode_path_segment(node));
        if include_partitions {
            append_query_param(&mut path, "include-partitions", "1");
        }
        if skip_smart {
            append_query_param(&mut path, "skipsmart", "1");
        }
        if let Some(t) = disk_type.filter(|s| !s.trim().is_empty()) {
            append_query_param(&mut path, "type", t.trim());
        }
        let mut disks: Vec<NodeDisk> = self.request(Method::GET, &path, None).await?;
        for d in &mut disks {
            if d.node.is_empty() {
                d.node = node.to_string();
            }
        }
        Ok(disks)
    }

    /// Inspect SMART health for a node disk (`GET /nodes/{node}/disks/smart`).
    pub async fn get_node_disk_smart(
        &self,
        node: &str,
        disk: &str,
        health_only: bool,
    ) -> Result<DiskSmart> {
        let mut path = format!("nodes/{}/disks/smart", encode_path_segment(node));
        append_query_param(&mut path, "disk", disk);
        if health_only {
            append_query_param(&mut path, "healthonly", "1");
        }
        self.request(Method::GET, &path, None).await
    }

    /// List ZFS pools on a node (`GET /nodes/{node}/disks/zfs`).
    pub async fn get_node_zfs_pools(&self, node: &str) -> Result<Vec<ZfsPool>> {
        let path = format!("nodes/{}/disks/zfs", encode_path_segment(node));
        let mut pools: Vec<ZfsPool> = self.request(Method::GET, &path, None).await?;
        for p in &mut pools {
            if p.node.is_empty() {
                p.node = node.to_string();
            }
        }
        Ok(pools)
    }

    /// Inspect a single ZFS pool on a node (`GET /nodes/{node}/disks/zfs/{name}`).
    pub async fn get_node_zfs_pool(&self, node: &str, name: &str) -> Result<Value> {
        let path = format!(
            "nodes/{}/disks/zfs/{}",
            encode_path_segment(node),
            encode_path_segment(name)
        );
        self.request(Method::GET, &path, None).await
    }

    /// Create a ZFS pool on a node (`POST /nodes/{node}/disks/zfs`).
    pub async fn create_node_zfs_pool(&self, node: &str, payload: &Value) -> Result<Value> {
        let path = format!("nodes/{}/disks/zfs", encode_path_segment(node));
        self.request(Method::POST, &path, Some(payload)).await
    }

    /// List LVM volume groups on a node (`GET /nodes/{node}/disks/lvm`).
    pub async fn get_node_lvm(&self, node: &str) -> Result<Vec<LvmVolumeGroup>> {
        let path = format!("nodes/{}/disks/lvm", encode_path_segment(node));
        let val: Value = self.request(Method::GET, &path, None).await?;
        let children = val.get("children").cloned().unwrap_or_else(|| {
            if val.is_array() {
                val
            } else {
                Value::Array(vec![])
            }
        });
        let mut groups: Vec<LvmVolumeGroup> =
            serde_json::from_value(children).map_err(PvectlError::Json)?;
        for g in &mut groups {
            if g.node.is_empty() {
                g.node = node.to_string();
            }
        }
        Ok(groups)
    }

    /// List LVM-thin pools on a node (`GET /nodes/{node}/disks/lvmthin`).
    pub async fn get_node_lvmthin(&self, node: &str) -> Result<Vec<LvmThinPool>> {
        let path = format!("nodes/{}/disks/lvmthin", encode_path_segment(node));
        let mut pools: Vec<LvmThinPool> = self.request(Method::GET, &path, None).await?;
        for p in &mut pools {
            if p.node.is_empty() {
                p.node = node.to_string();
            }
        }
        Ok(pools)
    }

    /// List directory storages on a node (`GET /nodes/{node}/disks/directory`).
    pub async fn get_node_directory_storages(&self, node: &str) -> Result<Vec<DirectoryStorage>> {
        let path = format!("nodes/{}/disks/directory", encode_path_segment(node));
        let mut dirs: Vec<DirectoryStorage> = self.request(Method::GET, &path, None).await?;
        for d in &mut dirs {
            if d.node.is_empty() {
                d.node = node.to_string();
            }
        }
        Ok(dirs)
    }

    /// Wipe a disk on a node (`PUT /nodes/{node}/disks/wipedisk`).
    pub async fn wipe_node_disk(&self, node: &str, disk: &str) -> Result<Value> {
        let path = format!("nodes/{}/disks/wipedisk", encode_path_segment(node));
        let payload = json!({ "disk": disk });
        self.request(Method::PUT, &path, Some(&payload)).await
    }

    /// Trigger node reboot or shutdown (`POST /nodes/{node}/status`).
    pub async fn set_node_power(&self, node: &str, command: &str) -> Result<Value> {
        let path = format!("nodes/{}/status", encode_path_segment(node));
        let payload = json!({ "command": command });
        self.request(Method::POST, &path, Some(&payload)).await
    }

    /// Get node DNS configuration (`GET /nodes/{node}/dns`).
    pub async fn get_node_dns(&self, node: &str) -> Result<NodeDns> {
        let path = format!("nodes/{}/dns", encode_path_segment(node));
        let mut dns: NodeDns = self.request(Method::GET, &path, None).await?;
        if dns.node.is_empty() {
            dns.node = node.to_string();
        }
        Ok(dns)
    }

    /// Update node DNS configuration (`PUT /nodes/{node}/dns`).
    pub async fn set_node_dns(&self, node: &str, payload: &Value) -> Result<Value> {
        let path = format!("nodes/{}/dns", encode_path_segment(node));
        self.request(Method::PUT, &path, Some(payload)).await
    }

    /// Read node `/etc/hosts` (`GET /nodes/{node}/hosts`).
    pub async fn get_node_hosts(&self, node: &str) -> Result<NodeHosts> {
        let path = format!("nodes/{}/hosts", encode_path_segment(node));
        let mut hosts: NodeHosts = self.request(Method::GET, &path, None).await?;
        if hosts.node.is_empty() {
            hosts.node = node.to_string();
        }
        Ok(hosts)
    }

    /// Write node `/etc/hosts` (`POST /nodes/{node}/hosts`).
    pub async fn set_node_hosts(&self, node: &str, payload: &Value) -> Result<Value> {
        let path = format!("nodes/{}/hosts", encode_path_segment(node));
        self.request(Method::POST, &path, Some(payload)).await
    }

    /// Read node timezone and system clock (`GET /nodes/{node}/time`).
    pub async fn get_node_time(&self, node: &str) -> Result<NodeTime> {
        let path = format!("nodes/{}/time", encode_path_segment(node));
        let mut time: NodeTime = self.request(Method::GET, &path, None).await?;
        if time.node.is_empty() {
            time.node = node.to_string();
        }
        Ok(time)
    }

    /// Update node timezone (`PUT /nodes/{node}/time`).
    pub async fn set_node_time(&self, node: &str, timezone: &str) -> Result<Value> {
        let path = format!("nodes/{}/time", encode_path_segment(node));
        let payload = json!({ "timezone": timezone });
        self.request(Method::PUT, &path, Some(&payload)).await
    }

    fn parse_node_journal_body(node_name: &str, text: &str) -> Result<Vec<String>> {
        let trimmed = text.trim();
        if trimmed == "{\"data\":[" {
            return Ok(Vec::new());
        }
        let val: Value = serde_json::from_str(trimmed).map_err(PvectlError::Json)?;
        let error_msg = val
            .get("error")
            .and_then(|v| v.as_str())
            .map(str::trim)
            .filter(|s| !s.is_empty());
        let is_failure = val
            .get("success")
            .is_some_and(|v| v.as_i64() == Some(0) || v.as_bool() == Some(false))
            || error_msg.is_some();
        if is_failure {
            if error_msg.is_some_and(|m| {
                m.to_ascii_lowercase()
                    .contains("cannot assign requested address")
            }) {
                return Ok(Vec::new());
            }
            let message = error_msg
                .or_else(|| {
                    val.get("message")
                        .and_then(|v| v.as_str())
                        .map(str::trim)
                        .filter(|s| !s.is_empty())
                })
                .unwrap_or("Proxmox journal query failed")
                .to_string();
            return Err(PvectlError::Api {
                node: node_name.to_string(),
                status: 200,
                message,
            });
        }
        let inner = val.get("data").cloned().unwrap_or(val);
        serde_json::from_value(inner).map_err(PvectlError::Json)
    }

    /// Fetch node systemd journal lines (`GET /nodes/{node}/journal`).
    pub async fn get_node_journal(
        &self,
        node: &str,
        params: &[(&str, String)],
    ) -> Result<Vec<String>> {
        let mut path = format!("nodes/{}/journal", encode_path_segment(node));
        for (k, v) in params {
            append_query_param(&mut path, k, v);
        }
        let text = self.request_text(Method::GET, &path, None).await?;
        Self::parse_node_journal_body(&self.node_name, &text)
    }

    /// Move a QEMU VM disk to another storage or VM (`POST /nodes/{node}/qemu/{vmid}/move_disk`).
    pub async fn move_vm_disk(&self, node: &str, vmid: u64, payload: &Value) -> Result<Value> {
        let path = format!("nodes/{}/qemu/{vmid}/move_disk", encode_path_segment(node));
        self.request(Method::POST, &path, Some(payload)).await
    }

    /// Move an LXC container volume to another storage or container (`POST /nodes/{node}/lxc/{vmid}/move_volume`).
    pub async fn move_ct_volume(&self, node: &str, vmid: u64, payload: &Value) -> Result<Value> {
        let path = format!("nodes/{}/lxc/{vmid}/move_volume", encode_path_segment(node));
        self.request(Method::POST, &path, Some(payload)).await
    }

    /// Read guest pending configuration changes (`GET /nodes/{node}/{lxc|qemu}/{vmid}/pending`).
    pub async fn get_guest_pending(
        &self,
        node: &str,
        kind: GuestKind,
        vmid: u64,
    ) -> Result<Vec<PendingConfigEntry>> {
        let path = format!(
            "nodes/{}/{}/{vmid}/pending",
            encode_path_segment(node),
            kind.api_segment()
        );
        self.request(Method::GET, &path, None).await
    }

    /// Dump generated VM cloud-init configuration (`GET /nodes/{node}/qemu/{vmid}/cloudinit/dump`).
    pub async fn get_vm_cloudinit_dump(
        &self,
        node: &str,
        vmid: u64,
        dump_type: &str,
    ) -> Result<String> {
        let mut path = format!(
            "nodes/{}/qemu/{vmid}/cloudinit/dump",
            encode_path_segment(node)
        );
        append_query_param(&mut path, "type", dump_type);
        self.request(Method::GET, &path, None).await
    }

    /// Regenerate VM cloud-init ISO (`PUT /nodes/{node}/qemu/{vmid}/cloudinit`).
    pub async fn regenerate_vm_cloudinit(&self, node: &str, vmid: u64) -> Result<Value> {
        let path = format!("nodes/{}/qemu/{vmid}/cloudinit", encode_path_segment(node));
        self.request(Method::PUT, &path, None).await
    }

    /// Query QEMU guest agent info (`GET /nodes/{node}/qemu/{vmid}/agent/info`).
    pub async fn agent_info(&self, node: &str, vmid: u64) -> Result<Value> {
        let path = format!("nodes/{}/qemu/{vmid}/agent/info", encode_path_segment(node));
        self.request(Method::GET, &path, None).await
    }

    /// Query QEMU guest agent OS info (`GET /nodes/{node}/qemu/{vmid}/agent/get-osinfo`).
    pub async fn agent_get_osinfo(&self, node: &str, vmid: u64) -> Result<Value> {
        let path = format!(
            "nodes/{}/qemu/{vmid}/agent/get-osinfo",
            encode_path_segment(node)
        );
        self.request(Method::GET, &path, None).await
    }

    /// Query QEMU guest agent filesystem info (`GET /nodes/{node}/qemu/{vmid}/agent/get-fsinfo`).
    pub async fn agent_get_fsinfo(&self, node: &str, vmid: u64) -> Result<Value> {
        let path = format!(
            "nodes/{}/qemu/{vmid}/agent/get-fsinfo",
            encode_path_segment(node)
        );
        self.request(Method::GET, &path, None).await
    }

    /// Query QEMU guest agent network interfaces (`GET /nodes/{node}/qemu/{vmid}/agent/network-get-interfaces`).
    pub async fn agent_network_get_interfaces(&self, node: &str, vmid: u64) -> Result<Value> {
        let path = format!(
            "nodes/{}/qemu/{vmid}/agent/network-get-interfaces",
            encode_path_segment(node)
        );
        self.request(Method::GET, &path, None).await
    }

    /// Request graceful guest shutdown via QEMU agent (`POST /nodes/{node}/qemu/{vmid}/agent/shutdown`).
    pub async fn agent_shutdown(&self, node: &str, vmid: u64) -> Result<Value> {
        let path = format!(
            "nodes/{}/qemu/{vmid}/agent/shutdown",
            encode_path_segment(node)
        );
        self.request(Method::POST, &path, None).await
    }

    /// Set guest user password via QEMU agent (`POST /nodes/{node}/qemu/{vmid}/agent/set-user-password`).
    pub async fn agent_set_user_password(
        &self,
        node: &str,
        vmid: u64,
        username: &str,
        password: &str,
        crypted: bool,
    ) -> Result<Value> {
        let path = format!(
            "nodes/{}/qemu/{vmid}/agent/set-user-password",
            encode_path_segment(node)
        );
        let mut payload = json!({
            "username": username,
            "password": password,
        });
        if crypted {
            payload["crypted"] = json!(1);
        }
        self.request(Method::POST, &path, Some(&payload)).await
    }

    /// Read firewall options at cluster/node/guest scope (`GET {base_path}/options`).
    pub async fn get_firewall_options(&self, base_path: &str) -> Result<Value> {
        let path = format!("{base_path}/options");
        self.request(Method::GET, &path, None).await
    }

    /// Update firewall options at cluster/node/guest scope (`PUT {base_path}/options`).
    pub async fn set_firewall_options(&self, base_path: &str, payload: &Value) -> Result<Value> {
        let path = format!("{base_path}/options");
        self.request(Method::PUT, &path, Some(payload)).await
    }

    /// List firewall IP sets at cluster/node/guest scope (`GET {base_path}/ipset`).
    pub async fn get_firewall_ipsets(&self, base_path: &str) -> Result<Vec<FirewallIpSet>> {
        let path = format!("{base_path}/ipset");
        self.request(Method::GET, &path, None).await
    }

    /// Create a firewall IP set (`POST {base_path}/ipset`).
    pub async fn create_firewall_ipset(&self, base_path: &str, payload: &Value) -> Result<Value> {
        let path = format!("{base_path}/ipset");
        self.request(Method::POST, &path, Some(payload)).await
    }

    /// Delete a firewall IP set (`DELETE {base_path}/ipset/{name}`).
    pub async fn delete_firewall_ipset(
        &self,
        base_path: &str,
        name: &str,
        force: bool,
    ) -> Result<Value> {
        let mut path = format!("{base_path}/ipset/{}", encode_path_segment(name));
        if force {
            append_query_param(&mut path, "force", "1");
        }
        self.request(Method::DELETE, &path, None).await
    }

    /// List entries of a firewall IP set (`GET {base_path}/ipset/{name}`).
    pub async fn get_firewall_ipset_entries(
        &self,
        base_path: &str,
        name: &str,
    ) -> Result<Vec<FirewallIpSetEntry>> {
        let path = format!("{base_path}/ipset/{}", encode_path_segment(name));
        self.request(Method::GET, &path, None).await
    }

    /// Add a CIDR entry to a firewall IP set (`POST {base_path}/ipset/{name}`).
    pub async fn add_firewall_ipset_entry(
        &self,
        base_path: &str,
        name: &str,
        payload: &Value,
    ) -> Result<Value> {
        let path = format!("{base_path}/ipset/{}", encode_path_segment(name));
        self.request(Method::POST, &path, Some(payload)).await
    }

    /// Remove a CIDR entry from a firewall IP set (`DELETE {base_path}/ipset/{name}/{cidr}`).
    pub async fn delete_firewall_ipset_entry(
        &self,
        base_path: &str,
        name: &str,
        cidr: &str,
    ) -> Result<Value> {
        let path = format!(
            "{base_path}/ipset/{}/{}",
            encode_path_segment(name),
            encode_path_segment(cidr)
        );
        self.request(Method::DELETE, &path, None).await
    }

    async fn get_firewall_log_page(
        &self,
        node: &str,
        params: &[(&str, String)],
    ) -> Result<(Vec<LogEntry>, Option<u64>)> {
        let mut path = format!("nodes/{}/firewall/log", encode_path_segment(node));
        for (k, v) in params {
            append_query_param(&mut path, k, v);
        }
        let val = self.request_raw(Method::GET, &path, None).await?;
        Self::parse_log_page(val)
    }

    /// Read node firewall log entries (`GET /nodes/{node}/firewall/log`), preferring tail-first pagination when `start` is omitted and Proxmox reports `total > limit`.
    pub async fn get_firewall_log(
        &self,
        node: &str,
        params: &[(&str, String)],
    ) -> Result<Vec<LogEntry>> {
        let (entries, total) = self.get_firewall_log_page(node, params).await?;
        let has_start = params.iter().any(|(k, _)| *k == "start");
        let limit = params
            .iter()
            .rev()
            .find(|(k, _)| *k == "limit")
            .and_then(|(_, v)| v.parse::<u64>().ok());
        if !has_start {
            if let (Some(total), Some(limit)) = (total, limit) {
                if limit > 0 && total > limit {
                    let tail_start = total - limit;
                    let mut tail_params = params.to_vec();
                    tail_params.push(("start", tail_start.to_string()));
                    let (tail, _) = self.get_firewall_log_page(node, &tail_params).await?;
                    return Ok(tail);
                }
            }
        }
        Ok(entries)
    }

    /// List user API tokens (`GET /access/users/{userid}/token`).
    pub async fn get_user_tokens(&self, userid: &str) -> Result<Vec<AccessToken>> {
        let path = format!("access/users/{}/token", encode_path_segment(userid));
        self.request(Method::GET, &path, None).await
    }

    /// Create a user API token (`POST /access/users/{userid}/token/{tokenid}`).
    pub async fn create_user_token(
        &self,
        userid: &str,
        tokenid: &str,
        payload: &Value,
    ) -> Result<AccessTokenCreateResponse> {
        let path = format!(
            "access/users/{}/token/{}",
            encode_path_segment(userid),
            encode_path_segment(tokenid)
        );
        self.request(Method::POST, &path, Some(payload)).await
    }

    /// Delete a user API token (`DELETE /access/users/{userid}/token/{tokenid}`).
    pub async fn delete_user_token(&self, userid: &str, tokenid: &str) -> Result<Value> {
        let path = format!(
            "access/users/{}/token/{}",
            encode_path_segment(userid),
            encode_path_segment(tokenid)
        );
        self.request(Method::DELETE, &path, None).await
    }

    /// List RBAC groups (`GET /access/groups`).
    pub async fn get_groups(&self) -> Result<Vec<AccessGroup>> {
        self.request(Method::GET, "access/groups", None).await
    }

    /// Create an RBAC group (`POST /access/groups`).
    pub async fn create_group(&self, payload: &Value) -> Result<Value> {
        self.request(Method::POST, "access/groups", Some(payload))
            .await
    }

    /// Update an RBAC group (`PUT /access/groups/{groupid}`).
    pub async fn update_group(&self, groupid: &str, payload: &Value) -> Result<Value> {
        let path = format!("access/groups/{}", encode_path_segment(groupid));
        self.request(Method::PUT, &path, Some(payload)).await
    }

    /// Delete an RBAC group (`DELETE /access/groups/{groupid}`).
    pub async fn delete_group(&self, groupid: &str) -> Result<Value> {
        let path = format!("access/groups/{}", encode_path_segment(groupid));
        self.request(Method::DELETE, &path, None).await
    }

    /// List authentication realms (`GET /access/domains`).
    pub async fn get_domains(&self) -> Result<Vec<AccessDomain>> {
        self.request(Method::GET, "access/domains", None).await
    }

    /// Sync users/groups from an authentication realm (`POST /access/domains/{realm}/sync`).
    pub async fn sync_domain(&self, realm: &str, payload: &Value) -> Result<Value> {
        let path = format!("access/domains/{}/sync", encode_path_segment(realm));
        self.request(Method::POST, &path, Some(payload)).await
    }

    /// Fetch cluster-wide resource inventory (`GET /cluster/resources`).
    pub async fn get_cluster_resources(
        &self,
        resource_type: Option<&str>,
    ) -> Result<Vec<ClusterResource>> {
        let mut path = "cluster/resources".to_string();
        if let Some(rt) = resource_type.filter(|s| !s.trim().is_empty()) {
            append_query_param(&mut path, "type", rt.trim());
        }
        self.request(Method::GET, &path, None).await
    }

    /// Read cluster-wide options (`GET /cluster/options`).
    pub async fn get_cluster_options(&self) -> Result<Value> {
        self.request(Method::GET, "cluster/options", None).await
    }

    /// Update cluster-wide options (`PUT /cluster/options`).
    pub async fn set_cluster_options(&self, payload: &Value) -> Result<Value> {
        self.request(Method::PUT, "cluster/options", Some(payload))
            .await
    }

    /// List notification targets (`GET /cluster/notifications/targets`).
    pub async fn get_notification_targets(&self) -> Result<Vec<NotificationTarget>> {
        self.request(Method::GET, "cluster/notifications/targets", None)
            .await
    }

    /// List notification matchers (`GET /cluster/notifications/matchers`).
    pub async fn get_notification_matchers(&self) -> Result<Vec<NotificationMatcher>> {
        self.request(Method::GET, "cluster/notifications/matchers", None)
            .await
    }

    /// Send a test notification to a target (`POST /cluster/notifications/targets/{target}/test`).
    pub async fn test_notification_target(&self, target: &str) -> Result<Value> {
        let path = format!(
            "cluster/notifications/targets/{}/test",
            encode_path_segment(target)
        );
        self.request(Method::POST, &path, None).await
    }
}

fn append_query_param(path: &mut String, key: &str, value: &str) {
    let sep = if path.contains('?') { '&' } else { '?' };
    path.push(sep);
    path.push_str(key);
    path.push('=');
    path.push_str(&encode_path_segment(value));
}

fn encode_path_segment(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for byte in s.bytes() {
        if byte.is_ascii_alphanumeric()
            || matches!(byte, b'-' | b'.' | b'_' | b'~' | b':' | b'@' | b'!')
        {
            out.push(byte as char);
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

fn strip_cidr(addr: &str) -> String {
    addr.split('/').next().unwrap_or(addr).to_string()
}

fn extract_error_message(raw: &str) -> String {
    serde_json::from_str::<Value>(raw)
        .ok()
        .and_then(|v| {
            v.get("message")
                .and_then(|m| m.as_str())
                .map(str::to_string)
        })
        .unwrap_or_else(|| raw.to_string())
}

fn is_missing_guest_config_message_lower(lower: &str) -> bool {
    (lower.contains("configuration file") && lower.contains("does not exist"))
        || (lower.contains(".conf") && lower.contains("does not exist"))
}

pub(crate) fn is_missing_guest_config_message(raw: &str) -> bool {
    is_missing_guest_config_message_lower(&extract_error_message(raw).to_ascii_lowercase())
}

fn is_ceph_unconfigured_message_lower(lower: &str) -> bool {
    let trimmed = lower.trim();
    lower.contains("binary not installed")
        || trimmed == "not initialized"
        || (lower.contains("ceph")
            && (lower.contains("not installed")
                || lower.contains("not initialized")
                || lower.contains("not configured")))
        || (lower.contains("/etc/pve/ceph.conf")
            && (lower.contains("does not exist")
                || lower.contains("no such file")
                || lower.contains("not found")))
}

pub(crate) fn is_permanent_server_error_message(raw: &str) -> bool {
    let lower = extract_error_message(raw).to_ascii_lowercase();
    is_missing_guest_config_message_lower(&lower)
        || is_ceph_unconfigured_message_lower(&lower)
        || lower.contains("guest agent is not running")
        || lower.contains("no qemu guest agent configured")
        || lower.contains("ct is not running")
        || lower.contains("ha groups have been migrated to rules")
        || ((lower.contains("vm ") || lower.contains("ct ") || lower.contains("container "))
            && lower.contains("is not running"))
}

pub(crate) fn is_ceph_not_installed_error(err: &PvectlError) -> bool {
    matches!(
        err,
        PvectlError::Api {
            status: 404 | 500 | 501,
            message,
            ..
        } if is_ceph_unconfigured_message_lower(&extract_error_message(message).to_ascii_lowercase())
    )
}

pub(crate) fn is_ha_groups_migrated_error(err: &PvectlError) -> bool {
    matches!(
        err,
        PvectlError::Api { message, .. }
            if extract_error_message(message)
                .to_ascii_lowercase()
                .contains("ha groups have been migrated to rules")
    )
}

pub(crate) fn is_not_implemented_error(err: &PvectlError) -> bool {
    matches!(err, PvectlError::Api { status: 501, .. })
}

pub(crate) fn is_missing_guest_error(err: &PvectlError) -> bool {
    matches!(
        err,
        PvectlError::Api {
            status: 404 | 500,
            message,
            ..
        } if is_missing_guest_config_message(message)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_encode_path_segment() {
        let upid = "UPID:pve04:00001234:000ABCDE:67521000:vzstart:101:root@pam!pvectl:";
        assert_eq!(encode_path_segment(upid), upid);

        assert_eq!(encode_path_segment("a/b?c#d%e f"), "a%2Fb%3Fc%23d%25e%20f");
    }

    #[test]
    fn test_is_permanent_server_error_message() {
        for msg in [
            "QEMU guest agent is not running",
            "No QEMU guest agent configured",
            "CT is not running",
            "CT 101 is not running",
            "VM 121 is not running\n",
            "Container '101' is not running",
            "Configuration file 'nodes/pve03/lxc/99999.conf' does not exist\n",
            r#"{"data":null,"message":"QEMU guest agent is not running\n"}"#,
            r#"{"data":null,"message":"No QEMU guest agent configured\n"}"#,
            r#"{"data":null,"message":"CT is not running\n"}"#,
            r#"{"data":null,"message":"CT 101 is not running\n"}"#,
            r#"{"data":null,"message":"VM 121 is not running\n"}"#,
            r#"{"data":null,"message":"Configuration file 'nodes/pve03/qemu-server/99999.conf' does not exist\n"}"#,
            r#"{"data":null,"message":"cannot index groups: ha groups have been migrated to rules\n"}"#,
            r#"{"message":"binary not installed: /usr/bin/ceph-mon\n","data":null}"#,
            r#"{"data":null,"message":"binary not installed: /usr/bin/ceph-mon\n"}"#,
            r#"{"data":null,"message":"not initialized\n"}"#,
            "Ceph is not initialized",
            "Configuration file '/etc/pve/ceph.conf' does not exist",
        ] {
            assert!(
                is_permanent_server_error_message(msg),
                "expected permanent error for: {msg}"
            );
        }

        for transient in [
            "internal error",
            "cluster not ready",
            "timeout",
            "",
            r#"{"data":null,"message":"temporary server overload"}"#,
        ] {
            assert!(
                !is_permanent_server_error_message(transient),
                "expected retryable error for: {transient}"
            );
        }
    }

    #[test]
    fn test_is_ceph_not_installed_error() {
        for (status, msg) in [
            (
                500,
                r#"{"message":"binary not installed: /usr/bin/ceph-mon\n","data":null}"#,
            ),
            (
                500,
                r#"{"data":null,"message":"binary not installed: /usr/bin/ceph-mon\n"}"#,
            ),
            (500, r#"{"data":null,"message":"not initialized\n"}"#),
            (501, "Ceph is not installed"),
            (500, "Ceph is not configured on this node"),
            (404, "/etc/pve/ceph.conf: no such file or directory"),
            (500, "/etc/pve/ceph.conf not found"),
        ] {
            let err = PvectlError::Api {
                node: "pve01".to_string(),
                status,
                message: msg.to_string(),
            };
            assert!(
                is_ceph_not_installed_error(&err),
                "expected ceph-not-installed match for HTTP {status}: {msg}"
            );
        }

        let unrelated = PvectlError::Api {
            node: "pve01".to_string(),
            status: 500,
            message: r#"{"data":null,"message":"rados monitor timeout\n"}"#.to_string(),
        };
        assert!(!is_ceph_not_installed_error(&unrelated));

        let non_api = PvectlError::Other("binary not installed".to_string());
        assert!(!is_ceph_not_installed_error(&non_api));
    }
}
