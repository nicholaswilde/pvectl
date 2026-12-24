use std::io::Write;

use serde::Serialize;
use serde_json::{json, Map, Value};

use crate::cli::{CephArgs, CephCommands, CephPoolCreateArgs, CephPoolRmArgs, CephPoolsCommands};
use crate::commands::node::{
    insert_extra_json_pairs, opt_text, resolve_node_filter, resolve_single_node,
};
use crate::commands::{emit_warnings, run_cluster_op};
use crate::config::{select_nodes, NodeConfig, OutputFormat, ResolvedConfig};
use crate::error::{PvectlError, Result};
use crate::output::{format_bytes, style_status, write_output};
use crate::pve::client::{is_ceph_not_installed_error, ProxmoxClient};
use crate::pve::models::{CephOsd, CephOsdsReport};
use crate::pve::MultiNodeCoordinator;

/// Maximum serialized byte size for compact `ceph health` JSON responses.
pub const CEPH_HEALTH_MAX_BYTES: usize = 1024;
const CEPH_CHECK_MESSAGE_MAX_BYTES: usize = 120;
const CEPH_NAME_MAX_BYTES: usize = 64;
const CEPH_SOURCE_MAX_BYTES: usize = 96;
const CEPH_SHORT_MAX_BYTES: usize = 11;

fn map_ceph_error(err: PvectlError) -> PvectlError {
    if is_ceph_not_installed_error(&err) {
        if let PvectlError::Api { node, .. } = &err {
            return PvectlError::Other(format!(
                "Ceph is not installed or configured on node '{node}'"
            ));
        }
    }
    err
}

/// Dispatch `pvectl ceph` subcommands.
pub async fn run(args: CephArgs, cfg: &ResolvedConfig, out: &mut dyn Write) -> Result<()> {
    match args.command {
        CephCommands::Health(target) => run_health(target.node.as_deref(), cfg, out).await,
        CephCommands::Status(target) => run_status(target.node.as_deref(), cfg, out).await,
        CephCommands::Pools(pools_args) => match pools_args
            .command
            .unwrap_or_else(|| CephPoolsCommands::Ls(crate::cli::CephNodeTargetArgs::default()))
        {
            CephPoolsCommands::Ls(target) => run_pools_ls(target.node.as_deref(), cfg, out).await,
            CephPoolsCommands::Create(c) => run_pools_create(c, cfg, out).await,
            CephPoolsCommands::Rm(r) => run_pools_rm(r, cfg, out).await,
        },
        CephCommands::Osds(target) => run_osds(target.node.as_deref(), cfg, out).await,
        CephCommands::Monitors(target) => run_monitors(target.node.as_deref(), cfg, out).await,
    }
    .map_err(map_ceph_error)
}

async fn fetch_ceph_status(
    node_arg: Option<&str>,
    cfg: &ResolvedConfig,
) -> Result<(Value, String)> {
    let target_node = resolve_node_filter(cfg, node_arg)?;
    let coord = MultiNodeCoordinator::from_config(cfg);
    match target_node {
        Some(node_name) => {
            let nodes = select_nodes(cfg, Some(node_name))?;
            let client = coord.client_for_node(nodes[0])?;
            let raw = client.get_ceph_status(&nodes[0].name).await?;
            Ok((raw, format!("/nodes/{}/ceph/status", nodes[0].name)))
        }
        None => {
            let raw = run_cluster_op(cfg, |client| async move {
                client.get_cluster_ceph_status().await
            })
            .await?;
            Ok((raw, "/cluster/ceph/status".to_string()))
        }
    }
}

async fn run_ceph_read_op<T, F, Fut>(
    node_arg: Option<&str>,
    cfg: &ResolvedConfig,
    op: F,
) -> Result<(T, NodeConfig)>
where
    F: FnMut(ProxmoxClient, NodeConfig) -> Fut,
    Fut: std::future::Future<Output = Result<T>>,
{
    let target_node = resolve_node_filter(cfg, node_arg)?;
    let coord = MultiNodeCoordinator::from_config(cfg);
    let (val, node_cfg, _, warnings) = coord.run_with_failover(cfg, target_node, op).await?;
    emit_warnings(&warnings);
    Ok((val, node_cfg))
}

