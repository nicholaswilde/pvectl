use std::collections::{HashMap, HashSet};
use std::io::Write;

use serde::Serialize;

use crate::config::{
    parse_alias_target, resolve_node_token_with_origin, validate_alias_name, OutputFormat,
    ResolvedConfig, TokenOrigin,
};
use crate::error::{PvectlError, Result};
use crate::output::{style_status, write_output};
use crate::pve::models::{GuestInfo, GuestKind};
use crate::pve::{resolve_target, summaries_to_guest_info, MultiNodeCoordinator};
use crate::ssh::check_ssh;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub(crate) struct DoctorCheck {
    pub component: String,
    pub status: String,
    pub detail: String,
}

#[derive(Debug, Default)]
pub(crate) struct NodeGuestSnapshot {
    pub guests: Vec<GuestInfo>,
    pub partial_errors: Vec<String>,
}

fn referenced_alias_nodes(cfg: &ResolvedConfig) -> HashSet<String> {
    let mut nodes = HashSet::new();
    for (name, raw_value) in &cfg.aliases {
        if validate_alias_name(name).is_err() {
            continue;
        }
        if let Ok((alias_node, _)) = parse_alias_target(name, raw_value) {
            if cfg.nodes.iter().any(|n| n.name == alias_node) {
                nodes.insert(alias_node.to_string());
            }
        }
    }
    nodes
}

