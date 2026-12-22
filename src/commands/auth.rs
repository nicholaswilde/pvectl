use std::io::{BufRead, Write};

use serde::Serialize;

use crate::cli::{AuthArgs, AuthCommands};
use crate::commands::node::resolve_node_filter;
use crate::commands::require_force;
use crate::config::{
    normalize_api_token_with_id, select_nodes, NodeConfig, OutputFormat, ResolvedConfig,
    KEYRING_SERVICE,
};
use crate::error::{PvectlError, Result};
use crate::output::{style_status, write_output};

/// Result of probing an OS keyring entry without exposing any secret value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KeyringProbe {
    Present,
    Missing,
    Invalid(String),
    Unavailable(String),
}

/// Abstraction over OS keyring operations for deterministic testing.
pub trait KeyringStore {
    fn set(&self, account: &str, token: &str) -> Result<()>;
    fn delete(&self, account: &str) -> Result<()>;
    fn probe(&self, account: &str, token_id: Option<&str>) -> KeyringProbe;
}

/// Default OS keyring backend backed by `keyring::Entry` under service `pvectl`.
pub struct OsKeyringStore;

impl KeyringStore for OsKeyringStore {
    fn set(&self, account: &str, token: &str) -> Result<()> {
        let entry = keyring::Entry::new(KEYRING_SERVICE, account).map_err(|e| {
            PvectlError::Other(format!("failed to access OS keyring for '{account}': {e}"))
        })?;
        entry.set_password(token).map_err(|e| {
            PvectlError::Other(format!(
                "failed to store token in OS keyring for '{account}': {e}"
            ))
        })
    }

    fn delete(&self, account: &str) -> Result<()> {
        let entry = keyring::Entry::new(KEYRING_SERVICE, account).map_err(|e| {
            PvectlError::Other(format!("failed to access OS keyring for '{account}': {e}"))
        })?;
        match entry.delete_credential() {
            Ok(()) => Ok(()),
            Err(keyring::Error::NoEntry) => Err(PvectlError::NotFound {
                target: format!("keyring token for '{account}'"),
            }),
            Err(e) => Err(PvectlError::Other(format!(
                "failed to remove token from OS keyring for '{account}': {e}"
            ))),
        }
    }

    fn probe(&self, account: &str, token_id: Option<&str>) -> KeyringProbe {
        let entry = match keyring::Entry::new(KEYRING_SERVICE, account) {
            Ok(e) => e,
            Err(e) => return KeyringProbe::Unavailable(e.to_string()),
        };
        match entry.get_password() {
            Ok(secret) => {
                if secret.trim().is_empty() {
                    KeyringProbe::Missing
                } else {
                    match normalize_api_token_with_id(&secret, token_id) {
                        Ok(_) => KeyringProbe::Present,
                        Err(e) => KeyringProbe::Invalid(e.to_string()),
                    }
                }
            }
            Err(keyring::Error::NoEntry) => KeyringProbe::Missing,
            Err(e) => KeyringProbe::Unavailable(e.to_string()),
        }
    }
}

/// Token resolution source per configured node (never contains secret values).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum TokenSource {
    Env,
    Keyring,
    Cmd,
    Invalid,
    Missing,
}

