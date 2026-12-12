use std::collections::BTreeMap;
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
    #[serde(default)]
    pub aliases: BTreeMap<String, String>,
}

/// Built-in default `--since` window for `pvectl logs` when omitted.
pub const DEFAULT_LOGS_SINCE: &str = "1h";

/// Built-in default SSH ControlMaster multiplexing toggle.
pub const DEFAULT_SSH_CONTROL_MASTER: bool = true;

/// Built-in default SSH ControlPersist lifetime in seconds.
pub const DEFAULT_SSH_CONTROL_PERSIST_SECS: u64 = 60;

/// Built-in default TTL in seconds for local guest metadata cache (`0` disables caching).
pub const DEFAULT_GUEST_CACHE_TTL_SECS: u64 = 0;

/// Global defaults section (`[defaults]`).
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct DefaultsConfig {
    pub output: Option<OutputFormat>,
    pub concurrency: Option<usize>,
    pub timeout_secs: Option<u64>,
    pub insecure: Option<bool>,
    pub logs_since: Option<String>,
    pub ssh_control_master: Option<bool>,
    pub ssh_control_persist: Option<u64>,
    pub guest_cache_ttl: Option<u64>,
    pub token_id: Option<String>,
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
    pub token_id: Option<String>,
    pub token_env: Option<String>,
    pub token_cmd: Option<String>,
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
    pub ssh_control_master: Option<bool>,
    pub ssh_control_persist: Option<u64>,
    pub guest_cache_ttl: Option<u64>,
    pub token_id: Option<String>,
}

/// Fully resolved runtime configuration.
#[derive(Debug, Clone)]
pub struct ResolvedConfig {
    pub output: OutputFormat,
    pub concurrency: usize,
    pub timeout_secs: u64,
    pub insecure: bool,
    pub logs_since: String,
    pub ssh_control_master: bool,
    pub ssh_control_persist: u64,
    pub guest_cache_ttl: u64,
    pub default_node: Option<String>,
    pub default_token_id: Option<String>,
    pub lxc_defaults: ResolvedLxcDefaults,
    pub nodes: Vec<NodeConfig>,
    pub aliases: BTreeMap<String, String>,
    pub loaded_paths: Vec<PathBuf>,
}

/// Starter `.pvectl.toml` template written by `pvectl init`.
pub const STARTER_CONFIG: &str = r#"# pvectl configuration
# Never store plaintext API tokens in this file; use `token_env`, `token_cmd`, or OS keyring.

[defaults]
output = "table"
concurrency = 8
timeout_secs = 30
insecure = true
logs_since = "1h"
# ssh_control_master = true
# ssh_control_persist = 60
# guest_cache_ttl = 15
# token_id = "root@pam!pvectl"

[lxc_defaults]
unprivileged = false
nesting = true
bridge = "vmbr0"
ip = "dhcp"
ip6 = "slaac"
template_match = "debian-13-standard"
# nameserver = "192.168.1.88 192.168.1.250"
# packages = ["openssh-server", "syncthing"]
# password_cmd = "pass show proxmox/lxc-default-password"
# ssh_public_keys = "~/.ssh/id_ed25519.pub"

[[nodes]]
name = "pve04"
api_url = "https://192.0.2.10:8006"
ssh_host = "pve04"
# token_id = "root@pam!pvectl"
token_env = "PVE04_API_TOKEN"
# token_cmd = "pass show proxmox/pve04-api-token"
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

# Optional guest target aliases (<node>/<vmid> or <node>/<name>)
# [aliases]
# homepage = "pve04/110"
# caddy = "pve04/caddy"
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

    let mut effective_overrides = overrides.clone();
    if effective_overrides.ssh_control_master.is_none() {
        if let Ok(raw) = std::env::var("PVECTL_SSH_CONTROL_MASTER") {
            if !raw.trim().is_empty() {
                effective_overrides.ssh_control_master =
                    Some(parse_env_bool("PVECTL_SSH_CONTROL_MASTER", &raw)?);
            }
        }
    }
    if effective_overrides.ssh_control_persist.is_none() {
        if let Ok(raw) = std::env::var("PVECTL_SSH_CONTROL_PERSIST") {
            if !raw.trim().is_empty() {
                effective_overrides.ssh_control_persist =
                    Some(parse_env_u64("PVECTL_SSH_CONTROL_PERSIST", &raw)?);
            }
        }
    }
    if effective_overrides.guest_cache_ttl.is_none() {
        if let Ok(raw) = std::env::var("PVECTL_GUEST_CACHE_TTL") {
            if !raw.trim().is_empty() {
                effective_overrides.guest_cache_ttl =
                    Some(parse_env_u64("PVECTL_GUEST_CACHE_TTL", &raw)?);
            }
        }
    }
    if effective_overrides.token_id.is_none() {
        if let Ok(raw) = std::env::var("PVECTL_TOKEN_ID") {
            let trimmed = raw.trim();
            if !trimmed.is_empty() {
                effective_overrides.token_id = Some(trimmed.to_string());
            }
        }
    }

    resolve_config_layers(
        user_cfg.as_ref(),
        local_cfg.as_ref(),
        &effective_overrides,
        loaded_paths,
    )
}

/// Parse a boolean environment variable (`1/true/yes/on` vs `0/false/no/off`).
pub fn parse_env_bool(name: &str, raw: &str) -> Result<bool> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "1" | "true" | "yes" | "on" => Ok(true),
        "0" | "false" | "no" | "off" => Ok(false),
        _ => Err(PvectlError::Config(format!(
            "invalid boolean value '{raw}' for {name}"
        ))),
    }
}

