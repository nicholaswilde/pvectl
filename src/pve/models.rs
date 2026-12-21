use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;

/// Proxmox guest virtualization kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum GuestKind {
    Lxc,
    Qemu,
}

impl GuestKind {
    /// API path segment (`lxc` or `qemu`).
    pub fn api_segment(self) -> &'static str {
        match self {
            Self::Lxc => "lxc",
            Self::Qemu => "qemu",
        }
    }

    /// Display label (`lxc` or `vm`).
    pub fn label(self) -> &'static str {
        match self {
            Self::Lxc => "lxc",
            Self::Qemu => "vm",
        }
    }
}

/// Proxmox node metadata returned by `/nodes`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NodeInfo {
    pub node: String,
    pub status: String,
    #[serde(default)]
    pub cpu: Option<f64>,
    #[serde(default)]
    pub maxcpu: Option<u64>,
    #[serde(default)]
    pub mem: Option<u64>,
    #[serde(default)]
    pub maxmem: Option<u64>,
    #[serde(default)]
    pub uptime: Option<u64>,
}

/// Proxmox version payload returned by `/version`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VersionInfo {
    pub version: String,
    #[serde(default)]
    pub release: Option<String>,
    #[serde(default)]
    pub repoid: Option<String>,
}

/// Raw guest record returned by `/nodes/{node}/lxc` or `/nodes/{node}/qemu`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GuestSummary {
    pub vmid: u64,
    #[serde(default)]
    pub name: Option<String>,
    pub status: String,
    #[serde(default)]
    pub cpus: Option<u64>,
    #[serde(default)]
    pub mem: Option<u64>,
    #[serde(default)]
    pub maxmem: Option<u64>,
    #[serde(default)]
    pub uptime: Option<u64>,
}

/// Unified guest record enriched with owning node and kind.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GuestInfo {
    pub node: String,
    pub vmid: u64,
    pub name: String,
    pub kind: GuestKind,
    pub status: String,
    #[serde(default)]
    pub cpus: Option<u64>,
    #[serde(default)]
    pub mem: Option<u64>,
    #[serde(default)]
    pub maxmem: Option<u64>,
    #[serde(default)]
    pub uptime: Option<u64>,
}

/// Normalized network interface information for both LXC and QEMU guests.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InterfaceInfo {
    pub name: String,
    pub ipv4: Vec<String>,
    pub ipv6: Vec<String>,
    #[serde(default)]
    pub hwaddr: Option<String>,
}

/// Raw LXC interface returned by `/nodes/{node}/lxc/{vmid}/interfaces`.
#[derive(Debug, Clone, Deserialize)]
pub(crate) struct RawLxcInterface {
    pub name: String,
    #[serde(default)]
    pub inet: Option<String>,
    #[serde(default)]
    pub inet6: Option<String>,
    #[serde(default)]
    pub hwaddr: Option<String>,
    #[serde(default)]
    pub ips: Option<Vec<RawLxcIp>>,
    #[serde(rename = "ip-addresses", default)]
    pub ip_addresses: Option<Vec<RawQemuIpAddress>>,
}

#[derive(Debug, Clone, Deserialize)]
pub(crate) struct RawLxcIp {
    #[serde(rename = "inet")]
    pub inet: Option<String>,
}

/// Raw QEMU guest-agent `network-get-interfaces` wrapper.
#[derive(Debug, Clone, Deserialize)]
pub(crate) struct QemuAgentNetworksResponse {
    #[serde(default)]
    pub result: Vec<RawQemuInterface>,
}

#[derive(Debug, Clone, Deserialize)]
pub(crate) struct RawQemuInterface {
    pub name: String,
    #[serde(rename = "hardware-address", default)]
    pub hardware_address: Option<String>,
    #[serde(rename = "ip-addresses", default)]
    pub ip_addresses: Vec<RawQemuIpAddress>,
}

#[derive(Debug, Clone, Deserialize)]
pub(crate) struct RawQemuIpAddress {
    #[serde(rename = "ip-address")]
    pub ip_address: String,
    #[serde(rename = "ip-address-type", default)]
    pub ip_address_type: String,
}

/// Snapshot entry returned by `/nodes/{node}/{kind}/{vmid}/snapshot`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SnapshotInfo {
    pub name: String,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub snaptime: Option<i64>,
    #[serde(default)]
    pub parent: Option<String>,
    #[serde(default)]
    pub vmstate: Option<u8>,
}

/// Syslog or task log line entry returned by `/nodes/{node}/syslog` or `/nodes/{node}/tasks/{upid}/log`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LogEntry {
    #[serde(default)]
    pub n: u64,
    pub t: String,
}

/// Storage entry returned by `/nodes/{node}/storage`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StorageEntry {
    #[serde(default)]
    pub node: String,
    pub storage: String,
    #[serde(rename = "type", default)]
    pub storage_type: Option<String>,
    #[serde(default)]
    pub content: Option<String>,
    #[serde(default)]
    pub active: Option<u8>,
    #[serde(default)]
    pub enabled: Option<u8>,
    #[serde(default)]
    pub used: Option<u64>,
    #[serde(default)]
    pub avail: Option<u64>,
    #[serde(default)]
    pub total: Option<u64>,
    #[serde(default)]
    pub used_fraction: Option<f64>,
    #[serde(default)]
    pub shared: Option<u8>,
}

impl StorageEntry {
    /// Returns true when the storage pool is reported as active (`active == Some(1)`).
    pub fn is_active(&self) -> bool {
        self.active == Some(1)
    }

    /// Effective display status (`disabled`, `active`, `inactive`, or `unknown`).
    pub fn display_status(&self) -> &'static str {
        if self.enabled == Some(0) {
            "disabled"
        } else if self.active == Some(1) {
            "active"
        } else if self.active == Some(0) {
            "inactive"
        } else {
            "unknown"
        }
    }

    /// Returns true if `content` includes `target` (comma-separated, case-insensitive).
    pub fn has_content(&self, target: &str) -> bool {
        let needle = target.trim();
        if needle.is_empty() {
            return false;
        }
        self.content
            .as_deref()
            .map(|c| c.split(',').any(|p| p.trim().eq_ignore_ascii_case(needle)))
            .unwrap_or(false)
    }

    /// Returns percentage used (0.0..=100.0) computed from `used`/`total` or `used_fraction`.
    pub fn usage_percent(&self) -> Option<f64> {
        match (self.used, self.total) {
            (Some(used), Some(total)) if total > 0 => Some((used as f64 / total as f64) * 100.0),
            _ => self.used_fraction.map(|f| f * 100.0),
        }
    }
}

/// LXC OS template entry returned by `/nodes/{node}/storage/{storage}/content?content=vztmpl`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TemplateInfo {
    #[serde(default)]
    pub node: String,
    #[serde(default)]
    pub storage: String,
    pub volid: String,
    #[serde(default)]
    pub format: Option<String>,
    #[serde(default)]
    pub size: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ctime: Option<i64>,
}

/// Response from `POST /nodes/{node}/qemu/{vmid}/agent/exec`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentExecStart {
    pub pid: i64,
}

/// Response from `GET /nodes/{node}/qemu/{vmid}/agent/exec-status`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentExecStatus {
    pub exited: i32,
    #[serde(default)]
    pub exitcode: Option<i32>,
    #[serde(default)]
    pub signal: Option<i32>,
    #[serde(rename = "out-data", default)]
    pub out_data: Option<String>,
    #[serde(rename = "err-data", default)]
    pub err_data: Option<String>,
}

/// Response from `GET /nodes/{node}/tasks/{upid}/status`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaskStatus {
    #[serde(default)]
    pub upid: Option<String>,
    #[serde(default)]
    pub node: Option<String>,
    #[serde(rename = "type", default)]
    pub task_type: Option<String>,
    #[serde(default)]
    pub id: Option<String>,
    #[serde(default)]
    pub user: Option<String>,
    pub status: String,
    #[serde(default)]
    pub exitstatus: Option<String>,
    #[serde(default)]
    pub pid: Option<u64>,
    #[serde(default)]
    pub starttime: Option<i64>,
}

impl TaskStatus {
    /// Returns true once Proxmox reports the task is no longer running (`status == "stopped"`).
    pub fn is_stopped(&self) -> bool {
        self.status.eq_ignore_ascii_case("stopped")
    }

    /// Returns true if the task completed with `exitstatus == "OK"`.
    pub fn is_ok(&self) -> bool {
        self.exitstatus.as_deref() == Some("OK")
    }
}

/// Task history / active task entry returned by `GET /nodes/{node}/tasks`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaskEntry {
    pub upid: String,
    #[serde(default)]
    pub node: String,
    #[serde(rename = "type", default)]
    pub task_type: String,
    #[serde(default)]
    pub id: Option<String>,
    #[serde(default)]
    pub user: Option<String>,
    #[serde(default)]
    pub status: Option<String>,
    #[serde(default)]
    pub starttime: Option<i64>,
    #[serde(default)]
    pub endtime: Option<i64>,
}