impl TokenSource {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Env => "env",
            Self::Keyring => "keyring",
            Self::Cmd => "cmd",
            Self::Invalid => "invalid",
            Self::Missing => "missing",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AuthNodeStatus {
    pub node: String,
    pub source: TokenSource,
    pub account: String,
    pub detail: String,
}

#[derive(Debug, Serialize)]
struct AuthActionResult {
    node: String,
    service: String,
    account: String,
    action: String,
}

pub fn run(args: AuthArgs, cfg: &ResolvedConfig, out: &mut dyn Write) -> Result<()> {
    let store = OsKeyringStore;
    let mut stdin = std::io::stdin().lock();
    run_with(
        args,
        cfg,
        &store,
        &mut stdin,
        prompt_hidden_token,
        |var| std::env::var(var).ok(),
        out,
    )
}

pub fn run_with<F, E>(
    args: AuthArgs,
    cfg: &ResolvedConfig,
    store: &dyn KeyringStore,
    stdin: &mut dyn BufRead,
    prompt_fn: F,
    env_get: E,
    out: &mut dyn Write,
) -> Result<()>
where
    F: FnOnce(&str) -> Result<String>,
    E: Fn(&str) -> Option<String>,
{
    match args.command {
        AuthCommands::Set {
            node,
            stdin: use_stdin,
        } => {
            let node = validate_node_name(&node)?;
            resolve_node_filter(cfg, Some(node))?;
            let account = resolve_account(cfg, node);
            let token_id = resolve_token_id(cfg, node);
            let raw = if use_stdin {
                read_token_from_reader(stdin)?
            } else {
                prompt_fn(node)?
            };
            let normalized = normalize_api_token_with_id(&raw, token_id)?;
            store.set(account, &normalized)?;
            let res = AuthActionResult {
                node: node.to_string(),
                service: KEYRING_SERVICE.to_string(),
                account: account.to_string(),
                action: "stored".to_string(),
            };
            write_action_result(cfg.output, res, out)
        }
        AuthCommands::Rm { node, force } => {
            let node = validate_node_name(&node)?;
            resolve_node_filter(cfg, Some(node))?;
            require_force(force, "auth rm")?;
            let account = resolve_account(cfg, node);
            store.delete(account)?;
            let res = AuthActionResult {
                node: node.to_string(),
                service: KEYRING_SERVICE.to_string(),
                account: account.to_string(),
                action: "removed".to_string(),
            };
            write_action_result(cfg.output, res, out)
        }
        AuthCommands::Status => {
            let nodes = select_nodes(cfg, cfg.default_node.as_deref())?;
            let statuses: Vec<AuthNodeStatus> = nodes
                .into_iter()
                .map(|n| inspect_node_auth(n, store, &env_get))
                .collect();
            let use_color = cfg.output == OutputFormat::Table;
            let rows: Vec<Vec<String>> = statuses
                .iter()
                .map(|s| {
                    let src = s.source.as_str();
                    let styled = if use_color {
                        style_status(src)
                    } else {
                        src.to_string()
                    };
                    vec![s.node.clone(), styled, s.account.clone(), s.detail.clone()]
                })
                .collect();
            write_output(
                out,
                cfg.output,
                &["NODE", "SOURCE", "ACCOUNT", "DETAIL"],
                rows,
                &statuses,
            )
        }
    }
}

/// Inspect token source for a node without ever returning or logging secret material.
pub fn inspect_node_auth(
    node: &NodeConfig,
    store: &dyn KeyringStore,
    env_get: impl Fn(&str) -> Option<String>,
) -> AuthNodeStatus {
    let account = node.keyring_account().to_string();
    let token_id = node.token_id.as_deref();

    if let Some(env_name) = &node.token_env {
        if let Some(val) = env_get(env_name) {
            if !val.trim().is_empty() {
                return match normalize_api_token_with_id(&val, token_id) {
                    Ok(_) => AuthNodeStatus {
                        node: node.name.clone(),
                        source: TokenSource::Env,
                        account,
                        detail: format!("env var '{env_name}'"),
                    },
                    Err(e) => AuthNodeStatus {
                        node: node.name.clone(),
                        source: TokenSource::Invalid,
                        account,
                        detail: format!("env var '{env_name}': {e}"),
                    },
                };
            }
        }
    }

    match store.probe(&account, token_id) {
        KeyringProbe::Present => AuthNodeStatus {
            node: node.name.clone(),
            source: TokenSource::Keyring,
            account: account.clone(),
            detail: format!("keyring ({KEYRING_SERVICE}/{account})"),
        },
        KeyringProbe::Invalid(reason) => AuthNodeStatus {
            node: node.name.clone(),
            source: TokenSource::Invalid,
            account: account.clone(),
            detail: format!("keyring ({KEYRING_SERVICE}/{account}): {reason}"),
        },
        KeyringProbe::Missing => {
            if let Some(cmd) = &node.token_cmd {
                return inspect_token_cmd(node, account, cmd);
            }
            let detail = match &node.token_env {
                Some(var) => format!("env '{var}' unset; no keyring entry"),
                None => "no token_env configured; no keyring entry".to_string(),
            };
            AuthNodeStatus {
                node: node.name.clone(),
                source: TokenSource::Missing,
                account,
                detail,
            }
        }
        KeyringProbe::Unavailable(reason) => {
            if let Some(cmd) = &node.token_cmd {
                return inspect_token_cmd(node, account, cmd);
            }
            AuthNodeStatus {
                node: node.name.clone(),
                source: TokenSource::Missing,
                account,
                detail: format!("keyring unavailable: {reason}"),
            }
        }
    }
}

fn inspect_token_cmd(node: &NodeConfig, account: String, cmd: &str) -> AuthNodeStatus {
    match crate::config::run_secret_cmd(cmd, "token_cmd") {
        Ok(raw) => match normalize_api_token_with_id(&raw, node.token_id.as_deref()) {
            Ok(_) => AuthNodeStatus {
                node: node.name.clone(),
                source: TokenSource::Cmd,
                account,
                detail: "token_cmd".to_string(),
            },
            Err(e) => AuthNodeStatus {
                node: node.name.clone(),
                source: TokenSource::Invalid,
                account,
                detail: format!("token_cmd: {e}"),
            },
        },
        Err(e) => AuthNodeStatus {
            node: node.name.clone(),
            source: TokenSource::Missing,
            account,
            detail: e.to_string(),
        },
    }
}

fn validate_node_name(node: &str) -> Result<&str> {
    let trimmed = node.trim();
    if trimmed.is_empty() {
        return Err(PvectlError::InvalidInput(
            "node name cannot be empty".to_string(),
        ));
    }
    Ok(trimmed)
}

fn resolve_account<'a>(cfg: &'a ResolvedConfig, node: &'a str) -> &'a str {
    cfg.nodes
        .iter()
        .find(|n| n.name == node)
        .map(NodeConfig::keyring_account)
        .unwrap_or(node)
}

fn resolve_token_id<'a>(cfg: &'a ResolvedConfig, node: &str) -> Option<&'a str> {
    cfg.nodes
        .iter()
        .find(|n| n.name == node)
        .and_then(|n| n.token_id.as_deref())
        .or(cfg.default_token_id.as_deref())
}