/// Parse a non-negative integer environment variable.
pub fn parse_env_u64(name: &str, raw: &str) -> Result<u64> {
    raw.trim()
        .parse::<u64>()
        .map_err(|_| PvectlError::Config(format!("invalid integer value '{raw}' for {name}")))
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
    let mut ssh_control_master = DEFAULT_SSH_CONTROL_MASTER;
    let mut ssh_control_persist = DEFAULT_SSH_CONTROL_PERSIST_SECS;
    let mut guest_cache_ttl = DEFAULT_GUEST_CACHE_TTL_SECS;
    let mut default_token_id: Option<String> = None;
    let mut lxc = ResolvedLxcDefaults::default();
    let mut nodes: Vec<NodeConfig> = Vec::new();
    let mut aliases: BTreeMap<String, String> = BTreeMap::new();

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
        if let Some(cm) = layer.defaults.ssh_control_master {
            ssh_control_master = cm;
        }
        if let Some(cp) = layer.defaults.ssh_control_persist {
            ssh_control_persist = cp;
        }
        if let Some(ttl) = layer.defaults.guest_cache_ttl {
            guest_cache_ttl = ttl;
        }
        if let Some(ref tid) = layer.defaults.token_id {
            default_token_id = Some(tid.clone());
        }
        merge_lxc_defaults(&mut lxc, &layer.lxc_defaults);
        for node in &layer.nodes {
            if let Some(existing) = nodes.iter_mut().find(|n| n.name == node.name) {
                *existing = node.clone();
            } else {
                nodes.push(node.clone());
            }
        }
        for (k, v) in &layer.aliases {
            aliases.insert(k.clone(), v.clone());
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
    if let Some(cm) = overrides.ssh_control_master {
        ssh_control_master = cm;
    }
    if let Some(cp) = overrides.ssh_control_persist {
        ssh_control_persist = cp;
    }
    if let Some(ttl) = overrides.guest_cache_ttl {
        guest_cache_ttl = ttl;
    }
    if let Some(ref tid) = overrides.token_id {
        default_token_id = Some(tid.clone());
    }

    if let Some(ref fallback_id) = default_token_id {
        for node in &mut nodes {
            if node.token_id.is_none() {
                node.token_id = Some(fallback_id.clone());
            }
        }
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
        ssh_control_master,
        ssh_control_persist,
        guest_cache_ttl,
        default_node: overrides.node.clone(),
        default_token_id,
        lxc_defaults: lxc,
        nodes,
        aliases,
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

/// Validate a guest alias key name (non-empty, no `/` or whitespace).
pub fn validate_alias_name(alias: &str) -> Result<()> {
    let trimmed = alias.trim();
    if trimmed.is_empty() || trimmed != alias {
        return Err(PvectlError::Config(format!(
            "invalid alias name '{alias}': must be non-empty without leading/trailing whitespace"
        )));
    }
    if alias.contains('/') || alias.chars().any(char::is_whitespace) {
        return Err(PvectlError::Config(format!(
            "invalid alias name '{alias}': cannot contain '/' or whitespace"
        )));
    }
    Ok(())
}

/// Parse an alias value (`"<node>/<vmid>"` or `"<node>/<name>"`) into `(node, target)`.
pub fn parse_alias_target<'a>(alias: &str, raw: &'a str) -> Result<(&'a str, &'a str)> {
    let trimmed = raw.trim();
    let Some((node, target)) = trimmed.split_once('/') else {
        return Err(PvectlError::Config(format!(
            "invalid alias '{alias}': expected '<node>/<target>', got '{raw}'"
        )));
    };
    if node.is_empty()
        || target.is_empty()
        || target.contains('/')
        || node.chars().any(char::is_whitespace)
        || target.chars().any(char::is_whitespace)
    {
        return Err(PvectlError::Config(format!(
            "invalid alias '{alias}': expected '<node>/<target>', got '{raw}'"
        )));
    }
    Ok((node, target))
}

/// Resolve an optional guest alias against `[aliases]`.
///
/// Explicit `-n <node>` overrides the alias node: if `explicit_node` names a different node
/// than the alias, the alias is bypassed so `target` is searched on `explicit_node`.
pub fn resolve_alias<'a>(
    aliases: &'a BTreeMap<String, String>,
    target: &'a str,
    explicit_node: Option<&'a str>,
) -> Result<(Option<&'a str>, &'a str)> {
    let trimmed = target.trim();
    let matched = aliases.get_key_value(trimmed).or_else(|| {
        aliases
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(trimmed))
    });
    let Some((alias_name, raw)) = matched else {
        return Ok((explicit_node, target));
    };
    let (alias_node, alias_target) = parse_alias_target(alias_name, raw)?;
    match explicit_node {
        None => Ok((Some(alias_node), alias_target)),
        Some(node) if node == alias_node => Ok((Some(node), alias_target)),
        Some(node) => Ok((Some(node), target)),
    }
}