impl TaskEntry {
    /// Effective display status: `"running"` if Proxmox omitted `status` and `endtime`.
    pub fn display_status(&self) -> &str {
        match self.status.as_deref().map(str::trim) {
            Some(s) if !s.is_empty() => s,
            _ if self.endtime.is_none() => "running",
            _ => "unknown",
        }
    }

    pub fn is_running(&self) -> bool {
        self.display_status().eq_ignore_ascii_case("running")
    }

    pub fn is_ok(&self) -> bool {
        self.display_status() == "OK"
    }

    pub fn is_error(&self) -> bool {
        !self.is_running() && !self.is_ok()
    }
}

/// Raw entry returned by `GET /api2/json/cluster/status`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClusterStatusEntry {
    pub id: String,
    #[serde(rename = "type")]
    pub entry_type: String,
    pub name: String,
    #[serde(default)]
    pub nodes: Option<u64>,
    #[serde(default)]
    pub quorate: Option<u8>,
    #[serde(default)]
    pub version: Option<u64>,
    #[serde(default)]
    pub nodeid: Option<u64>,
    #[serde(default)]
    pub ip: Option<String>,
    #[serde(default)]
    pub online: Option<u8>,
    #[serde(default)]
    pub local: Option<u8>,
    #[serde(default)]
    pub level: Option<String>,
    #[serde(default)]
    pub votes: Option<u64>,
}

/// Normalized cluster member node record.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClusterMember {
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub nodeid: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ip: Option<String>,
    pub online: bool,
    pub local: bool,
    pub votes: u64,
}

/// Normalized Proxmox cluster quorum and membership summary.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClusterStatus {
    pub cluster_name: Option<String>,
    pub clustered: bool,
    pub quorate: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<u64>,
    pub nodes_total: u64,
    pub nodes_online: u64,
    pub total_votes: u64,
    pub online_votes: u64,
    pub members: Vec<ClusterMember>,
}

impl ClusterStatus {
    /// Parse raw `/cluster/status` entries into a normalized summary.
    pub fn from_entries(entries: &[ClusterStatusEntry]) -> Self {
        let cluster_entry = entries
            .iter()
            .find(|e| e.entry_type.eq_ignore_ascii_case("cluster"));

        let mut members: Vec<ClusterMember> = entries
            .iter()
            .filter(|e| e.entry_type.eq_ignore_ascii_case("node"))
            .map(|e| ClusterMember {
                name: e.name.clone(),
                nodeid: e.nodeid,
                ip: e.ip.clone().filter(|s| !s.trim().is_empty()),
                online: e.online == Some(1),
                local: e.local == Some(1),
                votes: e.votes.unwrap_or(1),
            })
            .collect();

        members.sort_by(|a, b| {
            a.nodeid
                .unwrap_or(u64::MAX)
                .cmp(&b.nodeid.unwrap_or(u64::MAX))
                .then_with(|| a.name.cmp(&b.name))
        });

        let clustered = cluster_entry.is_some();
        let cluster_name = cluster_entry.map(|c| c.name.clone());
        let quorate = cluster_entry.map(|c| c.quorate == Some(1));
        let version = cluster_entry.and_then(|c| c.version);

        let nodes_online = members.iter().filter(|m| m.online).count() as u64;
        let nodes_total = cluster_entry
            .and_then(|c| c.nodes)
            .unwrap_or(members.len() as u64);
        let total_votes = if members.is_empty() {
            nodes_total
        } else {
            members.iter().map(|m| m.votes).sum()
        };
        let online_votes = members.iter().filter(|m| m.online).map(|m| m.votes).sum();

        Self {
            cluster_name,
            clustered,
            quorate,
            version,
            nodes_total,
            nodes_online,
            total_votes,
            online_votes,
            members,
        }
    }

    /// Human-readable quorum status label (`quorate`, `no-quorum`, or `standalone`).
    pub fn quorum_label(&self) -> &'static str {
        match self.quorate {
            Some(true) => "quorate",
            Some(false) => "no-quorum",
            None => "standalone",
        }
    }
}

fn deserialize_opt_string_or_number<'de, D>(
    deserializer: D,
) -> std::result::Result<Option<String>, D::Error>
where
    D: Deserializer<'de>,
{
    let val = Option::<serde_json::Value>::deserialize(deserializer)?;
    match val {
        None | Some(serde_json::Value::Null) => Ok(None),
        Some(serde_json::Value::String(s)) => Ok(Some(s)),
        Some(serde_json::Value::Number(n)) => Ok(Some(n.to_string())),
        Some(other) => Err(serde::de::Error::custom(format!(
            "expected string, number, or null, got {other}"
        ))),
    }
}

/// Host USB device returned by `GET /nodes/{node}/hardware/usb`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UsbDevice {
    #[serde(default)]
    pub node: String,
    #[serde(default)]
    pub busnum: Option<u32>,
    #[serde(default)]
    pub devnum: Option<u32>,
    #[serde(default)]
    pub vendid: String,
    #[serde(default)]
    pub prodid: String,
    #[serde(default)]
    pub manufacturer: Option<String>,
    #[serde(default)]
    pub product: Option<String>,
    #[serde(default)]
    pub serial: Option<String>,
    #[serde(default)]
    pub usbpath: Option<String>,
    #[serde(default, deserialize_with = "deserialize_opt_string_or_number")]
    pub speed: Option<String>,
    #[serde(default)]
    pub class: Option<u32>,
    #[serde(default)]
    pub level: Option<u32>,
    #[serde(default)]
    pub port: Option<u32>,
}

impl UsbDevice {
    /// Returns `<vendid>:<prodid>` when either identifier is present, otherwise `"-"`.
    pub fn usb_id(&self) -> String {
        if self.vendid.is_empty() && self.prodid.is_empty() {
            "-".to_string()
        } else {
            format!("{}:{}", self.vendid, self.prodid)
        }
    }

    /// Returns zero-padded `bus:dev` (e.g. `002:003`), or `"-"` when both are absent.
    pub fn bus_dev(&self) -> String {
        match (self.busnum, self.devnum) {
            (Some(b), Some(d)) => format!("{b:03}:{d:03}"),
            (Some(b), None) => format!("{b:03}:-"),
            (None, Some(d)) => format!("-:{d:03}"),
            (None, None) => "-".to_string(),
        }
    }

    /// Returns combined `<manufacturer> <product>`, whichever is present, or `"-"`.
    pub fn display_device(&self) -> String {
        let mfg = self
            .manufacturer
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty());
        let prod = self
            .product
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty());
        match (mfg, prod) {
            (Some(m), Some(p)) => format!("{m} {p}"),
            (Some(m), None) => m.to_string(),
            (None, Some(p)) => p.to_string(),
            (None, None) => "-".to_string(),
        }
    }
}

fn deserialize_opt_u64_or_string<'de, D>(
    deserializer: D,
) -> std::result::Result<Option<u64>, D::Error>
where
    D: Deserializer<'de>,
{
    let val = Option::<serde_json::Value>::deserialize(deserializer)?;
    match val {
        None | Some(serde_json::Value::Null) => Ok(None),
        Some(serde_json::Value::Number(n)) => n
            .as_u64()
            .map(Some)
            .ok_or_else(|| serde::de::Error::custom(format!("expected unsigned integer, got {n}"))),
        Some(serde_json::Value::String(s)) => {
            let trimmed = s.trim();
            if trimmed.is_empty() {
                Ok(None)
            } else {
                trimmed
                    .parse::<u64>()
                    .map(Some)
                    .map_err(|e| serde::de::Error::custom(format!("invalid u64 '{s}': {e}")))
            }
        }
        Some(other) => Err(serde::de::Error::custom(format!(
            "expected u64, string, or null, got {other}"
        ))),
    }
}

fn deserialize_opt_bool_or_int<'de, D>(
    deserializer: D,
) -> std::result::Result<Option<bool>, D::Error>
where
    D: Deserializer<'de>,
{
    let val = Option::<serde_json::Value>::deserialize(deserializer)?;
    match val {
        None | Some(serde_json::Value::Null) => Ok(None),
        Some(serde_json::Value::Bool(b)) => Ok(Some(b)),
        Some(serde_json::Value::Number(n)) => n
            .as_i64()
            .map(|v| Some(v != 0))
            .ok_or_else(|| serde::de::Error::custom(format!("expected integer bool, got {n}"))),
        Some(serde_json::Value::String(s)) => match s.trim().to_ascii_lowercase().as_str() {
            "1" | "true" => Ok(Some(true)),
            "0" | "false" => Ok(Some(false)),
            other => Err(serde::de::Error::custom(format!(
                "invalid bool string '{other}'"
            ))),
        },
        Some(other) => Err(serde::de::Error::custom(format!(
            "expected bool, int, or null, got {other}"
        ))),
    }
}

