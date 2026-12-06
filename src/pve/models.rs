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
    pub storage: String,
    #[serde(rename = "type", default)]
    pub storage_type: Option<String>,
    #[serde(default)]
    pub content: Option<String>,
    #[serde(default)]
    pub active: Option<u8>,
    #[serde(default)]
    pub enabled: Option<u8>,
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
