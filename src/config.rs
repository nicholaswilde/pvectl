use std::path::{Path, PathBuf};

use clap::ValueEnum;
use directories::ProjectDirs;
use serde::{Deserialize, Serialize};

use crate::error::{PvectlError, Result};

/// Supported CLI output formats.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, ValueEnum)]
#[serde(rename_all = "lowercase")]
pub enum OutputFormat {
    #[default]
    Table,
    Json,
    Plain,
}

/// Top-level TOML configuration file structure.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct ConfigFile {
    #[serde(default)]
    pub defaults: DefaultsConfig,
    #[serde(default)]
    pub lxc_defaults: LxcDefaults,
    #[serde(default)]
    pub nodes: Vec<NodeConfig>,
}

/// Built-in default `--since` window for `pvectl logs` when omitted.
pub const DEFAULT_LOGS_SINCE: &str = "1h";

/// Global defaults section (`[defaults]`).
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct DefaultsConfig {
    pub output: Option<OutputFormat>,
    pub concurrency: Option<usize>,
    pub timeout_secs: Option<u64>,
    pub insecure: Option<bool>,
    pub logs_since: Option<String>,
}

/// LXC creation defaults (`[lxc_defaults]`).
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct LxcDefaults {
    pub unprivileged: Option<bool>,
    pub nesting: Option<bool>,
    pub bridge: Option<String>,
    pub ip: Option<String>,
    pub ip6: Option<String>,
    pub template_match: Option<String>,
    pub storage: Option<String>,
    pub memory: Option<u64>,
    pub cores: Option<u32>,
    pub rootfs_gb: Option<u32>,
    pub nameserver: Option<String>,
    pub packages: Option<Vec<String>>,
    pub password_cmd: Option<String>,
    pub ssh_public_keys: Option<String>,
}

/// Resolved LXC defaults with built-in fallbacks applied.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ResolvedLxcDefaults {
    pub unprivileged: bool,
    pub nesting: bool,
    pub bridge: String,
    pub ip: String,
    pub ip6: String,
    pub template_match: String,
    pub storage: String,
    pub memory: u64,
    pub cores: u32,
    pub rootfs_gb: u32,
    pub nameserver: Option<String>,
    pub packages: Vec<String>,
    pub password_cmd: Option<String>,
    pub ssh_public_keys: Option<String>,
}

impl Default for ResolvedLxcDefaults {
    fn default() -> Self {
        Self {
            unprivileged: false,
            nesting: true,
            bridge: "vmbr0".to_string(),
            ip: "dhcp".to_string(),
            ip6: "slaac".to_string(),
            template_match: "debian-13-standard".to_string(),
            storage: "local-lvm".to_string(),
            memory: 1024,
            cores: 2,
            rootfs_gb: 8,
            nameserver: None,
            packages: vec!["openssh-server".to_string(), "syncthing".to_string()],
            password_cmd: None,
            ssh_public_keys: None,
        }
    }
}

/// Node entry (`[[nodes]]`). Never stores plaintext API tokens.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct NodeConfig {
    pub name: String,
    pub api_url: String,
    pub ssh_host: Option<String>,
    pub token_env: Option<String>,
    pub keyring_user: Option<String>,
    pub mac: Option<String>,
    pub broadcast: Option<String>,
    pub wol_relay: Option<String>,
    pub insecure: Option<bool>,
}

impl NodeConfig {
    /// Effective SSH host (falls back to `name` when `ssh_host` is unset).
    pub fn effective_ssh_host(&self) -> &str {
        self.ssh_host.as_deref().unwrap_or(&self.name)
    }

    /// Effective OS keyring account name (falls back to `name` when `keyring_user` is unset).
    pub fn keyring_account(&self) -> &str {
        self.keyring_user.as_deref().unwrap_or(&self.name)
    }

    /// Whether TLS verification should be skipped for this node.
    pub fn is_insecure(&self, global_insecure: bool) -> bool {
        self.insecure.unwrap_or(false) || global_insecure
    }
}

/// CLI and environment overrides merged on top of config files.
#[derive(Debug, Clone, Default)]
pub struct CliOverrides {
    pub config_path: Option<PathBuf>,
    pub node: Option<String>,
    pub output: Option<OutputFormat>,
    pub concurrency: Option<usize>,
    pub timeout_secs: Option<u64>,
    pub insecure: bool,
}

