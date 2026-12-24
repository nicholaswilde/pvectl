use std::io::Write;
use std::sync::Arc;

use chrono::{DateTime, Local, Utc};
use futures::future::join_all;
use tokio::sync::Semaphore;

use serde::Serialize;

use crate::cli::{TaskStatusFilter, TasksArgs, TasksCommands};
use crate::commands::node::resolve_journal_timestamp;
use crate::config::{select_nodes, NodeConfig, OutputFormat, ResolvedConfig};
use crate::error::{PvectlError, Result};
use crate::output::{format_uptime, style_status, write_output};
use crate::pve::client::TaskListParams;
use crate::pve::models::{LogEntry, TaskEntry, TaskStatus};
use crate::pve::MultiNodeCoordinator;

/// Dispatch `pvectl tasks` (list by default, or `status` / `wait` / `log` / `stop` subcommands).
pub async fn run(args: TasksArgs, cfg: &ResolvedConfig, out: &mut dyn Write) -> Result<()> {
    match args.command {
        None => run_list(args, cfg, out).await,
        Some(TasksCommands::Status { upid }) => run_status(&upid, cfg, out).await,
        Some(TasksCommands::Wait { upid, timeout }) => run_wait(&upid, timeout, cfg, out).await,
        Some(TasksCommands::Log { upid, limit }) => run_log(&upid, limit, cfg, out).await,
        Some(TasksCommands::Stop { upid }) => run_stop(&upid, cfg, out).await,
    }
}

/// Extract the `<node>` segment from a Proxmox UPID (`UPID:<node>:<pid>:...`).
pub fn parse_upid_node(upid: &str) -> Option<&str> {
    let trimmed = upid.trim();
    let rest = trimmed.strip_prefix("UPID:")?;
    let node = rest.split(':').next()?.trim();
    if node.is_empty() {
        None
    } else {
        Some(node)
    }
}

fn resolve_task_node<'a>(cfg: &'a ResolvedConfig, upid: &str) -> Result<&'a NodeConfig> {
    let flag_node = cfg
        .default_node
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());
    if let Some(node_name) = parse_upid_node(upid) {
        if let Some(flag) = flag_node {
            if flag != node_name {
                return Err(PvectlError::InvalidInput(format!(
                    "conflicting node targets: -n/--node '{flag}' and UPID node '{node_name}'"
                )));
            }
        }
        if let Some(found) = cfg.nodes.iter().find(|n| n.name == node_name) {
            return Ok(found);
        }
    }
    if let Some(default_name) = flag_node {
        return cfg
            .nodes
            .iter()
            .find(|n| n.name == default_name)
            .ok_or_else(|| PvectlError::NotFound {
                target: format!("node '{default_name}' in config"),
            });
    }
    if cfg.nodes.len() == 1 {
        return Ok(&cfg.nodes[0]);
    }
    Err(PvectlError::InvalidInput(format!(
        "cannot determine node from UPID '{upid}'; pass --node <NODE>"
    )))
}

async fn run_status(upid: &str, cfg: &ResolvedConfig, out: &mut dyn Write) -> Result<()> {
    let trimmed = upid.trim();
    if trimmed.is_empty() {
        return Err(PvectlError::InvalidInput(
            "UPID must not be empty".to_string(),
        ));
    }
    let node_cfg = resolve_task_node(cfg, trimmed)?;
    let coord = MultiNodeCoordinator::from_config(cfg);
    let client = coord.client_for_node(node_cfg)?;
    let status = client.get_task_status(&node_cfg.name, trimmed).await?;
    render_task_status(&node_cfg.name, trimmed, &status, cfg.output, out)
}

async fn run_wait(
    upid: &str,
    timeout: Option<u64>,
    cfg: &ResolvedConfig,
    out: &mut dyn Write,
) -> Result<()> {
    let trimmed = upid.trim();
    if trimmed.is_empty() {
        return Err(PvectlError::InvalidInput(
            "UPID must not be empty".to_string(),
        ));
    }
    let node_cfg = resolve_task_node(cfg, trimmed)?;
    let coord = MultiNodeCoordinator::from_config(cfg);
    let client = coord.client_for_node(node_cfg)?;
    let effective_timeout = timeout.unwrap_or(cfg.timeout_secs);
    let status = client
        .wait_for_task(&node_cfg.name, trimmed, effective_timeout)
        .await?;
    render_task_status(&node_cfg.name, trimmed, &status, cfg.output, out)
}

