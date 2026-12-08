use std::io::Write;

use serde::Serialize;

use crate::config::{
    parse_alias_target, resolve_node_token_with_origin, validate_alias_name, OutputFormat,
    ResolvedConfig, TokenOrigin,
};
use crate::error::{PvectlError, Result};
use crate::output::{style_status, write_output};
use crate::pve::MultiNodeCoordinator;
use crate::ssh::check_ssh;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub(crate) struct DoctorCheck {
    pub component: String,
    pub status: String,
    pub detail: String,
}

/// Validate `[aliases]` syntax and referenced node names for `pvectl doctor`.
pub(crate) fn validate_config_aliases(cfg: &ResolvedConfig) -> (Vec<DoctorCheck>, bool) {
    let mut checks = Vec::new();
    let mut all_ok = true;

    for (name, raw_value) in &cfg.aliases {
        if let Err(e) = validate_alias_name(name) {
            all_ok = false;
            checks.push(DoctorCheck {
                component: format!("alias:{name}"),
                status: "err".to_string(),
                detail: e.to_string(),
            });
            continue;
        }
        match parse_alias_target(name, raw_value) {
            Ok((alias_node, alias_target)) => {
                if !cfg.nodes.is_empty() && !cfg.nodes.iter().any(|n| n.name == alias_node) {
                    checks.push(DoctorCheck {
                        component: format!("alias:{name}"),
                        status: "warn".to_string(),
                        detail: format!(
                            "{alias_node}/{alias_target} (unknown node '{alias_node}')"
                        ),
                    });
                } else {
                    checks.push(DoctorCheck {
                        component: format!("alias:{name}"),
                        status: "ok".to_string(),
                        detail: format!("{alias_node}/{alias_target}"),
                    });
                }
            }
            Err(e) => {
                all_ok = false;
                checks.push(DoctorCheck {
                    component: format!("alias:{name}"),
                    status: "err".to_string(),
                    detail: e.to_string(),
                });
            }
        }
    }

    (checks, all_ok)
}