fn read_token_from_reader(reader: &mut dyn BufRead) -> Result<String> {
    let mut raw = String::new();
    reader.read_to_string(&mut raw)?;
    Ok(raw)
}

fn prompt_hidden_token(node: &str) -> Result<String> {
    rpassword::prompt_password(format!("API token for node '{node}': ")).map_err(|e| {
        PvectlError::InvalidInput(format!(
            "failed to read token from interactive terminal ({e}); pass --stdin to read from standard input"
        ))
    })
}

fn write_action_result(
    format: OutputFormat,
    res: AuthActionResult,
    out: &mut dyn Write,
) -> Result<()> {
    let rows = vec![vec![
        res.node.clone(),
        res.service.clone(),
        res.account.clone(),
        res.action.clone(),
    ]];
    write_output(
        out,
        format,
        &["NODE", "SERVICE", "ACCOUNT", "ACTION"],
        rows,
        &res,
    )
}

#[cfg(test)]
mod tests {
    use std::cell::{Cell, RefCell};
    use std::collections::HashMap;
    use std::io::Cursor;

    use super::*;
    use crate::config::ResolvedLxcDefaults;

    struct MockKeyring {
        entries: RefCell<HashMap<String, String>>,
        unavailable: Option<String>,
        probe_calls: Cell<usize>,
    }

    impl MockKeyring {
        fn new() -> Self {
            Self {
                entries: RefCell::new(HashMap::new()),
                unavailable: None,
                probe_calls: Cell::new(0),
            }
        }

        fn unavailable(reason: &str) -> Self {
            Self {
                entries: RefCell::new(HashMap::new()),
                unavailable: Some(reason.to_string()),
                probe_calls: Cell::new(0),
            }
        }
    }

    impl KeyringStore for MockKeyring {
        fn set(&self, account: &str, token: &str) -> Result<()> {
            if let Some(reason) = &self.unavailable {
                return Err(PvectlError::Other(reason.clone()));
            }
            self.entries
                .borrow_mut()
                .insert(account.to_string(), token.to_string());
            Ok(())
        }

        fn delete(&self, account: &str) -> Result<()> {
            if let Some(reason) = &self.unavailable {
                return Err(PvectlError::Other(reason.clone()));
            }
            match self.entries.borrow_mut().remove(account) {
                Some(_) => Ok(()),
                None => Err(PvectlError::NotFound {
                    target: format!("keyring token for '{account}'"),
                }),
            }
        }

        fn probe(&self, account: &str, token_id: Option<&str>) -> KeyringProbe {
            self.probe_calls.set(self.probe_calls.get() + 1);
            if let Some(reason) = &self.unavailable {
                return KeyringProbe::Unavailable(reason.clone());
            }
            match self.entries.borrow().get(account) {
                Some(s) if !s.trim().is_empty() => match normalize_api_token_with_id(s, token_id) {
                    Ok(_) => KeyringProbe::Present,
                    Err(e) => KeyringProbe::Invalid(e.to_string()),
                },
                _ => KeyringProbe::Missing,
            }
        }
    }

    fn node(name: &str, token_env: Option<&str>, keyring_user: Option<&str>) -> NodeConfig {
        NodeConfig {
            name: name.to_string(),
            api_url: "https://192.0.2.10:8006".to_string(),
            ssh_host: None,
            token_id: None,
            token_env: token_env.map(str::to_string),
            token_cmd: None,
            keyring_user: keyring_user.map(str::to_string),
            mac: None,
            broadcast: None,
            wol_relay: None,
            insecure: Some(true),
        }
    }

    fn sample_cfg(nodes: Vec<NodeConfig>, output: OutputFormat) -> ResolvedConfig {
        ResolvedConfig {
            output,
            concurrency: 4,
            timeout_secs: 10,
            insecure: true,
            logs_since: crate::config::DEFAULT_LOGS_SINCE.to_string(),
            ssh_control_master: crate::config::DEFAULT_SSH_CONTROL_MASTER,
            ssh_control_persist: crate::config::DEFAULT_SSH_CONTROL_PERSIST_SECS,
            guest_cache_ttl: crate::config::DEFAULT_GUEST_CACHE_TTL_SECS,
            default_node: None,
            default_token_id: None,
            lxc_defaults: ResolvedLxcDefaults::default(),
            nodes,
            aliases: Default::default(),
            loaded_paths: vec![],
        }
    }

