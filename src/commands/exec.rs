use std::io::Write;
use std::sync::Arc;
use std::time::{Duration, Instant};

use futures::future::join_all;
use globset::Glob;
use serde::Serialize;
use tokio::sync::Semaphore;

use crate::cli::ExecArgs;
use crate::config::{NodeConfig, OutputFormat, ResolvedConfig};
use crate::error::{PvectlError, Result};
use crate::output::style_prefix;
use crate::pve::models::{GuestInfo, GuestKind};
use crate::pve::{resolve_target, MultiNodeCoordinator};
use crate::ssh::{run_pct_exec, run_ssh, SshOptions};

#[derive(Debug, Clone, Serialize)]
pub struct ExecResult {
    pub node: String,
    pub vmid: u64,
    pub name: String,
    pub exit_code: i32,
    pub stdout: String,
    pub stderr: String,
}

pub async fn run(args: ExecArgs, cfg: &ResolvedConfig, out: &mut dyn Write) -> Result<()> {
    if !args.all && args.match_glob.is_none() && args.target.is_none() {
        return Err(PvectlError::InvalidInput(
            "specify <TARGET>, --all, or --match <GLOB>".to_string(),
        ));
    }

    let coord = MultiNodeCoordinator::from_config(cfg);
    let node_filter = cfg.default_node.as_deref();
    let (all_guests, warnings) = coord.list_guests(cfg, node_filter).await?;
    for warn in warnings {
        eprintln!("warning: {warn}");
    }

    let is_fanout = args.all || args.match_glob.is_some();
    let targets: Vec<GuestInfo> = if is_fanout {
        let matcher = args
            .match_glob
            .as_deref()
            .map(|pat| {
                Glob::new(pat)
                    .map(|g| g.compile_matcher())
                    .map_err(|e| PvectlError::InvalidInput(format!("invalid glob '{pat}': {e}")))
            })
            .transpose()?;

        all_guests
            .into_iter()
            .filter(|g| {
                if args.running && !g.status.eq_ignore_ascii_case("running") {
                    return false;
                }
                if let Some(ref m) = matcher {
                    if !m.is_match(&g.name) {
                        return false;
                    }
                }
                true
            })
            .collect()
    } else {
        let t = args.target.as_deref().unwrap_or_default();
        vec![resolve_target(t, node_filter, &all_guests)?]
    };

    if targets.is_empty() {
        return Err(PvectlError::NotFound {
            target: "matching guests".to_string(),
        });
    }

    let sem = Arc::new(Semaphore::new(cfg.concurrency.max(1)));
    let cmd = args.cmd.clone();
    let timeout_secs = cfg.timeout_secs;
    let global_insecure = cfg.insecure;

    let futures = targets.into_iter().map(|guest| {
        let sem = Arc::clone(&sem);
        let cmd = cmd.clone();
        let node_cfg = cfg.nodes.iter().find(|n| n.name == guest.node).cloned();
        async move {
            let _permit = sem
                .acquire()
                .await
                .map_err(|e| PvectlError::Other(e.to_string()))?;
            let node_cfg = node_cfg.ok_or_else(|| PvectlError::NotFound {
                target: guest.node.clone(),
            })?;
            exec_on_guest(&guest, &node_cfg, &cmd, timeout_secs, global_insecure).await
        }
    });

    let results: Vec<ExecResult> = join_all(futures)
        .await
        .into_iter()
        .collect::<Result<Vec<_>>>()?;

    render_exec_results(&results, cfg.output, is_fanout, out)?;

    if is_fanout {
        let failed = results.iter().filter(|r| r.exit_code != 0).count();
        if failed > 0 {
            return Err(PvectlError::ExecFailed {
                exit_code: 1,
                message: format!("{failed} of {} target(s) failed", results.len()),
            });
        }
    } else if let Some(first) = results.first() {
        if first.exit_code != 0 {
            return Err(PvectlError::ExecFailed {
                exit_code: first.exit_code,
                message: format!(
                    "{}/{} exited with {}",
                    first.node, first.name, first.exit_code
                ),
            });
        }
    }

    Ok(())
}

