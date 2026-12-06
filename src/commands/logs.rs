use std::io::Write;
use std::sync::Arc;

use chrono::{DateTime, Duration, Local, NaiveDate, NaiveDateTime};
use futures::future::join_all;
use serde::Serialize;
use tokio::sync::Semaphore;

use crate::cli::{LogLevel, LogsArgs};
use crate::config::{select_nodes, ResolvedConfig};
use crate::error::{PvectlError, Result};
use crate::output::write_output;
use crate::pve::models::LogEntry;
use crate::pve::MultiNodeCoordinator;

#[derive(Debug, Clone, Serialize)]
pub struct NodeLogLine {
    pub node: String,
    pub n: u64,
    pub t: String,
}

pub async fn run(args: LogsArgs, cfg: &ResolvedConfig, out: &mut dyn Write) -> Result<()> {
    let since = args
        .since
        .as_deref()
        .map(|s| resolve_since(s, Local::now()))
        .transpose()?;
    let coord = MultiNodeCoordinator::from_config(cfg);
    let nodes = select_nodes(cfg, cfg.default_node.as_deref())?;
    let sem = Arc::new(Semaphore::new(cfg.concurrency.max(1)));
    let limit = args.limit;

    let tasks = nodes.into_iter().map(|node_cfg| {
        let sem = Arc::clone(&sem);
        let node_cfg = node_cfg.clone();
        let since_ref = since.as_deref();
        let coord = &coord;
        async move {
            let _permit = sem.acquire().await.ok();
            let client = coord.client_for_node(&node_cfg)?;
            let entries = client.get_syslog(&node_cfg.name, limit, since_ref).await?;
            Ok::<(String, Vec<LogEntry>), PvectlError>((node_cfg.name, entries))
        }
    });

    let results = join_all(tasks).await;
    let mut all_lines = Vec::new();
    let mut errors = Vec::new();

    for res in results {
        match res {
            Ok((node, entries)) => {
                let filtered = filter_logs(&entries, args.level, args.service.as_deref());
                for e in filtered {
                    all_lines.push(NodeLogLine {
                        node: node.clone(),
                        n: e.n,
                        t: e.t,
                    });
                }
            }
            Err(e) => errors.push(e),
        }
    }

    if all_lines.is_empty() && !errors.is_empty() {
        return Err(errors.remove(0));
    }
    for err in errors {
        eprintln!("warning: {err}");
    }

    let rows: Vec<Vec<String>> = all_lines
        .iter()
        .map(|l| vec![l.node.clone(), l.n.to_string(), l.t.clone()])
        .collect();

    write_output(
        out,
        cfg.output,
        &["NODE", "LINE", "MESSAGE"],
        rows,
        &all_lines,
    )
}

/// Resolve `--since` (`30s`, `15m`, `1h`, `2d`, `YYYY-MM-DD`, or `YYYY-MM-DD HH:MM:SS`) into a Proxmox API timestamp.
pub fn resolve_since(raw: &str, now: DateTime<Local>) -> Result<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(PvectlError::InvalidInput(
            "invalid --since value '': expected relative duration (e.g. 30m, 1h, 2d) or 'YYYY-MM-DD[ HH:MM:SS]'".to_string(),
        ));
    }

    if let Some((num_str, unit)) = trimmed.len().checked_sub(1).map(|i| trimmed.split_at(i)) {
        if let Ok(n) = num_str.parse::<i64>() {
            if n > 0 {
                let delta = match unit {
                    "s" => Some(Duration::seconds(n)),
                    "m" => Some(Duration::minutes(n)),
                    "h" => Some(Duration::hours(n)),
                    "d" => Some(Duration::days(n)),
                    _ => None,
                };
                if let Some(d) = delta {
                    return Ok((now - d).format("%Y-%m-%d %H:%M:%S").to_string());
                }
            }
        }
    }

    if let Ok(date) = NaiveDate::parse_from_str(trimmed, "%Y-%m-%d") {
        return Ok(date.format("%Y-%m-%d").to_string());
    }
    if let Ok(dt) = NaiveDateTime::parse_from_str(trimmed, "%Y-%m-%d %H:%M:%S") {
        return Ok(dt.format("%Y-%m-%d %H:%M:%S").to_string());
    }

    Err(PvectlError::InvalidInput(format!(
        "invalid --since value '{raw}': expected relative duration (e.g. 30m, 1h, 2d) or 'YYYY-MM-DD[ HH:MM:SS]'"
    )))
}

/// Filter syslog entries by severity level (`err`, `warn`, `info`) and optional service/tag substring.
pub fn filter_logs(
    entries: &[LogEntry],
    level: Option<LogLevel>,
    service: Option<&str>,
) -> Vec<LogEntry> {
    entries
        .iter()
        .filter(|entry| {
            if let Some(min_lvl) = level {
                let detected = detect_log_level(&entry.t);
                if detected > min_lvl {
                    return false;
                }
            }
            if let Some(svc) = service {
                let needle = svc.to_ascii_lowercase();
                if !entry.t.to_ascii_lowercase().contains(&needle) {
                    return false;
                }
            }
            true
        })
        .cloned()
        .collect()
}

fn detect_log_level(line: &str) -> LogLevel {
    let lower = line.to_ascii_lowercase();
    if lower.contains("err")
        || lower.contains("crit")
        || lower.contains("emerg")
        || lower.contains("alert")
        || lower.contains("fail")
    {
        LogLevel::Err
    } else if lower.contains("warn") {
        LogLevel::Warn
    } else {
        LogLevel::Info
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(n: u64, t: &str) -> LogEntry {
        LogEntry {
            n,
            t: t.to_string(),
        }
    }

    #[test]
    fn test_filter_logs_priority_and_service() {
        let entries = vec![
            entry(1, "Dec 05 10:00:00 pve04 systemd[1]: Started Proxmox VE."),
            entry(
                2,
                "Dec 05 10:00:01 pve04 pvedaemon[123]: WARNING: high memory usage",
            ),
            entry(
                3,
                "Dec 05 10:00:02 pve04 pvedaemon[123]: ERROR: task failed",
            ),
            entry(4, "Dec 05 10:00:03 pve04 kernel: ERROR: I/O timeout"),
        ];

        let errs = filter_logs(&entries, Some(LogLevel::Err), None);
        assert_eq!(errs.len(), 2);

        let warns = filter_logs(&entries, Some(LogLevel::Warn), None);
        assert_eq!(warns.len(), 3);

        let pve_warns = filter_logs(&entries, Some(LogLevel::Warn), Some("pvedaemon"));
        assert_eq!(pve_warns.len(), 2);
        assert_eq!(pve_warns[0].n, 2);
        assert_eq!(pve_warns[1].n, 3);
    }
}