/// Fully resolved runtime configuration.
#[derive(Debug, Clone)]
pub struct ResolvedConfig {
    pub output: OutputFormat,
    pub concurrency: usize,
    pub timeout_secs: u64,
    pub insecure: bool,
    pub logs_since: String,
    pub default_node: Option<String>,
    pub lxc_defaults: ResolvedLxcDefaults,
    pub nodes: Vec<NodeConfig>,
    pub loaded_paths: Vec<PathBuf>,
}

/// Starter `.pvectl.toml` template written by `pvectl init`.
pub const STARTER_CONFIG: &str = r#"# pvectl configuration
# Never store plaintext API tokens in this file; use `token_env` or OS keyring.

[defaults]
output = "table"
concurrency = 8
timeout_secs = 30
insecure = true
logs_since = "1h"

[lxc_defaults]
unprivileged = false
nesting = true
bridge = "vmbr0"
ip = "dhcp"
ip6 = "slaac"
template_match = "debian-13-standard"

[[nodes]]
name = "pve04"
api_url = "https://192.0.2.10:8006"
ssh_host = "pve04"
token_env = "PVE04_API_TOKEN"
insecure = true

[[nodes]]
name = "pve03"
api_url = "https://192.0.2.11:8006"
ssh_host = "pve03"
token_env = "PVE03_API_TOKEN"
mac = "aa:bb:cc:dd:ee:ff"
broadcast = "192.0.2.255"
wol_relay = "pve04"
insecure = true
"#;

/// Return `~/.config/pvectl/config.toml` (or platform equivalent).
pub fn user_config_path() -> Option<PathBuf> {
    if let Ok(xdg) = std::env::var("XDG_CONFIG_HOME") {
        if !xdg.trim().is_empty() {
            return Some(PathBuf::from(xdg).join("pvectl").join("config.toml"));
        }
    }
    ProjectDirs::from("", "", "pvectl").map(|dirs| dirs.config_dir().join("config.toml"))
}

/// Return project-local `.pvectl.toml` in `cwd`.
pub fn local_config_path(cwd: &Path) -> PathBuf {
    cwd.join(".pvectl.toml")
}

/// Load and merge layered configuration:
/// CLI flags > `PVECTL_*` env vars > project-local `.pvectl.toml` > user global `~/.config/pvectl/config.toml` > defaults.
pub fn load_config(overrides: &CliOverrides) -> Result<ResolvedConfig> {
    let cwd = std::env::current_dir()?;
    let user_path = user_config_path();
    let local_path = local_config_path(&cwd);

    let mut loaded_paths = Vec::new();
    let (user_cfg, local_cfg) = if let Some(explicit) = &overrides.config_path {
        if !explicit.exists() {
            return Err(PvectlError::Config(format!(
                "config file not found: {}",
                explicit.display()
            )));
        }
        let parsed = parse_config_file(explicit)?;
        loaded_paths.push(explicit.clone());
        (None, Some(parsed))
    } else {
        let user_cfg = if let Some(ref up) = user_path {
            if up.exists() {
                loaded_paths.push(up.clone());
                Some(parse_config_file(up)?)
            } else {
                None
            }
        } else {
            None
        };

        let local_cfg = if local_path.exists() {
            loaded_paths.push(local_path);
            Some(parse_config_file(loaded_paths.last().unwrap())?)
        } else {
            None
        };

        (user_cfg, local_cfg)
    };

    resolve_config_layers(
        user_cfg.as_ref(),
        local_cfg.as_ref(),
        overrides,
        loaded_paths,
    )
}

fn parse_config_file(path: &Path) -> Result<ConfigFile> {
    let content = std::fs::read_to_string(path)
        .map_err(|e| PvectlError::Config(format!("failed reading '{}': {e}", path.display())))?;
    toml::from_str(&content)
        .map_err(|e| PvectlError::Config(format!("failed parsing '{}': {e}", path.display())))
}