async fn run_log(
    upid: &str,
    limit: Option<usize>,
    cfg: &ResolvedConfig,
    out: &mut dyn Write,
) -> Result<()> {
    let trimmed = upid.trim();
    if trimmed.is_empty() {
        return Err(PvectlError::InvalidInput(
            "UPID must not be empty".to_string(),
        ));
    }
    let node_cfg = resolve_task_node(cfg, trimmed)?;
    let coord = MultiNodeCoordinator::from_config(cfg);
    let client = coord.client_for_node(node_cfg)?;
    let entries: Vec<LogEntry> = client.get_task_log(&node_cfg.name, trimmed, limit).await?;
    let rows: Vec<Vec<String>> = entries
        .iter()
        .map(|e| vec![e.n.to_string(), e.t.clone()])
        .collect();
    write_output(out, cfg.output, &["LINE", "MESSAGE"], rows, &entries)
}

async fn run_stop(upid: &str, cfg: &ResolvedConfig, out: &mut dyn Write) -> Result<()> {
    let trimmed = upid.trim();
    if trimmed.is_empty() {
        return Err(PvectlError::InvalidInput(
            "UPID must not be empty".to_string(),
        ));
    }
    let node_cfg = resolve_task_node(cfg, trimmed)?;
    let coord = MultiNodeCoordinator::from_config(cfg);
    let client = coord.client_for_node(node_cfg)?;
    let result = client.stop_task(&node_cfg.name, trimmed).await?;

    #[derive(Serialize)]
    struct TaskStopResult {
        node: String,
        upid: String,
        action: String,
        result: serde_json::Value,
    }
    let res = TaskStopResult {
        node: node_cfg.name.clone(),
        upid: trimmed.to_string(),
        action: "stopped".to_string(),
        result,
    };
    write_output(
        out,
        cfg.output,
        &["NODE", "UPID", "ACTION"],
        vec![vec![res.node.clone(), res.upid.clone(), res.action.clone()]],
        &res,
    )
}

fn render_task_status(
    node_name: &str,
    upid: &str,
    status: &TaskStatus,
    format: OutputFormat,
    out: &mut dyn Write,
) -> Result<()> {
    let node = status.node.as_deref().unwrap_or(node_name).to_string();
    let task_type = status
        .task_type
        .as_deref()
        .filter(|s| !s.is_empty())
        .unwrap_or("-")
        .to_string();
    let id = status
        .id
        .as_deref()
        .filter(|s| !s.is_empty())
        .unwrap_or("-")
        .to_string();
    let state = if format == OutputFormat::Table {
        style_status(&status.status)
    } else {
        status.status.clone()
    };
    let exit_raw = status
        .exitstatus
        .as_deref()
        .filter(|s| !s.is_empty())
        .unwrap_or("-");
    let exit = if format == OutputFormat::Table && exit_raw != "-" {
        style_status(exit_raw)
    } else {
        exit_raw.to_string()
    };
    let user = status
        .user
        .as_deref()
        .filter(|s| !s.is_empty())
        .unwrap_or("-")
        .to_string();
    let upid_col = status.upid.as_deref().unwrap_or(upid).to_string();

    let rows = vec![vec![node, task_type, id, state, exit, user, upid_col]];
    write_output(
        out,
        format,
        &["NODE", "TYPE", "ID", "STATUS", "EXITSTATUS", "USER", "UPID"],
        rows,
        status,
    )
}