fn format_ceph_summary_row(summary: &Value, format: OutputFormat) -> Vec<String> {
    let health_raw = summary
        .get("health")
        .and_then(|v| v.as_str())
        .unwrap_or("-");
    let health = if format == OutputFormat::Table {
        style_status(health_raw)
    } else {
        health_raw.to_string()
    };

    let mons = summary
        .pointer("/monitors/count")
        .and_then(|v| v.as_u64())
        .map(|c| {
            let q = summary
                .pointer("/monitors/quorum")
                .and_then(|v| v.as_array())
                .map(|a| a.len())
                .unwrap_or(0);
            if q > 0 {
                format!("{q}/{c}")
            } else {
                c.to_string()
            }
        })
        .unwrap_or_else(|| "-".to_string());

    let osds = match (
        summary.pointer("/osds/up").and_then(|v| v.as_u64()),
        summary.pointer("/osds/in").and_then(|v| v.as_u64()),
        summary.pointer("/osds/total").and_then(|v| v.as_u64()),
    ) {
        (Some(up), Some(in_cnt), Some(total)) => format!("{up}up/{in_cnt}in/{total}"),
        (_, _, Some(total)) => total.to_string(),
        _ => "-".to_string(),
    };

    let pgs = summary
        .pointer("/placement_groups/total")
        .and_then(|v| v.as_u64())
        .map(|n| n.to_string())
        .unwrap_or_else(|| "-".to_string());

    let usage = match (
        summary
            .pointer("/usage/bytes_used")
            .and_then(|v| v.as_u64()),
        summary
            .pointer("/usage/bytes_total")
            .and_then(|v| v.as_u64()),
        summary
            .pointer("/usage/percent_used")
            .and_then(|v| v.as_f64()),
    ) {
        (Some(u), Some(t), Some(pct)) => {
            format!("{}/{} ({pct:.1}%)", format_bytes(u), format_bytes(t))
        }
        (_, _, Some(pct)) => format!("{pct:.1}%"),
        _ => "-".to_string(),
    };

    let checks_list = summary
        .get("checks")
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|c| c.get("name").and_then(|n| n.as_str()))
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    let omitted = summary
        .get("checks_omitted")
        .and_then(|v| v.as_u64())
        .unwrap_or(0);
    let checks_str = if checks_list.is_empty() && omitted == 0 {
        "-".to_string()
    } else if omitted > 0 {
        format!("{} (+{omitted} more)", checks_list.join(", "))
    } else {
        checks_list.join(", ")
    };

    let source = summary
        .get("source")
        .and_then(|v| v.as_str())
        .unwrap_or("-")
        .to_string();

    vec![health, mons, osds, pgs, usage, checks_str, source]
}

async fn run_health(node: Option<&str>, cfg: &ResolvedConfig, out: &mut dyn Write) -> Result<()> {
    let (raw, source) = fetch_ceph_status(node, cfg).await?;
    let summary = summarize_ceph_status_from(&raw, Some(&source));
    let rows = vec![format_ceph_summary_row(&summary, cfg.output)];
    write_output(
        out,
        cfg.output,
        &["HEALTH", "MONS", "OSDS", "PGS", "USAGE", "CHECKS", "SOURCE"],
        rows,
        &summary,
    )
}

async fn run_status(node: Option<&str>, cfg: &ResolvedConfig, out: &mut dyn Write) -> Result<()> {
    let (raw, source) = fetch_ceph_status(node, cfg).await?;
    let summary = summarize_ceph_status_from(&raw, Some(&source));
    let rows = vec![format_ceph_summary_row(&summary, cfg.output)];
    write_output(
        out,
        cfg.output,
        &["HEALTH", "MONS", "OSDS", "PGS", "USAGE", "CHECKS", "SOURCE"],
        rows,
        &raw,
    )
}