/// Storage volume entry returned by `/nodes/{node}/storage/{storage}/content`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StorageContentEntry {
    #[serde(default)]
    pub node: String,
    #[serde(default)]
    pub storage: String,
    pub volid: String,
    #[serde(default)]
    pub content: Option<String>,
    #[serde(default)]
    pub format: Option<String>,
    #[serde(default)]
    pub size: Option<u64>,
    #[serde(default, deserialize_with = "deserialize_opt_u64_or_string")]
    pub vmid: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ctime: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
}

/// Response from `GET /nodes/{node}/qemu/{vmid}/agent/file-read`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AgentFileReadResponse {
    #[serde(default)]
    pub content: String,
    #[serde(default, deserialize_with = "deserialize_opt_bool_or_int")]
    pub truncated: Option<bool>,
}

/// RRD telemetry datapoint returned by `/nodes/{node}/rrddata` or `/nodes/{node}/{kind}/{vmid}/rrddata`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RrdDataPoint {
    pub time: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cpu: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub maxcpu: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub memused: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub memtotal: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mem: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub maxmem: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub swapused: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub swaptotal: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rootused: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub roottotal: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub disk: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub maxdisk: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub diskread: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub diskwrite: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub netin: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub netout: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub loadavg: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub iowait: Option<f64>,
}

impl RrdDataPoint {
    /// Memory used in bytes (node uses `memused`, guest uses `mem`).
    pub fn mem_used(&self) -> Option<f64> {
        self.memused.or(self.mem)
    }

    /// Total memory in bytes (node uses `memtotal`, guest uses `maxmem`).
    pub fn mem_total(&self) -> Option<f64> {
        self.memtotal.or(self.maxmem)
    }

    /// Disk/root used in bytes (node uses `rootused`, guest uses `disk`).
    pub fn disk_used(&self) -> Option<f64> {
        self.rootused.or(self.disk)
    }

    /// Disk/root total in bytes (node uses `roottotal`, guest uses `maxdisk`).
    pub fn disk_total(&self) -> Option<f64> {
        self.roottotal.or(self.maxdisk)
    }

    /// Returns true if at least one metric field is populated.
    pub fn has_metrics(&self) -> bool {
        self.cpu.is_some()
            || self.mem_used().is_some()
            || self.mem_total().is_some()
            || self.disk_used().is_some()
            || self.disk_total().is_some()
            || self.diskread.is_some()
            || self.diskwrite.is_some()
            || self.netin.is_some()
            || self.netout.is_some()
            || self.loadavg.is_some()
    }
}

/// Aggregated summary of RRD datapoints for compact display and JSON output.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RrdSummary {
    pub samples: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub latest_time: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cpu_current_pct: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cpu_avg_pct: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cpu_max_pct: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mem_used: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mem_total: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mem_pct: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub loadavg: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub disk_read_bps: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub disk_write_bps: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub net_in_bps: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub net_out_bps: Option<f64>,
}

/// Summarize RRD telemetry datapoints in timestamp order, ignoring null trailing buckets per metric.
pub fn summarize_rrd(points: &[RrdDataPoint]) -> RrdSummary {
    let mut ordered: Vec<&RrdDataPoint> = points.iter().collect();
    ordered.sort_by_key(|p| p.time);

    let mut latest_time: Option<i64> = None;
    let mut cpu_current_pct: Option<f64> = None;
    let mut cpu_sum = 0.0_f64;
    let mut cpu_count = 0usize;
    let mut cpu_max_pct: Option<f64> = None;
    let mut mem_used_f: Option<f64> = None;
    let mut mem_total_f: Option<f64> = None;
    let mut loadavg: Option<f64> = None;
    let mut disk_read_bps: Option<f64> = None;
    let mut disk_write_bps: Option<f64> = None;
    let mut net_in_bps: Option<f64> = None;
    let mut net_out_bps: Option<f64> = None;

    for p in &ordered {
        if p.has_metrics() {
            latest_time = Some(p.time);
        }
        if let Some(c) = p.cpu.filter(|v| v.is_finite()) {
            let pct = c * 100.0;
            cpu_current_pct = Some(pct);
            cpu_sum += pct;
            cpu_count += 1;
            cpu_max_pct = Some(cpu_max_pct.map_or(pct, |m| m.max(pct)));
        }
        if let Some(m) = p.mem_used().filter(|v| v.is_finite() && *v >= 0.0) {
            mem_used_f = Some(m);
        }
        if let Some(m) = p.mem_total().filter(|v| v.is_finite() && *v >= 0.0) {
            mem_total_f = Some(m);
        }
        if let Some(l) = p.loadavg.filter(|v| v.is_finite()) {
            loadavg = Some(l);
        }
        if let Some(r) = p.diskread.filter(|v| v.is_finite() && *v >= 0.0) {
            disk_read_bps = Some(r);
        }
        if let Some(w) = p.diskwrite.filter(|v| v.is_finite() && *v >= 0.0) {
            disk_write_bps = Some(w);
        }
        if let Some(i) = p.netin.filter(|v| v.is_finite() && *v >= 0.0) {
            net_in_bps = Some(i);
        }
        if let Some(o) = p.netout.filter(|v| v.is_finite() && *v >= 0.0) {
            net_out_bps = Some(o);
        }
    }

    if latest_time.is_none() {
        latest_time = ordered.last().map(|p| p.time);
    }

    let mem_used = mem_used_f.map(|v| v.round() as u64);
    let mem_total = mem_total_f.map(|v| v.round() as u64);
    let mem_pct = match (mem_used, mem_total) {
        (Some(u), Some(t)) if t > 0 => Some((u as f64 / t as f64) * 100.0),
        _ => None,
    };

    RrdSummary {
        samples: points.len(),
        latest_time,
        cpu_current_pct,
        cpu_avg_pct: (cpu_count > 0).then(|| cpu_sum / cpu_count as f64),
        cpu_max_pct,
        mem_used,
        mem_total,
        mem_pct,
        loadavg,
        disk_read_bps,
        disk_write_bps,
        net_in_bps,
        net_out_bps,
    }
}

fn deserialize_bool_or_int<'de, D>(deserializer: D) -> std::result::Result<bool, D::Error>
where
    D: Deserializer<'de>,
{
    Ok(deserialize_opt_bool_or_int(deserializer)?.unwrap_or(false))
}

/// Host PCI device returned by `/nodes/{node}/hardware/pci`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PciDevice {
    #[serde(default)]
    pub node: String,
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub class: Option<String>,
    #[serde(default)]
    pub vendor: Option<String>,
    #[serde(default)]
    pub vendor_name: Option<String>,
    #[serde(default)]
    pub device: Option<String>,
    #[serde(default)]
    pub device_name: Option<String>,
    #[serde(default)]
    pub iommugroup: Option<i64>,
    #[serde(default)]
    pub subsystem_vendor: Option<String>,
    #[serde(default)]
    pub subsystem_device: Option<String>,
    #[serde(default)]
    pub mdev: Option<u8>,
}

impl PciDevice {
    /// Human-readable vendor name with hex vendor ID fallback.
    pub fn display_vendor(&self) -> String {
        self.vendor_name
            .as_deref()
            .or(self.vendor.as_deref())
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .unwrap_or("-")
            .to_string()
    }

    /// Human-readable device name with hex device ID fallback.
    pub fn display_device(&self) -> String {
        self.device_name
            .as_deref()
            .or(self.device.as_deref())
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .unwrap_or("-")
            .to_string()
    }
}

/// Cluster PCI/USB hardware mapping returned by `/cluster/mapping/{pci,usb}`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ClusterMapping {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cluster: Option<String>,
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub map: Vec<String>,
    #[serde(default)]
    pub mdev: Option<u8>,
}

/// Host systemd service entry returned by `/nodes/{node}/services`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct NodeService {
    #[serde(default)]
    pub node: String,
    #[serde(default)]
    pub service: String,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub state: String,
    #[serde(rename = "active-state", default)]
    pub active_state: Option<String>,
    #[serde(rename = "unit-state", default)]
    pub unit_state: Option<String>,
    #[serde(default)]
    pub desc: Option<String>,
}

/// Pending APT package update returned by `/nodes/{node}/apt/update`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AptUpdate {
    #[serde(default)]
    pub node: String,
    #[serde(rename = "Package", alias = "package", default)]
    pub package: String,
    #[serde(rename = "OldVersion", alias = "old_version", default)]
    pub old_version: Option<String>,
    #[serde(rename = "Version", alias = "version", default)]
    pub version: Option<String>,
    #[serde(rename = "Priority", alias = "priority", default)]
    pub priority: Option<String>,
    #[serde(rename = "Origin", alias = "origin", default)]
    pub origin: Option<String>,
    #[serde(rename = "Title", alias = "title", default)]
    pub title: Option<String>,
}