/// List recent, running, or failed Proxmox tasks across configured nodes.
async fn run_list(args: TasksArgs, cfg: &ResolvedConfig, out: &mut dyn Write) -> Result<()> {
    if args.errors
        && matches!(
            args.status,
            Some(TaskStatusFilter::Running | TaskStatusFilter::Ok)
        )
    {
        return Err(PvectlError::InvalidInput(
            "--errors cannot be combined with --status running or --status ok".to_string(),
        ));
    }

    let effective_status = if args.errors {
        Some(TaskStatusFilter::Error)
    } else {
        args.status
    };

    let (api_errors, api_status_filter, api_source) = match effective_status {
        None => (false, None, Some("all")),
        Some(TaskStatusFilter::Running) => (false, None, Some("active")),
        Some(TaskStatusFilter::Ok) => (false, Some("ok"), Some("archive")),
        Some(TaskStatusFilter::Error) => (true, None, Some("archive")),
    };

    let now = Local::now();
    let since_ts = args
        .since
        .as_deref()
        .map(|s| resolve_journal_timestamp("--since", s, now))
        .transpose()?;
    let until_ts = args
        .until
        .as_deref()
        .map(|u| resolve_journal_timestamp("--until", u, now))
        .transpose()?;
    if let (Some(s), Some(u)) = (since_ts, until_ts) {
        if s > u {
            return Err(PvectlError::InvalidInput(
                "--since must not be after --until".to_string(),
            ));
        }
    }
    let type_filter = match args.task_type.as_deref() {
        Some(raw) => {
            let trimmed = raw.trim();
            if trimmed.is_empty() {
                return Err(PvectlError::InvalidInput(
                    "--type must not be empty".to_string(),
                ));
            }
            Some(trimmed.to_string())
        }
        None => None,
    };
    let user_filter = match args.user.as_deref() {
        Some(raw) => {
            let trimmed = raw.trim();
            if trimmed.is_empty() {
                return Err(PvectlError::InvalidInput(
                    "--user must not be empty".to_string(),
                ));
            }
            Some(trimmed.to_string())
        }
        None => None,
    };

    if args.guest.is_some() && args.vmid.is_some() {
        return Err(PvectlError::InvalidInput(
            "--guest cannot be combined with --vmid".to_string(),
        ));
    }

    let coord = MultiNodeCoordinator::from_config(cfg);
    let (nodes, effective_vmid): (Vec<NodeConfig>, Option<u64>) = match args.guest.as_deref() {
        Some(raw) => {
            let target = raw.trim();
            if target.is_empty() {
                return Err(PvectlError::InvalidInput(
                    "--guest must not be empty".to_string(),
                ));
            }
            let (guest, node_cfg, _) = coord
                .resolve_guest(cfg, target, cfg.default_node.as_deref())
                .await?;
            (vec![node_cfg], Some(guest.vmid))
        }
        None => (
            select_nodes(cfg, cfg.default_node.as_deref())?
                .into_iter()
                .cloned()
                .collect(),
            args.vmid,
        ),
    };
    let sem = Arc::new(Semaphore::new(cfg.concurrency.max(1)));
    let params = TaskListParams {
        limit: args.limit,
        start: args.start,
        errors: api_errors,
        status_filter: api_status_filter,
        source: api_source,
        since: since_ts,
        until: until_ts,
        type_filter: type_filter.as_deref(),
        vmid: effective_vmid,
        user_filter: user_filter.as_deref(),
    };
    let params_ref = &params;

    let futures = nodes.into_iter().map(|node_cfg| {
        let sem = Arc::clone(&sem);
        let node_cfg = node_cfg.clone();
        let coord = &coord;
        async move {
            let _permit = sem.acquire().await.ok();
            let client = coord.client_for_node(&node_cfg)?;
            client
                .get_tasks_with_params(&node_cfg.name, params_ref)
                .await
        }
    });

    let results = join_all(futures).await;
    let mut succeeded = 0usize;
    let mut all_tasks = Vec::new();
    let mut errors = Vec::new();

    for res in results {
        match res {
            Ok(entries) => {
                succeeded += 1;
                all_tasks.extend(filter_tasks(&entries, effective_status));
            }
            Err(e) => errors.push(e),
        }
    }

    if succeeded == 0 && !errors.is_empty() {
        return Err(errors.remove(0));
    }
    for err in errors {
        eprintln!("warning: {err}");
    }

    all_tasks.sort_by(|a, b| {
        b.starttime
            .cmp(&a.starttime)
            .then_with(|| a.node.cmp(&b.node))
            .then_with(|| a.upid.cmp(&b.upid))
    });

    let rows: Vec<Vec<String>> = all_tasks
        .iter()
        .map(|t| {
            let status_raw = t.display_status();
            let status = if cfg.output == OutputFormat::Table {
                style_status(status_raw)
            } else {
                status_raw.to_string()
            };
            let started = t
                .starttime
                .and_then(|ts| DateTime::<Utc>::from_timestamp(ts, 0))
                .map(|dt| dt.format("%Y-%m-%d %H:%M:%S UTC").to_string())
                .unwrap_or_else(|| "-".to_string());
            let duration = format_task_duration(t.starttime, t.endtime);
            vec![
                t.node.clone(),
                t.task_type.clone(),
                t.id.clone().unwrap_or_else(|| "-".to_string()),
                status,
                started,
                duration,
                t.upid.clone(),
            ]
        })
        .collect();

    write_output(
        out,
        cfg.output,
        &[
            "NODE", "TYPE", "ID", "STATUS", "STARTED", "DURATION", "UPID",
        ],
        rows,
        &all_tasks,
    )
}

/// Filter Proxmox task entries by requested status (`running`, `ok`, or `error`).
pub fn filter_tasks(entries: &[TaskEntry], status: Option<TaskStatusFilter>) -> Vec<TaskEntry> {
    entries
        .iter()
        .filter(|entry| match status {
            None => true,
            Some(TaskStatusFilter::Running) => entry.is_running(),
            Some(TaskStatusFilter::Ok) => entry.is_ok(),
            Some(TaskStatusFilter::Error) => entry.is_error(),
        })
        .cloned()
        .collect()
}