/// Verify `[aliases]` targets against live guest lists fetched from reachable nodes.
pub(crate) fn verify_alias_targets(
    cfg: &ResolvedConfig,
    checks: &mut [DoctorCheck],
    node_guests: &HashMap<String, NodeGuestSnapshot>,
) {
    for (name, raw_value) in &cfg.aliases {
        let component = format!("alias:{name}");
        let Some(check) = checks
            .iter_mut()
            .find(|c| c.component == component && c.status == "ok")
        else {
            continue;
        };
        let Ok((alias_node, alias_target)) = parse_alias_target(name, raw_value) else {
            continue;
        };

        match node_guests.get(alias_node) {
            None => {
                if !cfg.nodes.is_empty() {
                    check.status = "warn".to_string();
                    check.detail = format!(
                        "{alias_node}/{alias_target} (unverified: node '{alias_node}' API unavailable)"
                    );
                }
            }
            Some(snap) => {
                if snap.guests.is_empty() && !snap.partial_errors.is_empty() {
                    check.status = "warn".to_string();
                    check.detail = format!(
                        "{alias_node}/{alias_target} (could not list guests on '{alias_node}': {})",
                        snap.partial_errors.join("; ")
                    );
                    continue;
                }
                match resolve_target(alias_target, Some(alias_node), &snap.guests) {
                    Ok(guest) => {
                        check.status = "ok".to_string();
                        check.detail = format!(
                            "{alias_node}/{alias_target} -> {} {} ({}, {})",
                            guest.kind.label(),
                            guest.vmid,
                            guest.name,
                            guest.status
                        );
                    }
                    Err(PvectlError::NotFound { .. }) => {
                        check.status = "warn".to_string();
                        let suffix = if snap.partial_errors.is_empty() {
                            String::new()
                        } else {
                            format!(
                                "; guest list incomplete: {}",
                                snap.partial_errors.join("; ")
                            )
                        };
                        check.detail = format!(
                            "{alias_node}/{alias_target} (target '{alias_target}' not found on '{alias_node}'{suffix})"
                        );
                    }
                    Err(PvectlError::AmbiguousTarget { matches, .. }) => {
                        check.status = "warn".to_string();
                        check.detail = format!(
                            "{alias_node}/{alias_target} (ambiguous on '{alias_node}': {matches})"
                        );
                    }
                    Err(e) => {
                        check.status = "warn".to_string();
                        check.detail = format!("{alias_node}/{alias_target} ({e})");
                    }
                }
            }
        }
    }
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

    let alias_nodes = referenced_alias_nodes(cfg);
    let mut node_guests: HashMap<String, NodeGuestSnapshot> = HashMap::new();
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
                        Ok(v) => {
                            checks.push(DoctorCheck {
                                component: format!("{}:api", node.name),
                                status: "ok".to_string(),
                                detail: format!("Proxmox VE {} ({})", v.version, node.api_url),
                            });
                            if alias_nodes.contains(&node.name) {
                                let (lxc_res, qemu_res) = tokio::join!(
                                    client.get_lxc_list(&node.name),
                                    client.get_qemu_list(&node.name)
                                );
                                let mut snapshot = NodeGuestSnapshot::default();
                                match lxc_res {
                                    Ok(list) => snapshot.guests.extend(summaries_to_guest_info(
                                        &node.name,
                                        GuestKind::Lxc,
                                        list,
                                    )),
                                    Err(e) => snapshot.partial_errors.push(format!("lxc: {e}")),
                                }
                                match qemu_res {
                                    Ok(list) => snapshot.guests.extend(summaries_to_guest_info(
                                        &node.name,
                                        GuestKind::Qemu,
                                        list,
                                    )),
                                    Err(e) => snapshot.partial_errors.push(format!("qemu: {e}")),
                                }
                                node_guests.insert(node.name.clone(), snapshot);
                            }
                        }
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

    verify_alias_targets(cfg, &mut checks, &node_guests);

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
            default_token_id: None,
            lxc_defaults: ResolvedLxcDefaults::default(),
            nodes: vec![NodeConfig {
                name: "pve04".to_string(),
                api_url: "https://192.0.2.10:8006".to_string(),
                ssh_host: Some("pve04".to_string()),
                token_id: None,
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

    fn guest(node: &str, vmid: u64, name: &str, kind: GuestKind, status: &str) -> GuestInfo {
        GuestInfo {
            node: node.to_string(),
            vmid,
            name: name.to_string(),
            kind,
            status: status.to_string(),
            cpus: None,
            mem: None,
            maxmem: None,
            uptime: None,
        }
    }

    #[test]
    fn test_verify_alias_targets_outcomes() {
        let mut cfg = cfg_with_aliases(BTreeMap::from([
            ("by_id".to_string(), "pve04/110".to_string()),
            ("by_name".to_string(), "pve04/OMV".to_string()),
            ("missing_id".to_string(), "pve04/999".to_string()),
            ("missing_name".to_string(), "pve04/nope".to_string()),
            ("dup_name".to_string(), "pve04/dup".to_string()),
            ("offline_node".to_string(), "pve03/101".to_string()),
            ("unknown_node".to_string(), "pve99/200".to_string()),
            ("bad_syntax".to_string(), "invalid".to_string()),
        ]));
        cfg.nodes.push(NodeConfig {
            name: "pve03".to_string(),
            api_url: "https://192.0.2.11:8006".to_string(),
            ssh_host: Some("pve03".to_string()),
            token_id: None,
            token_env: Some("PVE03_API_TOKEN".to_string()),
            token_cmd: None,
            keyring_user: None,
            mac: None,
            broadcast: None,
            wol_relay: None,
            insecure: Some(true),
        });

        let (mut checks, _) = validate_config_aliases(&cfg);
        let mut node_guests = HashMap::new();
        node_guests.insert(
            "pve04".to_string(),
            NodeGuestSnapshot {
                guests: vec![
                    guest("pve04", 110, "homepage", GuestKind::Lxc, "running"),
                    guest("pve04", 201, "omv", GuestKind::Qemu, "stopped"),
                    guest("pve04", 120, "dup", GuestKind::Lxc, "running"),
                    guest("pve04", 121, "dup", GuestKind::Lxc, "stopped"),
                ],
                partial_errors: vec![],
            },
        );
        // pve03 intentionally absent -> API unavailable

        verify_alias_targets(&cfg, &mut checks, &node_guests);

        let find = |comp: &str| checks.iter().find(|c| c.component == comp).unwrap();
        assert_eq!(find("alias:by_id").status, "ok");
        assert!(find("alias:by_id")
            .detail
            .contains("pve04/110 -> lxc 110 (homepage, running)"));

        assert_eq!(find("alias:by_name").status, "ok");
        assert!(find("alias:by_name")
            .detail
            .contains("pve04/OMV -> vm 201 (omv, stopped)"));

        assert_eq!(find("alias:missing_id").status, "warn");
        assert!(find("alias:missing_id")
            .detail
            .contains("target '999' not found on 'pve04'"));

        assert_eq!(find("alias:missing_name").status, "warn");
        assert!(find("alias:missing_name")
            .detail
            .contains("target 'nope' not found on 'pve04'"));

        assert_eq!(find("alias:dup_name").status, "warn");
        assert!(find("alias:dup_name")
            .detail
            .contains("ambiguous on 'pve04'"));

        assert_eq!(find("alias:offline_node").status, "warn");
        assert!(find("alias:offline_node")
            .detail
            .contains("node 'pve03' API unavailable"));

        // Preserves pre-existing unknown_node warn and bad_syntax err
        assert_eq!(find("alias:unknown_node").status, "warn");
        assert!(find("alias:unknown_node")
            .detail
            .contains("unknown node 'pve99'"));
        assert_eq!(find("alias:bad_syntax").status, "err");
    }

    #[test]
    fn test_verify_alias_targets_partial_guest_list_errors() {
        let cfg = cfg_with_aliases(BTreeMap::from([
            ("found_ct".to_string(), "pve04/110".to_string()),
            ("missing_vm".to_string(), "pve04/201".to_string()),
        ]));
        let (mut checks, _) = validate_config_aliases(&cfg);
        let mut node_guests = HashMap::new();
        node_guests.insert(
            "pve04".to_string(),
            NodeGuestSnapshot {
                guests: vec![guest("pve04", 110, "homepage", GuestKind::Lxc, "running")],
                partial_errors: vec!["qemu: timeout".to_string()],
            },
        );

        verify_alias_targets(&cfg, &mut checks, &node_guests);
        let found = checks
            .iter()
            .find(|c| c.component == "alias:found_ct")
            .unwrap();
        assert_eq!(found.status, "ok");

        let missing = checks
            .iter()
            .find(|c| c.component == "alias:missing_vm")
            .unwrap();
        assert_eq!(missing.status, "warn");
        assert!(missing
            .detail
            .contains("guest list incomplete: qemu: timeout"));

        // When all guest lists fail on a reachable node
        let (mut checks2, _) = validate_config_aliases(&cfg);
        let mut node_guests2 = HashMap::new();
        node_guests2.insert(
            "pve04".to_string(),
            NodeGuestSnapshot {
                guests: vec![],
                partial_errors: vec!["lxc: err".to_string(), "qemu: err".to_string()],
            },
        );
        verify_alias_targets(&cfg, &mut checks2, &node_guests2);
        assert!(checks2
            .iter()
            .all(|c| c.status == "warn" && c.detail.contains("could not list guests")));
    }
}