/// Pure config merger for deterministic unit testing of precedence layers.
pub fn resolve_config_layers(
    user_cfg: Option<&ConfigFile>,
    local_cfg: Option<&ConfigFile>,
    overrides: &CliOverrides,
    loaded_paths: Vec<PathBuf>,
) -> Result<ResolvedConfig> {
    let mut output = OutputFormat::Table;
    let mut concurrency = 8usize;
    let mut timeout_secs = 30u64;
    let mut insecure = false;
    let mut logs_since = DEFAULT_LOGS_SINCE.to_string();
    let mut lxc = ResolvedLxcDefaults::default();
    let mut nodes: Vec<NodeConfig> = Vec::new();

    for layer in [user_cfg, local_cfg].into_iter().flatten() {
        if let Some(o) = layer.defaults.output {
            output = o;
        }
        if let Some(c) = layer.defaults.concurrency {
            concurrency = c;
        }
        if let Some(t) = layer.defaults.timeout_secs {
            timeout_secs = t;
        }
        if let Some(i) = layer.defaults.insecure {
            insecure = i;
        }
        if let Some(ref s) = layer.defaults.logs_since {
            logs_since = s.clone();
        }
        merge_lxc_defaults(&mut lxc, &layer.lxc_defaults);
        for node in &layer.nodes {
            if let Some(existing) = nodes.iter_mut().find(|n| n.name == node.name) {
                *existing = node.clone();
            } else {
                nodes.push(node.clone());
            }
        }
    }

    if let Some(o) = overrides.output {
        output = o;
    }
    if let Some(c) = overrides.concurrency {
        concurrency = c;
    }
    if let Some(t) = overrides.timeout_secs {
        timeout_secs = t;
    }
    if overrides.insecure {
        insecure = true;
    }

    if concurrency == 0 {
        return Err(PvectlError::Config(
            "concurrency must be greater than 0".to_string(),
        ));
    }

    Ok(ResolvedConfig {
        output,
        concurrency,
        timeout_secs,
        insecure,
        logs_since,
        default_node: overrides.node.clone(),
        lxc_defaults: lxc,
        nodes,
        loaded_paths,
    })
}

fn merge_lxc_defaults(target: &mut ResolvedLxcDefaults, layer: &LxcDefaults) {
    if let Some(v) = layer.unprivileged {
        target.unprivileged = v;
    }
    if let Some(v) = layer.nesting {
        target.nesting = v;
    }
    if let Some(ref v) = layer.bridge {
        target.bridge = v.clone();
    }
    if let Some(ref v) = layer.ip {
        target.ip = v.clone();
    }
    if let Some(ref v) = layer.ip6 {
        target.ip6 = v.clone();
    }
    if let Some(ref v) = layer.template_match {
        target.template_match = v.clone();
    }
    if let Some(ref v) = layer.storage {
        target.storage = v.clone();
    }
    if let Some(v) = layer.memory {
        target.memory = v;
    }
    if let Some(v) = layer.cores {
        target.cores = v;
    }
    if let Some(v) = layer.rootfs_gb {
        target.rootfs_gb = v;
    }
    if let Some(ref v) = layer.nameserver {
        target.nameserver = Some(v.clone());
    }
    if let Some(ref v) = layer.packages {
        target.packages = v.clone();
    }
    if let Some(ref v) = layer.password_cmd {
        target.password_cmd = Some(v.clone());
    }
    if let Some(ref v) = layer.ssh_public_keys {
        target.ssh_public_keys = Some(v.clone());
    }
}

/// Filter configured nodes by optional `--node` override.
pub fn select_nodes<'a>(
    cfg: &'a ResolvedConfig,
    node_filter: Option<&str>,
) -> Result<Vec<&'a NodeConfig>> {
    if cfg.nodes.is_empty() {
        return Err(PvectlError::Config(
            "no nodes configured; run `pvectl init` or configure [[nodes]] in .pvectl.toml"
                .to_string(),
        ));
    }
    let filter = node_filter.or(cfg.default_node.as_deref());
    match filter {
        Some(name) => {
            let matched: Vec<&NodeConfig> = cfg.nodes.iter().filter(|n| n.name == name).collect();
            if matched.is_empty() {
                return Err(PvectlError::NotFound {
                    target: format!("node '{name}' in config"),
                });
            }
            Ok(matched)
        }
        None => Ok(cfg.nodes.iter().collect()),
    }
}

/// OS keyring service name used for storing and reading Proxmox API tokens.
pub const KEYRING_SERVICE: &str = "pvectl";