    #[test]
    fn test_auth_set_stdin_and_prompt_across_formats() {
        let store = MockKeyring::new();
        let cfg = sample_cfg(
            vec![node("pve04", None, Some("custom-pve04"))],
            OutputFormat::Json,
        );
        let secret = "super-secret-value-123";
        let input = format!("  root@pam!pvectl={secret}\r\n");

        let mut out = Vec::new();
        run_with(
            AuthArgs {
                command: AuthCommands::Set {
                    node: "pve04".to_string(),
                    stdin: true,
                },
            },
            &cfg,
            &store,
            &mut Cursor::new(input.as_bytes()),
            |_| panic!("prompt should not be called when --stdin is set"),
            |_| None,
            &mut out,
        )
        .unwrap();

        let rendered = String::from_utf8(out).unwrap();
        assert!(!rendered.contains(secret));
        assert!(rendered.contains("\"action\": \"stored\""));
        assert!(rendered.contains("\"account\": \"custom-pve04\""));
        assert_eq!(
            store.entries.borrow().get("custom-pve04").unwrap(),
            &format!("PVEAPIToken=root@pam!pvectl={secret}")
        );

        // Prompt path + unconfigured node fallback + table/plain output
        for fmt in [OutputFormat::Table, OutputFormat::Plain] {
            let mut cfg_fmt = sample_cfg(vec![], fmt);
            cfg_fmt.nodes.clear();
            let mut out = Vec::new();
            let prompt_secret = "prompt-secret-xyz";
            run_with(
                AuthArgs {
                    command: AuthCommands::Set {
                        node: "pve05".to_string(),
                        stdin: false,
                    },
                },
                &cfg_fmt,
                &store,
                &mut Cursor::new(b""),
                |_| Ok(format!("PVEAPIToken=root@pam!cli={prompt_secret}")),
                |_| None,
                &mut out,
            )
            .unwrap();
            let rendered = String::from_utf8(out).unwrap();
            assert!(!rendered.contains(prompt_secret));
            assert!(rendered.contains("pve05"));
            assert!(rendered.contains("stored"));
        }
    }

    #[test]
    fn test_auth_set_validation_and_prompt_errors_never_leak_secrets() {
        let store = MockKeyring::new();
        let cfg = sample_cfg(vec![node("pve04", None, None)], OutputFormat::Plain);

        let bad_cases = [
            ("pve04", b"   \n".as_slice()),
            ("pve04", b"bad-token-secret-abc\n".as_slice()),
            ("pve04", b"root@pam!id=line1\nline2\n".as_slice()),
            ("   ", b"root@pam!id=ok\n".as_slice()),
        ];

        for (node_name, payload) in bad_cases {
            let mut out = Vec::new();
            let err = run_with(
                AuthArgs {
                    command: AuthCommands::Set {
                        node: node_name.to_string(),
                        stdin: true,
                    },
                },
                &cfg,
                &store,
                &mut Cursor::new(payload),
                |_| unreachable!(),
                |_| None,
                &mut out,
            )
            .unwrap_err();
            assert!(matches!(err, PvectlError::InvalidInput(_)));
            assert!(!err.to_string().contains("bad-token-secret-abc"));
            assert!(!err.to_string().contains("line1"));
            assert!(store.entries.borrow().is_empty());
        }

        // Prompt failure propagates InvalidInput
        let mut out = Vec::new();
        let err = run_with(
            AuthArgs {
                command: AuthCommands::Set {
                    node: "pve04".to_string(),
                    stdin: false,
                },
            },
            &cfg,
            &store,
            &mut Cursor::new(b""),
            |_| Err(PvectlError::InvalidInput("no tty".to_string())),
            |_| None,
            &mut out,
        )
        .unwrap_err();
        assert!(matches!(err, PvectlError::InvalidInput(_)));
    }