async fn run_pools_ls(node: Option<&str>, cfg: &ResolvedConfig, out: &mut dyn Write) -> Result<()> {
    let (mut pools, _) = run_ceph_read_op(node, cfg, |client, node_cfg| async move {
        client.get_ceph_pools(&node_cfg.name).await
    })
    .await?;
    pools.sort_by(|a, b| a.pool_name.cmp(&b.pool_name));
    let rows: Vec<Vec<String>> = pools
        .iter()
        .map(|p| {
            vec![
                p.node.clone(),
                p.pool_name.clone(),
                p.pool
                    .map(|id| id.to_string())
                    .unwrap_or_else(|| "-".to_string()),
                p.size
                    .map(|s| s.to_string())
                    .unwrap_or_else(|| "-".to_string()),
                p.min_size
                    .map(|s| s.to_string())
                    .unwrap_or_else(|| "-".to_string()),
                p.pg_num
                    .map(|n| n.to_string())
                    .unwrap_or_else(|| "-".to_string()),
                p.bytes_used
                    .map(format_bytes)
                    .unwrap_or_else(|| "-".to_string()),
                p.percent_used
                    .map(|pct| format!("{pct:.1}%"))
                    .unwrap_or_else(|| "-".to_string()),
                opt_text(p.crush_rule_name.as_deref()),
            ]
        })
        .collect();
    write_output(
        out,
        cfg.output,
        &[
            "NODE",
            "NAME",
            "POOL",
            "SIZE",
            "MIN_SIZE",
            "PG_NUM",
            "USED",
            "%USED",
            "CRUSH_RULE",
        ],
        rows,
        &pools,
    )
}

pub(crate) fn build_ceph_pool_create_payload(args: &CephPoolCreateArgs) -> Result<Value> {
    let name = args.name.trim();
    if name.is_empty() {
        return Err(PvectlError::InvalidInput(
            "pool name must not be empty".to_string(),
        ));
    }
    let mut map = Map::new();
    map.insert("name".to_string(), Value::String(name.to_string()));
    if let Some(size) = args.size {
        map.insert("size".to_string(), Value::from(size));
    }
    if let Some(min_size) = args.min_size {
        map.insert("min_size".to_string(), Value::from(min_size));
    }
    if let Some(pg_num) = args.pg_num {
        map.insert("pg_num".to_string(), Value::from(pg_num));
    }
    if let Some(rule) = &args.crush_rule {
        map.insert("crush_rule".to_string(), Value::String(rule.clone()));
    }
    if let Some(app) = &args.application {
        map.insert("application".to_string(), Value::String(app.clone()));
    }
    if let Some(add_storages) = args.add_storages {
        map.insert(
            "add_storages".to_string(),
            Value::from(u8::from(add_storages)),
        );
    }
    insert_extra_json_pairs(&args.extra, &mut map)?;
    Ok(Value::Object(map))
}

async fn run_pools_create(
    args: CephPoolCreateArgs,
    cfg: &ResolvedConfig,
    out: &mut dyn Write,
) -> Result<()> {
    let (node_cfg, client) = resolve_single_node(cfg, None)?;
    let payload = build_ceph_pool_create_payload(&args)?;
    let result = client.create_ceph_pool(&node_cfg.name, &payload).await?;
    let task_status = if args.wait && result.as_str().is_some_and(|s| s.starts_with("UPID:")) {
        let st = client
            .wait_for_upid_value(&node_cfg.name, &result, cfg.timeout_secs)
            .await?;
        Some(st.exitstatus.unwrap_or_else(|| "OK".to_string()))
    } else {
        None
    };

    #[derive(Serialize)]
    struct CephPoolActionResult {
        node: String,
        pool: String,
        action: String,
        result: Value,
        #[serde(skip_serializing_if = "Option::is_none")]
        task_status: Option<String>,
    }

    let res = CephPoolActionResult {
        node: node_cfg.name.clone(),
        pool: args.name.trim().to_string(),
        action: "created".to_string(),
        result,
        task_status: task_status.clone(),
    };
    let status_col = task_status.unwrap_or_else(|| "created".to_string());
    let rows = vec![vec![res.node.clone(), res.pool.clone(), status_col]];
    write_output(out, cfg.output, &["NODE", "POOL", "STATUS"], rows, &res)
}