/// Installed Proxmox package version returned by `/nodes/{node}/apt/versions`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AptVersion {
    #[serde(default)]
    pub node: String,
    #[serde(rename = "Package", alias = "package", default)]
    pub package: String,
    #[serde(rename = "Version", alias = "version", default)]
    pub version: Option<String>,
    #[serde(rename = "RunningKernel", alias = "running_kernel", default)]
    pub running_kernel: Option<String>,
    #[serde(rename = "ExtraInfo", alias = "extra_info", default)]
    pub extra_info: Option<String>,
}

/// Single APT repository entry inside an [`AptRepositoryFile`].
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AptRepositoryEntry {
    #[serde(
        rename = "Enabled",
        alias = "enabled",
        default,
        deserialize_with = "deserialize_bool_or_int"
    )]
    pub enabled: bool,
    #[serde(rename = "Types", alias = "types", default)]
    pub types: Vec<String>,
    #[serde(rename = "URIs", alias = "uris", default)]
    pub uris: Vec<String>,
    #[serde(rename = "Suites", alias = "suites", default)]
    pub suites: Vec<String>,
    #[serde(rename = "Components", alias = "components", default)]
    pub components: Vec<String>,
    #[serde(rename = "Comment", alias = "comment", default)]
    pub comment: Option<String>,
}

/// Configured APT sources file returned inside `/nodes/{node}/apt/repositories`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AptRepositoryFile {
    #[serde(default)]
    pub path: String,
    #[serde(rename = "file-type", default)]
    pub file_type: Option<String>,
    #[serde(default)]
    pub repositories: Vec<AptRepositoryEntry>,
}

/// Standard Proxmox repository handle entry returned by `/nodes/{node}/apt/repositories`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AptStandardRepo {
    #[serde(default)]
    pub handle: String,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default, deserialize_with = "deserialize_opt_bool_or_int")]
    pub status: Option<bool>,
}

/// Full APT repositories response returned by `GET /nodes/{node}/apt/repositories`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AptRepositoriesResponse {
    #[serde(default)]
    pub node: String,
    #[serde(default)]
    pub digest: Option<String>,
    #[serde(default)]
    pub files: Vec<AptRepositoryFile>,
    #[serde(rename = "standard-repos", default)]
    pub standard_repos: Vec<AptStandardRepo>,
}

/// TLS certificate metadata returned by `/nodes/{node}/certificates/info`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct NodeCertificate {
    #[serde(default)]
    pub node: String,
    #[serde(default)]
    pub filename: String,
    #[serde(default)]
    pub subject: Option<String>,
    #[serde(default)]
    pub issuer: Option<String>,
    #[serde(default)]
    pub notbefore: Option<i64>,
    #[serde(default)]
    pub notafter: Option<i64>,
    #[serde(default)]
    pub san: Vec<String>,
    #[serde(default)]
    pub fingerprint: Option<String>,
    #[serde(rename = "public-key-type", default)]
    pub public_key_type: Option<String>,
    #[serde(rename = "public-key-bits", default)]
    pub public_key_bits: Option<u32>,
}

/// Node subscription status returned by `/nodes/{node}/subscription`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct NodeSubscription {
    #[serde(default)]
    pub node: String,
    #[serde(default)]
    pub status: String,
    #[serde(default)]
    pub key: Option<String>,
    #[serde(default)]
    pub level: Option<String>,
    #[serde(default)]
    pub productname: Option<String>,
    #[serde(default)]
    pub regdate: Option<String>,
    #[serde(default)]
    pub nextduedate: Option<String>,
    #[serde(default)]
    pub message: Option<String>,
}

/// Node network interface entry returned by `/nodes/{node}/network`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct NodeNetworkInterface {
    #[serde(default)]
    pub node: String,
    #[serde(default)]
    pub iface: String,
    #[serde(rename = "type", default)]
    pub iface_type: String,
    #[serde(default)]
    pub active: Option<u8>,
    #[serde(default)]
    pub autostart: Option<u8>,
    #[serde(default)]
    pub cidr: Option<String>,
    #[serde(default)]
    pub address: Option<String>,
    #[serde(default)]
    pub netmask: Option<String>,
    #[serde(default)]
    pub gateway: Option<String>,
    #[serde(default)]
    pub bridge_ports: Option<String>,
    #[serde(default)]
    pub slaves: Option<String>,
    #[serde(default)]
    pub bond_mode: Option<String>,
    #[serde(default)]
    pub method: Option<String>,
    #[serde(default)]
    pub comments: Option<String>,
}

/// Cluster log entry returned by `/cluster/log`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ClusterLogEntry {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cluster: Option<String>,
    #[serde(default)]
    pub id: Option<String>,
    #[serde(default)]
    pub time: Option<i64>,
    #[serde(default)]
    pub node: Option<String>,
    #[serde(default)]
    pub user: Option<String>,
    #[serde(default)]
    pub tag: Option<String>,
    #[serde(default)]
    pub pri: Option<u8>,
    #[serde(default)]
    pub pid: Option<u64>,
    #[serde(default)]
    pub msg: Option<String>,
}

/// Cluster backup job returned by `/cluster/backup`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct BackupSchedule {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cluster: Option<String>,
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub schedule: Option<String>,
    #[serde(default)]
    pub storage: Option<String>,
    #[serde(default)]
    pub node: Option<String>,
    #[serde(default, deserialize_with = "deserialize_opt_string_or_number")]
    pub vmid: Option<String>,
    #[serde(default)]
    pub all: Option<u8>,
    #[serde(default)]
    pub mode: Option<String>,
    #[serde(default)]
    pub compress: Option<String>,
    #[serde(default)]
    pub enabled: Option<u8>,
    #[serde(default)]
    pub comment: Option<String>,
}

/// Cluster HA resource returned by `/cluster/ha/resources`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct HaResource {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cluster: Option<String>,
    #[serde(default)]
    pub sid: String,
    #[serde(rename = "type", default)]
    pub resource_type: Option<String>,
    #[serde(default)]
    pub state: Option<String>,
    #[serde(default)]
    pub group: Option<String>,
    #[serde(default)]
    pub max_restart: Option<u64>,
    #[serde(default)]
    pub max_relocate: Option<u64>,
    #[serde(default)]
    pub comment: Option<String>,
}

/// Cluster HA group returned by `/cluster/ha/groups`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct HaGroup {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cluster: Option<String>,
    #[serde(default)]
    pub group: String,
    #[serde(default)]
    pub nodes: Option<String>,
    #[serde(default)]
    pub restricted: Option<u8>,
    #[serde(default)]
    pub nofailback: Option<u8>,
    #[serde(default)]
    pub comment: Option<String>,
}

/// Cluster HA rule returned by `/cluster/ha/rules` (Proxmox VE 9+).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct HaRule {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cluster: Option<String>,
    #[serde(default)]
    pub rule: String,
    #[serde(rename = "type", default)]
    pub rule_type: Option<String>,
    #[serde(default)]
    pub resources: Option<String>,
    #[serde(default)]
    pub nodes: Option<String>,
    #[serde(default)]
    pub affinity: Option<String>,
    #[serde(default, deserialize_with = "deserialize_opt_bool_or_int")]
    pub strict: Option<bool>,
    #[serde(default, deserialize_with = "deserialize_opt_bool_or_int")]
    pub disable: Option<bool>,
    #[serde(default)]
    pub comment: Option<String>,
}

/// Resource pool summary returned by `GET /pools`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PoolSummary {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cluster: Option<String>,
    #[serde(default)]
    pub poolid: String,
    #[serde(default)]
    pub comment: Option<String>,
}

/// Member entry inside [`PoolDetails`].
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PoolMember {
    #[serde(default)]
    pub id: Option<String>,
    #[serde(rename = "type", default)]
    pub member_type: Option<String>,
    #[serde(default)]
    pub node: Option<String>,
    #[serde(default, deserialize_with = "deserialize_opt_u64_or_string")]
    pub vmid: Option<u64>,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub storage: Option<String>,
    #[serde(default)]
    pub status: Option<String>,
}

/// Resource pool detail returned by `GET /pools/{poolid}`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PoolDetails {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cluster: Option<String>,
    #[serde(default)]
    pub poolid: String,
    #[serde(default)]
    pub comment: Option<String>,
    #[serde(default)]
    pub members: Vec<PoolMember>,
}