    #[test]
    fn test_auth_rm_and_errors() {
        let store = MockKeyring::new();
        store
            .set("custom-user", "PVEAPIToken=root@pam!pvectl=sec")
            .unwrap();
        store
            .set("pve03", "PVEAPIToken=root@pam!pvectl=sec2")
            .unwrap();

        let cfg = sample_cfg(
            vec![node("pve04", None, Some("custom-user"))],
            OutputFormat::Json,
        );

        let mut out = Vec::new();
        let err = run_with(
            AuthArgs {
                command: AuthCommands::Rm {
                    node: "pve04".to_string(),
                    force: false,
                },
            },
            &cfg,
            &store,
            &mut Cursor::new(b""),
            |_| unreachable!(),
            |_| None,
            &mut Vec::new(),
        )
        .unwrap_err();
        assert!(
            matches!(err, PvectlError::InvalidInput(ref m) if m.contains("requires --force/--yes"))
        );
        assert!(store.entries.borrow().contains_key("custom-user"));

        run_with(
            AuthArgs {
                command: AuthCommands::Rm {
                    node: "pve04".to_string(),
                    force: true,
                },
            },
            &cfg,
            &store,
            &mut Cursor::new(b""),
            |_| unreachable!(),
            |_| None,
            &mut out,
        )
        .unwrap();
        let json_out = String::from_utf8(out).unwrap();
        assert!(json_out.contains("\"action\": \"removed\""));
        assert!(json_out.contains("\"account\": \"custom-user\""));
        assert!(!store.entries.borrow().contains_key("custom-user"));

        // Removing missing entry returns NotFound
        let mut out = Vec::new();
        let err = run_with(
            AuthArgs {
                command: AuthCommands::Rm {
                    node: "pve04".to_string(),
                    force: true,
                },
            },
            &cfg,
            &store,
            &mut Cursor::new(b""),
            |_| unreachable!(),
            |_| None,
            &mut out,
        )
        .unwrap_err();
        assert!(matches!(err, PvectlError::NotFound { .. }));

        // Empty node rejected
        let mut out = Vec::new();
        let err = run_with(
            AuthArgs {
                command: AuthCommands::Rm {
                    node: "  ".to_string(),
                    force: true,
                },
            },
            &cfg,
            &store,
            &mut Cursor::new(b""),
            |_| unreachable!(),
            |_| None,
            &mut out,
        )
        .unwrap_err();
        assert!(matches!(err, PvectlError::InvalidInput(_)));

        // Unconfigured node fallback in table/plain mode
        for fmt in [OutputFormat::Table, OutputFormat::Plain] {
            store
                .set("pve03", "PVEAPIToken=root@pam!pvectl=sec2")
                .unwrap();
            let cfg_fmt = sample_cfg(vec![], fmt);
            let mut out = Vec::new();
            run_with(
                AuthArgs {
                    command: AuthCommands::Rm {
                        node: "pve03".to_string(),
                        force: true,
                    },
                },
                &cfg_fmt,
                &store,
                &mut Cursor::new(b""),
                |_| unreachable!(),
                |_| None,
                &mut out,
            )
            .unwrap();
            assert!(String::from_utf8(out).unwrap().contains("removed"));
        }
    }