async fn run_pools_rm(
    args: CephPoolRmArgs,
    cfg: &ResolvedConfig,
    out: &mut dyn Write,
) -> Result<()> {
    if !args.force {
        return Err(PvectlError::InvalidInput(
            "ceph pools rm requires --force/--yes to confirm deletion".to_string(),
        ));
    }
    let name = args.name.trim();
    if name.is_empty() {
        return Err(PvectlError::InvalidInput(
            "pool name must not be empty".to_string(),
        ));
    }
    let (node_cfg, client) = resolve_single_node(cfg, None)?;
    let result = client
        .delete_ceph_pool(&node_cfg.name, name, args.remove_storages)
        .await?;
    let task_status = if args.wait && result.as_str().is_some_and(|s| s.starts_with("UPID:")) {
        let st = client
            .wait_for_upid_value(&node_cfg.name, &result, cfg.timeout_secs)
            .await?;
        Some(st.exitstatus.unwrap_or_else(|| "OK".to_string()))
    } else {
        None
    };

    #[derive(Serialize)]
    struct CephPoolRmResult {
        node: String,
        pool: String,
        remove_storages: bool,
        result: Value,
        #[serde(skip_serializing_if = "Option::is_none")]
        task_status: Option<String>,
    }

    let res = CephPoolRmResult {
        node: node_cfg.name.clone(),
        pool: name.to_string(),
        remove_storages: args.remove_storages,
        result,
        task_status: task_status.clone(),
    };
    let status_col = task_status.unwrap_or_else(|| "deleted".to_string());
    let rows = vec![vec![res.node.clone(), res.pool.clone(), status_col]];
    write_output(out, cfg.output, &["NODE", "POOL", "STATUS"], rows, &res)
}

async fn run_osds(node: Option<&str>, cfg: &ResolvedConfig, out: &mut dyn Write) -> Result<()> {
    let (raw, node_cfg) = run_ceph_read_op(node, cfg, |client, node_cfg| async move {
        client.get_ceph_osds(&node_cfg.name).await
    })
    .await?;
    let mut report = flatten_ceph_osds(&node_cfg.name, &raw)?;
    report.osds.sort_by_key(|o| o.id.unwrap_or(i64::MAX));
    let rows: Vec<Vec<String>> = report
        .osds
        .iter()
        .map(|o| {
            let status_raw = o.status.as_deref().unwrap_or("-");
            let status = if cfg.output == OutputFormat::Table {
                style_status(status_raw)
            } else {
                status_raw.to_string()
            };
            let in_col = match o.in_cluster {
                Some(1) => "in".to_string(),
                Some(0) => "out".to_string(),
                _ => "-".to_string(),
            };
            vec![
                report.node.clone(),
                o.id.map(|id| id.to_string())
                    .unwrap_or_else(|| "-".to_string()),
                opt_text(o.name.as_deref()),
                opt_text(o.host.as_deref()),
                status,
                in_col,
                opt_text(o.device_class.as_deref()),
                o.crush_weight
                    .map(|w| format!("{w:.4}"))
                    .unwrap_or_else(|| "-".to_string()),
                o.percent_used
                    .map(|p| format!("{p:.1}%"))
                    .unwrap_or_else(|| "-".to_string()),
                o.pgs
                    .map(|p| p.to_string())
                    .unwrap_or_else(|| "-".to_string()),
            ]
        })
        .collect();
    write_output(
        out,
        cfg.output,
        &[
            "NODE", "ID", "NAME", "HOST", "STATUS", "IN", "CLASS", "WEIGHT", "%USED", "PGS",
        ],
        rows,
        &report,
    )
}

async fn run_monitors(node: Option<&str>, cfg: &ResolvedConfig, out: &mut dyn Write) -> Result<()> {
    let (mut mons, _) = run_ceph_read_op(node, cfg, |client, node_cfg| async move {
        client.get_ceph_monitors(&node_cfg.name).await
    })
    .await?;
    mons.sort_by(|a, b| a.name.cmp(&b.name));
    let rows: Vec<Vec<String>> = mons
        .iter()
        .map(|m| {
            let state_raw = m.state.as_deref().unwrap_or("-");
            let state = if cfg.output == OutputFormat::Table {
                style_status(state_raw)
            } else {
                state_raw.to_string()
            };
            let quorum = match m.quorum {
                Some(true) => "yes".to_string(),
                Some(false) => "no".to_string(),
                None => "-".to_string(),
            };
            vec![
                m.node.clone(),
                m.name.clone(),
                opt_text(m.host.as_deref()),
                opt_text(m.addr.as_deref()),
                state,
                quorum,
                m.rank
                    .map(|r| r.to_string())
                    .unwrap_or_else(|| "-".to_string()),
            ]
        })
        .collect();
    write_output(
        out,
        cfg.output,
        &["NODE", "NAME", "HOST", "ADDR", "STATE", "QUORUM", "RANK"],
        rows,
        &mons,
    )
}