/// Cluster replication job returned by `/cluster/replication`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ReplicationJob {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cluster: Option<String>,
    #[serde(default)]
    pub id: String,
    #[serde(rename = "type", default)]
    pub job_type: Option<String>,
    #[serde(default, deserialize_with = "deserialize_opt_u64_or_string")]
    pub guest: Option<u64>,
    #[serde(default)]
    pub target: Option<String>,
    #[serde(default)]
    pub schedule: Option<String>,
    #[serde(default)]
    pub rate: Option<f64>,
    #[serde(default)]
    pub disable: Option<u8>,
    #[serde(default)]
    pub comment: Option<String>,
}

/// Ceph pool entry returned by `GET /nodes/{node}/ceph/pool`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CephPool {
    #[serde(default)]
    pub node: String,
    #[serde(default)]
    pub pool_name: String,
    #[serde(default)]
    pub pool: Option<u64>,
    #[serde(default)]
    pub size: Option<u64>,
    #[serde(default)]
    pub min_size: Option<u64>,
    #[serde(default)]
    pub pg_num: Option<u64>,
    #[serde(default)]
    pub bytes_used: Option<u64>,
    #[serde(default)]
    pub percent_used: Option<f64>,
    #[serde(default)]
    pub crush_rule_name: Option<String>,
    #[serde(default)]
    pub application_metadata: Option<serde_json::Value>,
}

/// Flattened Ceph OSD entry extracted from `/nodes/{node}/ceph/osd`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CephOsd {
    #[serde(default)]
    pub id: Option<i64>,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub host: Option<String>,
    #[serde(default)]
    pub status: Option<String>,
    #[serde(rename = "in", default)]
    pub in_cluster: Option<u8>,
    #[serde(default)]
    pub device_class: Option<String>,
    #[serde(default)]
    pub crush_weight: Option<f64>,
    #[serde(default)]
    pub percent_used: Option<f64>,
    #[serde(default)]
    pub pgs: Option<u64>,
}

/// Flattened Ceph OSD report with cluster-wide OSD flags.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CephOsdsReport {
    #[serde(default)]
    pub node: String,
    #[serde(default)]
    pub flags: Option<serde_json::Value>,
    #[serde(default)]
    pub osds: Vec<CephOsd>,
}

/// Ceph monitor entry returned by `GET /nodes/{node}/ceph/mon`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CephMonitor {
    #[serde(default)]
    pub node: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub host: Option<String>,
    #[serde(default)]
    pub addr: Option<String>,
    #[serde(default)]
    pub state: Option<String>,
    #[serde(default, deserialize_with = "deserialize_opt_bool_or_int")]
    pub quorum: Option<bool>,
    #[serde(default)]
    pub rank: Option<i64>,
}

/// Proxmox firewall rule entry returned by `/.../firewall/rules` or `/cluster/firewall/groups/{group}`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FirewallRule {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cluster: Option<String>,
    #[serde(default)]
    pub pos: Option<u64>,
    #[serde(rename = "type", default)]
    pub rule_type: Option<String>,
    #[serde(default)]
    pub action: Option<String>,
    #[serde(default, deserialize_with = "deserialize_opt_bool_or_int")]
    pub enable: Option<bool>,
    #[serde(default)]
    pub proto: Option<String>,
    #[serde(default, deserialize_with = "deserialize_opt_string_or_number")]
    pub sport: Option<String>,
    #[serde(default, deserialize_with = "deserialize_opt_string_or_number")]
    pub dport: Option<String>,
    #[serde(default)]
    pub source: Option<String>,
    #[serde(default)]
    pub dest: Option<String>,
    #[serde(default)]
    pub iface: Option<String>,
    #[serde(rename = "macro", default)]
    pub macro_name: Option<String>,
    #[serde(default)]
    pub log: Option<String>,
    #[serde(default)]
    pub comment: Option<String>,
}

/// Proxmox firewall alias entry returned by `/.../firewall/aliases`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FirewallAlias {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cluster: Option<String>,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub cidr: String,
    #[serde(default)]
    pub comment: Option<String>,
    #[serde(default)]
    pub digest: Option<String>,
}

/// Proxmox cluster firewall security group entry returned by `GET /cluster/firewall/groups`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FirewallSecurityGroup {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cluster: Option<String>,
    #[serde(default)]
    pub group: String,
    #[serde(default)]
    pub comment: Option<String>,
    #[serde(default)]
    pub digest: Option<String>,
}

/// Proxmox SDN zone entry returned by `GET /cluster/sdn/zones`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SdnZone {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cluster: Option<String>,
    #[serde(default)]
    pub zone: String,
    #[serde(rename = "type", default)]
    pub zone_type: Option<String>,
    #[serde(default)]
    pub bridge: Option<String>,
    #[serde(default)]
    pub mtu: Option<u64>,
    #[serde(default)]
    pub nodes: Option<String>,
    #[serde(default)]
    pub state: Option<String>,
    #[serde(default)]
    pub pending: Option<serde_json::Value>,
}

/// Proxmox SDN vnet entry returned by `GET /cluster/sdn/vnets`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SdnVnet {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cluster: Option<String>,
    #[serde(default)]
    pub vnet: String,
    #[serde(default)]
    pub zone: Option<String>,
    #[serde(default)]
    pub alias: Option<String>,
    #[serde(default)]
    pub tag: Option<u64>,
    #[serde(default, deserialize_with = "deserialize_opt_bool_or_int")]
    pub vlanaware: Option<bool>,
    #[serde(default)]
    pub state: Option<String>,
}

/// Proxmox RBAC user entry returned by `GET /access/users`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AccessUser {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cluster: Option<String>,
    #[serde(default)]
    pub userid: String,
    #[serde(default, deserialize_with = "deserialize_opt_bool_or_int")]
    pub enable: Option<bool>,
    #[serde(default)]
    pub expire: Option<i64>,
    #[serde(default)]
    pub email: Option<String>,
    #[serde(default)]
    pub firstname: Option<String>,
    #[serde(default)]
    pub lastname: Option<String>,
    #[serde(default)]
    pub groups: Option<String>,
    #[serde(default)]
    pub comment: Option<String>,
}

/// Proxmox RBAC role entry returned by `GET /access/roles`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AccessRole {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cluster: Option<String>,
    #[serde(default)]
    pub roleid: String,
    #[serde(default, deserialize_with = "deserialize_opt_bool_or_int")]
    pub special: Option<bool>,
    #[serde(default)]
    pub privs: Option<String>,
}

/// Proxmox RBAC ACL entry returned by `GET /access/acl`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AccessAcl {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cluster: Option<String>,
    #[serde(default)]
    pub path: String,
    #[serde(rename = "type", default)]
    pub acl_type: String,
    #[serde(default)]
    pub ugid: String,
    #[serde(default)]
    pub roleid: String,
    #[serde(default, deserialize_with = "deserialize_opt_bool_or_int")]
    pub propagate: Option<bool>,
}

/// Proxmox external metric server entry returned by `GET /cluster/metrics/server`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MetricServer {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cluster: Option<String>,
    #[serde(default)]
    pub id: String,
    #[serde(rename = "type", default)]
    pub server_type: Option<String>,
    #[serde(default)]
    pub server: Option<String>,
    #[serde(default)]
    pub port: Option<u16>,
    #[serde(default, deserialize_with = "deserialize_opt_bool_or_int")]
    pub disable: Option<bool>,
}

// --- Tier 4: Final Parity & Extended Proxmox VE Day-2 Operations (#67-#72) ---

/// Cluster-wide storage definition returned by `GET /storage`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct StorageDefinition {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cluster: Option<String>,
    #[serde(default)]
    pub storage: String,
    #[serde(rename = "type", default)]
    pub storage_type: Option<String>,
    #[serde(default)]
    pub content: Option<String>,
    #[serde(default)]
    pub nodes: Option<String>,
    #[serde(default, deserialize_with = "deserialize_opt_bool_or_int")]
    pub shared: Option<bool>,
    #[serde(default, deserialize_with = "deserialize_opt_bool_or_int")]
    pub disable: Option<bool>,
    #[serde(default)]
    pub path: Option<String>,
    #[serde(default)]
    pub server: Option<String>,
    #[serde(default)]
    pub export: Option<String>,
    #[serde(default)]
    pub pool: Option<String>,
    #[serde(default)]
    pub datastore: Option<String>,
}

/// Backup prune entry returned by `GET /nodes/{node}/storage/{storage}/prunebackups`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PruneBackupEntry {
    #[serde(default)]
    pub volid: String,
    #[serde(rename = "type", default)]
    pub backup_type: Option<String>,
    #[serde(default, deserialize_with = "deserialize_opt_u64_or_string")]
    pub vmid: Option<u64>,
    #[serde(default)]
    pub ctime: Option<i64>,
    #[serde(default)]
    pub mark: Option<String>,
}