/// Normalize a Proxmox API token to `PVEAPIToken=<user@realm!tokenid=secret>`.
pub fn normalize_api_token(raw: &str) -> Result<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(PvectlError::InvalidInput("API token is empty".to_string()));
    }
    if trimmed.contains(['\n', '\r']) {
        return Err(PvectlError::InvalidInput(
            "API token must be a single line".to_string(),
        ));
    }
    if let Some(rest) = trimmed.strip_prefix("PVEAPIToken=") {
        if !rest.contains('!') || !rest.contains('=') {
            return Err(PvectlError::InvalidInput(
                "PVEAPIToken must have form 'user@realm!tokenid=secret'".to_string(),
            ));
        }
        Ok(trimmed.to_string())
    } else {
        if !trimmed.contains('!') || !trimmed.contains('=') {
            return Err(PvectlError::InvalidInput(
                "API token must have form 'user@realm!tokenid=secret'".to_string(),
            ));
        }
        Ok(format!("PVEAPIToken={trimmed}"))
    }
}

/// Resolve a node's API token from `token_env` environment variable or OS keyring (`service = "pvectl"`).
pub fn resolve_node_token(node: &NodeConfig) -> Result<String> {
    if let Some(env_name) = &node.token_env {
        if let Ok(val) = std::env::var(env_name) {
            if !val.trim().is_empty() {
                return normalize_api_token(&val);
            }
        }
    }

    let account = node.keyring_account();
    if let Ok(entry) = keyring::Entry::new(KEYRING_SERVICE, account) {
        if let Ok(secret) = entry.get_password() {
            if !secret.trim().is_empty() {
                return normalize_api_token(&secret);
            }
        }
    }

    let hint = match &node.token_env {
        Some(var) => format!(
            "set environment variable '{var}' or store secret in OS keyring (service='{KEYRING_SERVICE}', user='{account}')"
        ),
        None => format!(
            "configure 'token_env' on node '{}' or store secret in OS keyring (service='{KEYRING_SERVICE}', user='{account}')",
            node.name
        ),
    };
    Err(PvectlError::MissingToken {
        node: node.name.clone(),
        reason: hint,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_node(name: &str, url: &str) -> NodeConfig {
        NodeConfig {
            name: name.to_string(),
            api_url: url.to_string(),
            ssh_host: Some(name.to_string()),
            token_env: Some(format!("{}_API_TOKEN", name.to_uppercase())),
            keyring_user: None,
            mac: None,
            broadcast: None,
            wol_relay: None,
            insecure: Some(true),
        }
    }

    #[test]
    fn test_layered_config_precedence() {
        let user_cfg = ConfigFile {
            defaults: DefaultsConfig {
                output: Some(OutputFormat::Plain),
                concurrency: Some(4),
                timeout_secs: Some(15),
                insecure: Some(false),
                logs_since: Some("24h".to_string()),
            },
            lxc_defaults: LxcDefaults {
                bridge: Some("vmbr1".to_string()),
                ..Default::default()
            },
            nodes: vec![sample_node("pve01", "https://10.0.0.1:8006")],
        };

        let local_cfg = ConfigFile {
            defaults: DefaultsConfig {
                output: Some(OutputFormat::Json),
                concurrency: Some(12),
                timeout_secs: None,
                insecure: Some(true),
                logs_since: Some("6h".to_string()),
            },
            lxc_defaults: LxcDefaults {
                bridge: Some("vmbr0".to_string()),
                nesting: Some(false),
                ..Default::default()
            },
            nodes: vec![sample_node("pve04", "https://192.0.2.10:8006")],
        };

        let cli = CliOverrides {
            config_path: None,
            node: Some("pve04".to_string()),
            output: Some(OutputFormat::Table),
            concurrency: None,
            timeout_secs: Some(45),
            insecure: false,
        };

        let resolved =
            resolve_config_layers(Some(&user_cfg), Some(&local_cfg), &cli, vec![]).unwrap();

        // CLI wins over local, local wins over user, user wins over built-in defaults
        assert_eq!(resolved.output, OutputFormat::Table);
        assert_eq!(resolved.concurrency, 12);
        assert_eq!(resolved.timeout_secs, 45);
        assert!(resolved.insecure);
        assert_eq!(resolved.logs_since, "6h");
        assert_eq!(resolved.default_node.as_deref(), Some("pve04"));
        assert_eq!(resolved.lxc_defaults.bridge, "vmbr0");
        assert!(!resolved.lxc_defaults.nesting);
        assert_eq!(resolved.nodes.len(), 2);

        // Built-in default applies when no layer specifies logs_since
        let bare = resolve_config_layers(None, None, &CliOverrides::default(), vec![]).unwrap();
        assert_eq!(bare.logs_since, DEFAULT_LOGS_SINCE);
    }

    #[test]
    fn test_local_overrides_existing_node_by_name() {
        let user_cfg = ConfigFile {
            nodes: vec![sample_node("pve04", "https://10.0.0.10:8006")],
            ..Default::default()
        };
        let local_cfg = ConfigFile {
            nodes: vec![sample_node("pve04", "https://192.0.2.10:8006")],
            ..Default::default()
        };

        let resolved = resolve_config_layers(
            Some(&user_cfg),
            Some(&local_cfg),
            &CliOverrides::default(),
            vec![],
        )
        .unwrap();

        assert_eq!(resolved.nodes.len(), 1);
        assert_eq!(resolved.nodes[0].api_url, "https://192.0.2.10:8006");
    }

    #[test]
    fn test_normalize_api_token() {
        assert_eq!(
            normalize_api_token("root@pam!pvectl=secret-123").unwrap(),
            "PVEAPIToken=root@pam!pvectl=secret-123"
        );
        assert_eq!(
            normalize_api_token("PVEAPIToken=root@pam!pvectl=secret-123").unwrap(),
            "PVEAPIToken=root@pam!pvectl=secret-123"
        );
        assert!(normalize_api_token("missing-bang").is_err());
        assert!(normalize_api_token("   ").is_err());
        assert!(normalize_api_token("root@pam!pvectl=sec\nret").is_err());
        assert!(normalize_api_token("root@pam!pvectl=sec\rret").is_err());
    }

    #[test]
    fn test_node_keyring_account() {
        let mut node = sample_node("pve04", "https://192.0.2.10:8006");
        assert_eq!(node.keyring_account(), "pve04");
        node.keyring_user = Some("custom-account".to_string());
        assert_eq!(node.keyring_account(), "custom-account");
    }

    #[test]
    fn test_starter_config_is_valid_toml() {
        let parsed: ConfigFile = toml::from_str(STARTER_CONFIG).expect("starter config parses");
        assert_eq!(parsed.nodes.len(), 2);
        assert_eq!(parsed.defaults.output, Some(OutputFormat::Table));
        assert_eq!(parsed.defaults.logs_since.as_deref(), Some("1h"));
    }

    #[test]
    fn test_lxc_defaults_new_fields_layered_merge() {
        let user_cfg = ConfigFile {
            lxc_defaults: LxcDefaults {
                nameserver: Some("1.1.1.1".to_string()),
                packages: Some(vec!["openssh-server".to_string(), "micro".to_string()]),
                password_cmd: Some("pass show user/lxc".to_string()),
                ssh_public_keys: Some("/home/user/.ssh/id_ed25519.pub".to_string()),
                ..Default::default()
            },
            ..Default::default()
        };
        let local_cfg = ConfigFile {
            lxc_defaults: LxcDefaults {
                nameserver: Some("192.168.1.88 192.168.1.250".to_string()),
                packages: Some(vec!["openssh-server".to_string(), "python3".to_string()]),
                ..Default::default()
            },
            ..Default::default()
        };

        let resolved = resolve_config_layers(
            Some(&user_cfg),
            Some(&local_cfg),
            &CliOverrides::default(),
            vec![],
        )
        .unwrap();

        assert_eq!(
            resolved.lxc_defaults.nameserver.as_deref(),
            Some("192.168.1.88 192.168.1.250")
        );
        assert_eq!(
            resolved.lxc_defaults.packages,
            vec!["openssh-server".to_string(), "python3".to_string()]
        );
        assert_eq!(
            resolved.lxc_defaults.password_cmd.as_deref(),
            Some("pass show user/lxc")
        );
        assert_eq!(
            resolved.lxc_defaults.ssh_public_keys.as_deref(),
            Some("/home/user/.ssh/id_ed25519.pub")
        );
    }
}
