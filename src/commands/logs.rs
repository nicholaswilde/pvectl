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
    let now = Local::now();
    let since = resolve_effective_since(args.since.as_deref(), &cfg.logs_since, now)?;
    let until = args
        .until
        .as_deref()
        .map(|u| resolve_until(u, now))
        .transpose()?;
    if let (Some(ref s), Some(ref u)) = (&since, &until) {
        if let (Some(s_dt), Some(u_dt)) = (
            parse_syslog_timestamp_for_cmp(s),
            parse_syslog_timestamp_for_cmp(u),
        ) {
            if s_dt > u_dt {
                return Err(PvectlError::InvalidInput(
                    "--since must not be after --until".to_string(),
                ));
            }
        }
    }
    let service = match args.service.as_deref() {
        Some(raw) => {
            let trimmed = raw.trim();
            if trimmed.is_empty() {
                return Err(PvectlError::InvalidInput(
                    "--service must not be empty".to_string(),
                ));
            }
            Some(trimmed.to_string())
        }
        None => None,
    };
    let coord = MultiNodeCoordinator::from_config(cfg);
    let nodes = select_nodes(cfg, cfg.default_node.as_deref())?;
    let sem = Arc::new(Semaphore::new(cfg.concurrency.max(1)));
    let limit = args.limit;

    let level = args.level;

    let tasks = nodes.into_iter().map(|node_cfg| {
        let sem = Arc::clone(&sem);
        let node_cfg = node_cfg.clone();
        let since_ref = since.as_deref();
        let until_ref = until.as_deref();
        let service_ref = service.as_deref();
        let coord = &coord;
        async move {
            let _permit = sem.acquire().await.ok();
            let client = coord.client_for_node(&node_cfg)?;
            let entries = match level {
                Some(min_lvl) if min_lvl < LogLevel::Info => {
                    client
                        .get_syslog_filtered(
                            &node_cfg.name,
                            limit,
                            since_ref,
                            until_ref,
                            service_ref,
                            |e| matches_log_level(&e.t, min_lvl),
                        )
                        .await?
                }
                _ => {
                    client
                        .get_syslog(&node_cfg.name, limit, since_ref, until_ref, service_ref)
                        .await?
                }
            };
            Ok::<(String, Vec<LogEntry>), PvectlError>((node_cfg.name, entries))
        }
    });

    let results = join_all(tasks).await;
    let mut succeeded = 0usize;
    let mut all_lines = Vec::new();
    let mut errors = Vec::new();

    for res in results {
        match res {
            Ok((node, entries)) => {
                succeeded += 1;
                for e in entries {
                    all_lines.push(NodeLogLine {
                        node: node.clone(),
                        n: e.n,
                        t: e.t,
                    });
                }
            }
            Err(e) => errors.push(enrich_unbounded_since_timeout(e, since.is_none())),
        }
    }

    if succeeded == 0 && !errors.is_empty() {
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

fn is_timeout_error(err: &PvectlError) -> bool {
    match err {
        PvectlError::Timeout { .. } => true,
        PvectlError::Network { source, .. } => source.is_timeout(),
        PvectlError::Api { status, .. } => matches!(*status, 504 | 596),
        _ => false,
    }
}

fn enrich_unbounded_since_timeout(err: PvectlError, unbounded_since: bool) -> PvectlError {
    if unbounded_since && is_timeout_error(&err) {
        PvectlError::Other(format!(
            "{err} (hint: `--since all` scans the full Proxmox journal and may time out on large journals; use a bounded `--since` window such as `--since 24h` or increase `-t`/`--timeout`)"
        ))
    } else {
        err
    }
}

/// Parse a non-negative relative duration (`0s`, `30s`, `15m`, `1h`, `2d`) into a `chrono::Duration`.
pub(crate) fn parse_non_negative_relative_duration(raw: &str) -> Option<Duration> {
    let trimmed = raw.trim();
    let idx = trimmed.len().checked_sub(1)?;
    if !trimmed.is_char_boundary(idx) {
        return None;
    }
    let (num_str, unit) = trimmed.split_at(idx);
    if num_str.is_empty() || !num_str.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let n = num_str.parse::<i64>().ok()?;
    match unit {
        "s" => Duration::try_seconds(n),
        "m" => Duration::try_minutes(n),
        "h" => Duration::try_hours(n),
        "d" => Duration::try_days(n),
        _ => None,
    }
}

/// Resolve `--since` (`0s`, `30s`, `15m`, `1h`, `2d`, `now`, `YYYY-MM-DD`, `YYYY-MM-DD HH:MM:SS`, or `all`) into an optional Proxmox API timestamp.
pub fn resolve_since(raw: &str, now: DateTime<Local>) -> Result<Option<String>> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(PvectlError::InvalidInput(
            "invalid --since value '': expected 'all', 'now', relative duration (e.g. 0s, 30m, 1h, 2d), or 'YYYY-MM-DD[ HH:MM:SS]'".to_string(),
        ));
    }

    if trimmed.eq_ignore_ascii_case("all") {
        return Ok(None);
    }

    if trimmed.eq_ignore_ascii_case("now") {
        return Ok(Some(now.format("%Y-%m-%d %H:%M:%S").to_string()));
    }

    if let Some(d) = parse_non_negative_relative_duration(trimmed) {
        return Ok(Some((now - d).format("%Y-%m-%d %H:%M:%S").to_string()));
    }

    if let Ok(date) = NaiveDate::parse_from_str(trimmed, "%Y-%m-%d") {
        return Ok(Some(date.format("%Y-%m-%d").to_string()));
    }
    if let Ok(dt) = NaiveDateTime::parse_from_str(trimmed, "%Y-%m-%d %H:%M:%S") {
        return Ok(Some(dt.format("%Y-%m-%d %H:%M:%S").to_string()));
    }

    Err(PvectlError::InvalidInput(format!(
        "invalid --since value '{raw}': expected 'all', 'now', relative duration (e.g. 0s, 30m, 1h, 2d), or 'YYYY-MM-DD[ HH:MM:SS]'"
    )))
}