async fn exec_on_guest(
    guest: &GuestInfo,
    node_cfg: &NodeConfig,
    cmd: &[String],
    timeout_secs: u64,
    global_insecure: bool,
) -> Result<ExecResult> {
    let ssh_opts = SshOptions {
        timeout_secs,
        control_master: true,
    };

    match guest.kind {
        GuestKind::Lxc => {
            let output =
                run_pct_exec(node_cfg.effective_ssh_host(), guest.vmid, cmd, &ssh_opts).await?;
            Ok(ExecResult {
                node: guest.node.clone(),
                vmid: guest.vmid,
                name: guest.name.clone(),
                exit_code: output.exit_code,
                stdout: output.stdout,
                stderr: output.stderr,
            })
        }
        GuestKind::Qemu => {
            let coord_cfg = crate::config::ResolvedConfig {
                output: OutputFormat::Json,
                concurrency: 1,
                timeout_secs,
                insecure: global_insecure,
                default_node: None,
                lxc_defaults: Default::default(),
                nodes: vec![node_cfg.clone()],
                loaded_paths: vec![],
            };
            let coord = MultiNodeCoordinator::from_config(&coord_cfg);
            let client = coord.client_for_node(node_cfg)?;

            match client.agent_exec(&guest.node, guest.vmid, cmd).await {
                Ok(started) => {
                    let deadline = Instant::now() + Duration::from_secs(timeout_secs);
                    loop {
                        let status = client
                            .agent_exec_status(&guest.node, guest.vmid, started.pid)
                            .await?;
                        if status.exited != 0 {
                            return Ok(ExecResult {
                                node: guest.node.clone(),
                                vmid: guest.vmid,
                                name: guest.name.clone(),
                                exit_code: status.exitcode.unwrap_or(0),
                                stdout: status.out_data.unwrap_or_default(),
                                stderr: status.err_data.unwrap_or_default(),
                            });
                        }
                        if Instant::now() >= deadline {
                            return Err(PvectlError::Timeout {
                                secs: timeout_secs,
                                context: format!(
                                    "waiting for qemu-guest-agent exec on {}/{}",
                                    guest.node, guest.vmid
                                ),
                            });
                        }
                        tokio::time::sleep(Duration::from_millis(200)).await;
                    }
                }
                Err(_) => {
                    // Fallback to SSH directly to guest hostname when QEMU guest-agent is unavailable.
                    let output = run_ssh(&guest.name, cmd, &ssh_opts).await?;
                    Ok(ExecResult {
                        node: guest.node.clone(),
                        vmid: guest.vmid,
                        name: guest.name.clone(),
                        exit_code: output.exit_code,
                        stdout: output.stdout,
                        stderr: output.stderr,
                    })
                }
            }
        }
    }
}

fn render_exec_results(
    results: &[ExecResult],
    format: OutputFormat,
    is_fanout: bool,
    out: &mut dyn Write,
) -> Result<()> {
    match format {
        OutputFormat::Json => {
            if is_fanout {
                serde_json::to_writer_pretty(&mut *out, results)?;
            } else if let Some(first) = results.first() {
                serde_json::to_writer_pretty(&mut *out, first)?;
            }
            writeln!(out)?;
        }
        OutputFormat::Plain | OutputFormat::Table => {
            if !is_fanout && results.len() == 1 {
                let r = &results[0];
                write!(out, "{}", r.stdout)?;
                if !r.stderr.is_empty() {
                    eprint!("{}", r.stderr);
                }
                return Ok(());
            }
            for r in results {
                let tag = format!("[{}/{}]", r.node, r.name);
                let header = if format == OutputFormat::Table {
                    style_prefix(&tag, r.exit_code == 0)
                } else {
                    tag
                };
                if r.stdout.is_empty() && r.stderr.is_empty() {
                    writeln!(out, "{header} (exit {})", r.exit_code)?;
                } else {
                    for line in r.stdout.lines() {
                        writeln!(out, "{header} {line}")?;
                    }
                    for line in r.stderr.lines() {
                        eprintln!("{header} stderr: {line}");
                    }
                }
            }
        }
    }
    Ok(())
}