/// Flatten Proxmox 9 CRUSH tree (`{flags, root}`) or legacy OSD array into [`CephOsdsReport`].
pub fn flatten_ceph_osds(node: &str, v: &Value) -> Result<CephOsdsReport> {
    fn walk(node_val: &Value, out: &mut Vec<CephOsd>) {
        if node_val.get("type").and_then(|t| t.as_str()) == Some("osd") {
            let osd = CephOsd {
                id: node_val.get("id").and_then(|x| x.as_i64()),
                name: node_val
                    .get("name")
                    .and_then(|x| x.as_str())
                    .map(ToString::to_string),
                host: node_val
                    .get("host")
                    .and_then(|x| x.as_str())
                    .map(ToString::to_string),
                status: node_val
                    .get("status")
                    .and_then(|x| x.as_str())
                    .map(ToString::to_string),
                in_cluster: node_val.get("in").and_then(|x| x.as_u64()).map(|n| n as u8),
                device_class: node_val
                    .get("device_class")
                    .and_then(|x| x.as_str())
                    .map(ToString::to_string),
                crush_weight: node_val.get("crush_weight").and_then(|x| x.as_f64()),
                percent_used: node_val.get("percent_used").and_then(|x| x.as_f64()),
                pgs: node_val.get("pgs").and_then(|x| x.as_u64()),
            };
            out.push(osd);
        }
        if let Some(children) = node_val.get("children").and_then(|c| c.as_array()) {
            for c in children {
                walk(c, out);
            }
        }
    }

    match v {
        Value::Object(m) if m.contains_key("root") => {
            let mut osds = Vec::new();
            walk(&m["root"], &mut osds);
            Ok(CephOsdsReport {
                node: node.to_string(),
                flags: m.get("flags").cloned(),
                osds,
            })
        }
        Value::Array(arr) => {
            let osds: Vec<CephOsd> = arr
                .iter()
                .filter_map(|item| serde_json::from_value(item.clone()).ok())
                .collect();
            Ok(CephOsdsReport {
                node: node.to_string(),
                flags: None,
                osds,
            })
        }
        other => {
            let desc = match other {
                Value::Object(_) => "an object without \"root\"",
                Value::Null => "null",
                Value::Bool(_) => "a boolean",
                Value::Number(_) => "a number",
                Value::String(_) => "a string",
                Value::Array(_) => unreachable!(),
            };
            Err(PvectlError::Other(format!(
                "unexpected Ceph OSD response: expected a tree with \"root\" or a list, got {desc}"
            )))
        }
    }
}

fn ceph_severity_rank(severity: Option<&str>) -> u8 {
    match severity {
        Some("HEALTH_ERR") => 0,
        Some("HEALTH_WARN") => 1,
        _ => 2,
    }
}

fn drop_null_fields(v: &mut Value) {
    if let Value::Object(m) = v {
        m.retain(|_, val| !val.is_null());
        m.values_mut().for_each(drop_null_fields);
    }
}

fn clip(s: &str, max_bytes: usize) -> String {
    let encoded = serde_json::to_string(s).unwrap_or_default();
    let e = encoded.as_bytes();
    let mut pos = 1;
    let mut used = 0;
    for (i, c) in s.char_indices() {
        let n = match (e.get(pos), e.get(pos + 1)) {
            (Some(b'\\'), Some(b'u')) => 6,
            (Some(b'\\'), _) => 2,
            _ => c.len_utf8(),
        };
        pos += n;
        used += n;
        if used > max_bytes {
            return format!("{}…", &s[..i]);
        }
    }
    s.to_string()
}

fn clipped_str(v: Option<&Value>, max_bytes: usize) -> Value {
    v.and_then(|val| val.as_str())
        .map_or(Value::Null, |s| json!(clip(s, max_bytes)))
}

fn number_only(v: Option<&Value>) -> Value {
    v.filter(|val| val.is_number())
        .cloned()
        .unwrap_or(Value::Null)
}

fn json_len(v: &Value) -> usize {
    serde_json::to_string(v).map_or(usize::MAX, |t| t.len())
}

fn set_count(out: &mut Value, at: &str, n: usize) {
    if let Some(o) = out.pointer_mut(at) {
        *o = json!(n);
    }
}