pub async fn run(cfg: &ResolvedConfig, out: &mut dyn Write) -> Result<()> {
    let mut checks = Vec::new();
    let mut all_ok = true;

    let config_detail = if cfg.loaded_paths.is_empty() {
        "no config file found (using defaults)".to_string()
    } else {
        cfg.loaded_paths
            .iter()
            .map(|p| p.display().to_string())
            .collect::<Vec<_>>()
            .join(", ")
    };
    checks.push(DoctorCheck {
        component: "config".to_string(),
        status: if cfg.nodes.is_empty() { "warn" } else { "ok" }.to_string(),
        detail: config_detail,
    });

    let (alias_checks, aliases_ok) = validate_config_aliases(cfg);
    if !aliases_ok {
        all_ok = false;
    }
    checks.extend(alias_checks);

    let ssh_present = tokio::process::Command::new("ssh")
        .arg("-V")
        .output()
        .await
        .is_ok();
    if !ssh_present {
        all_ok = false;
    }
    checks.push(DoctorCheck {
        component: "ssh-binary".to_string(),
        status: if ssh_present { "ok" } else { "err" }.to_string(),
        detail: if ssh_present {
            "ssh available on PATH".to_string()
        } else {
            "ssh binary not found on PATH".to_string()
        },
    });

    let coord = MultiNodeCoordinator::from_config(cfg);
    for node in &cfg.nodes {
        match resolve_node_token_with_origin(node) {
            Ok((token, origin)) => {
                let token_detail = match origin {
                    TokenOrigin::Env(var) => format!("API token resolved (env '{var}')"),
                    TokenOrigin::Keyring(acct) => {
                        format!("API token resolved (keyring '{acct}')")
                    }
                    TokenOrigin::Cmd => "API token resolved (token_cmd)".to_string(),
                };
                checks.push(DoctorCheck {
                    component: format!("{}:token", node.name),
                    status: "ok".to_string(),
                    detail: token_detail,
                });
                match coord.client_for_node_with_token(node, token) {
                    Ok(client) => match client.get_version().await {
                        Ok(v) => checks.push(DoctorCheck {
                            component: format!("{}:api", node.name),
                            status: "ok".to_string(),
                            detail: format!("Proxmox VE {} ({})", v.version, node.api_url),
                        }),
                        Err(e) => {
                            all_ok = false;
                            checks.push(DoctorCheck {
                                component: format!("{}:api", node.name),
                                status: "err".to_string(),
                                detail: e.to_string(),
                            });
                        }
                    },
                    Err(e) => {
                        all_ok = false;
                        checks.push(DoctorCheck {
                            component: format!("{}:api", node.name),
                            status: "err".to_string(),
                            detail: e.to_string(),
                        });
                    }
                }
            }
            Err(e) => {
                all_ok = false;
                checks.push(DoctorCheck {
                    component: format!("{}:token", node.name),
                    status: "err".to_string(),
                    detail: e.to_string(),
                });
            }
        }

        if ssh_present {
            match check_ssh(node.effective_ssh_host(), cfg.timeout_secs.min(10)).await {
                Ok(()) => checks.push(DoctorCheck {
                    component: format!("{}:ssh", node.name),
                    status: "ok".to_string(),
                    detail: format!("ssh {} reachable", node.effective_ssh_host()),
                }),
                Err(e) => {
                    all_ok = false;
                    checks.push(DoctorCheck {
                        component: format!("{}:ssh", node.name),
                        status: "err".to_string(),
                        detail: e.to_string(),
                    });
                }
            }
        }
    }

    let use_color = cfg.output == OutputFormat::Table;
    let rows: Vec<Vec<String>> = checks
        .iter()
        .map(|c| {
            let status = if use_color {
                style_status(&c.status)
            } else {
                c.status.clone()
            };
            vec![c.component.clone(), status, c.detail.clone()]
        })
        .collect();

    write_output(
        out,
        cfg.output,
        &["COMPONENT", "STATUS", "DETAIL"],
        rows,
        &checks,
    )?;

    if !all_ok {
        return Err(PvectlError::Other(
            "doctor found one or more failing checks".to_string(),
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::*;
    use crate::config::{
        NodeConfig, ResolvedLxcDefaults, DEFAULT_LOGS_SINCE, DEFAULT_SSH_CONTROL_MASTER,
        DEFAULT_SSH_CONTROL_PERSIST_SECS,
    };

    fn cfg_with_aliases(aliases: BTreeMap<String, String>) -> ResolvedConfig {
        ResolvedConfig {
            output: OutputFormat::Json,
            concurrency: 4,
            timeout_secs: 10,
            insecure: true,
            logs_since: DEFAULT_LOGS_SINCE.to_string(),
            ssh_control_master: DEFAULT_SSH_CONTROL_MASTER,
            ssh_control_persist: DEFAULT_SSH_CONTROL_PERSIST_SECS,
            guest_cache_ttl: crate::config::DEFAULT_GUEST_CACHE_TTL_SECS,
            default_node: None,
            lxc_defaults: ResolvedLxcDefaults::default(),
            nodes: vec![NodeConfig {
                name: "pve04".to_string(),
                api_url: "https://192.0.2.10:8006".to_string(),
                ssh_host: Some("pve04".to_string()),
                token_env: Some("PVE04_API_TOKEN".to_string()),
                token_cmd: None,
                keyring_user: None,
                mac: None,
                broadcast: None,
                wol_relay: None,
                insecure: Some(true),
            }],
            aliases,
            loaded_paths: vec![],
        }
    }

    #[test]
    fn test_validate_config_aliases_ok_warn_err() {
        let ok_cfg = cfg_with_aliases(BTreeMap::from([
            ("homepage".to_string(), "pve04/110".to_string()),
            ("ghost".to_string(), "pve99/200".to_string()),
        ]));
        let (checks, all_ok) = validate_config_aliases(&ok_cfg);
        assert!(all_ok);
        assert_eq!(checks.len(), 2);
        assert_eq!(checks[0].component, "alias:ghost");
        assert_eq!(checks[0].status, "warn");
        assert!(checks[0].detail.contains("unknown node 'pve99'"));
        assert_eq!(checks[1].component, "alias:homepage");
        assert_eq!(checks[1].status, "ok");
        assert_eq!(checks[1].detail, "pve04/110");

        let bad_cfg = cfg_with_aliases(BTreeMap::from([
            ("bad_val".to_string(), "missing-slash".to_string()),
            ("bad/key".to_string(), "pve04/110".to_string()),
        ]));
        let (bad_checks, bad_ok) = validate_config_aliases(&bad_cfg);
        assert!(!bad_ok);
        assert_eq!(bad_checks.len(), 2);
        assert!(bad_checks.iter().all(|c| c.status == "err"));
    }
}