/// Physical node block device returned by `GET /nodes/{node}/disks/list`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct NodeDisk {
    #[serde(default)]
    pub node: String,
    #[serde(default)]
    pub devpath: String,
    #[serde(rename = "type", default)]
    pub disk_type: Option<String>,
    #[serde(default)]
    pub model: Option<String>,
    #[serde(default)]
    pub serial: Option<String>,
    #[serde(default, deserialize_with = "deserialize_opt_u64_or_string")]
    pub size: Option<u64>,
    #[serde(default)]
    pub health: Option<String>,
    #[serde(default, deserialize_with = "deserialize_opt_string_or_number")]
    pub wearout: Option<String>,
    #[serde(default)]
    pub used: Option<String>,
}

/// Disk SMART report returned by `GET /nodes/{node}/disks/smart`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DiskSmart {
    #[serde(default)]
    pub health: Option<String>,
    #[serde(rename = "type", default)]
    pub smart_type: Option<String>,
    #[serde(default)]
    pub text: Option<String>,
    #[serde(default)]
    pub attributes: Option<Vec<Value>>,
}

/// Node ZFS pool summary returned by `GET /nodes/{node}/disks/zfs`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ZfsPool {
    #[serde(default)]
    pub node: String,
    #[serde(default)]
    pub name: String,
    #[serde(default, deserialize_with = "deserialize_opt_u64_or_string")]
    pub size: Option<u64>,
    #[serde(default, deserialize_with = "deserialize_opt_u64_or_string")]
    pub alloc: Option<u64>,
    #[serde(default, deserialize_with = "deserialize_opt_u64_or_string")]
    pub free: Option<u64>,
    #[serde(default, deserialize_with = "deserialize_opt_string_or_number")]
    pub frag: Option<String>,
    #[serde(default, deserialize_with = "deserialize_opt_string_or_number")]
    pub dedup: Option<String>,
    #[serde(default)]
    pub health: Option<String>,
}

/// Node LVM volume group returned by `GET /nodes/{node}/disks/lvm`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct LvmVolumeGroup {
    #[serde(default)]
    pub node: String,
    #[serde(default)]
    pub name: String,
    #[serde(default, deserialize_with = "deserialize_opt_u64_or_string")]
    pub size: Option<u64>,
    #[serde(default, deserialize_with = "deserialize_opt_u64_or_string")]
    pub free: Option<u64>,
    #[serde(default, deserialize_with = "deserialize_opt_u64_or_string")]
    pub lvcount: Option<u64>,
}

/// Node LVM-thin pool returned by `GET /nodes/{node}/disks/lvmthin`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct LvmThinPool {
    #[serde(default)]
    pub node: String,
    #[serde(default)]
    pub lv: String,
    #[serde(default)]
    pub vg: Option<String>,
    #[serde(default, deserialize_with = "deserialize_opt_u64_or_string")]
    pub lv_size: Option<u64>,
    #[serde(default, deserialize_with = "deserialize_opt_u64_or_string")]
    pub used: Option<u64>,
    #[serde(default, deserialize_with = "deserialize_opt_u64_or_string")]
    pub metadata_size: Option<u64>,
    #[serde(default, deserialize_with = "deserialize_opt_u64_or_string")]
    pub metadata_used: Option<u64>,
}

/// Node directory storage returned by `GET /nodes/{node}/disks/directory`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DirectoryStorage {
    #[serde(default)]
    pub node: String,
    #[serde(default)]
    pub path: String,
    #[serde(default)]
    pub device: Option<String>,
    #[serde(rename = "type", default)]
    pub fs_type: Option<String>,
    #[serde(default)]
    pub options: Option<String>,
    #[serde(default)]
    pub unitfile: Option<String>,
}

/// Node DNS settings returned by `GET /nodes/{node}/dns`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct NodeDns {
    #[serde(default)]
    pub node: String,
    #[serde(default)]
    pub search: Option<String>,
    #[serde(default)]
    pub dns1: Option<String>,
    #[serde(default)]
    pub dns2: Option<String>,
    #[serde(default)]
    pub dns3: Option<String>,
}

/// Node `/etc/hosts` contents returned by `GET /nodes/{node}/hosts`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct NodeHosts {
    #[serde(default)]
    pub node: String,
    #[serde(default)]
    pub data: String,
    #[serde(default)]
    pub digest: Option<String>,
}

/// Node timezone and clock returned by `GET /nodes/{node}/time`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct NodeTime {
    #[serde(default)]
    pub node: String,
    #[serde(default)]
    pub timezone: Option<String>,
    #[serde(default)]
    pub time: Option<i64>,
    #[serde(default)]
    pub localtime: Option<i64>,
}

/// Guest pending configuration entry returned by `GET /nodes/{node}/{lxc|qemu}/{vmid}/pending`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PendingConfigEntry {
    #[serde(default)]
    pub key: String,
    #[serde(default)]
    pub value: Option<Value>,
    #[serde(default)]
    pub pending: Option<Value>,
    #[serde(default, deserialize_with = "deserialize_opt_u64_or_string")]
    pub delete: Option<u64>,
}

/// Firewall IP set summary returned by `GET .../firewall/ipset`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FirewallIpSet {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cluster: Option<String>,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub comment: Option<String>,
    #[serde(default)]
    pub digest: Option<String>,
}

/// Firewall IP set CIDR entry returned by `GET .../firewall/ipset/{name}`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FirewallIpSetEntry {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cluster: Option<String>,
    #[serde(default)]
    pub cidr: String,
    #[serde(default, deserialize_with = "deserialize_opt_bool_or_int")]
    pub nomatch: Option<bool>,
    #[serde(default)]
    pub comment: Option<String>,
    #[serde(default)]
    pub digest: Option<String>,
}

/// User API token entry returned by `GET /access/users/{userid}/token`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AccessToken {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cluster: Option<String>,
    #[serde(default)]
    pub tokenid: String,
    #[serde(default, deserialize_with = "deserialize_opt_bool_or_int")]
    pub privsep: Option<bool>,
    #[serde(default)]
    pub expire: Option<i64>,
    #[serde(default)]
    pub comment: Option<String>,
}

/// User API token creation response returned by `POST /access/users/{userid}/token/{tokenid}`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AccessTokenCreateResponse {
    #[serde(rename = "full-tokenid", default)]
    pub full_tokenid: String,
    #[serde(default)]
    pub value: String,
    #[serde(default)]
    pub info: Option<AccessToken>,
}

/// Proxmox RBAC group entry returned by `GET /access/groups`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AccessGroup {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cluster: Option<String>,
    #[serde(default)]
    pub groupid: String,
    #[serde(default)]
    pub comment: Option<String>,
    #[serde(default)]
    pub users: Option<String>,
}

/// Proxmox authentication realm entry returned by `GET /access/domains`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AccessDomain {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cluster: Option<String>,
    #[serde(default)]
    pub realm: String,
    #[serde(rename = "type", default)]
    pub domain_type: Option<String>,
    #[serde(default)]
    pub comment: Option<String>,
    #[serde(default)]
    pub tfa: Option<String>,
    #[serde(default, deserialize_with = "deserialize_opt_bool_or_int")]
    pub default: Option<bool>,
}

/// Cluster resource inventory entry returned by `GET /cluster/resources`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ClusterResource {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cluster: Option<String>,
    #[serde(default)]
    pub id: String,
    #[serde(rename = "type", default)]
    pub resource_type: String,
    #[serde(default)]
    pub node: Option<String>,
    #[serde(default)]
    pub status: Option<String>,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default, deserialize_with = "deserialize_opt_u64_or_string")]
    pub vmid: Option<u64>,
    #[serde(default)]
    pub storage: Option<String>,
    #[serde(default)]
    pub pool: Option<String>,
    #[serde(default)]
    pub cpu: Option<f64>,
    #[serde(default, deserialize_with = "deserialize_opt_u64_or_string")]
    pub maxcpu: Option<u64>,
    #[serde(default, deserialize_with = "deserialize_opt_u64_or_string")]
    pub mem: Option<u64>,
    #[serde(default, deserialize_with = "deserialize_opt_u64_or_string")]
    pub maxmem: Option<u64>,
    #[serde(default, deserialize_with = "deserialize_opt_u64_or_string")]
    pub disk: Option<u64>,
    #[serde(default, deserialize_with = "deserialize_opt_u64_or_string")]
    pub maxdisk: Option<u64>,
    #[serde(default, deserialize_with = "deserialize_opt_u64_or_string")]
    pub uptime: Option<u64>,
    #[serde(default)]
    pub tags: Option<String>,
    #[serde(default, deserialize_with = "deserialize_opt_bool_or_int")]
    pub template: Option<bool>,
}

/// Notification target entry returned by `GET /cluster/notifications/targets`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct NotificationTarget {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cluster: Option<String>,
    #[serde(default)]
    pub name: String,
    #[serde(rename = "type", default)]
    pub target_type: Option<String>,
    #[serde(default)]
    pub origin: Option<String>,
    #[serde(default)]
    pub comment: Option<String>,
    #[serde(default, deserialize_with = "deserialize_opt_bool_or_int")]
    pub disable: Option<bool>,
}