/// Resolve `--until` (`0s`, `30s`, `15m`, `1h`, `2d`, `now`, `YYYY-MM-DD`, or `YYYY-MM-DD HH:MM:SS`) into a Proxmox API timestamp.
pub fn resolve_until(raw: &str, now: DateTime<Local>) -> Result<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(PvectlError::InvalidInput(
            "invalid --until value '': expected 'now', relative duration (e.g. 0s, 30m, 1h, 2d), or 'YYYY-MM-DD[ HH:MM:SS]'".to_string(),
        ));
    }

    if trimmed.eq_ignore_ascii_case("now") {
        return Ok(now.format("%Y-%m-%d %H:%M:%S").to_string());
    }

    if let Some(d) = parse_non_negative_relative_duration(trimmed) {
        return Ok((now - d).format("%Y-%m-%d %H:%M:%S").to_string());
    }

    if let Ok(date) = NaiveDate::parse_from_str(trimmed, "%Y-%m-%d") {
        return Ok(date.format("%Y-%m-%d").to_string());
    }
    if let Ok(dt) = NaiveDateTime::parse_from_str(trimmed, "%Y-%m-%d %H:%M:%S") {
        return Ok(dt.format("%Y-%m-%d %H:%M:%S").to_string());
    }

    Err(PvectlError::InvalidInput(format!(
        "invalid --until value '{raw}': expected 'now', relative duration (e.g. 0s, 30m, 1h, 2d), or 'YYYY-MM-DD[ HH:MM:SS]'"
    )))
}

fn parse_syslog_timestamp_for_cmp(ts: &str) -> Option<NaiveDateTime> {
    NaiveDateTime::parse_from_str(ts, "%Y-%m-%d %H:%M:%S")
        .ok()
        .or_else(|| {
            NaiveDate::parse_from_str(ts, "%Y-%m-%d")
                .ok()?
                .and_hms_opt(0, 0, 0)
        })
}

