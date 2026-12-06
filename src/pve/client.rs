use std::time::Duration;

use reqwest::{Client, Method, StatusCode};
use serde::de::DeserializeOwned;
use serde::Deserialize;
use serde_json::{json, Value};
use url::Url;

use crate::error::{PvectlError, Result};
use crate::pve::models::{
    AgentExecStart, AgentExecStatus, GuestKind, GuestSummary, InterfaceInfo, LogEntry, NodeInfo,
    QemuAgentNetworksResponse, RawLxcInterface, SnapshotInfo, StorageEntry, TemplateInfo,
    VersionInfo,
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

        let client = Client::builder()
            .danger_accept_invalid_certs(insecure)
            .cookie_store(true)
            .timeout(Duration::from_secs(timeout_secs))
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

    async fn request<T: DeserializeOwned>(
        &self,
        method: Method,
        path: &str,
        body: Option<&Value>,
    ) -> Result<T> {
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
            let mut req = self.client.request(method.clone(), url.clone());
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

            let val: Value = resp.json().await.map_err(|e| PvectlError::Network {
                node: self.node_name.clone(),
                source: e,
            })?;
            let inner = val.get("data").cloned().unwrap_or(val);
            return serde_json::from_value(inner).map_err(PvectlError::Json);
        }

        Err(last_err.unwrap_or_else(|| {
            PvectlError::Other(format!("request to '{}' failed", self.node_name))
        }))
    }

    pub async fn get_version(&self) -> Result<VersionInfo> {
        self.request(Method::GET, "version", None).await
    }

    pub async fn get_nodes(&self) -> Result<Vec<NodeInfo>> {
        self.request(Method::GET, "nodes", None).await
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
                if let Some(inet) = iface.inet {
                    ipv4.push(strip_cidr(&inet));
                }
                if let Some(ips) = iface.ips {
                    for ip in ips {
                        if let Some(addr) = ip.inet {
                            let clean = strip_cidr(&addr);
                            if !clean.contains(':') && !ipv4.contains(&clean) {
                                ipv4.push(clean);
                            }
                        }
                    }
                }
                let mut ipv6 = Vec::new();
                if let Some(inet6) = iface.inet6 {
                    ipv6.push(strip_cidr(&inet6));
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

    pub async fn get_syslog(
        &self,
        node: &str,
        limit: usize,
        since: Option<&str>,
    ) -> Result<Vec<LogEntry>> {
        let mut path = format!("nodes/{node}/syslog?limit={limit}");
        if let Some(s) = since {
            path.push_str("&since=");
            path.push_str(&s.replace(' ', "%20"));
        }
        self.request(Method::GET, &path, None).await
    }

    pub async fn get_storages(&self, node: &str) -> Result<Vec<StorageEntry>> {
        let path = format!("nodes/{node}/storage");
        self.request(Method::GET, &path, None).await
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

    pub async fn agent_exec(
        &self,
        node: &str,
        vmid: u64,
        command: &[String],
    ) -> Result<AgentExecStart> {
        let path = format!("nodes/{node}/qemu/{vmid}/agent/exec");
        let payload = json!({ "command": command });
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
}

fn strip_cidr(addr: &str) -> String {
    addr.split('/').next().unwrap_or(addr).to_string()
}