/// Return configured alias names (in sorted order) that resolve to `(node, vmid, name)`.
/// Malformed alias values are skipped.
pub fn aliases_for_guest(
    aliases: &BTreeMap<String, String>,
    node: &str,
    vmid: u64,
    name: &str,
) -> Vec<String> {
    let mut matched = Vec::new();
    for (alias_name, raw) in aliases {
        let Ok((alias_node, alias_target)) = parse_alias_target(alias_name, raw) else {
            continue;
        };
        if alias_node != node {
            continue;
        }
        let is_match = if let Ok(target_vmid) = alias_target.parse::<u64>() {
            target_vmid == vmid
        } else {
            alias_target.eq_ignore_ascii_case(name)
        };
        if is_match {
            matched.push(alias_name.clone());
        }
    }
    matched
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

/// Validate a Proxmox API token identifier of the form `user@realm!tokenid`.
pub fn validate_token_id(raw: &str) -> Result<&str> {
    let trimmed = raw.trim();
    if trimmed.is_empty()
        || trimmed.contains(['\n', '\r', '='])
        || trimmed.chars().any(char::is_whitespace)
    {
        return Err(PvectlError::InvalidInput(
            "token_id must have form 'user@realm!tokenid'".to_string(),
        ));
    }
    let Some((user_realm, tok_name)) = trimmed.split_once('!') else {
        return Err(PvectlError::InvalidInput(
            "token_id must have form 'user@realm!tokenid'".to_string(),
        ));
    };
    let Some((user, realm)) = user_realm.split_once('@') else {
        return Err(PvectlError::InvalidInput(
            "token_id must have form 'user@realm!tokenid'".to_string(),
        ));
    };
    if user.is_empty()
        || realm.is_empty()
        || tok_name.is_empty()
        || realm.contains('@')
        || tok_name.contains('!')
    {
        return Err(PvectlError::InvalidInput(
            "token_id must have form 'user@realm!tokenid'".to_string(),
        ));
    }
    Ok(trimmed)
}

/// Normalize a Proxmox API token to `PVEAPIToken=<user@realm!tokenid=secret>`.
///
/// If `raw` is a bare secret (without `PVEAPIToken=`, `!`, or `=`) and `token_id`
/// is provided, combines them into `PVEAPIToken=<token_id>=<secret>`.
pub fn normalize_api_token_with_id(raw: &str, token_id: Option<&str>) -> Result<String> {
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
        return Ok(trimmed.to_string());
    }
    if trimmed.contains('!') && trimmed.contains('=') {
        return Ok(format!("PVEAPIToken={trimmed}"));
    }
    if let Some(id) = token_id {
        let id = validate_token_id(id)?;
        if trimmed.contains(['!', '=']) || trimmed.chars().any(char::is_whitespace) {
            return Err(PvectlError::InvalidInput(
                "API token secret must not contain '!', '=', or whitespace when combined with token_id"
                    .to_string(),
            ));
        }
        return Ok(format!("PVEAPIToken={id}={trimmed}"));
    }
    Err(PvectlError::InvalidInput(
        "API token must have form 'user@realm!tokenid=secret' (or configure 'token_id' in [defaults], on the node, or via PVECTL_TOKEN_ID for bare secrets)"
            .to_string(),
    ))
}

/// Normalize a Proxmox API token to `PVEAPIToken=<user@realm!tokenid=secret>`.
pub fn normalize_api_token(raw: &str) -> Result<String> {
    normalize_api_token_with_id(raw, None)
}

/// Source that resolved a node's Proxmox API token.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TokenOrigin {
    Env(String),
    Keyring(String),
    Cmd,
}