    #[test]
    fn test_auth_status_sources_filtering_and_no_secret_leak() {
        let store = MockKeyring::new();
        store
            .set("pve-kr", "PVEAPIToken=root@pam!pvectl=kr-secret-111")
            .unwrap();
        store.set("pve-bad-kr", "not-a-valid-token").unwrap();

        let nodes = vec![
            node("pve-env", Some("ENV_OK"), None),
            node("pve-bad-env", Some("ENV_BAD"), None),
            node("pve-kr", Some("ENV_UNSET"), None),
            node("pve-bad-kr", None, None),
            node("pve-miss-env", Some("ENV_UNSET"), Some("acct-miss")),
            node("pve-miss-none", None, None),
        ];

        let env_lookup = |var: &str| -> Option<String> {
            match var {
                "ENV_OK" => Some("root@pam!pvectl=env-secret-999".to_string()),
                "ENV_BAD" => Some("malformed-env-secret-888".to_string()),
                _ => None,
            }
        };

        // Env node alone must NOT probe the keyring at all
        let single_env_cfg = sample_cfg(vec![nodes[0].clone()], OutputFormat::Json);
        let mut out = Vec::new();
        run_with(
            AuthArgs {
                command: AuthCommands::Status,
            },
            &single_env_cfg,
            &store,
            &mut Cursor::new(b""),
            |_| unreachable!(),
            env_lookup,
            &mut out,
        )
        .unwrap();
        assert_eq!(store.probe_calls.get(), 0);
        let single_out = String::from_utf8(out).unwrap();
        assert!(single_out.contains("\"source\": \"env\""));
        assert!(!single_out.contains("env-secret-999"));

        // Full status across Table, Plain, and Json
        for fmt in [OutputFormat::Table, OutputFormat::Plain, OutputFormat::Json] {
            let cfg = sample_cfg(nodes.clone(), fmt);
            let mut out = Vec::new();
            run_with(
                AuthArgs {
                    command: AuthCommands::Status,
                },
                &cfg,
                &store,
                &mut Cursor::new(b""),
                |_| unreachable!(),
                env_lookup,
                &mut out,
            )
            .unwrap();
            let rendered = String::from_utf8(out).unwrap();
            assert!(!rendered.contains("env-secret-999"));
            assert!(!rendered.contains("kr-secret-111"));
            assert!(!rendered.contains("malformed-env-secret-888"));
            assert!(rendered.contains("pve-env"));
            assert!(rendered.contains("pve-kr"));
            assert!(rendered.contains("pve-miss-env"));
            assert!(rendered.contains("acct-miss"));
        }

        // JSON field assertions
        let cfg = sample_cfg(nodes.clone(), OutputFormat::Json);
        let mut out = Vec::new();
        run_with(
            AuthArgs {
                command: AuthCommands::Status,
            },
            &cfg,
            &store,
            &mut Cursor::new(b""),
            |_| unreachable!(),
            env_lookup,
            &mut out,
        )
        .unwrap();
        let parsed: Vec<serde_json::Value> = serde_json::from_slice(&out).unwrap();
        assert_eq!(parsed.len(), 6);
        assert_eq!(parsed[0]["source"], "env");
        assert_eq!(parsed[1]["source"], "invalid");
        assert_eq!(parsed[2]["source"], "keyring");
        assert_eq!(parsed[3]["source"], "invalid");
        assert_eq!(parsed[4]["source"], "missing");
        assert_eq!(parsed[5]["source"], "missing");

        // Unavailable keyring reports missing with detail
        let unavail = MockKeyring::unavailable("dbus offline");
        let st = inspect_node_auth(&nodes[5], &unavail, |_| None);
        assert_eq!(st.source, TokenSource::Missing);
        assert!(st.detail.contains("keyring unavailable: dbus offline"));

        // Node filter via default_node
        let mut filtered_cfg = sample_cfg(nodes, OutputFormat::Plain);
        filtered_cfg.default_node = Some("pve-kr".to_string());
        let mut out = Vec::new();
        run_with(
            AuthArgs {
                command: AuthCommands::Status,
            },
            &filtered_cfg,
            &store,
            &mut Cursor::new(b""),
            |_| unreachable!(),
            env_lookup,
            &mut out,
        )
        .unwrap();
        let lines: Vec<_> = String::from_utf8(out)
            .unwrap()
            .lines()
            .map(str::to_string)
            .collect();
        assert_eq!(lines.len(), 1);
        assert!(lines[0].starts_with("pve-kr\tkeyring\t"));

        // Empty config fails cleanly
        let empty = sample_cfg(vec![], OutputFormat::Table);
        let mut out = Vec::new();
        assert!(matches!(
            run_with(
                AuthArgs {
                    command: AuthCommands::Status,
                },
                &empty,
                &store,
                &mut Cursor::new(b""),
                |_| unreachable!(),
                env_lookup,
                &mut out,
            )
            .unwrap_err(),
            PvectlError::Config(_)
        ));
    }

    #[test]
    fn test_auth_status_token_cmd_sources() {
        #[cfg(unix)]
        let (ok_cmd, bad_cmd, fail_cmd) = (
            "printf 'root@pam!cmd=sec-123\\n'",
            "printf 'bad-token-format\\n'",
            "exit 4",
        );
        #[cfg(windows)]
        let (ok_cmd, bad_cmd, fail_cmd) = (
            "echo root@pam!cmd=sec-123",
            "echo bad-token-format",
            "exit /b 4",
        );

        let miss_store = MockKeyring::new();
        let unavail_store = MockKeyring::unavailable("dbus offline");

        let mut ok_node = node("pve04", Some("ENV_UNSET"), None);
        ok_node.token_cmd = Some(ok_cmd.to_string());
        for store in [&miss_store, &unavail_store] {
            let st = inspect_node_auth(&ok_node, store, |_| None);
            assert_eq!(st.source, TokenSource::Cmd);
            assert_eq!(st.detail, "token_cmd");
        }

        let mut bad_node = node("pve04", None, None);
        bad_node.token_cmd = Some(bad_cmd.to_string());
        let st_bad = inspect_node_auth(&bad_node, &miss_store, |_| None);
        assert_eq!(st_bad.source, TokenSource::Invalid);
        assert!(
            st_bad.detail.starts_with("token_cmd: "),
            "{}",
            st_bad.detail
        );
        assert!(
            st_bad.detail.contains("user@realm!tokenid=secret"),
            "{}",
            st_bad.detail
        );
        assert!(!st_bad.detail.contains("bad-token-format"));

        let mut fail_node = node("pve04", None, None);
        fail_node.token_cmd = Some(fail_cmd.to_string());
        let st_fail = inspect_node_auth(&fail_node, &unavail_store, |_| None);
        assert_eq!(st_fail.source, TokenSource::Missing);
        assert!(st_fail.detail.contains("exit code 4"));
    }