/// Resolve the effective `--since` timestamp from CLI flag override and configured `[defaults].logs_since`.
pub fn resolve_effective_since(
    cli_since: Option<&str>,
    default_since: &str,
    now: DateTime<Local>,
) -> Result<Option<String>> {
    resolve_since(cli_since.unwrap_or(default_since), now)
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
                if !matches_log_level(&entry.t, min_lvl) {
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

fn matches_log_level(line: &str, min_lvl: LogLevel) -> bool {
    detect_log_level(line) <= min_lvl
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

    #[test]
    fn test_resolve_since_and_effective_defaults() {
        use chrono::TimeZone;
        let now = Local.with_ymd_and_hms(2026, 12, 5, 22, 30, 0).unwrap();

        assert_eq!(resolve_since("all", now).unwrap(), None);
        assert_eq!(resolve_since("ALL", now).unwrap(), None);
        assert_eq!(resolve_since(" all ", now).unwrap(), None);

        for current in ["now", "NOW", " now ", "0s", "0m", "0h", "0d"] {
            assert_eq!(
                resolve_since(current, now).unwrap().as_deref(),
                Some("2026-12-05 22:30:00"),
                "expected now timestamp for {current:?}"
            );
        }

        assert_eq!(
            resolve_since("30s", now).unwrap().as_deref(),
            Some("2026-12-05 22:29:30")
        );
        assert_eq!(
            resolve_since("15m", now).unwrap().as_deref(),
            Some("2026-12-05 22:15:00")
        );
        assert_eq!(
            resolve_since("1h", now).unwrap().as_deref(),
            Some("2026-12-05 21:30:00")
        );
        assert_eq!(
            resolve_since("2d", now).unwrap().as_deref(),
            Some("2026-12-03 22:30:00")
        );
        assert_eq!(
            resolve_since("2026-12-05", now).unwrap().as_deref(),
            Some("2026-12-05")
        );
        assert_eq!(
            resolve_since("2026-12-05 22:00:00", now)
                .unwrap()
                .as_deref(),
            Some("2026-12-05 22:00:00")
        );

        for bad in ["", "-1h", "5x", "2026-99-99"] {
            assert!(matches!(
                resolve_since(bad, now).unwrap_err(),
                PvectlError::InvalidInput(_)
            ));
        }

        // Default fallback when CLI --since is omitted
        assert_eq!(
            resolve_effective_since(None, "1h", now).unwrap().as_deref(),
            Some("2026-12-05 21:30:00")
        );
        assert_eq!(
            resolve_effective_since(None, "24h", now)
                .unwrap()
                .as_deref(),
            Some("2026-12-04 22:30:00")
        );
        assert_eq!(resolve_effective_since(None, "all", now).unwrap(), None);

        // CLI overrides config default
        assert_eq!(
            resolve_effective_since(Some("all"), "1h", now).unwrap(),
            None
        );
        assert_eq!(
            resolve_effective_since(Some("now"), "1h", now)
                .unwrap()
                .as_deref(),
            Some("2026-12-05 22:30:00")
        );
        assert_eq!(
            resolve_effective_since(Some("0s"), "1h", now)
                .unwrap()
                .as_deref(),
            Some("2026-12-05 22:30:00")
        );
        assert_eq!(
            resolve_effective_since(Some("5m"), "24h", now)
                .unwrap()
                .as_deref(),
            Some("2026-12-05 22:25:00")
        );
        assert_eq!(
            resolve_effective_since(Some("2026-12-01"), "1h", now)
                .unwrap()
                .as_deref(),
            Some("2026-12-01")
        );

        assert!(matches!(
            resolve_effective_since(Some(""), "1h", now).unwrap_err(),
            PvectlError::InvalidInput(_)
        ));
        assert!(matches!(
            resolve_effective_since(None, "invalid", now).unwrap_err(),
            PvectlError::InvalidInput(_)
        ));
    }

    #[test]
    fn test_resolve_until() {
        use chrono::TimeZone;
        let now = Local.with_ymd_and_hms(2026, 12, 5, 22, 30, 0).unwrap();

        for current in ["now", "NOW", " now ", "0s", "0m", "0h", "0d"] {
            assert_eq!(resolve_until(current, now).unwrap(), "2026-12-05 22:30:00");
        }
        assert_eq!(resolve_until("30m", now).unwrap(), "2026-12-05 22:00:00");
        assert_eq!(resolve_until("1h", now).unwrap(), "2026-12-05 21:30:00");
        assert_eq!(resolve_until("2d", now).unwrap(), "2026-12-03 22:30:00");
        assert_eq!(resolve_until("2026-12-05", now).unwrap(), "2026-12-05");
        assert_eq!(
            resolve_until("2026-12-05 22:00:00", now).unwrap(),
            "2026-12-05 22:00:00"
        );

        for bad in ["", "all", "ALL", "-1h", "bad", "2026-99-99"] {
            assert!(matches!(
                resolve_until(bad, now).unwrap_err(),
                PvectlError::InvalidInput(_)
            ));
        }
    }

    #[test]
    fn test_enrich_unbounded_since_timeout() {
        let timeout = PvectlError::Timeout {
            secs: 30,
            context: "syslog".to_string(),
        };
        let enriched = enrich_unbounded_since_timeout(timeout, true);
        let msg = enriched.to_string();
        assert!(msg.contains("--since all"), "unexpected msg: {msg}");
        assert!(msg.contains("-t`/`--timeout"), "unexpected msg: {msg}");

        for status in [504u16, 596] {
            let api = PvectlError::Api {
                node: "pve01".to_string(),
                status,
                message: "timeout".to_string(),
            };
            let msg = enrich_unbounded_since_timeout(api, true).to_string();
            assert!(msg.contains("--since all"), "status {status}: {msg}");
        }

        // Bounded --since leaves timeout errors untouched
        let bounded = enrich_unbounded_since_timeout(
            PvectlError::Timeout {
                secs: 30,
                context: "syslog".to_string(),
            },
            false,
        );
        assert!(matches!(bounded, PvectlError::Timeout { .. }));

        // Non-timeout errors remain untouched even with unbounded --since
        let api_500 = enrich_unbounded_since_timeout(
            PvectlError::Api {
                node: "pve01".to_string(),
                status: 500,
                message: "boom".to_string(),
            },
            true,
        );
        assert!(matches!(api_500, PvectlError::Api { status: 500, .. }));

        let auth = enrich_unbounded_since_timeout(
            PvectlError::Auth {
                node: "pve01".to_string(),
                message: "denied".to_string(),
            },
            true,
        );
        assert!(matches!(auth, PvectlError::Auth { .. }));

        let invalid =
            enrich_unbounded_since_timeout(PvectlError::InvalidInput("bad".to_string()), true);
        assert!(matches!(invalid, PvectlError::InvalidInput(_)));
    }
}
