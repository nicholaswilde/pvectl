use serde::{Deserialize, Deserializer, Serialize};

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
}