/// Notification matcher entry returned by `GET /cluster/notifications/matchers`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct NotificationMatcher {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cluster: Option<String>,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub mode: Option<String>,
    #[serde(default)]
    pub target: Option<Vec<String>>,
    #[serde(
        rename = "invert-match",
        default,
        deserialize_with = "deserialize_opt_bool_or_int"
    )]
    pub invert_match: Option<bool>,
    #[serde(default, deserialize_with = "deserialize_opt_bool_or_int")]
    pub disable: Option<bool>,
    #[serde(default)]
    pub origin: Option<String>,
    #[serde(default)]
    pub comment: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cluster_entry(name: &str, quorate: u8, nodes: u64, version: u64) -> ClusterStatusEntry {
        ClusterStatusEntry {
            id: "cluster".to_string(),
            entry_type: "cluster".to_string(),
            name: name.to_string(),
            nodes: Some(nodes),
            quorate: Some(quorate),
            version: Some(version),
            nodeid: None,
            ip: None,
            online: None,
            local: None,
            level: None,
            votes: None,
        }
    }

    fn node_entry(
        name: &str,
        nodeid: Option<u64>,
        online: u8,
        local: u8,
        ip: Option<&str>,
        votes: Option<u64>,
    ) -> ClusterStatusEntry {
        ClusterStatusEntry {
            id: format!("node/{name}"),
            entry_type: "node".to_string(),
            name: name.to_string(),
            nodes: None,
            quorate: None,
            version: None,
            nodeid,
            ip: ip.map(ToString::to_string),
            online: Some(online),
            local: Some(local),
            level: None,
            votes,
        }
    }

    #[test]
    fn test_cluster_status_quorate_and_non_quorate() {
        let entries = vec![
            cluster_entry("homelab", 1, 3, 5),
            node_entry("pve03", Some(3), 0, 0, Some("192.0.2.13"), None),
            node_entry("pve01", Some(1), 1, 1, Some("192.0.2.11"), None),
            node_entry("pve02", Some(2), 1, 0, Some("192.0.2.12"), Some(2)),
        ];
        let status = ClusterStatus::from_entries(&entries);
        assert!(status.clustered);
        assert_eq!(status.cluster_name.as_deref(), Some("homelab"));
        assert_eq!(status.quorate, Some(true));
        assert_eq!(status.quorum_label(), "quorate");
        assert_eq!(status.version, Some(5));
        assert_eq!(status.nodes_total, 3);
        assert_eq!(status.nodes_online, 2);
        assert_eq!(status.total_votes, 4);
        assert_eq!(status.online_votes, 3);
        assert_eq!(
            status
                .members
                .iter()
                .map(|m| m.name.as_str())
                .collect::<Vec<_>>(),
            vec!["pve01", "pve02", "pve03"]
        );
        assert!(status.members[0].local);
        assert!(!status.members[2].online);

        let degraded = vec![
            cluster_entry("homelab", 0, 3, 5),
            node_entry("pve01", Some(1), 1, 1, Some("192.0.2.11"), None),
            node_entry("pve02", Some(2), 0, 0, Some("192.0.2.12"), None),
            node_entry("pve03", Some(3), 0, 0, Some("192.0.2.13"), None),
        ];
        let no_quorum = ClusterStatus::from_entries(&degraded);
        assert_eq!(no_quorum.quorate, Some(false));
        assert_eq!(no_quorum.quorum_label(), "no-quorum");
        assert_eq!(no_quorum.nodes_online, 1);
        assert_eq!(no_quorum.online_votes, 1);
        assert_eq!(no_quorum.total_votes, 3);
    }

    #[test]
    fn test_cluster_status_standalone_and_empty() {
        let standalone =
            ClusterStatus::from_entries(&[node_entry("pve-solo", None, 1, 1, Some(" "), None)]);
        assert!(!standalone.clustered);
        assert_eq!(standalone.cluster_name, None);
        assert_eq!(standalone.quorate, None);
        assert_eq!(standalone.quorum_label(), "standalone");
        assert_eq!(standalone.nodes_total, 1);
        assert_eq!(standalone.nodes_online, 1);
        assert_eq!(standalone.total_votes, 1);
        assert_eq!(standalone.online_votes, 1);
        assert_eq!(standalone.members[0].ip, None);

        let empty = ClusterStatus::from_entries(&[]);
        assert!(!empty.clustered);
        assert_eq!(empty.nodes_total, 0);
        assert_eq!(empty.total_votes, 0);
        assert!(empty.members.is_empty());
    }

    #[test]
    fn test_usb_device_deserialization_and_usb_id() {
        let full_json = r#"{
            "busnum": 2,
            "devnum": 3,
            "vendid": "0bc2",
            "prodid": "ab31",
            "manufacturer": "Seagate",
            "product": "Backup Plus",
            "serial": "NA8XYZ12",
            "usbpath": "2-1",
            "speed": "5000",
            "class": 0,
            "level": 1,
            "port": 1
        }"#;
        let full: UsbDevice = serde_json::from_str(full_json).unwrap();
        assert_eq!(full.node, "");
        assert_eq!(full.busnum, Some(2));
        assert_eq!(full.devnum, Some(3));
        assert_eq!(full.usb_id(), "0bc2:ab31");
        assert_eq!(full.manufacturer.as_deref(), Some("Seagate"));
        assert_eq!(full.product.as_deref(), Some("Backup Plus"));
        assert_eq!(full.serial.as_deref(), Some("NA8XYZ12"));
        assert_eq!(full.usbpath.as_deref(), Some("2-1"));
        assert_eq!(full.speed.as_deref(), Some("5000"));
        assert_eq!(full.class, Some(0));
        assert_eq!(full.level, Some(1));
        assert_eq!(full.port, Some(1));

        let numeric_speed_json = r#"{
            "node": "pve04",
            "busnum": 1,
            "devnum": 1,
            "vendid": "1d6b",
            "prodid": "0002",
            "speed": 480,
            "serial": null
        }"#;
        let num_dev: UsbDevice = serde_json::from_str(numeric_speed_json).unwrap();
        assert_eq!(num_dev.node, "pve04");
        assert_eq!(num_dev.speed.as_deref(), Some("480"));
        assert_eq!(num_dev.serial, None);
        assert_eq!(num_dev.usb_id(), "1d6b:0002");

        let minimal: UsbDevice = serde_json::from_str("{}").unwrap();
        assert_eq!(minimal.usb_id(), "-");
        assert_eq!(minimal.speed, None);
    }

    #[test]
    fn test_storage_content_agent_file_read_and_log_entry_deserialization() {
        let content: StorageContentEntry = serde_json::from_str(
            r#"{
                "volid": "local:backup/vzdump-qemu-201.vma.zst",
                "content": "backup",
                "format": "vma.zst",
                "size": 1024,
                "vmid": "201",
                "ctime": 1700000000
            }"#,
        )
        .unwrap();
        assert_eq!(content.vmid, Some(201));

        let num_vmid: StorageContentEntry =
            serde_json::from_str(r#"{"volid":"local:iso/a.iso","vmid":105}"#).unwrap();
        assert_eq!(num_vmid.vmid, Some(105));

        let rd0: AgentFileReadResponse =
            serde_json::from_str(r#"{"content":"abc","truncated":0}"#).unwrap();
        assert_eq!(rd0.truncated, Some(false));
        let rd1: AgentFileReadResponse =
            serde_json::from_str(r#"{"content":"abc","truncated":1}"#).unwrap();
        assert_eq!(rd1.truncated, Some(true));
        let rdb: AgentFileReadResponse =
            serde_json::from_str(r#"{"content":"abc","truncated":true}"#).unwrap();
        assert_eq!(rdb.truncated, Some(true));
        let rd_none: AgentFileReadResponse = serde_json::from_str(r#"{"content":"abc"}"#).unwrap();
        assert_eq!(rd_none.truncated, None);

        let log_no_n: LogEntry = serde_json::from_str(r#"{"t":"TASK OK"}"#).unwrap();
        assert_eq!(log_no_n.n, 0);
        assert_eq!(log_no_n.t, "TASK OK");
    }

    #[test]
    fn test_summarize_rrd_node_guest_and_trailing_nulls() {
        let empty = summarize_rrd(&[]);
        assert_eq!(empty.samples, 0);
        assert_eq!(empty.cpu_current_pct, None);

        // Out-of-order + trailing null bucket + node fields (memused/memtotal)
        let node_pts = vec![
            RrdDataPoint {
                time: 200,
                cpu: Some(0.25),
                maxcpu: Some(8.0),
                memused: Some(400.0),
                memtotal: Some(1000.0),
                mem: None,
                maxmem: None,
                swapused: None,
                swaptotal: None,
                rootused: None,
                roottotal: None,
                disk: None,
                maxdisk: None,
                diskread: None,
                diskwrite: None,
                netin: Some(2000.0),
                netout: Some(1000.0),
                loadavg: Some(1.5),
                iowait: None,
            },
            RrdDataPoint {
                time: 100,
                cpu: Some(0.05),
                maxcpu: None,
                memused: Some(200.0),
                memtotal: Some(1000.0),
                mem: None,
                maxmem: None,
                swapused: None,
                swaptotal: None,
                rootused: None,
                roottotal: None,
                disk: None,
                maxdisk: None,
                diskread: None,
                diskwrite: None,
                netin: None,
                netout: None,
                loadavg: None,
                iowait: None,
            },
            RrdDataPoint {
                time: 300,
                cpu: None,
                maxcpu: None,
                memused: None,
                memtotal: None,
                mem: None,
                maxmem: None,
                swapused: None,
                swaptotal: None,
                rootused: None,
                roottotal: None,
                disk: None,
                maxdisk: None,
                diskread: None,
                diskwrite: None,
                netin: None,
                netout: None,
                loadavg: None,
                iowait: None,
            },
        ];
        let s = summarize_rrd(&node_pts);
        assert_eq!(s.samples, 3);
        assert_eq!(s.latest_time, Some(200));
        assert!((s.cpu_current_pct.unwrap() - 25.0).abs() < 1e-6);
        assert!((s.cpu_avg_pct.unwrap() - 15.0).abs() < 1e-6);
        assert!((s.cpu_max_pct.unwrap() - 25.0).abs() < 1e-6);
        assert_eq!(s.mem_used, Some(400));
        assert_eq!(s.mem_total, Some(1000));
        assert!((s.mem_pct.unwrap() - 40.0).abs() < 1e-6);
        assert!((s.loadavg.unwrap() - 1.5).abs() < 1e-6);
        assert_eq!(s.net_in_bps, Some(2000.0));

        // Guest fields (mem/maxmem, diskread/diskwrite)
        let guest_pts = vec![RrdDataPoint {
            time: 500,
            cpu: Some(0.5),
            maxcpu: None,
            memused: None,
            memtotal: None,
            mem: Some(500.0),
            maxmem: Some(2000.0),
            swapused: None,
            swaptotal: None,
            rootused: None,
            roottotal: None,
            disk: Some(100.0),
            maxdisk: Some(1000.0),
            diskread: Some(4096.0),
            diskwrite: Some(8192.0),
            netin: None,
            netout: None,
            loadavg: None,
            iowait: None,
        }];
        let gs = summarize_rrd(&guest_pts);
        assert_eq!(gs.mem_used, Some(500));
        assert_eq!(gs.mem_total, Some(2000));
        assert!((gs.mem_pct.unwrap() - 25.0).abs() < 1e-6);
        assert_eq!(gs.disk_read_bps, Some(4096.0));
        assert_eq!(gs.disk_write_bps, Some(8192.0));
    }

    #[test]
    fn test_tier2_models_deserialization() {
        let pci: PciDevice = serde_json::from_str(
            r#"{
                "id": "0000:01:00.0",
                "class": "0x030000",
                "vendor": "0x10de",
                "device": "0x2684",
                "iommugroup": 12,
                "mdev": 0
            }"#,
        )
        .unwrap();
        assert_eq!(pci.display_vendor(), "0x10de");
        assert_eq!(pci.display_device(), "0x2684");
        assert_eq!(pci.iommugroup, Some(12));

        let repos: AptRepositoriesResponse = serde_json::from_str(
            r#"{
                "digest": "abc",
                "files": [{
                    "path": "/etc/apt/sources.list.d/pve-enterprise.list",
                    "file-type": "list",
                    "repositories": [{
                        "Enabled": 1,
                        "Types": ["deb"],
                        "URIs": ["https://enterprise.proxmox.com/debian/pve"],
                        "Suites": ["bookworm"],
                        "Components": ["pve-enterprise"]
                    }]
                }],
                "standard-repos": [{"handle": "no-subscription", "status": 0}]
            }"#,
        )
        .unwrap();
        assert_eq!(repos.files.len(), 1);
        assert!(repos.files[0].repositories[0].enabled);
        assert_eq!(repos.standard_repos[0].status, Some(false));

        let sched: BackupSchedule =
            serde_json::from_str(r#"{"id":"backup-1","vmid":101,"enabled":1}"#).unwrap();
        assert_eq!(sched.vmid.as_deref(), Some("101"));

        let pool: PoolDetails = serde_json::from_str(
            r#"{
                "comment": "prod",
                "members": [{"id": "qemu/201", "type": "qemu", "vmid": "201", "node": "pve04"}]
            }"#,
        )
        .unwrap();
        assert_eq!(pool.members[0].vmid, Some(201));

        let rep: ReplicationJob =
            serde_json::from_str(r#"{"id":"101-0","guest":"101","target":"pve02"}"#).unwrap();
        assert_eq!(rep.guest, Some(101));
    }

    #[test]
    fn test_tier3_models_deserialization() {
        let pool: CephPool = serde_json::from_str(
            r#"{"pool_name":"rbd","pool":1,"size":3,"min_size":2,"pg_num":128,"bytes_used":1024,"percent_used":1.5,"crush_rule_name":"replicated_rule"}"#,
        )
        .unwrap();
        assert_eq!(pool.pool_name, "rbd");
        assert_eq!(pool.pg_num, Some(128));

        let mon: CephMonitor = serde_json::from_str(
            r#"{"name":"pve01","host":"pve01","addr":"10.0.0.1:6789","state":"running","quorum":1,"rank":0}"#,
        )
        .unwrap();
        assert_eq!(mon.quorum, Some(true));

        let rule: FirewallRule = serde_json::from_str(
            r#"{"pos":0,"type":"in","action":"ACCEPT","enable":1,"proto":"tcp","dport":22,"comment":"ssh"}"#,
        )
        .unwrap();
        assert_eq!(rule.enable, Some(true));
        assert_eq!(rule.dport.as_deref(), Some("22"));

        let vnet: SdnVnet =
            serde_json::from_str(r#"{"vnet":"vn10","zone":"z1","tag":10,"vlanaware":1}"#).unwrap();
        assert_eq!(vnet.vlanaware, Some(true));

        let user: AccessUser =
            serde_json::from_str(r#"{"userid":"alice@pve","enable":1,"email":"a@b.c"}"#).unwrap();
        assert_eq!(user.enable, Some(true));

        let acl: AccessAcl = serde_json::from_str(
            r#"{"path":"/","type":"user","ugid":"alice@pve","roleid":"PVEAuditor","propagate":1}"#,
        )
        .unwrap();
        assert_eq!(acl.propagate, Some(true));

        let ms: MetricServer = serde_json::from_str(
            r#"{"id":"influx1","type":"influxdb","server":"10.0.0.5","port":8086,"disable":0}"#,
        )
        .unwrap();
        assert_eq!(ms.disable, Some(false));
    }

    #[test]
    fn test_ha_rule_deserialization() {
        let node_rule: HaRule = serde_json::from_str(
            r#"{"rule":"pin-prod","type":"node-affinity","resources":"vm:101,ct:200","nodes":"pve1:2,pve2:1","strict":1,"disable":0,"comment":"preferred nodes"}"#,
        )
        .unwrap();
        assert_eq!(node_rule.rule, "pin-prod");
        assert_eq!(node_rule.rule_type.as_deref(), Some("node-affinity"));
        assert_eq!(node_rule.resources.as_deref(), Some("vm:101,ct:200"));
        assert_eq!(node_rule.nodes.as_deref(), Some("pve1:2,pve2:1"));
        assert_eq!(node_rule.strict, Some(true));
        assert_eq!(node_rule.disable, Some(false));
        assert_eq!(node_rule.comment.as_deref(), Some("preferred nodes"));

        let res_rule: HaRule = serde_json::from_str(
            r#"{"rule":"split-dns","type":"resource-affinity","affinity":"negative","resources":"vm:100,vm:101","disable":false}"#,
        )
        .unwrap();
        assert_eq!(res_rule.rule, "split-dns");
        assert_eq!(res_rule.rule_type.as_deref(), Some("resource-affinity"));
        assert_eq!(res_rule.affinity.as_deref(), Some("negative"));
        assert_eq!(res_rule.strict, None);
        assert_eq!(res_rule.disable, Some(false));

        let soft_disabled: HaRule =
            serde_json::from_str(r#"{"rule":"soft-pin","strict":0,"disable":1}"#).unwrap();
        assert_eq!(soft_disabled.strict, Some(false));
        assert_eq!(soft_disabled.disable, Some(true));
    }
}
