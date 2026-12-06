use std::io::Write;

use serde::Serialize;

use crate::config::{resolve_node_token, OutputFormat, ResolvedConfig};
use crate::error::{PvectlError, Result};
use crate::output::{style_status, write_output};
use crate::pve::MultiNodeCoordinator;
use crate::ssh::check_ssh;

#[derive(Debug, Serialize)]
struct DoctorCheck {
    component: String,
    status: String,
    detail: String,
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
        match resolve_node_token(node) {
            Ok(_) => {
                checks.push(DoctorCheck {
                    component: format!("{}:token", node.name),
                    status: "ok".to_string(),
                    detail: "API token resolved".to_string(),
                });
                match coord.client_for_node(node) {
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