    #[test]
    fn test_auth_with_node_token_id_and_bare_secret() {
        let uuid = "12345678-1234-1234-1234-123456789abc";
        let store = MockKeyring::new();
        let mut n = node("pve04", Some("PVE04_BARE_TOK"), None);
        n.token_id = Some("root@pam!pvectl".to_string());
        let cfg = sample_cfg(vec![n.clone()], OutputFormat::Json);

        // 1. auth set --stdin with bare UUID stores combined PVEAPIToken=...
        let mut out = Vec::new();
        run_with(
            AuthArgs {
                command: AuthCommands::Set {
                    node: "pve04".to_string(),
                    stdin: true,
                },
            },
            &cfg,
            &store,
            &mut Cursor::new(format!("{uuid}\n").as_bytes()),
            |_| panic!("prompt should not be called"),
            |_| None,
            &mut out,
        )
        .unwrap();
        assert_eq!(
            store.entries.borrow().get("pve04").unwrap(),
            &format!("PVEAPIToken=root@pam!pvectl={uuid}")
        );

        // 2. auth set via interactive prompt with bare UUID stores combined PVEAPIToken=...
        let mut n_prompt = node("pve05", None, None);
        n_prompt.token_id = Some("admin@pve!cli".to_string());
        let cfg_prompt = sample_cfg(vec![n_prompt], OutputFormat::Json);
        let mut out = Vec::new();
        run_with(
            AuthArgs {
                command: AuthCommands::Set {
                    node: "pve05".to_string(),
                    stdin: false,
                },
            },
            &cfg_prompt,
            &store,
            &mut Cursor::new(b""),
            |_| Ok(uuid.to_string()),
            |_| None,
            &mut out,
        )
        .unwrap();
        assert_eq!(
            store.entries.borrow().get("pve05").unwrap(),
            &format!("PVEAPIToken=admin@pve!cli={uuid}")
        );

        // 3. inspect_node_auth accepts bare UUID in env when token_id is set
        let miss_store = MockKeyring::new();
        let st_env = inspect_node_auth(&n, &miss_store, |var| {
            (var == "PVE04_BARE_TOK").then(|| uuid.to_string())
        });
        assert_eq!(st_env.source, TokenSource::Env);

        // 4. inspect_node_auth accepts bare UUID stored raw in keyring when token_id is set
        let kr_store = MockKeyring::new();
        kr_store
            .entries
            .borrow_mut()
            .insert("pve04".to_string(), uuid.to_string());
        let st_kr = inspect_node_auth(&n, &kr_store, |_| None);
        assert_eq!(st_kr.source, TokenSource::Keyring);

        // 5. inspect_node_auth accepts bare UUID from token_cmd when token_id is set
        #[cfg(unix)]
        let cmd_bare = format!("printf '{uuid}\\n'");
        #[cfg(windows)]
        let cmd_bare = format!("echo {uuid}");
        let mut n_cmd = node("pve04", None, None);
        n_cmd.token_id = Some("root@pam!pvectl".to_string());
        n_cmd.token_cmd = Some(cmd_bare);
        let st_cmd = inspect_node_auth(&n_cmd, &miss_store, |_| None);
        assert_eq!(st_cmd.source, TokenSource::Cmd);

        // 6. inspect_node_auth reports Invalid with exact reason across env, keyring, and token_cmd
        // when token_id is missing or malformed for bare UUID
        let n_no_id = node("pve04", Some("PVE04_BARE_TOK"), None);
        let st_no_id = inspect_node_auth(&n_no_id, &miss_store, |_| Some(uuid.to_string()));
        assert_eq!(st_no_id.source, TokenSource::Invalid);
        assert!(
            st_no_id.detail.contains("configure 'token_id'"),
            "{}",
            st_no_id.detail
        );
        assert!(!st_no_id.detail.contains(uuid));

        let mut n_bad_id = node("pve04", Some("PVE04_BARE_TOK"), None);
        n_bad_id.token_id = Some("invalid-id".to_string());
        let st_bad_id = inspect_node_auth(&n_bad_id, &miss_store, |_| Some(uuid.to_string()));
        assert_eq!(st_bad_id.source, TokenSource::Invalid);
        assert!(
            st_bad_id
                .detail
                .contains("token_id must have form 'user@realm!tokenid'"),
            "{}",
            st_bad_id.detail
        );
        assert!(!st_bad_id.detail.contains(uuid));

        let kr_no_id = MockKeyring::new();
        kr_no_id
            .entries
            .borrow_mut()
            .insert("pve04".to_string(), uuid.to_string());
        let st_kr_no_id = inspect_node_auth(&node("pve04", None, None), &kr_no_id, |_| None);
        assert_eq!(st_kr_no_id.source, TokenSource::Invalid);
        assert!(
            st_kr_no_id.detail.contains("configure 'token_id'"),
            "{}",
            st_kr_no_id.detail
        );
        assert!(!st_kr_no_id.detail.contains(uuid));

        let mut n_kr_bad_id = node("pve04", None, None);
        n_kr_bad_id.token_id = Some("invalid-id".to_string());
        let st_kr_bad_id = inspect_node_auth(&n_kr_bad_id, &kr_no_id, |_| None);
        assert_eq!(st_kr_bad_id.source, TokenSource::Invalid);
        assert!(
            st_kr_bad_id
                .detail
                .contains("token_id must have form 'user@realm!tokenid'"),
            "{}",
            st_kr_bad_id.detail
        );
        assert!(!st_kr_bad_id.detail.contains(uuid));

        #[cfg(unix)]
        let cmd_bare_err = format!("printf '{uuid}\\n'");
        #[cfg(windows)]
        let cmd_bare_err = format!("echo {uuid}");
        let mut n_cmd_no_id = node("pve04", None, None);
        n_cmd_no_id.token_cmd = Some(cmd_bare_err.clone());
        let st_cmd_no_id = inspect_node_auth(&n_cmd_no_id, &miss_store, |_| None);
        assert_eq!(st_cmd_no_id.source, TokenSource::Invalid);
        assert!(
            st_cmd_no_id.detail.contains("configure 'token_id'"),
            "{}",
            st_cmd_no_id.detail
        );
        assert!(!st_cmd_no_id.detail.contains(uuid));

        let mut n_cmd_bad_id = node("pve04", None, None);
        n_cmd_bad_id.token_id = Some("invalid-id".to_string());
        n_cmd_bad_id.token_cmd = Some(cmd_bare_err);
        let st_cmd_bad_id = inspect_node_auth(&n_cmd_bad_id, &miss_store, |_| None);
        assert_eq!(st_cmd_bad_id.source, TokenSource::Invalid);
        assert!(
            st_cmd_bad_id
                .detail
                .contains("token_id must have form 'user@realm!tokenid'"),
            "{}",
            st_cmd_bad_id.detail
        );
        assert!(!st_cmd_bad_id.detail.contains(uuid));
    }