fn fill_within_cap(
    out: &mut Value,
    at: &str,
    omitted_at: &str,
    entries: Vec<(String, Value)>,
    max_bytes: usize,
) {
    let total = entries.len();
    let mut kept = 0;
    for (key, v) in entries {
        match out.pointer_mut(at) {
            Some(Value::Array(a)) => a.push(v),
            Some(Value::Object(m)) if !m.contains_key(&key) => {
                m.insert(key.clone(), v);
            }
            Some(Value::Object(_)) => continue,
            _ => return,
        }
        set_count(out, omitted_at, total - kept - 1);
        if json_len(out) > max_bytes {
            match out.pointer_mut(at) {
                Some(Value::Array(a)) => {
                    a.pop();
                }
                Some(Value::Object(m)) => {
                    m.remove(&key);
                }
                _ => {}
            }
            set_count(out, omitted_at, total - kept);
            return;
        }
        kept += 1;
    }
}

fn drop_all(out: &mut Value, at: &str, omitted_at: &str) {
    let n = match out.pointer_mut(at) {
        Some(Value::Array(a)) => std::mem::take(a).len(),
        Some(Value::Object(m)) => std::mem::take(m).len(),
        _ => 0,
    };
    if let Some(o) = out.pointer_mut(omitted_at) {
        *o = json!(o.as_u64().unwrap_or(0) + n as u64);
    }
}

fn shorten(out: &mut Value, at: &str, max_bytes: usize) {
    if let Some(v) = out.pointer_mut(at) {
        if let Some(s) = v.as_str() {
            *v = json!(clip(s, max_bytes));
        }
    }
}

fn ceph_health_fallback(out: &Value) -> Value {
    let num = |at: &str| number_only(out.pointer(at));
    let mut v = json!({
        "health": clipped_str(out.get("health"), CEPH_SHORT_MAX_BYTES),
        "osds": { "total": num("/osds/total"), "up": num("/osds/up"), "in": num("/osds/in") },
        "placement_groups": { "total": num("/placement_groups/total") },
        "usage": {
            "bytes_used": num("/usage/bytes_used"),
            "bytes_total": num("/usage/bytes_total"),
            "percent_used": num("/usage/percent_used"),
        },
        "truncated": true,
    });
    drop_null_fields(&mut v);
    v
}

fn fit_ceph_summary(mut out: Value, max_bytes: usize) -> Value {
    let steps: [fn(&mut Value); 5] = [
        |o| {
            drop_all(
                o,
                "/placement_groups/by_state",
                "/placement_groups/by_state_omitted",
            )
        },
        |o| drop_all(o, "/monitors/quorum", "/monitors/quorum_omitted"),
        |o| drop_all(o, "/checks", "/checks_omitted"),
        |o| shorten(o, "/source", CEPH_SHORT_MAX_BYTES),
        |o| shorten(o, "/health", CEPH_SHORT_MAX_BYTES),
    ];
    for step in steps {
        if json_len(&out) <= max_bytes {
            return out;
        }
        step(&mut out);
    }
    if json_len(&out) <= max_bytes {
        out
    } else {
        ceph_health_fallback(&out)
    }
}

/// Summarize Proxmox's Ceph status within [`CEPH_HEALTH_MAX_BYTES`], preserving source path.
pub fn summarize_ceph_status_from(s: &Value, source: Option<&str>) -> Value {
    summarize_ceph_status_within(s, source, CEPH_HEALTH_MAX_BYTES)
}

