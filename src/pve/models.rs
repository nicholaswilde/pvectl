use serde::{Deserialize, Serialize};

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
    #[serde(rename = "ip-address-type")]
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

/// Syslog line entry returned by `/nodes/{node}/syslog`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LogEntry {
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
#[derive(Debug, Clone, Serialize, Deserialize)]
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