    #[test]
    fn test_auth_set_uses_default_token_id_for_unconfigured_node() {
        let uuid = "12345678-1234-1234-1234-123456789abc";
        let store = MockKeyring::new();
        let mut cfg = sample_cfg(vec![], OutputFormat::Json);
        cfg.default_token_id = Some("root@pam!shared".to_string());

        let mut out = Vec::new();
        run_with(
            AuthArgs {
                command: AuthCommands::Set {
                    node: "pve-unconfigured".to_string(),
                    stdin: true,
                },
            },
            &cfg,
            &store,
            &mut Cursor::new(format!("{uuid}\n").as_bytes()),
            |_| panic!("prompt should not be called"),
            |_| None,
            &mut out,
        )
        .unwrap();

        assert_eq!(
            store.entries.borrow().get("pve-unconfigured").unwrap(),
            &format!("PVEAPIToken=root@pam!shared={uuid}")
        );
    }

    #[test]
    fn test_auth_set_rm_node_conflict_validation() {
        let uuid = "12345678-1234-1234-1234-123456789abc";
        let store = MockKeyring::new();
        let mut cfg = sample_cfg(
            vec![node("pve01", None, None), node("pve04", None, None)],
            OutputFormat::Json,
        );
        cfg.default_token_id = Some("root@pam!pvectl".to_string());
        cfg.default_node = Some("pve01".to_string());

        let set_err = run_with(
            AuthArgs {
                command: AuthCommands::Set {
                    node: "pve04".to_string(),
                    stdin: true,
                },
            },
            &cfg,
            &store,
            &mut Cursor::new(format!("{uuid}\n").as_bytes()),
            |_| panic!("prompt should not be called"),
            |_| None,
            &mut Vec::new(),
        )
        .unwrap_err();
        assert!(matches!(set_err, PvectlError::InvalidInput(_)));

        let rm_err = run_with(
            AuthArgs {
                command: AuthCommands::Rm {
                    node: "pve04".to_string(),
                    force: true,
                },
            },
            &cfg,
            &store,
            &mut Cursor::new(&[]),
            |_| panic!("prompt should not be called"),
            |_| None,
            &mut Vec::new(),
        )
        .unwrap_err();
        assert!(matches!(rm_err, PvectlError::InvalidInput(_)));

        run_with(
            AuthArgs {
                command: AuthCommands::Set {
                    node: "pve01".to_string(),
                    stdin: true,
                },
            },
            &cfg,
            &store,
            &mut Cursor::new(format!("{uuid}\n").as_bytes()),
            |_| panic!("prompt should not be called"),
            |_| None,
            &mut Vec::new(),
        )
        .unwrap();
        run_with(
            AuthArgs {
                command: AuthCommands::Rm {
                    node: "pve01".to_string(),
                    force: true,
                },
            },
            &cfg,
            &store,
            &mut Cursor::new(&[]),
            |_| panic!("prompt should not be called"),
            |_| None,
            &mut Vec::new(),
        )
        .unwrap();
    }
}