/// Format elapsed duration between `starttime` and `endtime` Unix timestamps.
pub fn format_task_duration(starttime: Option<i64>, endtime: Option<i64>) -> String {
    match (starttime, endtime) {
        (Some(start), Some(end)) if end == start => "0s".to_string(),
        (Some(start), Some(end)) if end > start => format_uptime((end - start) as u64),
        _ => "-".to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn task(upid: &str, status: Option<&str>, start: Option<i64>, end: Option<i64>) -> TaskEntry {
        TaskEntry {
            upid: upid.to_string(),
            node: "pve04".to_string(),
            task_type: "vzstart".to_string(),
            id: Some("101".to_string()),
            user: Some("root@pam".to_string()),
            status: status.map(ToString::to_string),
            starttime: start,
            endtime: end,
        }
    }

    #[test]
    fn test_task_entry_display_status_and_filter() {
        let running = task("UPID:run", None, Some(1000), None);
        let ok = task("UPID:ok", Some("OK"), Some(1000), Some(1005));
        let err = task(
            "UPID:err",
            Some("command 'lxc-start' failed: exit code 1"),
            Some(1000),
            Some(1002),
        );
        let unknown = task("UPID:unk", Some(" "), Some(1000), Some(1001));

        assert_eq!(running.display_status(), "running");
        assert_eq!(ok.display_status(), "OK");
        assert_eq!(unknown.display_status(), "unknown");

        let all = vec![running, ok, err];
        assert_eq!(filter_tasks(&all, None).len(), 3);
        assert_eq!(
            filter_tasks(&all, Some(TaskStatusFilter::Running))
                .into_iter()
                .map(|t| t.upid)
                .collect::<Vec<_>>(),
            vec!["UPID:run"]
        );
        assert_eq!(
            filter_tasks(&all, Some(TaskStatusFilter::Ok))
                .into_iter()
                .map(|t| t.upid)
                .collect::<Vec<_>>(),
            vec!["UPID:ok"]
        );
        assert_eq!(
            filter_tasks(&all, Some(TaskStatusFilter::Error))
                .into_iter()
                .map(|t| t.upid)
                .collect::<Vec<_>>(),
            vec!["UPID:err"]
        );
    }

    #[test]
    fn test_format_task_duration() {
        assert_eq!(format_task_duration(Some(100), Some(100)), "0s");
        assert_eq!(format_task_duration(Some(100), Some(142)), "42s");
        assert_eq!(format_task_duration(Some(100), Some(3700)), "1h0m");
        assert_eq!(format_task_duration(Some(100), None), "-");
        assert_eq!(format_task_duration(Some(200), Some(100)), "-");
    }

    #[test]
    fn test_parse_upid_node() {
        assert_eq!(
            parse_upid_node("UPID:pve04:00001001:00000001:67521000:vzstart:101:root@pam:"),
            Some("pve04")
        );
        assert_eq!(parse_upid_node("  UPID:pve03:1234  "), Some("pve03"));
        assert_eq!(parse_upid_node("UPID::1234"), None);
        assert_eq!(parse_upid_node("not-a-upid"), None);
    }

    #[test]
    fn test_resolve_task_node_conflict_and_fallback() {
        let mk_node = |name: &str| NodeConfig {
            name: name.to_string(),
            api_url: format!("https://{name}:8006"),
            ssh_host: None,
            token_id: None,
            token_env: Some("TOK".to_string()),
            token_cmd: None,
            keyring_user: None,
            insecure: Some(true),
            mac: None,
            broadcast: None,
            wol_relay: None,
        };
        let base_cfg = |default_node: Option<&str>| ResolvedConfig {
            output: OutputFormat::Json,
            concurrency: 2,
            timeout_secs: 5,
            insecure: true,
            logs_since: crate::config::DEFAULT_LOGS_SINCE.to_string(),
            ssh_control_master: crate::config::DEFAULT_SSH_CONTROL_MASTER,
            ssh_control_persist: crate::config::DEFAULT_SSH_CONTROL_PERSIST_SECS,
            guest_cache_ttl: 0,
            default_node: default_node.map(ToString::to_string),
            default_token_id: None,
            lxc_defaults: crate::config::ResolvedLxcDefaults::default(),
            nodes: vec![mk_node("pve01"), mk_node("pve04")],
            aliases: std::collections::BTreeMap::new(),
            loaded_paths: vec![],
        };
        let upid = "UPID:pve04:00001001:00000001:67521000:vzstart:101:root@pam:";

        let cfg_conflict = base_cfg(Some("pve01"));
        assert!(matches!(
            resolve_task_node(&cfg_conflict, upid),
            Err(PvectlError::InvalidInput(_))
        ));

        let cfg_match = base_cfg(Some("pve04"));
        assert_eq!(resolve_task_node(&cfg_match, upid).unwrap().name, "pve04");

        let cfg_none = base_cfg(None);
        assert_eq!(resolve_task_node(&cfg_none, upid).unwrap().name, "pve04");

        assert_eq!(
            resolve_task_node(&cfg_conflict, "not-a-upid").unwrap().name,
            "pve01"
        );
    }
}