/// Summarize Proxmox's Ceph status within an explicit byte cap.
pub fn summarize_ceph_status_within(s: &Value, source: Option<&str>, max_bytes: usize) -> Value {
    let mut checks: Vec<Value> = s
        .pointer("/health/checks")
        .and_then(|c| c.as_object())
        .map(|m| {
            m.iter()
                .map(|(name, c)| {
                    let mut check = json!({
                        "name": clip(name, CEPH_NAME_MAX_BYTES),
                        "severity": clipped_str(c.get("severity"), CEPH_NAME_MAX_BYTES),
                        "summary": clipped_str(
                            c.pointer("/summary/message"),
                            CEPH_CHECK_MESSAGE_MAX_BYTES,
                        ),
                    });
                    drop_null_fields(&mut check);
                    check
                })
                .collect()
        })
        .unwrap_or_default();
    checks.sort_by_key(|c| ceph_severity_rank(c.get("severity").and_then(|v| v.as_str())));

    let quorum: Option<Vec<Value>> = s.get("quorum_names").and_then(|q| q.as_array()).map(|a| {
        a.iter()
            .map(|n| clipped_str(Some(n), CEPH_NAME_MAX_BYTES))
            .filter(|n| !n.is_null())
            .collect()
    });
    let quorum_total = s
        .get("quorum_names")
        .and_then(|q| q.as_array())
        .map(|a| a.len());

    let osdmap = match s.pointer("/osdmap/osdmap") {
        Some(inner) => inner,
        None => s.get("osdmap").unwrap_or(&Value::Null),
    };
    let pgmap = s.get("pgmap").unwrap_or(&Value::Null);
    let states: Option<Vec<(String, Value)>> = pgmap
        .get("pgs_by_state")
        .and_then(|p| p.as_array())
        .map(|a| {
            a.iter()
                .filter_map(|e| {
                    Some((
                        clip(e.get("state_name")?.as_str()?, CEPH_NAME_MAX_BYTES),
                        number_only(e.get("count")),
                    ))
                })
                .collect()
        });
    let used = pgmap.get("bytes_used").and_then(|v| v.as_f64());
    let total = pgmap.get("bytes_total").and_then(|v| v.as_f64());
    let percent = match (used, total) {
        (Some(u), Some(t)) if t > 0.0 => json!((u / t * 1000.0).round() / 10.0),
        _ => Value::Null,
    };

    let mut out = json!({
        "health": clipped_str(s.pointer("/health/status"), CEPH_NAME_MAX_BYTES),
        "checks": [],
        "checks_omitted": checks.len(),
        "monitors": {
            "quorum": quorum.as_ref().map(|_| json!([])),
            "count": quorum_total,
            "quorum_omitted": quorum_total,
        },
        "osds": {
            "total": number_only(osdmap.get("num_osds")),
            "up": number_only(osdmap.get("num_up_osds")),
            "in": number_only(osdmap.get("num_in_osds")),
        },
        "placement_groups": {
            "total": number_only(pgmap.get("num_pgs")),
            "by_state": states.as_ref().map(|_| json!({})),
            "by_state_omitted": states.as_ref().map(|st| st.len()),
        },
        "usage": {
            "bytes_used": number_only(pgmap.get("bytes_used")),
            "bytes_total": number_only(pgmap.get("bytes_total")),
            "percent_used": percent,
        },
        "source": source.map(|p| clip(p, CEPH_SOURCE_MAX_BYTES)),
    });
    drop_null_fields(&mut out);

    if let Some(q) = quorum {
        let names = q.into_iter().map(|n| (String::new(), n)).collect();
        fill_within_cap(
            &mut out,
            "/monitors/quorum",
            "/monitors/quorum_omitted",
            names,
            max_bytes,
        );
    }
    let checks = checks.into_iter().map(|c| (String::new(), c)).collect();
    fill_within_cap(&mut out, "/checks", "/checks_omitted", checks, max_bytes);
    if let Some(st) = states {
        fill_within_cap(
            &mut out,
            "/placement_groups/by_state",
            "/placement_groups/by_state_omitted",
            st,
            max_bytes,
        );
    }
    fit_ceph_summary(out, max_bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_summarize_ceph_status_nested_and_flat_osdmap() {
        let nested = json!({
            "health": {
                "status": "HEALTH_WARN",
                "checks": {
                    "Z_WARN": { "severity": "HEALTH_WARN", "summary": { "message": "minor warn" } },
                    "A_ERR": { "severity": "HEALTH_ERR", "summary": { "message": "critical err" } }
                }
            },
            "quorum_names": ["pve01", "pve02", "pve03"],
            "osdmap": { "osdmap": { "num_osds": 6, "num_up_osds": 5, "num_in_osds": 6 } },
            "pgmap": {
                "num_pgs": 128,
                "bytes_used": 1000,
                "bytes_total": 4000,
                "pgs_by_state": [{ "state_name": "active+clean", "count": 128 }]
            }
        });
        let s = summarize_ceph_status_from(&nested, Some("/cluster/ceph/status"));
        assert!(json_len(&s) <= CEPH_HEALTH_MAX_BYTES);
        assert_eq!(s["health"], "HEALTH_WARN");
        assert_eq!(s["checks"][0]["name"], "A_ERR");
        assert_eq!(s["checks"][1]["name"], "Z_WARN");
        assert_eq!(s["osds"]["up"], 5);
        assert_eq!(s["usage"]["percent_used"], 25.0);

        let flat = json!({
            "health": { "status": "HEALTH_OK" },
            "osdmap": { "num_osds": 3, "num_up_osds": 3, "num_in_osds": 3 },
            "pgmap": { "num_pgs": 64 }
        });
        let s2 = summarize_ceph_status_from(&flat, None);
        assert_eq!(s2["health"], "HEALTH_OK");
        assert_eq!(s2["osds"]["total"], 3);
    }

    #[test]
    fn test_summarize_ceph_status_cap_and_fallback() {
        let mut checks = serde_json::Map::new();
        for i in 0..20 {
            checks.insert(
                format!("CHECK_{i:02}"),
                json!({
                    "severity": "HEALTH_WARN",
                    "summary": { "message": "x".repeat(120) }
                }),
            );
        }
        let large = json!({
            "health": { "status": "HEALTH_WARN", "checks": checks },
            "quorum_names": ["pve01", "pve02", "pve03"],
            "osdmap": { "num_osds": 9, "num_up_osds": 9, "num_in_osds": 9 },
            "pgmap": { "num_pgs": 256, "bytes_used": 500, "bytes_total": 1000 }
        });
        let capped = summarize_ceph_status_from(&large, Some("/cluster/ceph/status"));
        assert!(json_len(&capped) <= CEPH_HEALTH_MAX_BYTES);
        assert!(capped["checks_omitted"].as_u64().unwrap() > 0);

        let tiny =
            summarize_ceph_status_within(&large, Some("/nodes/verylongnode/ceph/status"), 250);
        assert_eq!(tiny["truncated"], true);
        assert_eq!(tiny["health"], "HEALTH_WARN");
    }

    #[test]
    fn test_clip_multibyte_utf8_boundary() {
        let s = "héllo€world";
        let clipped = clip(s, 7);
        assert!(clipped.ends_with('…'));
        assert!(std::str::from_utf8(clipped.as_bytes()).is_ok());
    }

    #[test]
    fn test_flatten_ceph_osds_tree_array_and_invalid() {
        let pve9 = json!({
            "flags": "noout",
            "root": {
                "type": "root",
                "children": [{
                    "type": "host",
                    "children": [{
                        "type": "osd",
                        "id": 0,
                        "name": "osd.0",
                        "host": "pve01",
                        "status": "up",
                        "in": 1,
                        "device_class": "nvme",
                        "crush_weight": 1.8,
                        "percent_used": 12.5,
                        "pgs": 32
                    }]
                }]
            }
        });
        let report = flatten_ceph_osds("pve01", &pve9).unwrap();
        assert_eq!(report.flags, Some(json!("noout")));
        assert_eq!(report.osds.len(), 1);
        assert_eq!(report.osds[0].name.as_deref(), Some("osd.0"));

        let legacy = json!([{ "id": 1, "name": "osd.1", "status": "down", "in": 0 }]);
        let report2 = flatten_ceph_osds("pve01", &legacy).unwrap();
        assert_eq!(report2.osds.len(), 1);
        assert_eq!(report2.osds[0].status.as_deref(), Some("down"));

        assert!(flatten_ceph_osds("pve01", &json!({ "unexpected": true })).is_err());
    }

    #[test]
    fn test_map_ceph_error() {
        let not_installed = PvectlError::Api {
            node: "pve01".to_string(),
            status: 500,
            message: r#"{"message":"binary not installed: /usr/bin/ceph-mon\n","data":null}"#
                .to_string(),
        };
        assert_eq!(
            map_ceph_error(not_installed).to_string(),
            "Ceph is not installed or configured on node 'pve01'"
        );

        let unrelated = PvectlError::Api {
            node: "pve01".to_string(),
            status: 500,
            message: r#"{"data":null,"message":"rados monitor timeout\n"}"#.to_string(),
        };
        assert!(map_ceph_error(unrelated)
            .to_string()
            .contains("Proxmox API error on node 'pve01' (HTTP 500)"));
    }
}