/// Execute a local shell command and return the first non-empty stdout line (without trailing CR/LF).
pub fn run_secret_cmd(cmd: &str, label: &str) -> Result<String> {
    let trimmed = cmd.trim();
    if trimmed.is_empty() {
        return Err(PvectlError::InvalidInput(format!(
            "{label} must not be empty"
        )));
    }

    #[cfg(unix)]
    let mut proc_cmd = {
        let mut c = std::process::Command::new("sh");
        c.arg("-c").arg(trimmed);
        c
    };
    #[cfg(windows)]
    let mut proc_cmd = {
        let mut c = std::process::Command::new("cmd");
        c.arg("/C").arg(trimmed);
        c
    };

    let output = proc_cmd
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .output()
        .map_err(|e| PvectlError::Other(format!("failed executing {label}: {e}")))?;

    if !output.status.success() {
        let code = output.status.code().unwrap_or(1);
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
        return Err(PvectlError::Other(if stderr.is_empty() {
            format!("{label} failed with exit code {code}")
        } else {
            format!("{label} failed with exit code {code}: {stderr}")
        }));
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    let first_line = stdout
        .lines()
        .map(|l| l.trim_end_matches('\r'))
        .find(|l| !l.trim().is_empty())
        .ok_or_else(|| PvectlError::InvalidInput(format!("{label} produced empty output")))?;
    Ok(first_line.to_string())
}

/// Resolve a node's API token and report its origin (`token_env` -> OS keyring -> `token_cmd`).
pub fn resolve_node_token_with_origin(node: &NodeConfig) -> Result<(String, TokenOrigin)> {
    let token_id = node.token_id.as_deref();
    if let Some(env_name) = &node.token_env {
        if let Ok(val) = std::env::var(env_name) {
            if !val.trim().is_empty() {
                return Ok((
                    normalize_api_token_with_id(&val, token_id)?,
                    TokenOrigin::Env(env_name.clone()),
                ));
            }
        }
    }

    let account = node.keyring_account();
    if let Ok(entry) = keyring::Entry::new(KEYRING_SERVICE, account) {
        if let Ok(secret) = entry.get_password() {
            if !secret.trim().is_empty() {
                return Ok((
                    normalize_api_token_with_id(&secret, token_id)?,
                    TokenOrigin::Keyring(account.to_string()),
                ));
            }
        }
    }

    if let Some(cmd) = &node.token_cmd {
        match run_secret_cmd(cmd, "token_cmd") {
            Ok(raw) => {
                return Ok((
                    normalize_api_token_with_id(&raw, token_id)?,
                    TokenOrigin::Cmd,
                ));
            }
            Err(e) => {
                return Err(PvectlError::MissingToken {
                    node: node.name.clone(),
                    reason: e.to_string(),
                });
            }
        }
    }

    let hint = match &node.token_env {
        Some(var) => format!(
            "set environment variable '{var}', configure 'token_cmd', or store secret in OS keyring (service='{KEYRING_SERVICE}', user='{account}')"
        ),
        None => format!(
            "configure 'token_env' or 'token_cmd' on node '{}', or store secret in OS keyring (service='{KEYRING_SERVICE}', user='{account}')",
            node.name
        ),
    };
    Err(PvectlError::MissingToken {
        node: node.name.clone(),
        reason: hint,
    })
}

/// Resolve a node's API token from `token_env`, OS keyring (`service = "pvectl"`), or `token_cmd`.
pub fn resolve_node_token(node: &NodeConfig) -> Result<String> {
    resolve_node_token_with_origin(node).map(|(tok, _)| tok)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_node(name: &str, url: &str) -> NodeConfig {
        NodeConfig {
            name: name.to_string(),
            api_url: url.to_string(),
            ssh_host: Some(name.to_string()),
            token_id: None,
            token_env: Some(format!("{}_API_TOKEN", name.to_uppercase())),
            token_cmd: None,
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
                ..Default::default()
            },
            lxc_defaults: LxcDefaults {
                bridge: Some("vmbr1".to_string()),
                ..Default::default()
            },
            nodes: vec![sample_node("pve01", "https://10.0.0.1:8006")],
            ..Default::default()
        };

        let local_cfg = ConfigFile {
            defaults: DefaultsConfig {
                output: Some(OutputFormat::Json),
                concurrency: Some(12),
                timeout_secs: None,
                insecure: Some(true),
                logs_since: Some("6h".to_string()),
                ..Default::default()
            },
            lxc_defaults: LxcDefaults {
                bridge: Some("vmbr0".to_string()),
                nesting: Some(false),
                ..Default::default()
            },
            nodes: vec![sample_node("pve04", "https://192.0.2.10:8006")],
            ..Default::default()
        };

        let cli = CliOverrides {
            config_path: None,
            node: Some("pve04".to_string()),
            output: Some(OutputFormat::Table),
            concurrency: None,
            timeout_secs: Some(45),
            insecure: false,
            ..Default::default()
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
        assert!(STARTER_CONFIG.contains("# token_id ="));
        assert!(STARTER_CONFIG.contains("# token_cmd ="));
        assert!(STARTER_CONFIG.contains("# guest_cache_ttl ="));
        assert!(STARTER_CONFIG.contains("# [aliases]"));

        let example = include_str!("../assets/config.example.toml").replace("\r\n", "\n");
        let starter_body = STARTER_CONFIG
            .split_once("[defaults]")
            .expect("starter has [defaults]")
            .1
            .trim();
        let example_body = example
            .split_once("[defaults]")
            .expect("example has [defaults]")
            .1
            .trim();
        assert_eq!(starter_body, example_body);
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

    #[test]
    fn test_validate_and_parse_aliases() {
        assert!(validate_alias_name("homepage").is_ok());
        assert!(validate_alias_name("my-app_01").is_ok());
        for bad_name in ["", "   ", " home", "a/b", "my app"] {
            assert!(
                validate_alias_name(bad_name).is_err(),
                "expected alias name error for '{bad_name}'"
            );
        }

        assert_eq!(
            parse_alias_target("homepage", "pve04/110").unwrap(),
            ("pve04", "110")
        );
        assert_eq!(
            parse_alias_target("caddy", "  pve03/caddy  ").unwrap(),
            ("pve03", "caddy")
        );
        for bad_target in [
            "",
            "110",
            "/110",
            "pve04/",
            "pve04/a/b",
            "pve 04/110",
            "pve04/my ct",
        ] {
            assert!(
                parse_alias_target("homepage", bad_target).is_err(),
                "expected alias target error for '{bad_target}'"
            );
        }
    }

    #[test]
    fn test_resolve_alias_precedence_and_override() {
        let mut aliases = BTreeMap::new();
        aliases.insert("homepage".to_string(), "pve04/110".to_string());
        aliases.insert("Caddy".to_string(), "pve03/caddy".to_string());
        aliases.insert("broken".to_string(), "invalid_no_slash".to_string());

        // Non-alias passthrough
        assert_eq!(
            resolve_alias(&aliases, "jellyfin", None).unwrap(),
            (None, "jellyfin")
        );
        assert_eq!(
            resolve_alias(&aliases, "jellyfin", Some("pve03")).unwrap(),
            (Some("pve03"), "jellyfin")
        );

        // Alias without explicit -n expands to aliased node and target
        assert_eq!(
            resolve_alias(&aliases, "homepage", None).unwrap(),
            (Some("pve04"), "110")
        );
        // Case-insensitive alias lookup
        assert_eq!(
            resolve_alias(&aliases, "caddy", None).unwrap(),
            (Some("pve03"), "caddy")
        );

        // Explicit -n matching alias node keeps aliased target
        assert_eq!(
            resolve_alias(&aliases, "homepage", Some("pve04")).unwrap(),
            (Some("pve04"), "110")
        );

        // Explicit -n on another node overrides alias so target is searched on that node
        assert_eq!(
            resolve_alias(&aliases, "homepage", Some("pve03")).unwrap(),
            (Some("pve03"), "homepage")
        );

        // Malformed alias fails cleanly
        assert!(matches!(
            resolve_alias(&aliases, "broken", None).unwrap_err(),
            PvectlError::Config(_)
        ));
    }

    #[test]
    fn test_layered_aliases_and_ssh_multiplexing_precedence() {
        let user_cfg = ConfigFile {
            defaults: DefaultsConfig {
                ssh_control_master: Some(false),
                ssh_control_persist: Some(15),
                ..Default::default()
            },
            aliases: BTreeMap::from([
                ("homepage".to_string(), "pve03/117".to_string()),
                ("dns".to_string(), "pve03/102".to_string()),
            ]),
            ..Default::default()
        };
        let local_cfg = ConfigFile {
            defaults: DefaultsConfig {
                ssh_control_master: Some(true),
                ssh_control_persist: Some(120),
                ..Default::default()
            },
            aliases: BTreeMap::from([
                ("homepage".to_string(), "pve04/110".to_string()),
                ("omv".to_string(), "pve04/omv".to_string()),
            ]),
            ..Default::default()
        };

        let resolved = resolve_config_layers(
            Some(&user_cfg),
            Some(&local_cfg),
            &CliOverrides::default(),
            vec![],
        )
        .unwrap();
        assert!(resolved.ssh_control_master);
        assert_eq!(resolved.ssh_control_persist, 120);
        assert_eq!(
            resolved.aliases.get("homepage").map(String::as_str),
            Some("pve04/110")
        );
        assert_eq!(
            resolved.aliases.get("dns").map(String::as_str),
            Some("pve03/102")
        );
        assert_eq!(
            resolved.aliases.get("omv").map(String::as_str),
            Some("pve04/omv")
        );

        let overridden = resolve_config_layers(
            Some(&user_cfg),
            Some(&local_cfg),
            &CliOverrides {
                ssh_control_master: Some(false),
                ssh_control_persist: Some(0),
                ..Default::default()
            },
            vec![],
        )
        .unwrap();
        assert!(!overridden.ssh_control_master);
        assert_eq!(overridden.ssh_control_persist, 0);

        let bare = resolve_config_layers(None, None, &CliOverrides::default(), vec![]).unwrap();
        assert_eq!(bare.ssh_control_master, DEFAULT_SSH_CONTROL_MASTER);
        assert_eq!(bare.ssh_control_persist, DEFAULT_SSH_CONTROL_PERSIST_SECS);
    }

    #[test]
    fn test_parse_env_bool_and_u64() {
        for truthy in ["1", "true", "TRUE", "yes", "on"] {
            assert!(parse_env_bool("PVECTL_SSH_CONTROL_MASTER", truthy).unwrap());
        }
        for falsy in ["0", "false", "FALSE", "no", "off"] {
            assert!(!parse_env_bool("PVECTL_SSH_CONTROL_MASTER", falsy).unwrap());
        }
        assert!(parse_env_bool("PVECTL_SSH_CONTROL_MASTER", "maybe").is_err());

        assert_eq!(
            parse_env_u64("PVECTL_SSH_CONTROL_PERSIST", " 90 ").unwrap(),
            90
        );
        assert!(parse_env_u64("PVECTL_SSH_CONTROL_PERSIST", "-1").is_err());
        assert!(parse_env_u64("PVECTL_SSH_CONTROL_PERSIST", "abc").is_err());
    }

    #[test]
    fn test_parse_toml_with_aliases_and_ssh_defaults() {
        let toml_src = r#"
[defaults]
ssh_control_master = false
ssh_control_persist = 30

[aliases]
homepage = "pve04/110"
omv = "pve04/omv"
"#;
        let parsed: ConfigFile = toml::from_str(toml_src).unwrap();
        assert_eq!(parsed.defaults.ssh_control_master, Some(false));
        assert_eq!(parsed.defaults.ssh_control_persist, Some(30));
        assert_eq!(
            parsed.aliases.get("homepage").map(String::as_str),
            Some("pve04/110")
        );
        assert_eq!(
            parsed.aliases.get("omv").map(String::as_str),
            Some("pve04/omv")
        );

        let example = include_str!("../assets/config.example.toml");
        let parsed_example: ConfigFile = toml::from_str(example).expect("example config parses");
        assert_eq!(parsed_example.nodes.len(), 2);
    }

    #[test]
    fn test_run_secret_cmd() {
        #[cfg(unix)]
        let (ok_cmd, empty_cmd, ws_cmd, fail_cmd) = (
            "printf '\\n  \\nroot@pam!tok=sec\\r\\nsecondline\\n'",
            "printf ''",
            "printf '   \\n\\t\\n'",
            "printf 'bad secret cmd\\n' >&2; exit 2",
        );
        #[cfg(windows)]
        let (ok_cmd, empty_cmd, ws_cmd, fail_cmd) = (
            "echo root@pam!tok=sec& echo secondline",
            "rem",
            "echo.   & echo.",
            "echo bad secret cmd 1>&2 & exit /b 2",
        );

        let val = run_secret_cmd(ok_cmd, "token_cmd").unwrap();
        assert_eq!(val, "root@pam!tok=sec");

        assert!(matches!(
            run_secret_cmd("   ", "token_cmd").unwrap_err(),
            PvectlError::InvalidInput(_)
        ));
        assert!(matches!(
            run_secret_cmd(empty_cmd, "token_cmd").unwrap_err(),
            PvectlError::InvalidInput(_)
        ));
        assert!(matches!(
            run_secret_cmd(ws_cmd, "token_cmd").unwrap_err(),
            PvectlError::InvalidInput(_)
        ));
        let err = run_secret_cmd(fail_cmd, "token_cmd").unwrap_err();
        assert!(err.to_string().contains("exit code 2"));
        assert!(err.to_string().contains("bad secret cmd"));
    }

    #[test]
    fn test_resolve_node_token_with_origin_and_token_cmd() {
        #[cfg(unix)]
        let (ok_cmd, bad_fmt_cmd, fail_cmd, touch_fail_cmd) = (
            "printf 'root@pam!cmd=from-cmd\\n'",
            "printf 'not-a-valid-token\\n'",
            "printf 'boom\\n' >&2; exit 3",
            "exit 9",
        );
        #[cfg(windows)]
        let (ok_cmd, bad_fmt_cmd, fail_cmd, touch_fail_cmd) = (
            "echo root@pam!cmd=from-cmd",
            "echo not-a-valid-token",
            "echo boom 1>&2 & exit /b 3",
            "exit /b 9",
        );

        // 1. token_env wins over token_cmd (failing token_cmd is never executed)
        let env_name = "PVECTL_TEST_ENV_OVER_TOKEN_CMD";
        std::env::set_var(env_name, "user@pam!env=from-env");
        let mut node_both = sample_node("pve04-test-both", "https://192.0.2.10:8006");
        node_both.token_env = Some(env_name.to_string());
        node_both.token_cmd = Some(touch_fail_cmd.to_string());
        let (tok, origin) = resolve_node_token_with_origin(&node_both).unwrap();
        assert_eq!(tok, "PVEAPIToken=user@pam!env=from-env");
        assert_eq!(origin, TokenOrigin::Env(env_name.to_string()));
        std::env::remove_var(env_name);

        // 2. Fallback to token_cmd when env and keyring are absent
        let mut node_cmd = sample_node("pve04-test-cmd-only", "https://192.0.2.10:8006");
        node_cmd.token_env = Some("PVECTL_TEST_UNSET_FOR_CMD_999".to_string());
        node_cmd.token_cmd = Some(ok_cmd.to_string());
        let (tok, origin) = resolve_node_token_with_origin(&node_cmd).unwrap();
        assert_eq!(tok, "PVEAPIToken=root@pam!cmd=from-cmd");
        assert_eq!(origin, TokenOrigin::Cmd);
        assert_eq!(
            resolve_node_token(&node_cmd).unwrap(),
            "PVEAPIToken=root@pam!cmd=from-cmd"
        );

        // 3. Failing token_cmd returns MissingToken with failure reason
        node_cmd.token_cmd = Some(fail_cmd.to_string());
        let err = resolve_node_token_with_origin(&node_cmd).unwrap_err();
        assert!(matches!(err, PvectlError::MissingToken { .. }), "{err:?}");
        assert!(err.to_string().contains("exit code 3"));
        assert!(err.to_string().contains("boom"));

        // 4. Invalid token format from token_cmd returns InvalidInput
        node_cmd.token_cmd = Some(bad_fmt_cmd.to_string());
        let err = resolve_node_token_with_origin(&node_cmd).unwrap_err();
        assert!(matches!(err, PvectlError::InvalidInput(_)), "{err:?}");

        // 5. Missing all sources produces hint mentioning token_cmd
        node_cmd.token_cmd = None;
        let err = resolve_node_token_with_origin(&node_cmd).unwrap_err();
        assert!(matches!(err, PvectlError::MissingToken { .. }));
        assert!(err.to_string().contains("token_cmd"));
    }

    #[test]
    fn test_guest_cache_ttl_precedence_and_toml() {
        let bare = resolve_config_layers(None, None, &CliOverrides::default(), vec![]).unwrap();
        assert_eq!(bare.guest_cache_ttl, DEFAULT_GUEST_CACHE_TTL_SECS);
        assert_eq!(bare.guest_cache_ttl, 0);

        let user_cfg: ConfigFile = toml::from_str(
            r#"
[defaults]
guest_cache_ttl = 15

[[nodes]]
name = "pve04"
api_url = "https://192.0.2.10:8006"
token_cmd = "pass show proxmox/pve04-api-token"
"#,
        )
        .unwrap();
        assert_eq!(user_cfg.defaults.guest_cache_ttl, Some(15));
        assert_eq!(
            user_cfg.nodes[0].token_cmd.as_deref(),
            Some("pass show proxmox/pve04-api-token")
        );

        let local_cfg = ConfigFile {
            defaults: DefaultsConfig {
                guest_cache_ttl: Some(45),
                ..Default::default()
            },
            ..Default::default()
        };

        let merged = resolve_config_layers(
            Some(&user_cfg),
            Some(&local_cfg),
            &CliOverrides::default(),
            vec![],
        )
        .unwrap();
        assert_eq!(merged.guest_cache_ttl, 45);

        let overridden = resolve_config_layers(
            Some(&user_cfg),
            Some(&local_cfg),
            &CliOverrides {
                guest_cache_ttl: Some(0),
                ..Default::default()
            },
            vec![],
        )
        .unwrap();
        assert_eq!(overridden.guest_cache_ttl, 0);
    }

    #[test]
    fn test_aliases_for_guest_lookup() {
        let aliases = BTreeMap::from([
            ("alpha".to_string(), "pve04/110".to_string()),
            ("web".to_string(), "pve04/Homepage".to_string()),
            ("other_node".to_string(), "pve03/110".to_string()),
            ("malformed".to_string(), "no-slash".to_string()),
            ("different".to_string(), "pve04/111".to_string()),
        ]);

        assert_eq!(
            aliases_for_guest(&aliases, "pve04", 110, "homepage"),
            vec!["alpha".to_string(), "web".to_string()]
        );
        assert_eq!(
            aliases_for_guest(&aliases, "pve03", 110, "homepage"),
            vec!["other_node".to_string()]
        );
        assert!(aliases_for_guest(&aliases, "pve04", 999, "unknown").is_empty());
    }

    #[test]
    fn test_validate_token_id() {
        assert_eq!(
            validate_token_id("root@pam!pvectl").unwrap(),
            "root@pam!pvectl"
        );
        assert_eq!(
            validate_token_id("  admin@pve!auto-1  ").unwrap(),
            "admin@pve!auto-1"
        );
        assert_eq!(
            validate_token_id("ci_user@ad.example.com!tok.1").unwrap(),
            "ci_user@ad.example.com!tok.1"
        );

        for bad in [
            "",
            "   ",
            "root@pam",
            "pam!pvectl",
            "@pam!pvectl",
            "root@!pvectl",
            "root@pam!",
            "root@pam!id=secret",
            "root @pam!id",
            "root@pam!id\nbad",
            "a@b@c!tok",
            "a@b!tok!extra",
        ] {
            let err = validate_token_id(bad).unwrap_err();
            assert!(
                matches!(err, PvectlError::InvalidInput(_)),
                "expected InvalidInput for {bad:?}, got {err:?}"
            );
            assert!(
                err.to_string().contains("token_id must have form"),
                "unexpected error for {bad:?}: {err}"
            );
        }
    }

    #[test]
    fn test_normalize_api_token_with_id() {
        let uuid = "12345678-1234-1234-1234-123456789abc";
        assert_eq!(
            normalize_api_token_with_id(&format!("  {uuid} \n"), Some("root@pam!pvectl")).unwrap(),
            format!("PVEAPIToken=root@pam!pvectl={uuid}")
        );
        assert_eq!(
            normalize_api_token_with_id("admin@pve!other=full-sec", Some("root@pam!pvectl"))
                .unwrap(),
            "PVEAPIToken=admin@pve!other=full-sec"
        );
        assert_eq!(
            normalize_api_token_with_id(
                "PVEAPIToken=admin@pve!other=full-sec",
                Some("root@pam!pvectl")
            )
            .unwrap(),
            "PVEAPIToken=admin@pve!other=full-sec"
        );

        assert!(normalize_api_token_with_id("PVEAPIToken=bad", Some("root@pam!pvectl")).is_err());

        let err_none = normalize_api_token_with_id(uuid, None).unwrap_err();
        assert!(err_none.to_string().contains("user@realm!tokenid=secret"));

        let err_bad_id = normalize_api_token_with_id(uuid, Some("bad-id")).unwrap_err();
        assert!(err_bad_id.to_string().contains("token_id"));

        for bad_secret in ["sec!ret", "sec=ret", "sec ret"] {
            assert!(
                normalize_api_token_with_id(bad_secret, Some("root@pam!pvectl")).is_err(),
                "expected error for partial secret {bad_secret:?}"
            );
        }
    }

    #[test]
    fn test_resolve_node_token_with_token_id() {
        let uuid = "aaaaaaaa-bbbb-cccc-dddd-eeeeeeeeeeee";

        // 1. Bare UUID in token_env + token_id
        let env_bare = "PVECTL_TEST_BARE_UUID_ENV";
        std::env::set_var(env_bare, uuid);
        let mut node = sample_node("pve04-bare-env", "https://192.0.2.10:8006");
        node.token_id = Some("root@pam!pvectl".to_string());
        node.token_env = Some(env_bare.to_string());
        let (tok, origin) = resolve_node_token_with_origin(&node).unwrap();
        assert_eq!(tok, format!("PVEAPIToken=root@pam!pvectl={uuid}"));
        assert_eq!(origin, TokenOrigin::Env(env_bare.to_string()));
        std::env::remove_var(env_bare);

        // 2. Full token in token_env still wins unchanged when token_id is set
        let env_full = "PVECTL_TEST_FULL_WITH_TOKEN_ID_ENV";
        std::env::set_var(env_full, "admin@pve!custom=override-secret");
        node.token_env = Some(env_full.to_string());
        let (tok, _) = resolve_node_token_with_origin(&node).unwrap();
        assert_eq!(tok, "PVEAPIToken=admin@pve!custom=override-secret");
        std::env::remove_var(env_full);

        // 3. Bare UUID in token_env + invalid token_id returns InvalidInput
        let env_bad_id = "PVECTL_TEST_BAD_TOKEN_ID_ENV";
        std::env::set_var(env_bad_id, uuid);
        let mut bad_id_node = sample_node("pve04-bad-id", "https://192.0.2.10:8006");
        bad_id_node.token_id = Some("not-a-valid-id".to_string());
        bad_id_node.token_env = Some(env_bad_id.to_string());
        let err = resolve_node_token_with_origin(&bad_id_node).unwrap_err();
        assert!(matches!(err, PvectlError::InvalidInput(_)), "{err:?}");
        std::env::remove_var(env_bad_id);

        // 4. Bare UUID from token_cmd + token_id
        #[cfg(unix)]
        let cmd_bare = format!("printf '{uuid}\\n'");
        #[cfg(windows)]
        let cmd_bare = format!("echo {uuid}");
        let mut cmd_node = sample_node("pve04-bare-cmd", "https://192.0.2.10:8006");
        cmd_node.token_id = Some("root@pam!cmdtok".to_string());
        cmd_node.token_env = Some("PVECTL_TEST_UNSET_FOR_BARE_CMD_999".to_string());
        cmd_node.token_cmd = Some(cmd_bare);
        let (tok, origin) = resolve_node_token_with_origin(&cmd_node).unwrap();
        assert_eq!(tok, format!("PVEAPIToken=root@pam!cmdtok={uuid}"));
        assert_eq!(origin, TokenOrigin::Cmd);

        // 5. TOML parsing with and without token_id
        let cfg: ConfigFile = toml::from_str(
            r#"
[[nodes]]
name = "pve01"
api_url = "https://192.0.2.1:8006"
token_id = "root@pam!pvectl"
token_env = "PVE01_API_TOKEN"

[[nodes]]
name = "pve02"
api_url = "https://192.0.2.2:8006"
token_env = "PVE02_API_TOKEN"
"#,
        )
        .unwrap();
        assert_eq!(cfg.nodes[0].token_id.as_deref(), Some("root@pam!pvectl"));
        assert_eq!(cfg.nodes[1].token_id, None);
    }

    #[test]
    fn test_default_token_id_precedence_and_node_override() {
        let mut user_n1 = sample_node("pve01", "https://192.0.2.1:8006");
        user_n1.token_env = Some("PVECTL_TEST_DEF_TID_P1".to_string());
        let user_cfg = ConfigFile {
            defaults: DefaultsConfig {
                token_id: Some("root@pam!userdef".to_string()),
                ..Default::default()
            },
            nodes: vec![user_n1],
            ..Default::default()
        };

        let mut local_n2 = sample_node("pve02", "https://192.0.2.2:8006");
        local_n2.token_env = Some("PVECTL_TEST_DEF_TID_P2".to_string());
        local_n2.token_id = Some("admin@pve!node2".to_string());
        let local_cfg = ConfigFile {
            defaults: DefaultsConfig {
                token_id: Some("root@pam!localdef".to_string()),
                ..Default::default()
            },
            nodes: vec![local_n2],
            ..Default::default()
        };

        // 1. User [defaults].token_id inherited when no local/override
        let res_user =
            resolve_config_layers(Some(&user_cfg), None, &CliOverrides::default(), vec![]).unwrap();
        assert_eq!(
            res_user.default_token_id.as_deref(),
            Some("root@pam!userdef")
        );
        assert_eq!(
            res_user.nodes[0].token_id.as_deref(),
            Some("root@pam!userdef")
        );

        // 2. Local [defaults].token_id overrides user [defaults].token_id; per-node token_id wins
        let res_local = resolve_config_layers(
            Some(&user_cfg),
            Some(&local_cfg),
            &CliOverrides::default(),
            vec![],
        )
        .unwrap();
        assert_eq!(
            res_local.default_token_id.as_deref(),
            Some("root@pam!localdef")
        );
        assert_eq!(
            res_local
                .nodes
                .iter()
                .find(|n| n.name == "pve01")
                .unwrap()
                .token_id
                .as_deref(),
            Some("root@pam!localdef")
        );
        assert_eq!(
            res_local
                .nodes
                .iter()
                .find(|n| n.name == "pve02")
                .unwrap()
                .token_id
                .as_deref(),
            Some("admin@pve!node2")
        );

        // 3. CliOverrides.token_id (PVECTL_TOKEN_ID) overrides [defaults].token_id,
        //    but per-node [[nodes]].token_id still takes precedence
        let res_env = resolve_config_layers(
            Some(&user_cfg),
            Some(&local_cfg),
            &CliOverrides {
                token_id: Some("ops@pve!envdef".to_string()),
                ..Default::default()
            },
            vec![],
        )
        .unwrap();
        assert_eq!(res_env.default_token_id.as_deref(), Some("ops@pve!envdef"));
        assert_eq!(
            res_env
                .nodes
                .iter()
                .find(|n| n.name == "pve01")
                .unwrap()
                .token_id
                .as_deref(),
            Some("ops@pve!envdef")
        );
        assert_eq!(
            res_env
                .nodes
                .iter()
                .find(|n| n.name == "pve02")
                .unwrap()
                .token_id
                .as_deref(),
            Some("admin@pve!node2")
        );

        // 4. TOML parsing of [defaults].token_id + resolve_node_token with bare UUIDs
        let parsed: ConfigFile = toml::from_str(
            r#"
[defaults]
token_id = "root@pam!pvectl"

[[nodes]]
name = "pve01"
api_url = "https://192.0.2.1:8006"
token_env = "PVECTL_TEST_DEF_TID_TOML_1"

[[nodes]]
name = "pve02"
api_url = "https://192.0.2.2:8006"
token_id = "custom@pve!tok2"
token_env = "PVECTL_TEST_DEF_TID_TOML_2"
"#,
        )
        .unwrap();
        let resolved =
            resolve_config_layers(None, Some(&parsed), &CliOverrides::default(), vec![]).unwrap();
        let uuid = "12345678-1234-1234-1234-123456789abc";
        std::env::set_var("PVECTL_TEST_DEF_TID_TOML_1", uuid);
        std::env::set_var("PVECTL_TEST_DEF_TID_TOML_2", uuid);
        let tok1 = resolve_node_token(&resolved.nodes[0]).unwrap();
        let tok2 = resolve_node_token(&resolved.nodes[1]).unwrap();
        std::env::remove_var("PVECTL_TEST_DEF_TID_TOML_1");
        std::env::remove_var("PVECTL_TEST_DEF_TID_TOML_2");
        assert_eq!(tok1, format!("PVEAPIToken=root@pam!pvectl={uuid}"));
        assert_eq!(tok2, format!("PVEAPIToken=custom@pve!tok2={uuid}"));
    }
}
