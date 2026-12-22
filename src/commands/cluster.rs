use std::collections::HashSet;
use std::io::Write;

use chrono::DateTime;
use serde::Serialize;
use serde_json::{Map, Value};

use crate::cli::{
    AllClustersArgs, ClusterArgs, ClusterBackupCreateArgs, ClusterBackupLsArgs,
    ClusterBackupScheduleArgs, ClusterBackupScheduleCommands, ClusterBackupUpdateArgs,
    ClusterCommands, ClusterCreateArgs, ClusterHaAddArgs, ClusterHaArgs, ClusterHaCommands,
    ClusterHaGroupsCommands, ClusterHaRuleAddArgs, ClusterHaRuleUpdateArgs, ClusterHaRulesCommands,
    ClusterHaUpdateArgs, ClusterJoinArgs, ClusterLogArgs, ClusterMappingArgs,
    ClusterMappingCommands, ClusterMappingKind, ClusterMappingSetArgs, ClusterMetricCreateArgs,
    ClusterMetricUpdateArgs, ClusterMetricsArgs, ClusterMetricsCommands, ClusterNotificationsArgs,
    ClusterNotificationsCommands, ClusterOptionsArgs, ClusterOptionsCommands,
    ClusterOptionsSetArgs, ClusterPoolArgs, ClusterPoolCommands, ClusterPoolUpdateArgs,
    ClusterReplicationArgs, ClusterReplicationCommands, ClusterReplicationCreateArgs,
    ClusterReplicationUpdateArgs, ClusterResourcesArgs,
};
use crate::commands::node::{insert_extra_json_pairs, opt_text as opt_str, resolve_single_node};
use crate::commands::{
    emit_warnings, ensure_all_compatible, require_force, resolve_secret_input, run_cluster_list_op,
    run_cluster_op, run_cluster_write_op, run_cluster_write_op_with_client,
};
use crate::config::{OutputFormat, ResolvedConfig};
use crate::error::{PvectlError, Result};
use crate::output::{format_bytes, style_status, write_output};
use crate::pve::client::{is_ha_groups_migrated_error, is_not_implemented_error};
use crate::pve::models::ClusterStatus;
use crate::pve::MultiNodeCoordinator;

/// Dispatch `pvectl cluster` subcommands.
pub async fn run(args: ClusterArgs, cfg: &ResolvedConfig, out: &mut dyn Write) -> Result<()> {
    match args.command {
        ClusterCommands::Status(status_args) => run_status(status_args, cfg, out).await,
        ClusterCommands::Mapping(m_args) => run_mapping(m_args, cfg, out).await,
        ClusterCommands::Log(log_args) => run_log(log_args, cfg, out).await,
        ClusterCommands::BackupSchedule(bs_args) => run_backup_schedule(bs_args, cfg, out).await,
        ClusterCommands::Ha(ha_args) => run_ha(ha_args, cfg, out).await,
        ClusterCommands::Pool(pool_args) => run_pool(pool_args, cfg, out).await,
        ClusterCommands::Replication(rep_args) => run_replication(rep_args, cfg, out).await,
        ClusterCommands::Metrics(m_args) => run_metrics(m_args, cfg, out).await,
        ClusterCommands::Create(c_args) => run_cluster_create(c_args, cfg, out).await,
        ClusterCommands::JoinInfo => run_cluster_join_info(cfg, out).await,
        ClusterCommands::Join(j_args) => run_cluster_join(j_args, cfg, out).await,
        ClusterCommands::Resources(r_args) => run_resources(r_args, cfg, out).await,
        ClusterCommands::Options(o_args) => run_options(o_args, cfg, out).await,
        ClusterCommands::Notifications(n_args) => run_notifications(n_args, cfg, out).await,
    }
}

#[derive(Serialize)]
struct ClusteredStatus {
    cluster: String,
    #[serde(flatten)]
    status: ClusterStatus,
}

fn attach_cluster_to_object(val: Value, label: &str) -> Value {
    match val {
        Value::Object(mut map) => {
            map.insert("cluster".to_string(), Value::String(label.to_string()));
            Value::Object(map)
        }
        other => serde_json::json!({ "cluster": label, "value": other }),
    }
}

fn object_kv_rows(val: &Value, cluster: Option<&str>) -> Vec<Vec<String>> {
    let Some(obj) = val.as_object() else {
        return Vec::new();
    };
    let mut keys: Vec<&String> = obj.keys().collect();
    keys.sort();
    keys.into_iter()
        .map(|k| {
            let v = match &obj[k] {
                Value::Null => "-".to_string(),
                Value::String(s) => s.clone(),
                other => other.to_string(),
            };
            let mut row = vec![k.clone(), v];
            if let Some(c) = cluster {
                row.insert(0, c.to_string());
            }
            row
        })
        .collect()
}

async fn run_status(
    args: AllClustersArgs,
    cfg: &ResolvedConfig,
    out: &mut dyn Write,
) -> Result<()> {
    ensure_all_compatible(args.all, cfg)?;
    let coord = MultiNodeCoordinator::from_config(cfg);
    if !args.all {
        let (status, warnings) = coord
            .get_cluster_status(cfg, cfg.default_node.as_deref())
            .await?;
        emit_warnings(&warnings);
        return render_cluster_status(&status, cfg.output, out);
    }

    let (batches, warnings) = coord
        .fanout_clusters(cfg, |client, _| async move {
            let entries = client.get_cluster_status().await?;
            Ok(ClusterStatus::from_entries(&entries))
        })
        .await?;
    emit_warnings(&warnings);

    let mut statuses: Vec<ClusteredStatus> = batches
        .into_iter()
        .map(|(target, status)| ClusteredStatus {
            cluster: target.label,
            status,
        })
        .collect();
    statuses.sort_by(|a, b| a.cluster.cmp(&b.cluster));

    if cfg.output == OutputFormat::Json {
        serde_json::to_writer_pretty(&mut *out, &statuses)?;
        writeln!(out)?;
        return Ok(());
    }

    let mut rows = Vec::new();
    for entry in &statuses {
        let quorum = if cfg.output == OutputFormat::Table {
            style_status(entry.status.quorum_label())
        } else {
            entry.status.quorum_label().to_string()
        };
        if entry.status.members.is_empty() {
            rows.push(vec![
                entry.cluster.clone(),
                quorum,
                "-".to_string(),
                "-".to_string(),
                "-".to_string(),
                "-".to_string(),
                "-".to_string(),
                "-".to_string(),
            ]);
        } else {
            for m in &entry.status.members {
                let raw_status = if m.online { "online" } else { "offline" };
                let node_status = if cfg.output == OutputFormat::Table {
                    style_status(raw_status)
                } else {
                    raw_status.to_string()
                };
                rows.push(vec![
                    entry.cluster.clone(),
                    quorum.clone(),
                    m.name.clone(),
                    m.nodeid
                        .map(|id| id.to_string())
                        .unwrap_or_else(|| "-".to_string()),
                    node_status,
                    m.votes.to_string(),
                    if m.local { "yes" } else { "no" }.to_string(),
                    m.ip.clone().unwrap_or_else(|| "-".to_string()),
                ]);
            }
        }
    }
    write_output(
        out,
        cfg.output,
        &[
            "CLUSTER", "QUORUM", "NODE", "ID", "STATUS", "VOTES", "LOCAL", "IP",
        ],
        rows,
        &statuses,
    )
}

/// Render cluster quorum and member status in table, plain, or JSON format.
pub fn render_cluster_status(
    status: &ClusterStatus,
    format: OutputFormat,
    out: &mut dyn Write,
) -> Result<()> {
    match format {
        OutputFormat::Json => {
            serde_json::to_writer_pretty(&mut *out, status)?;
            writeln!(out)?;
            Ok(())
        }
        OutputFormat::Plain => {
            let cluster_label = status
                .cluster_name
                .as_deref()
                .unwrap_or("standalone")
                .to_string();
            let quorum = status.quorum_label().to_string();
            let rows: Vec<Vec<String>> = if status.members.is_empty() {
                vec![vec![
                    cluster_label,
                    quorum,
                    "-".to_string(),
                    "-".to_string(),
                    "-".to_string(),
                    "-".to_string(),
                    "-".to_string(),
                    "-".to_string(),
                ]]
            } else {
                status
                    .members
                    .iter()
                    .map(|m| {
                        vec![
                            cluster_label.clone(),
                            quorum.clone(),
                            m.name.clone(),
                            m.nodeid
                                .map(|id| id.to_string())
                                .unwrap_or_else(|| "-".to_string()),
                            if m.online { "online" } else { "offline" }.to_string(),
                            m.votes.to_string(),
                            if m.local { "yes" } else { "no" }.to_string(),
                            m.ip.clone().unwrap_or_else(|| "-".to_string()),
                        ]
                    })
                    .collect()
            };
            write_output(
                out,
                OutputFormat::Plain,
                &[
                    "CLUSTER", "QUORUM", "NODE", "ID", "STATUS", "VOTES", "LOCAL", "IP",
                ],
                rows,
                status,
            )
        }
        OutputFormat::Table => {
            let cluster_label = status.cluster_name.as_deref().unwrap_or("standalone");
            let quorum_styled = style_status(status.quorum_label());
            let version_part = status
                .version
                .map(|v| format!("  Version: {v}"))
                .unwrap_or_default();
            writeln!(
                out,
                "Cluster: {cluster_label}  Quorum: {quorum_styled}  Nodes: {}/{}  Votes: {}/{}{version_part}",
                status.nodes_online, status.nodes_total, status.online_votes, status.total_votes,
            )?;

            let rows: Vec<Vec<String>> = status
                .members
                .iter()
                .map(|m| {
                    let node_status = style_status(if m.online { "online" } else { "offline" });
                    vec![
                        m.name.clone(),
                        m.nodeid
                            .map(|id| id.to_string())
                            .unwrap_or_else(|| "-".to_string()),
                        node_status,
                        m.votes.to_string(),
                        if m.local { "yes" } else { "no" }.to_string(),
                        m.ip.clone().unwrap_or_else(|| "-".to_string()),
                    ]
                })
                .collect();
            write_output(
                out,
                OutputFormat::Table,
                &["NODE", "ID", "STATUS", "VOTES", "LOCAL", "IP"],
                rows,
                status,
            )
        }
    }
}

fn render_cluster_action(
    kind: &str,
    id: &str,
    action: &str,
    detail: Option<&str>,
    format: OutputFormat,
    out: &mut dyn Write,
) -> Result<()> {
    #[derive(Serialize)]
    struct ClusterActionResult {
        resource: String,
        id: String,
        action: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        detail: Option<String>,
    }
    let res = ClusterActionResult {
        resource: kind.to_string(),
        id: id.to_string(),
        action: action.to_string(),
        detail: detail.map(ToString::to_string),
    };
    let rows = vec![vec![
        res.resource.clone(),
        res.id.clone(),
        res.action.clone(),
        detail.unwrap_or("-").to_string(),
    ]];
    write_output(
        out,
        format,
        &["RESOURCE", "ID", "ACTION", "DETAIL"],
        rows,
        &res,
    )
}

async fn run_mapping(
    args: ClusterMappingArgs,
    cfg: &ResolvedConfig,
    out: &mut dyn Write,
) -> Result<()> {
    let (kind, kind_args) = match args.kind {
        ClusterMappingKind::Pci(a) => ("pci", a),
        ClusterMappingKind::Usb(a) => ("usb", a),
    };
    match kind_args
        .command
        .unwrap_or_else(|| ClusterMappingCommands::Ls(AllClustersArgs::default()))
    {
        ClusterMappingCommands::Ls(ls_args) => {
            let all = args.all || kind_args.all || ls_args.all;
            let mut items = run_cluster_list_op(
                all,
                cfg,
                |client| async move { client.get_cluster_mappings(kind).await },
                |m| m.id.clone(),
                |m, label| m.cluster = Some(label),
            )
            .await?;
            items.sort_by(|a, b| a.cluster.cmp(&b.cluster).then_with(|| a.id.cmp(&b.id)));
            let rows: Vec<Vec<String>> = items
                .iter()
                .map(|m| {
                    let mut row = vec![
                        m.id.clone(),
                        opt_str(m.description.as_deref()),
                        if m.map.is_empty() {
                            "-".to_string()
                        } else {
                            m.map.join(" ; ")
                        },
                    ];
                    if all {
                        row.insert(0, opt_str(m.cluster.as_deref()));
                    }
                    row
                })
                .collect();
            let headers: &[&str] = if all {
                &["CLUSTER", "ID", "DESCRIPTION", "MAP"]
            } else {
                &["ID", "DESCRIPTION", "MAP"]
            };
            write_output(out, cfg.output, headers, rows, &items)
        }
        ClusterMappingCommands::Set(set_args) => {
            if args.all || kind_args.all {
                return Err(PvectlError::InvalidInput(format!(
                    "--all is only supported for `cluster mapping {kind} ls`"
                )));
            }
            let id = set_args.id.trim();
            if id.is_empty() {
                return Err(PvectlError::InvalidInput(
                    "mapping id must not be empty".to_string(),
                ));
            }
            let payload_map = build_mapping_map(&set_args)?;
            let (existing, _, client) =
                run_cluster_write_op_with_client(cfg, |client, _| async move {
                    client.get_cluster_mappings(kind).await
                })
                .await?;
            let action = if existing.iter().any(|m| m.id == id) {
                client
                    .update_cluster_mapping(kind, id, &Value::Object(payload_map))
                    .await?;
                "updated"
            } else {
                let mut create_map = payload_map;
                create_map.insert("id".to_string(), Value::String(id.to_string()));
                client
                    .create_cluster_mapping(kind, &Value::Object(create_map))
                    .await?;
                "created"
            };
            let maps_joined = set_args.map.join(" ; ");
            render_cluster_action(
                &format!("mapping/{kind}"),
                id,
                action,
                Some(&maps_joined),
                cfg.output,
                out,
            )
        }
        ClusterMappingCommands::Rm { id, force } => {
            if args.all || kind_args.all {
                return Err(PvectlError::InvalidInput(format!(
                    "--all is only supported for `cluster mapping {kind} ls`"
                )));
            }
            let trimmed = id.trim();
            if trimmed.is_empty() {
                return Err(PvectlError::InvalidInput(
                    "mapping id must not be empty".to_string(),
                ));
            }
            require_force(force, "cluster mapping rm")?;
            let id_owned = trimmed.to_string();
            run_cluster_write_op(cfg, |client| {
                let id_owned = id_owned.clone();
                async move { client.delete_cluster_mapping(kind, &id_owned).await }
            })
            .await?;
            render_cluster_action(
                &format!("mapping/{kind}"),
                trimmed,
                "deleted",
                None,
                cfg.output,
                out,
            )
        }
    }
}

pub(crate) fn build_mapping_map(args: &ClusterMappingSetArgs) -> Result<Map<String, Value>> {
    let mut map = Map::new();
    map.insert(
        "map".to_string(),
        Value::Array(args.map.iter().cloned().map(Value::String).collect()),
    );
    if let Some(desc) = &args.description {
        map.insert("description".to_string(), Value::String(desc.clone()));
    }
    insert_extra_json_pairs(&args.extra, &mut map)?;
    Ok(map)
}

async fn run_log(args: ClusterLogArgs, cfg: &ResolvedConfig, out: &mut dyn Write) -> Result<()> {
    ensure_all_compatible(args.all, cfg)?;
    let limit = args.limit;
    let entries = if args.all {
        let coord = MultiNodeCoordinator::from_config(cfg);
        let (batches, warnings) = coord
            .fanout_clusters(cfg, |client, _| async move {
                client.get_cluster_log(Some(limit)).await
            })
            .await?;
        emit_warnings(&warnings);
        let mut seen = HashSet::new();
        let mut merged = Vec::new();
        for (target, batch) in batches {
            for mut entry in batch {
                let key = (
                    entry.time,
                    entry.node.clone(),
                    entry.pid,
                    entry.tag.clone(),
                    entry.msg.clone(),
                );
                if seen.insert(key) {
                    entry.cluster = Some(target.label.clone());
                    merged.push(entry);
                }
            }
        }
        merged.sort_by(|a, b| {
            b.time
                .cmp(&a.time)
                .then_with(|| a.node.cmp(&b.node))
                .then_with(|| a.id.cmp(&b.id))
        });
        merged.truncate(limit);
        merged
    } else {
        run_cluster_op(cfg, |client| async move {
            client.get_cluster_log(Some(limit)).await
        })
        .await?
    };

    let rows: Vec<Vec<String>> = entries
        .iter()
        .map(|e| {
            let time_str = e
                .time
                .and_then(|t| DateTime::from_timestamp(t, 0))
                .map(|dt| dt.format("%Y-%m-%d %H:%M:%S").to_string())
                .unwrap_or_else(|| "-".to_string());
            let mut row = vec![
                time_str,
                opt_str(e.node.as_deref()),
                opt_str(e.user.as_deref()),
                opt_str(e.tag.as_deref()),
                e.pri
                    .map(|p| p.to_string())
                    .unwrap_or_else(|| "-".to_string()),
                opt_str(e.msg.as_deref()),
            ];
            if args.all {
                row.insert(0, opt_str(e.cluster.as_deref()));
            }
            row
        })
        .collect();
    let headers: &[&str] = if args.all {
        &["CLUSTER", "TIME", "NODE", "USER", "TAG", "PRI", "MESSAGE"]
    } else {
        &["TIME", "NODE", "USER", "TAG", "PRI", "MESSAGE"]
    };
    write_output(out, cfg.output, headers, rows, &entries)
}

pub(crate) fn build_backup_create_payload(args: &ClusterBackupCreateArgs) -> Result<Value> {
    let mut map = Map::new();
    map.insert("schedule".to_string(), Value::String(args.schedule.clone()));
    map.insert("storage".to_string(), Value::String(args.storage.clone()));
    if let Some(vmid) = &args.vmid {
        map.insert("vmid".to_string(), Value::String(vmid.clone()));
    }
    if args.all {
        map.insert("all".to_string(), Value::from(1));
    }
    if let Some(node) = &args.target_node {
        map.insert("node".to_string(), Value::String(node.clone()));
    }
    if let Some(mode) = &args.mode {
        map.insert("mode".to_string(), Value::String(mode.clone()));
    }
    if let Some(compress) = &args.compress {
        map.insert("compress".to_string(), Value::String(compress.clone()));
    }
    if let Some(enabled) = args.enabled {
        map.insert("enabled".to_string(), Value::from(u8::from(enabled)));
    }
    if let Some(comment) = &args.comment {
        map.insert("comment".to_string(), Value::String(comment.clone()));
    }
    insert_extra_json_pairs(&args.extra, &mut map)?;
    Ok(Value::Object(map))
}

pub(crate) fn build_backup_update_payload(args: &ClusterBackupUpdateArgs) -> Result<Value> {
    let mut map = Map::new();
    if let Some(s) = &args.schedule {
        map.insert("schedule".to_string(), Value::String(s.clone()));
    }
    if let Some(s) = &args.storage {
        map.insert("storage".to_string(), Value::String(s.clone()));
    }
    if let Some(v) = &args.vmid {
        map.insert("vmid".to_string(), Value::String(v.clone()));
    }
    if let Some(all) = args.all {
        map.insert("all".to_string(), Value::from(u8::from(all)));
    }
    if let Some(n) = &args.target_node {
        map.insert("node".to_string(), Value::String(n.clone()));
    }
    if let Some(m) = &args.mode {
        map.insert("mode".to_string(), Value::String(m.clone()));
    }
    if let Some(c) = &args.compress {
        map.insert("compress".to_string(), Value::String(c.clone()));
    }
    if let Some(e) = args.enabled {
        map.insert("enabled".to_string(), Value::from(u8::from(e)));
    }
    if let Some(c) = &args.comment {
        map.insert("comment".to_string(), Value::String(c.clone()));
    }
    if let Some(d) = &args.delete {
        map.insert("delete".to_string(), Value::String(d.clone()));
    }
    insert_extra_json_pairs(&args.extra, &mut map)?;
    if map.is_empty() {
        return Err(PvectlError::InvalidInput(
            "cluster backup-schedule update requires at least one field".to_string(),
        ));
    }
    Ok(Value::Object(map))
}

async fn run_backup_schedule(
    args: ClusterBackupScheduleArgs,
    cfg: &ResolvedConfig,
    out: &mut dyn Write,
) -> Result<()> {
    match args
        .command
        .unwrap_or_else(|| ClusterBackupScheduleCommands::Ls(ClusterBackupLsArgs::default()))
    {
        ClusterBackupScheduleCommands::Ls(ls_args) => {
            let all = args.all || ls_args.all;
            ensure_all_compatible(all, cfg)?;
            let items = if all {
                let coord = MultiNodeCoordinator::from_config(cfg);
                let (batches, warnings) = coord
                    .fanout_clusters(cfg, |client, _| async move {
                        client.get_backup_schedules().await
                    })
                    .await?;
                emit_warnings(&warnings);
                let mut seen = HashSet::new();
                let mut merged = Vec::new();
                for (target, batch) in batches {
                    for mut item in batch {
                        if seen.insert((target.key.clone(), item.id.clone())) {
                            item.cluster = Some(target.label.clone());
                            merged.push(item);
                        }
                    }
                }
                merged.sort_by(|a, b| a.cluster.cmp(&b.cluster).then_with(|| a.id.cmp(&b.id)));
                merged
            } else {
                let mut items =
                    run_cluster_op(
                        cfg,
                        |client| async move { client.get_backup_schedules().await },
                    )
                    .await?;
                items.sort_by(|a, b| a.id.cmp(&b.id));
                items
            };
            let rows: Vec<Vec<String>> = items
                .iter()
                .map(|b| {
                    let target = if b.all == Some(1) {
                        "all".to_string()
                    } else {
                        opt_str(b.vmid.as_deref())
                    };
                    let enabled = match b.enabled {
                        Some(0) => "disabled",
                        Some(1) => "enabled",
                        _ => "-",
                    };
                    let enabled_cell = if cfg.output == OutputFormat::Table && enabled != "-" {
                        style_status(enabled)
                    } else {
                        enabled.to_string()
                    };
                    let mut row = vec![
                        b.id.clone(),
                        opt_str(b.schedule.as_deref()),
                        opt_str(b.storage.as_deref()),
                        opt_str(b.node.as_deref()),
                        target,
                        opt_str(b.mode.as_deref()),
                        enabled_cell,
                        opt_str(b.comment.as_deref()),
                    ];
                    if all {
                        row.insert(0, opt_str(b.cluster.as_deref()));
                    }
                    row
                })
                .collect();
            let headers: &[&str] = if all {
                &[
                    "CLUSTER", "ID", "SCHEDULE", "STORAGE", "NODE", "TARGET", "MODE", "ENABLED",
                    "COMMENT",
                ]
            } else {
                &[
                    "ID", "SCHEDULE", "STORAGE", "NODE", "TARGET", "MODE", "ENABLED", "COMMENT",
                ]
            };
            write_output(out, cfg.output, headers, rows, &items)
        }
        ClusterBackupScheduleCommands::Create(create_args) => {
            if args.all {
                return Err(PvectlError::InvalidInput(
                    "--all is only supported for `cluster backup-schedule ls`".to_string(),
                ));
            }
            let payload = build_backup_create_payload(&create_args)?;
            let created = run_cluster_write_op(cfg, |client| {
                let payload = payload.clone();
                async move { client.create_backup_schedule(&payload).await }
            })
            .await?;
            let id = created
                .get("id")
                .and_then(|v| v.as_str())
                .unwrap_or(&create_args.schedule);
            render_cluster_action(
                "backup-schedule",
                id,
                "created",
                Some(&create_args.storage),
                cfg.output,
                out,
            )
        }
        ClusterBackupScheduleCommands::Update(update_args) => {
            if args.all {
                return Err(PvectlError::InvalidInput(
                    "--all is only supported for `cluster backup-schedule ls`".to_string(),
                ));
            }
            let payload = build_backup_update_payload(&update_args)?;
            let id_owned = update_args.id.trim().to_string();
            run_cluster_write_op(cfg, |client| {
                let id_owned = id_owned.clone();
                let payload = payload.clone();
                async move { client.update_backup_schedule(&id_owned, &payload).await }
            })
            .await?;
            render_cluster_action(
                "backup-schedule",
                update_args.id.trim(),
                "updated",
                None,
                cfg.output,
                out,
            )
        }
        ClusterBackupScheduleCommands::Rm { id, force } => {
            if args.all {
                return Err(PvectlError::InvalidInput(
                    "--all is only supported for `cluster backup-schedule ls`".to_string(),
                ));
            }
            let trimmed = id.trim();
            if trimmed.is_empty() {
                return Err(PvectlError::InvalidInput(
                    "backup schedule id must not be empty".to_string(),
                ));
            }
            require_force(force, "cluster backup-schedule rm")?;
            let id_owned = trimmed.to_string();
            run_cluster_write_op(cfg, |client| {
                let id_owned = id_owned.clone();
                async move { client.delete_backup_schedule(&id_owned).await }
            })
            .await?;
            render_cluster_action("backup-schedule", trimmed, "deleted", None, cfg.output, out)
        }
    }
}

pub(crate) fn build_ha_add_payload(args: &ClusterHaAddArgs) -> Result<Value> {
    let sid = args.sid.trim();
    if sid.is_empty() {
        return Err(PvectlError::InvalidInput(
            "HA resource SID must not be empty".to_string(),
        ));
    }
    let mut map = Map::new();
    map.insert("sid".to_string(), Value::String(sid.to_string()));
    if let Some(s) = &args.state {
        map.insert("state".to_string(), Value::String(s.clone()));
    }
    if let Some(g) = &args.group {
        map.insert("group".to_string(), Value::String(g.clone()));
    }
    if let Some(r) = args.max_restart {
        map.insert("max_restart".to_string(), Value::from(r));
    }
    if let Some(r) = args.max_relocate {
        map.insert("max_relocate".to_string(), Value::from(r));
    }
    if let Some(c) = &args.comment {
        map.insert("comment".to_string(), Value::String(c.clone()));
    }
    insert_extra_json_pairs(&args.extra, &mut map)?;
    Ok(Value::Object(map))
}

pub(crate) fn build_ha_update_payload(args: &ClusterHaUpdateArgs) -> Result<Value> {
    let mut map = Map::new();
    if let Some(s) = &args.state {
        map.insert("state".to_string(), Value::String(s.clone()));
    }
    if let Some(g) = &args.group {
        map.insert("group".to_string(), Value::String(g.clone()));
    }
    if let Some(r) = args.max_restart {
        map.insert("max_restart".to_string(), Value::from(r));
    }
    if let Some(r) = args.max_relocate {
        map.insert("max_relocate".to_string(), Value::from(r));
    }
    if let Some(c) = &args.comment {
        map.insert("comment".to_string(), Value::String(c.clone()));
    }
    if let Some(d) = &args.delete {
        map.insert("delete".to_string(), Value::String(d.clone()));
    }
    insert_extra_json_pairs(&args.extra, &mut map)?;
    if map.is_empty() {
        return Err(PvectlError::InvalidInput(
            "cluster ha update requires at least one field".to_string(),
        ));
    }
    Ok(Value::Object(map))
}

fn map_ha_rules_error(err: PvectlError) -> PvectlError {
    if is_not_implemented_error(&err) {
        if let PvectlError::Api { node, .. } = &err {
            return PvectlError::Other(format!(
                "HA rules are not supported on node '{node}' (requires Proxmox VE 9+); use `pvectl cluster ha groups` instead"
            ));
        }
    }
    err
}

fn normalize_ha_rule_type(raw: &str) -> Result<&'static str> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "node-affinity" => Ok("node-affinity"),
        "resource-affinity" => Ok("resource-affinity"),
        _ => Err(PvectlError::InvalidInput(format!(
            "invalid HA rule type '{raw}': expected 'node-affinity' or 'resource-affinity'"
        ))),
    }
}

fn normalize_ha_rule_affinity(raw: &str) -> Result<&'static str> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "positive" => Ok("positive"),
        "negative" => Ok("negative"),
        _ => Err(PvectlError::InvalidInput(format!(
            "invalid HA rule affinity '{raw}': expected 'positive' or 'negative'"
        ))),
    }
}

pub(crate) fn build_ha_rule_add_payload(args: &ClusterHaRuleAddArgs) -> Result<Value> {
    let rule = args.rule.trim();
    if rule.is_empty() {
        return Err(PvectlError::InvalidInput(
            "HA rule name must not be empty".to_string(),
        ));
    }
    let rule_type = normalize_ha_rule_type(&args.rule_type)?;
    let resources = args.resources.trim();
    if resources.is_empty() {
        return Err(PvectlError::InvalidInput(
            "HA rule --resources must not be empty".to_string(),
        ));
    }
    let mut map = Map::new();
    map.insert("rule".to_string(), Value::String(rule.to_string()));
    map.insert("type".to_string(), Value::String(rule_type.to_string()));
    map.insert(
        "resources".to_string(),
        Value::String(resources.to_string()),
    );
    if let Some(n) = &args.nodes {
        let trimmed = n.trim();
        if trimmed.is_empty() {
            return Err(PvectlError::InvalidInput(
                "HA rule --nodes must not be empty".to_string(),
            ));
        }
        map.insert("nodes".to_string(), Value::String(trimmed.to_string()));
    }
    if let Some(a) = &args.affinity {
        let norm = normalize_ha_rule_affinity(a)?;
        map.insert("affinity".to_string(), Value::String(norm.to_string()));
    }
    if let Some(s) = args.strict {
        map.insert("strict".to_string(), Value::from(u8::from(s)));
    }
    if let Some(d) = args.disable {
        map.insert("disable".to_string(), Value::from(u8::from(d)));
    }
    if let Some(c) = &args.comment {
        map.insert("comment".to_string(), Value::String(c.clone()));
    }
    insert_extra_json_pairs(&args.extra, &mut map)?;
    if rule_type == "node-affinity" && !map.contains_key("nodes") {
        return Err(PvectlError::InvalidInput(
            "node-affinity HA rule requires --nodes (e.g. 'pve01:2,pve02:1')".to_string(),
        ));
    }
    if rule_type == "resource-affinity" && !map.contains_key("affinity") {
        return Err(PvectlError::InvalidInput(
            "resource-affinity HA rule requires --affinity positive|negative".to_string(),
        ));
    }
    Ok(Value::Object(map))
}

pub(crate) fn build_ha_rule_update_payload(args: &ClusterHaRuleUpdateArgs) -> Result<Value> {
    if args.rule.trim().is_empty() {
        return Err(PvectlError::InvalidInput(
            "HA rule name must not be empty".to_string(),
        ));
    }
    let rule_type = normalize_ha_rule_type(&args.rule_type)?;
    let mut map = Map::new();
    map.insert("type".to_string(), Value::String(rule_type.to_string()));
    if let Some(r) = &args.resources {
        let trimmed = r.trim();
        if trimmed.is_empty() {
            return Err(PvectlError::InvalidInput(
                "HA rule --resources must not be empty".to_string(),
            ));
        }
        map.insert("resources".to_string(), Value::String(trimmed.to_string()));
    }
    if let Some(n) = &args.nodes {
        let trimmed = n.trim();
        if trimmed.is_empty() {
            return Err(PvectlError::InvalidInput(
                "HA rule --nodes must not be empty".to_string(),
            ));
        }
        map.insert("nodes".to_string(), Value::String(trimmed.to_string()));
    }
    if let Some(a) = &args.affinity {
        let norm = normalize_ha_rule_affinity(a)?;
        map.insert("affinity".to_string(), Value::String(norm.to_string()));
    }
    if let Some(s) = args.strict {
        map.insert("strict".to_string(), Value::from(u8::from(s)));
    }
    if let Some(d) = args.disable {
        map.insert("disable".to_string(), Value::from(u8::from(d)));
    }
    if let Some(c) = &args.comment {
        map.insert("comment".to_string(), Value::String(c.clone()));
    }
    if let Some(del) = &args.delete {
        let trimmed = del.trim();
        if trimmed.is_empty() {
            return Err(PvectlError::InvalidInput(
                "HA rule --delete must not be empty".to_string(),
            ));
        }
        map.insert("delete".to_string(), Value::String(trimmed.to_string()));
    }
    insert_extra_json_pairs(&args.extra, &mut map)?;
    if map.len() <= 1 {
        return Err(PvectlError::InvalidInput(
            "cluster ha rules update requires at least one field to update".to_string(),
        ));
    }
    Ok(Value::Object(map))
}

async fn run_ha(args: ClusterHaArgs, cfg: &ResolvedConfig, out: &mut dyn Write) -> Result<()> {
    match args
        .command
        .unwrap_or_else(|| ClusterHaCommands::Ls(AllClustersArgs::default()))
    {
        ClusterHaCommands::Ls(ls_args) => {
            let all = args.all || ls_args.all;
            let mut items = run_cluster_list_op(
                all,
                cfg,
                |client| async move { client.get_ha_resources().await },
                |r| r.sid.clone(),
                |r, label| r.cluster = Some(label),
            )
            .await?;
            items.sort_by(|a, b| a.cluster.cmp(&b.cluster).then_with(|| a.sid.cmp(&b.sid)));
            let rows: Vec<Vec<String>> = items
                .iter()
                .map(|r| {
                    let st = opt_str(r.state.as_deref());
                    let st_cell = if cfg.output == OutputFormat::Table && st != "-" {
                        style_status(&st)
                    } else {
                        st
                    };
                    let mut row = vec![
                        r.sid.clone(),
                        opt_str(r.resource_type.as_deref()),
                        st_cell,
                        opt_str(r.group.as_deref()),
                        r.max_restart
                            .map(|v| v.to_string())
                            .unwrap_or_else(|| "-".to_string()),
                        r.max_relocate
                            .map(|v| v.to_string())
                            .unwrap_or_else(|| "-".to_string()),
                        opt_str(r.comment.as_deref()),
                    ];
                    if all {
                        row.insert(0, opt_str(r.cluster.as_deref()));
                    }
                    row
                })
                .collect();
            let headers: &[&str] = if all {
                &[
                    "CLUSTER",
                    "SID",
                    "TYPE",
                    "STATE",
                    "GROUP",
                    "MAX_RESTART",
                    "MAX_RELOCATE",
                    "COMMENT",
                ]
            } else {
                &[
                    "SID",
                    "TYPE",
                    "STATE",
                    "GROUP",
                    "MAX_RESTART",
                    "MAX_RELOCATE",
                    "COMMENT",
                ]
            };
            write_output(out, cfg.output, headers, rows, &items)
        }
        ClusterHaCommands::Groups(g_args) => {
            let ls_all = match g_args
                .command
                .unwrap_or_else(|| ClusterHaGroupsCommands::Ls(AllClustersArgs::default()))
            {
                ClusterHaGroupsCommands::Ls(ls_args) => ls_args.all,
            };
            let all = args.all || g_args.all || ls_all;
            let mut groups = run_cluster_list_op(
                all,
                cfg,
                |client| async move {
                    client.get_ha_groups().await.map_err(|err| {
                        if is_ha_groups_migrated_error(&err) {
                            if let PvectlError::Api { node, .. } = &err {
                                return PvectlError::Other(format!(
                                    "HA groups on node '{node}' have been migrated to HA rules (Proxmox VE 9+); use `pvectl cluster ha rules` instead"
                                ));
                            }
                        }
                        err
                    })
                },
                |g| g.group.clone(),
                |g, label| g.cluster = Some(label),
            )
            .await?;
            groups.sort_by(|a, b| {
                a.cluster
                    .cmp(&b.cluster)
                    .then_with(|| a.group.cmp(&b.group))
            });
            let rows: Vec<Vec<String>> = groups
                .iter()
                .map(|g| {
                    let mut row = vec![
                        g.group.clone(),
                        opt_str(g.nodes.as_deref()),
                        g.restricted
                            .map(|v| if v == 1 { "yes" } else { "no" }.to_string())
                            .unwrap_or_else(|| "-".to_string()),
                        g.nofailback
                            .map(|v| if v == 1 { "yes" } else { "no" }.to_string())
                            .unwrap_or_else(|| "-".to_string()),
                        opt_str(g.comment.as_deref()),
                    ];
                    if all {
                        row.insert(0, opt_str(g.cluster.as_deref()));
                    }
                    row
                })
                .collect();
            let headers: &[&str] = if all {
                &[
                    "CLUSTER",
                    "GROUP",
                    "NODES",
                    "RESTRICTED",
                    "NOFAILBACK",
                    "COMMENT",
                ]
            } else {
                &["GROUP", "NODES", "RESTRICTED", "NOFAILBACK", "COMMENT"]
            };
            write_output(out, cfg.output, headers, rows, &groups)
        }
        ClusterHaCommands::Rules(r_args) => {
            match r_args
                .command
                .unwrap_or_else(|| ClusterHaRulesCommands::Ls(AllClustersArgs::default()))
            {
                ClusterHaRulesCommands::Ls(ls_args) => {
                    let all = args.all || r_args.all || ls_args.all;
                    let mut rules =
                        run_cluster_list_op(
                            all,
                            cfg,
                            |client| async move {
                                client.get_ha_rules().await.map_err(map_ha_rules_error)
                            },
                            |r| r.rule.clone(),
                            |r, label| r.cluster = Some(label),
                        )
                        .await?;
                    rules.sort_by(|a, b| {
                        a.cluster.cmp(&b.cluster).then_with(|| a.rule.cmp(&b.rule))
                    });
                    let rows: Vec<Vec<String>> = rules
                        .iter()
                        .map(|r| {
                            let mut row = vec![
                                r.rule.clone(),
                                opt_str(r.rule_type.as_deref()),
                                opt_str(r.resources.as_deref()),
                                opt_str(r.nodes.as_deref()),
                                opt_str(r.affinity.as_deref()),
                                r.strict
                                    .map(|v| if v { "yes" } else { "no" }.to_string())
                                    .unwrap_or_else(|| "-".to_string()),
                                r.disable
                                    .map(|v| if v { "yes" } else { "no" }.to_string())
                                    .unwrap_or_else(|| "-".to_string()),
                                opt_str(r.comment.as_deref()),
                            ];
                            if all {
                                row.insert(0, opt_str(r.cluster.as_deref()));
                            }
                            row
                        })
                        .collect();
                    let headers: &[&str] = if all {
                        &[
                            "CLUSTER",
                            "RULE",
                            "TYPE",
                            "RESOURCES",
                            "NODES",
                            "AFFINITY",
                            "STRICT",
                            "DISABLED",
                            "COMMENT",
                        ]
                    } else {
                        &[
                            "RULE",
                            "TYPE",
                            "RESOURCES",
                            "NODES",
                            "AFFINITY",
                            "STRICT",
                            "DISABLED",
                            "COMMENT",
                        ]
                    };
                    write_output(out, cfg.output, headers, rows, &rules)
                }
                ClusterHaRulesCommands::Add(add_args) => {
                    if args.all || r_args.all {
                        return Err(PvectlError::InvalidInput(
                            "--all is only supported for listing HA rules".to_string(),
                        ));
                    }
                    let payload = build_ha_rule_add_payload(&add_args)?;
                    let rule_type = normalize_ha_rule_type(&add_args.rule_type)?;
                    run_cluster_write_op(cfg, |client| {
                        let payload = payload.clone();
                        async move {
                            client
                                .add_ha_rule(&payload)
                                .await
                                .map_err(map_ha_rules_error)
                        }
                    })
                    .await?;
                    render_cluster_action(
                        "ha-rule",
                        add_args.rule.trim(),
                        "added",
                        Some(rule_type),
                        cfg.output,
                        out,
                    )
                }
                ClusterHaRulesCommands::Update(update_args) => {
                    if args.all || r_args.all {
                        return Err(PvectlError::InvalidInput(
                            "--all is only supported for listing HA rules".to_string(),
                        ));
                    }
                    let payload = build_ha_rule_update_payload(&update_args)?;
                    let rule_type = normalize_ha_rule_type(&update_args.rule_type)?;
                    let rule_owned = update_args.rule.trim().to_string();
                    run_cluster_write_op(cfg, |client| {
                        let rule_owned = rule_owned.clone();
                        let payload = payload.clone();
                        async move {
                            client
                                .update_ha_rule(&rule_owned, &payload)
                                .await
                                .map_err(map_ha_rules_error)
                        }
                    })
                    .await?;
                    render_cluster_action(
                        "ha-rule",
                        update_args.rule.trim(),
                        "updated",
                        Some(rule_type),
                        cfg.output,
                        out,
                    )
                }
                ClusterHaRulesCommands::Rm { rule, force } => {
                    if args.all || r_args.all {
                        return Err(PvectlError::InvalidInput(
                            "--all is only supported for listing HA rules".to_string(),
                        ));
                    }
                    let trimmed = rule.trim();
                    if trimmed.is_empty() {
                        return Err(PvectlError::InvalidInput(
                            "HA rule name must not be empty".to_string(),
                        ));
                    }
                    require_force(force, "cluster ha rules rm")?;
                    let rule_owned = trimmed.to_string();
                    run_cluster_write_op(cfg, |client| {
                        let rule_owned = rule_owned.clone();
                        async move {
                            client
                                .delete_ha_rule(&rule_owned)
                                .await
                                .map_err(map_ha_rules_error)
                        }
                    })
                    .await?;
                    render_cluster_action("ha-rule", trimmed, "deleted", None, cfg.output, out)
                }
            }
        }
        ClusterHaCommands::Add(add_args) => {
            if args.all {
                return Err(PvectlError::InvalidInput(
                    "--all is only supported for `cluster ha ls`, `cluster ha groups`, and `cluster ha rules`"
                        .to_string(),
                ));
            }
            let payload = build_ha_add_payload(&add_args)?;
            run_cluster_write_op(cfg, |client| {
                let payload = payload.clone();
                async move { client.add_ha_resource(&payload).await }
            })
            .await?;
            render_cluster_action(
                "ha",
                add_args.sid.trim(),
                "added",
                add_args.state.as_deref(),
                cfg.output,
                out,
            )
        }
        ClusterHaCommands::Update(update_args) => {
            if args.all {
                return Err(PvectlError::InvalidInput(
                    "--all is only supported for `cluster ha ls`, `cluster ha groups`, and `cluster ha rules`"
                        .to_string(),
                ));
            }
            let payload = build_ha_update_payload(&update_args)?;
            let sid_owned = update_args.sid.trim().to_string();
            run_cluster_write_op(cfg, |client| {
                let sid_owned = sid_owned.clone();
                let payload = payload.clone();
                async move { client.update_ha_resource(&sid_owned, &payload).await }
            })
            .await?;
            render_cluster_action(
                "ha",
                update_args.sid.trim(),
                "updated",
                update_args.state.as_deref(),
                cfg.output,
                out,
            )
        }
        ClusterHaCommands::Rm { sid, force } => {
            if args.all {
                return Err(PvectlError::InvalidInput(
                    "--all is only supported for `cluster ha ls`, `cluster ha groups`, and `cluster ha rules`"
                        .to_string(),
                ));
            }
            let trimmed = sid.trim();
            if trimmed.is_empty() {
                return Err(PvectlError::InvalidInput(
                    "HA resource SID must not be empty".to_string(),
                ));
            }
            require_force(force, "cluster ha rm")?;
            let sid_owned = trimmed.to_string();
            run_cluster_write_op(cfg, |client| {
                let sid_owned = sid_owned.clone();
                async move { client.delete_ha_resource(&sid_owned).await }
            })
            .await?;
            render_cluster_action("ha", trimmed, "deleted", None, cfg.output, out)
        }
    }
}

pub(crate) fn build_pool_update_payload(args: &ClusterPoolUpdateArgs) -> Result<Value> {
    let mut map = Map::new();
    if let Some(c) = &args.comment {
        map.insert("comment".to_string(), Value::String(c.clone()));
    }
    if let Some(v) = &args.vms {
        map.insert("vms".to_string(), Value::String(v.clone()));
    }
    if let Some(s) = &args.storage {
        map.insert("storage".to_string(), Value::String(s.clone()));
    }
    if args.delete {
        map.insert("delete".to_string(), Value::from(1));
    }
    if args.allow_move {
        map.insert("allow-move".to_string(), Value::from(1));
    }
    if map.is_empty() {
        return Err(PvectlError::InvalidInput(
            "cluster pool update requires at least one field".to_string(),
        ));
    }
    Ok(Value::Object(map))
}

async fn run_pool(args: ClusterPoolArgs, cfg: &ResolvedConfig, out: &mut dyn Write) -> Result<()> {
    match args
        .command
        .unwrap_or_else(|| ClusterPoolCommands::Ls(AllClustersArgs::default()))
    {
        ClusterPoolCommands::Ls(ls_args) => {
            let all = args.all || ls_args.all;
            let mut pools = run_cluster_list_op(
                all,
                cfg,
                |client| async move { client.get_pools().await },
                |p| p.poolid.clone(),
                |p, label| p.cluster = Some(label),
            )
            .await?;
            pools.sort_by(|a, b| {
                a.cluster
                    .cmp(&b.cluster)
                    .then_with(|| a.poolid.cmp(&b.poolid))
            });
            let rows: Vec<Vec<String>> = pools
                .iter()
                .map(|p| {
                    let mut row = vec![p.poolid.clone(), opt_str(p.comment.as_deref())];
                    if all {
                        row.insert(0, opt_str(p.cluster.as_deref()));
                    }
                    row
                })
                .collect();
            let headers: &[&str] = if all {
                &["CLUSTER", "POOL", "COMMENT"]
            } else {
                &["POOL", "COMMENT"]
            };
            write_output(out, cfg.output, headers, rows, &pools)
        }
        ClusterPoolCommands::Show {
            poolid,
            all: show_all,
        } => {
            let all = args.all || show_all;
            ensure_all_compatible(all, cfg)?;
            let pool_owned = poolid.trim().to_string();
            if all {
                let coord = MultiNodeCoordinator::from_config(cfg);
                let (batches, warnings) = coord
                    .fanout_clusters(cfg, |client, _| {
                        let pool_owned = pool_owned.clone();
                        async move { client.get_pool(&pool_owned).await }
                    })
                    .await?;
                emit_warnings(&warnings);
                let mut pools: Vec<_> = batches
                    .into_iter()
                    .map(|(target, mut details)| {
                        details.cluster = Some(target.label);
                        details
                    })
                    .collect();
                pools.sort_by(|a, b| {
                    a.cluster
                        .cmp(&b.cluster)
                        .then_with(|| a.poolid.cmp(&b.poolid))
                });
                let mut rows = Vec::new();
                for details in &pools {
                    let cluster_label = opt_str(details.cluster.as_deref());
                    if details.members.is_empty() {
                        rows.push(vec![
                            cluster_label,
                            details.poolid.clone(),
                            "-".to_string(),
                            "-".to_string(),
                            "-".to_string(),
                            "-".to_string(),
                            "-".to_string(),
                            "-".to_string(),
                        ]);
                    } else {
                        for m in &details.members {
                            let status = opt_str(m.status.as_deref());
                            let status_cell = if cfg.output == OutputFormat::Table && status != "-"
                            {
                                style_status(&status)
                            } else {
                                status
                            };
                            rows.push(vec![
                                cluster_label.clone(),
                                details.poolid.clone(),
                                opt_str(m.id.as_deref()),
                                opt_str(m.member_type.as_deref()),
                                opt_str(m.node.as_deref()),
                                m.vmid
                                    .map(|v| v.to_string())
                                    .unwrap_or_else(|| "-".to_string()),
                                opt_str(m.name.as_deref().or(m.storage.as_deref())),
                                status_cell,
                            ]);
                        }
                    }
                }
                return write_output(
                    out,
                    cfg.output,
                    &[
                        "CLUSTER", "POOL", "ID", "TYPE", "NODE", "VMID", "NAME", "STATUS",
                    ],
                    rows,
                    &pools,
                );
            }
            let details = run_cluster_op(cfg, |client| {
                let pool_owned = pool_owned.clone();
                async move { client.get_pool(&pool_owned).await }
            })
            .await?;
            if cfg.output == OutputFormat::Table {
                let comment = opt_str(details.comment.as_deref());
                writeln!(out, "Pool: {}  Comment: {comment}", details.poolid)?;
            }
            let rows: Vec<Vec<String>> = details
                .members
                .iter()
                .map(|m| {
                    let status = opt_str(m.status.as_deref());
                    let status_cell = if cfg.output == OutputFormat::Table && status != "-" {
                        style_status(&status)
                    } else {
                        status
                    };
                    vec![
                        details.poolid.clone(),
                        opt_str(m.id.as_deref()),
                        opt_str(m.member_type.as_deref()),
                        opt_str(m.node.as_deref()),
                        m.vmid
                            .map(|v| v.to_string())
                            .unwrap_or_else(|| "-".to_string()),
                        opt_str(m.name.as_deref().or(m.storage.as_deref())),
                        status_cell,
                    ]
                })
                .collect();
            write_output(
                out,
                cfg.output,
                &["POOL", "ID", "TYPE", "NODE", "VMID", "NAME", "STATUS"],
                rows,
                &details,
            )
        }
        ClusterPoolCommands::Create { poolid, comment } => {
            if args.all {
                return Err(PvectlError::InvalidInput(
                    "--all is only supported for `cluster pool ls` and `cluster pool show`"
                        .to_string(),
                ));
            }
            let id = poolid.trim();
            if id.is_empty() {
                return Err(PvectlError::InvalidInput(
                    "poolid must not be empty".to_string(),
                ));
            }
            let id_owned = id.to_string();
            let comment_owned = comment.clone();
            run_cluster_write_op(cfg, |client| {
                let id_owned = id_owned.clone();
                let comment_owned = comment_owned.clone();
                async move {
                    client
                        .create_pool(&id_owned, comment_owned.as_deref())
                        .await
                }
            })
            .await?;
            render_cluster_action("pool", id, "created", comment.as_deref(), cfg.output, out)
        }
        ClusterPoolCommands::Update(update_args) => {
            if args.all {
                return Err(PvectlError::InvalidInput(
                    "--all is only supported for `cluster pool ls` and `cluster pool show`"
                        .to_string(),
                ));
            }
            let payload = build_pool_update_payload(&update_args)?;
            let pool_owned = update_args.poolid.trim().to_string();
            run_cluster_write_op(cfg, |client| {
                let pool_owned = pool_owned.clone();
                let payload = payload.clone();
                async move { client.update_pool(&pool_owned, &payload).await }
            })
            .await?;
            render_cluster_action(
                "pool",
                update_args.poolid.trim(),
                "updated",
                None,
                cfg.output,
                out,
            )
        }
        ClusterPoolCommands::Rm { poolid, force } => {
            if args.all {
                return Err(PvectlError::InvalidInput(
                    "--all is only supported for `cluster pool ls` and `cluster pool show`"
                        .to_string(),
                ));
            }
            let trimmed = poolid.trim();
            if trimmed.is_empty() {
                return Err(PvectlError::InvalidInput(
                    "poolid must not be empty".to_string(),
                ));
            }
            require_force(force, "cluster pool rm")?;
            let pool_owned = trimmed.to_string();
            run_cluster_write_op(cfg, |client| {
                let pool_owned = pool_owned.clone();
                async move { client.delete_pool(&pool_owned).await }
            })
            .await?;
            render_cluster_action("pool", trimmed, "deleted", None, cfg.output, out)
        }
    }
}

pub(crate) fn build_replication_create_payload(
    args: &ClusterReplicationCreateArgs,
) -> Result<Value> {
    let id = args.id.trim();
    if id.is_empty() {
        return Err(PvectlError::InvalidInput(
            "replication job id must not be empty".to_string(),
        ));
    }
    let mut map = Map::new();
    map.insert("id".to_string(), Value::String(id.to_string()));
    map.insert(
        "target".to_string(),
        Value::String(args.target.trim().to_string()),
    );
    map.insert(
        "type".to_string(),
        Value::String(args.job_type.trim().to_string()),
    );
    if let Some(s) = &args.schedule {
        map.insert("schedule".to_string(), Value::String(s.clone()));
    }
    if let Some(r) = args.rate {
        map.insert("rate".to_string(), Value::from(r));
    }
    if args.disable {
        map.insert("disable".to_string(), Value::from(1));
    }
    if let Some(c) = &args.comment {
        map.insert("comment".to_string(), Value::String(c.clone()));
    }
    insert_extra_json_pairs(&args.extra, &mut map)?;
    Ok(Value::Object(map))
}

pub(crate) fn build_replication_update_payload(
    args: &ClusterReplicationUpdateArgs,
) -> Result<Value> {
    let mut map = Map::new();
    if let Some(s) = &args.schedule {
        map.insert("schedule".to_string(), Value::String(s.clone()));
    }
    if let Some(r) = args.rate {
        map.insert("rate".to_string(), Value::from(r));
    }
    if let Some(d) = args.disable {
        map.insert("disable".to_string(), Value::from(u8::from(d)));
    }
    if let Some(c) = &args.comment {
        map.insert("comment".to_string(), Value::String(c.clone()));
    }
    if let Some(del) = &args.delete {
        map.insert("delete".to_string(), Value::String(del.clone()));
    }
    insert_extra_json_pairs(&args.extra, &mut map)?;
    if map.is_empty() {
        return Err(PvectlError::InvalidInput(
            "cluster replication update requires at least one field".to_string(),
        ));
    }
    Ok(Value::Object(map))
}

async fn run_replication(
    args: ClusterReplicationArgs,
    cfg: &ResolvedConfig,
    out: &mut dyn Write,
) -> Result<()> {
    match args
        .command
        .unwrap_or_else(|| ClusterReplicationCommands::Ls(AllClustersArgs::default()))
    {
        ClusterReplicationCommands::Ls(ls_args) => {
            let all = args.all || ls_args.all;
            let mut jobs = run_cluster_list_op(
                all,
                cfg,
                |client| async move { client.get_replication_jobs().await },
                |j| j.id.clone(),
                |j, label| j.cluster = Some(label),
            )
            .await?;
            jobs.sort_by(|a, b| a.cluster.cmp(&b.cluster).then_with(|| a.id.cmp(&b.id)));
            let rows: Vec<Vec<String>> = jobs
                .iter()
                .map(|j| {
                    let st = if j.disable == Some(1) {
                        "disabled"
                    } else {
                        "enabled"
                    };
                    let st_cell = if cfg.output == OutputFormat::Table {
                        style_status(st)
                    } else {
                        st.to_string()
                    };
                    let mut row = vec![
                        j.id.clone(),
                        j.guest
                            .map(|g| g.to_string())
                            .unwrap_or_else(|| "-".to_string()),
                        opt_str(j.target.as_deref()),
                        opt_str(j.schedule.as_deref()),
                        j.rate
                            .map(|r| format!("{r:.1}"))
                            .unwrap_or_else(|| "-".to_string()),
                        st_cell,
                        opt_str(j.comment.as_deref()),
                    ];
                    if all {
                        row.insert(0, opt_str(j.cluster.as_deref()));
                    }
                    row
                })
                .collect();
            let headers: &[&str] = if all {
                &[
                    "CLUSTER", "ID", "GUEST", "TARGET", "SCHEDULE", "RATE", "STATUS", "COMMENT",
                ]
            } else {
                &[
                    "ID", "GUEST", "TARGET", "SCHEDULE", "RATE", "STATUS", "COMMENT",
                ]
            };
            write_output(out, cfg.output, headers, rows, &jobs)
        }
        ClusterReplicationCommands::Create(create_args) => {
            if args.all {
                return Err(PvectlError::InvalidInput(
                    "--all is only supported for `cluster replication ls`".to_string(),
                ));
            }
            let payload = build_replication_create_payload(&create_args)?;
            run_cluster_write_op(cfg, |client| {
                let payload = payload.clone();
                async move { client.create_replication_job(&payload).await }
            })
            .await?;
            render_cluster_action(
                "replication",
                create_args.id.trim(),
                "created",
                Some(create_args.target.trim()),
                cfg.output,
                out,
            )
        }
        ClusterReplicationCommands::Update(update_args) => {
            if args.all {
                return Err(PvectlError::InvalidInput(
                    "--all is only supported for `cluster replication ls`".to_string(),
                ));
            }
            let payload = build_replication_update_payload(&update_args)?;
            let id_owned = update_args.id.trim().to_string();
            run_cluster_write_op(cfg, |client| {
                let id_owned = id_owned.clone();
                let payload = payload.clone();
                async move { client.update_replication_job(&id_owned, &payload).await }
            })
            .await?;
            render_cluster_action(
                "replication",
                update_args.id.trim(),
                "updated",
                None,
                cfg.output,
                out,
            )
        }
        ClusterReplicationCommands::Rm {
            id,
            force,
            force_remove,
            keep,
        } => {
            if args.all {
                return Err(PvectlError::InvalidInput(
                    "--all is only supported for `cluster replication ls`".to_string(),
                ));
            }
            let trimmed = id.trim();
            if trimmed.is_empty() {
                return Err(PvectlError::InvalidInput(
                    "replication job id must not be empty".to_string(),
                ));
            }
            require_force(force, "cluster replication rm")?;
            let id_owned = trimmed.to_string();
            run_cluster_write_op(cfg, |client| {
                let id_owned = id_owned.clone();
                async move {
                    client
                        .delete_replication_job(&id_owned, force_remove, keep)
                        .await
                }
            })
            .await?;
            render_cluster_action("replication", trimmed, "deleted", None, cfg.output, out)
        }
    }
}

pub(crate) fn build_metric_create_payload(args: &ClusterMetricCreateArgs) -> Result<Value> {
    let id = args.id.trim();
    let server_type = args.server_type.trim();
    let server = args.server.trim();
    if id.is_empty() || server_type.is_empty() || server.is_empty() {
        return Err(PvectlError::InvalidInput(
            "metric server id, --type, and --server must not be empty".to_string(),
        ));
    }
    let mut map = Map::new();
    map.insert("id".to_string(), Value::String(id.to_string()));
    map.insert("type".to_string(), Value::String(server_type.to_string()));
    map.insert("server".to_string(), Value::String(server.to_string()));
    map.insert("port".to_string(), Value::from(args.port));
    if let Some(p) = &args.proto {
        map.insert("proto".to_string(), Value::String(p.clone()));
    }
    if let Some(d) = args.disable {
        map.insert("disable".to_string(), Value::from(u8::from(d)));
    }
    if let Some(t) = args.server_timeout {
        map.insert("timeout".to_string(), Value::from(t));
    }
    if let Some(m) = args.mtu {
        map.insert("mtu".to_string(), Value::from(m));
    }
    if let Some(b) = &args.bucket {
        map.insert("bucket".to_string(), Value::String(b.clone()));
    }
    if let Some(o) = &args.organization {
        map.insert("organization".to_string(), Value::String(o.clone()));
    }
    if let Some(tok) = resolve_secret_input(
        args.token.as_deref(),
        args.token_env.as_deref(),
        args.token_cmd.as_deref(),
        "token",
    )? {
        map.insert("token".to_string(), Value::String(tok));
    }
    if let Some(ip) = &args.influxdbproto {
        map.insert("influxdbproto".to_string(), Value::String(ip.clone()));
    }
    if let Some(path) = &args.path {
        map.insert("path".to_string(), Value::String(path.clone()));
    }
    insert_extra_json_pairs(&args.extra, &mut map)?;
    Ok(Value::Object(map))
}

pub(crate) fn build_metric_update_payload(args: &ClusterMetricUpdateArgs) -> Result<Value> {
    let mut map = Map::new();
    if let Some(s) = &args.server {
        map.insert("server".to_string(), Value::String(s.clone()));
    }
    if let Some(p) = args.port {
        map.insert("port".to_string(), Value::from(p));
    }
    if let Some(p) = &args.proto {
        map.insert("proto".to_string(), Value::String(p.clone()));
    }
    if let Some(d) = args.disable {
        map.insert("disable".to_string(), Value::from(u8::from(d)));
    }
    if let Some(t) = args.server_timeout {
        map.insert("timeout".to_string(), Value::from(t));
    }
    if let Some(m) = args.mtu {
        map.insert("mtu".to_string(), Value::from(m));
    }
    if let Some(b) = &args.bucket {
        map.insert("bucket".to_string(), Value::String(b.clone()));
    }
    if let Some(o) = &args.organization {
        map.insert("organization".to_string(), Value::String(o.clone()));
    }
    if let Some(tok) = resolve_secret_input(
        args.token.as_deref(),
        args.token_env.as_deref(),
        args.token_cmd.as_deref(),
        "token",
    )? {
        map.insert("token".to_string(), Value::String(tok));
    }
    if let Some(ip) = &args.influxdbproto {
        map.insert("influxdbproto".to_string(), Value::String(ip.clone()));
    }
    if let Some(path) = &args.path {
        map.insert("path".to_string(), Value::String(path.clone()));
    }
    if let Some(del) = &args.delete {
        map.insert("delete".to_string(), Value::String(del.clone()));
    }
    insert_extra_json_pairs(&args.extra, &mut map)?;
    if map.is_empty() {
        return Err(PvectlError::InvalidInput(
            "cluster metrics update requires at least one field to update".to_string(),
        ));
    }
    Ok(Value::Object(map))
}

async fn run_metrics(
    args: ClusterMetricsArgs,
    cfg: &ResolvedConfig,
    out: &mut dyn Write,
) -> Result<()> {
    match args
        .command
        .unwrap_or_else(|| ClusterMetricsCommands::Ls(AllClustersArgs::default()))
    {
        ClusterMetricsCommands::Ls(ls_args) => {
            let all = args.all || ls_args.all;
            let mut items = run_cluster_list_op(
                all,
                cfg,
                |client| async move { client.get_metric_servers().await },
                |m| m.id.clone(),
                |m, label| m.cluster = Some(label),
            )
            .await?;
            items.sort_by(|a, b| a.cluster.cmp(&b.cluster).then_with(|| a.id.cmp(&b.id)));
            let rows: Vec<Vec<String>> = items
                .iter()
                .map(|m| {
                    let enabled = match m.disable {
                        Some(true) => "no".to_string(),
                        Some(false) | None => "yes".to_string(),
                    };
                    let mut row = vec![
                        m.id.clone(),
                        opt_str(m.server_type.as_deref()),
                        opt_str(m.server.as_deref()),
                        m.port
                            .map(|p| p.to_string())
                            .unwrap_or_else(|| "-".to_string()),
                        enabled,
                    ];
                    if all {
                        row.insert(0, opt_str(m.cluster.as_deref()));
                    }
                    row
                })
                .collect();
            let headers: &[&str] = if all {
                &["CLUSTER", "ID", "TYPE", "SERVER", "PORT", "ENABLED"]
            } else {
                &["ID", "TYPE", "SERVER", "PORT", "ENABLED"]
            };
            write_output(out, cfg.output, headers, rows, &items)
        }
        ClusterMetricsCommands::Show { id, all: show_all } => {
            let all = args.all || show_all;
            ensure_all_compatible(all, cfg)?;
            let trimmed = id.trim();
            let id_owned = trimmed.to_string();
            if all {
                let coord = MultiNodeCoordinator::from_config(cfg);
                let (batches, warnings) = coord
                    .fanout_clusters(cfg, |client, _| {
                        let id_owned = id_owned.clone();
                        async move { client.get_metric_server(&id_owned).await }
                    })
                    .await?;
                emit_warnings(&warnings);
                let mut items: Vec<_> = batches.into_iter().collect();
                items.sort_by(|a, b| a.0.label.cmp(&b.0.label));
                let mut rows = Vec::new();
                let mut json_items = Vec::new();
                for (target, val) in items {
                    rows.extend(object_kv_rows(&val, Some(&target.label)));
                    json_items.push(attach_cluster_to_object(val, &target.label));
                }
                return write_output(
                    out,
                    cfg.output,
                    &["CLUSTER", "KEY", "VALUE"],
                    rows,
                    &json_items,
                );
            }
            let val = run_cluster_op(cfg, |client| {
                let id_owned = id_owned.clone();
                async move { client.get_metric_server(&id_owned).await }
            })
            .await?;
            let rows = object_kv_rows(&val, None);
            write_output(out, cfg.output, &["KEY", "VALUE"], rows, &val)
        }
        ClusterMetricsCommands::Create(create_args) => {
            if args.all {
                return Err(PvectlError::InvalidInput(
                    "--all is only supported for `cluster metrics ls` and `cluster metrics show`"
                        .to_string(),
                ));
            }
            let payload = build_metric_create_payload(&create_args)?;
            run_cluster_write_op(cfg, |client| {
                let payload = payload.clone();
                async move { client.create_metric_server(&payload).await }
            })
            .await?;
            render_cluster_action(
                "metrics",
                create_args.id.trim(),
                "created",
                Some(create_args.server_type.trim()),
                cfg.output,
                out,
            )
        }
        ClusterMetricsCommands::Update(update_args) => {
            if args.all {
                return Err(PvectlError::InvalidInput(
                    "--all is only supported for `cluster metrics ls` and `cluster metrics show`"
                        .to_string(),
                ));
            }
            let payload = build_metric_update_payload(&update_args)?;
            let id_owned = update_args.id.trim().to_string();
            run_cluster_write_op(cfg, |client| {
                let id_owned = id_owned.clone();
                let payload = payload.clone();
                async move { client.update_metric_server(&id_owned, &payload).await }
            })
            .await?;
            render_cluster_action(
                "metrics",
                update_args.id.trim(),
                "updated",
                None,
                cfg.output,
                out,
            )
        }
        ClusterMetricsCommands::Rm { id, force } => {
            if args.all {
                return Err(PvectlError::InvalidInput(
                    "--all is only supported for `cluster metrics ls` and `cluster metrics show`"
                        .to_string(),
                ));
            }
            let trimmed = id.trim();
            if trimmed.is_empty() {
                return Err(PvectlError::InvalidInput(
                    "metric server id must not be empty".to_string(),
                ));
            }
            require_force(force, "cluster metrics rm")?;
            let id_owned = trimmed.to_string();
            run_cluster_write_op(cfg, |client| {
                let id_owned = id_owned.clone();
                async move { client.delete_metric_server(&id_owned).await }
            })
            .await?;
            render_cluster_action("metrics", trimmed, "deleted", None, cfg.output, out)
        }
    }
}

pub(crate) fn build_cluster_create_payload(args: &ClusterCreateArgs) -> Result<Value> {
    let name = args.clustername.trim();
    if name.is_empty() {
        return Err(PvectlError::InvalidInput(
            "clustername must not be empty".to_string(),
        ));
    }
    let mut map = Map::new();
    map.insert("clustername".to_string(), Value::String(name.to_string()));
    if let Some(l0) = &args.link0 {
        map.insert("link0".to_string(), Value::String(l0.clone()));
    }
    if let Some(l1) = &args.link1 {
        map.insert("link1".to_string(), Value::String(l1.clone()));
    }
    insert_extra_json_pairs(&args.extra, &mut map)?;
    Ok(Value::Object(map))
}

async fn run_cluster_create(
    args: ClusterCreateArgs,
    cfg: &ResolvedConfig,
    out: &mut dyn Write,
) -> Result<()> {
    let payload = build_cluster_create_payload(&args)?;
    let (node_cfg, client) = resolve_single_node(cfg, None)?;
    let result = client.create_cluster(&payload).await?;
    let detail = if args.wait && result.as_str().is_some_and(|s| s.starts_with("UPID:")) {
        let st = client
            .wait_for_upid_value(&node_cfg.name, &result, cfg.timeout_secs)
            .await?;
        st.exitstatus.unwrap_or_else(|| "OK".to_string())
    } else {
        result
            .as_str()
            .map(ToString::to_string)
            .unwrap_or_else(|| "created".to_string())
    };
    render_cluster_action(
        "cluster",
        args.clustername.trim(),
        "created",
        Some(&detail),
        cfg.output,
        out,
    )
}

async fn run_cluster_join_info(cfg: &ResolvedConfig, out: &mut dyn Write) -> Result<()> {
    let val = run_cluster_op(
        cfg,
        |client| async move { client.get_cluster_join_info().await },
    )
    .await?;
    let mut rows = Vec::new();
    if let Some(preferred) = val.get("preferred_node").and_then(|v| v.as_str()) {
        rows.push(vec!["preferred_node".to_string(), preferred.to_string()]);
    }
    if let Some(nodelist) = val.get("nodelist").and_then(|v| v.as_array()) {
        for node in nodelist {
            let name = node.get("name").and_then(|v| v.as_str()).unwrap_or("-");
            let addr = node.get("pve_addr").and_then(|v| v.as_str()).unwrap_or("-");
            let fp = node.get("pve_fp").and_then(|v| v.as_str()).unwrap_or("-");
            rows.push(vec![format!("node:{name}"), format!("{addr} ({fp})")]);
        }
    }
    if rows.is_empty() {
        if let Some(obj) = val.as_object() {
            for (k, v) in obj {
                rows.push(vec![k.clone(), v.to_string()]);
            }
        }
    }
    write_output(out, cfg.output, &["KEY", "VALUE"], rows, &val)
}

pub(crate) fn build_cluster_join_payload(args: &ClusterJoinArgs) -> Result<Value> {
    let hostname = args.hostname.trim();
    let fingerprint = args.fingerprint.trim();
    if hostname.is_empty() || fingerprint.is_empty() {
        return Err(PvectlError::InvalidInput(
            "hostname and --fingerprint must not be empty".to_string(),
        ));
    }
    let password = resolve_secret_input(
        args.password.as_deref(),
        args.password_env.as_deref(),
        args.password_cmd.as_deref(),
        "password",
    )?
    .ok_or_else(|| {
        PvectlError::InvalidInput(
            "cluster join requires --password, --password-env, or --password-cmd".to_string(),
        )
    })?;

    let mut map = Map::new();
    map.insert("hostname".to_string(), Value::String(hostname.to_string()));
    map.insert(
        "fingerprint".to_string(),
        Value::String(fingerprint.to_string()),
    );
    map.insert("password".to_string(), Value::String(password));
    if let Some(l0) = &args.link0 {
        map.insert("link0".to_string(), Value::String(l0.clone()));
    }
    if args.force {
        map.insert("force".to_string(), Value::from(1));
    }
    insert_extra_json_pairs(&args.extra, &mut map)?;
    Ok(Value::Object(map))
}

async fn run_cluster_join(
    args: ClusterJoinArgs,
    cfg: &ResolvedConfig,
    out: &mut dyn Write,
) -> Result<()> {
    let payload = build_cluster_join_payload(&args)?;
    let (node_cfg, client) = resolve_single_node(cfg, None)?;
    let result = client.join_cluster(&payload).await?;
    let detail = if args.wait && result.as_str().is_some_and(|s| s.starts_with("UPID:")) {
        let st = client
            .wait_for_upid_value(&node_cfg.name, &result, cfg.timeout_secs)
            .await?;
        st.exitstatus.unwrap_or_else(|| "OK".to_string())
    } else {
        result
            .as_str()
            .map(ToString::to_string)
            .unwrap_or_else(|| "joined".to_string())
    };
    render_cluster_action(
        "cluster",
        args.hostname.trim(),
        "joined",
        Some(&detail),
        cfg.output,
        out,
    )
}

async fn run_resources(
    args: ClusterResourcesArgs,
    cfg: &ResolvedConfig,
    out: &mut dyn Write,
) -> Result<()> {
    ensure_all_compatible(args.all, cfg)?;
    let res_type = args.resource_type.map(|t| t.as_str());
    let resources = if args.all {
        let coord = MultiNodeCoordinator::from_config(cfg);
        let (batches, warnings) = coord
            .fanout_clusters(cfg, |client, _| async move {
                client.get_cluster_resources(res_type).await
            })
            .await?;
        emit_warnings(&warnings);
        let mut seen = HashSet::new();
        let mut merged = Vec::new();
        for (target, batch) in batches {
            for mut r in batch {
                let dedup_key = if let Some(node) = &r.node {
                    format!("node:{node}:{}", r.id)
                } else {
                    format!("{}:{}", target.key, r.id)
                };
                if seen.insert(dedup_key) {
                    r.cluster = Some(target.label.clone());
                    merged.push(r);
                }
            }
        }
        merged
    } else {
        run_cluster_op(cfg, |client| async move {
            client.get_cluster_resources(res_type).await
        })
        .await?
    };

    let mut resources = resources;
    resources.sort_by(|a, b| {
        a.resource_type
            .cmp(&b.resource_type)
            .then_with(|| a.node.cmp(&b.node))
            .then_with(|| a.id.cmp(&b.id))
            .then_with(|| a.cluster.cmp(&b.cluster))
    });

    let rows: Vec<Vec<String>> = resources
        .iter()
        .map(|r| {
            let status_raw = r.status.as_deref().unwrap_or("-");
            let status = if cfg.output == OutputFormat::Table && status_raw != "-" {
                style_status(status_raw)
            } else {
                status_raw.to_string()
            };
            let label = r
                .name
                .as_deref()
                .filter(|s| !s.is_empty())
                .or(r.storage.as_deref())
                .or(r.pool.as_deref())
                .unwrap_or("-");
            let cpu = r
                .cpu
                .map(|c| format!("{:.1}%", c * 100.0))
                .unwrap_or_else(|| "-".to_string());
            let mem = match (r.mem, r.maxmem) {
                (Some(u), Some(m)) if m > 0 => format!("{} / {}", format_bytes(u), format_bytes(m)),
                (Some(u), _) => format_bytes(u),
                _ => "-".to_string(),
            };
            let disk = match (r.disk, r.maxdisk) {
                (Some(u), Some(m)) if m > 0 => format!("{} / {}", format_bytes(u), format_bytes(m)),
                (Some(u), _) => format_bytes(u),
                _ => "-".to_string(),
            };
            let mut row = vec![
                r.id.clone(),
                r.resource_type.clone(),
                opt_str(r.node.as_deref()),
                status,
                label.to_string(),
                cpu,
                mem,
                disk,
            ];
            if args.all {
                row.insert(0, opt_str(r.cluster.as_deref()));
            }
            row
        })
        .collect();
    let headers: &[&str] = if args.all {
        &[
            "CLUSTER", "ID", "TYPE", "NODE", "STATUS", "NAME", "CPU", "MEM", "DISK",
        ]
    } else {
        &["ID", "TYPE", "NODE", "STATUS", "NAME", "CPU", "MEM", "DISK"]
    };
    write_output(out, cfg.output, headers, rows, &resources)
}

pub(crate) fn build_cluster_options_payload(args: &ClusterOptionsSetArgs) -> Result<Value> {
    let mut map = Map::new();
    if let Some(v) = args
        .keyboard
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        map.insert("keyboard".to_string(), Value::String(v.to_string()));
    }
    if let Some(v) = args
        .language
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        map.insert("language".to_string(), Value::String(v.to_string()));
    }
    if let Some(v) = args
        .console
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        map.insert("console".to_string(), Value::String(v.to_string()));
    }
    if let Some(v) = args
        .email_from
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        map.insert("email_from".to_string(), Value::String(v.to_string()));
    }
    if let Some(w) = args.max_workers {
        map.insert("max_workers".to_string(), Value::from(w));
    }
    if let Some(v) = args
        .migration
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        map.insert("migration".to_string(), Value::String(v.to_string()));
    }
    if let Some(v) = args
        .description
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        map.insert("description".to_string(), Value::String(v.to_string()));
    }
    if let Some(v) = args
        .delete
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        map.insert("delete".to_string(), Value::String(v.to_string()));
    }
    insert_extra_json_pairs(&args.set, &mut map)?;
    if map.is_empty() {
        return Err(PvectlError::InvalidInput(
            "cluster options set requires at least one option flag or --set KEY=VAL".to_string(),
        ));
    }
    Ok(Value::Object(map))
}

async fn run_options(
    args: ClusterOptionsArgs,
    cfg: &ResolvedConfig,
    out: &mut dyn Write,
) -> Result<()> {
    match args
        .command
        .unwrap_or_else(|| ClusterOptionsCommands::Get(AllClustersArgs::default()))
    {
        ClusterOptionsCommands::Get(get_args) => {
            let all = args.all || get_args.all;
            ensure_all_compatible(all, cfg)?;
            if all {
                let coord = MultiNodeCoordinator::from_config(cfg);
                let (batches, warnings) = coord
                    .fanout_clusters(cfg, |client, _| async move {
                        client.get_cluster_options().await
                    })
                    .await?;
                emit_warnings(&warnings);
                let mut items: Vec<_> = batches.into_iter().collect();
                items.sort_by(|a, b| a.0.label.cmp(&b.0.label));
                let mut rows = Vec::new();
                let mut json_items = Vec::new();
                for (target, opts) in items {
                    rows.extend(object_kv_rows(&opts, Some(&target.label)));
                    json_items.push(attach_cluster_to_object(opts, &target.label));
                }
                return write_output(
                    out,
                    cfg.output,
                    &["CLUSTER", "KEY", "VALUE"],
                    rows,
                    &json_items,
                );
            }
            let opts = run_cluster_op(
                cfg,
                |client| async move { client.get_cluster_options().await },
            )
            .await?;
            let rows = object_kv_rows(&opts, None);
            write_output(out, cfg.output, &["KEY", "VALUE"], rows, &opts)
        }
        ClusterOptionsCommands::Set(set_args) => {
            if args.all {
                return Err(PvectlError::InvalidInput(
                    "--all is only supported for `cluster options get`".to_string(),
                ));
            }
            let payload = build_cluster_options_payload(&set_args)?;
            run_cluster_write_op(cfg, |client| {
                let payload = payload.clone();
                async move { client.set_cluster_options(&payload).await }
            })
            .await?;
            render_cluster_action(
                "cluster-options",
                "cluster",
                "updated",
                None,
                cfg.output,
                out,
            )
        }
    }
}

async fn run_notifications(
    args: ClusterNotificationsArgs,
    cfg: &ResolvedConfig,
    out: &mut dyn Write,
) -> Result<()> {
    match args
        .command
        .unwrap_or_else(|| ClusterNotificationsCommands::Targets(AllClustersArgs::default()))
    {
        ClusterNotificationsCommands::Targets(t_args) => {
            let all = args.all || t_args.all;
            let mut targets = run_cluster_list_op(
                all,
                cfg,
                |client| async move { client.get_notification_targets().await },
                |t| t.name.clone(),
                |t, label| t.cluster = Some(label),
            )
            .await?;
            targets.sort_by(|a, b| a.cluster.cmp(&b.cluster).then_with(|| a.name.cmp(&b.name)));
            let rows: Vec<Vec<String>> = targets
                .iter()
                .map(|t| {
                    let mut row = vec![
                        t.name.clone(),
                        opt_str(t.target_type.as_deref()),
                        opt_str(t.origin.as_deref()),
                        match t.disable {
                            Some(true) => "no".to_string(),
                            _ => "yes".to_string(),
                        },
                        opt_str(t.comment.as_deref()),
                    ];
                    if all {
                        row.insert(0, opt_str(t.cluster.as_deref()));
                    }
                    row
                })
                .collect();
            let headers: &[&str] = if all {
                &["CLUSTER", "NAME", "TYPE", "ORIGIN", "ENABLED", "COMMENT"]
            } else {
                &["NAME", "TYPE", "ORIGIN", "ENABLED", "COMMENT"]
            };
            write_output(out, cfg.output, headers, rows, &targets)
        }
        ClusterNotificationsCommands::Matchers(m_args) => {
            let all = args.all || m_args.all;
            let mut matchers = run_cluster_list_op(
                all,
                cfg,
                |client| async move { client.get_notification_matchers().await },
                |m| m.name.clone(),
                |m, label| m.cluster = Some(label),
            )
            .await?;
            matchers.sort_by(|a, b| a.cluster.cmp(&b.cluster).then_with(|| a.name.cmp(&b.name)));
            let rows: Vec<Vec<String>> = matchers
                .iter()
                .map(|m| {
                    let targets = m
                        .target
                        .as_ref()
                        .filter(|v| !v.is_empty())
                        .map(|v| v.join(","))
                        .unwrap_or_else(|| "-".to_string());
                    let mut row = vec![
                        m.name.clone(),
                        opt_str(m.mode.as_deref()),
                        targets,
                        match m.disable {
                            Some(true) => "no".to_string(),
                            _ => "yes".to_string(),
                        },
                        opt_str(m.comment.as_deref()),
                    ];
                    if all {
                        row.insert(0, opt_str(m.cluster.as_deref()));
                    }
                    row
                })
                .collect();
            let headers: &[&str] = if all {
                &["CLUSTER", "NAME", "MODE", "TARGETS", "ENABLED", "COMMENT"]
            } else {
                &["NAME", "MODE", "TARGETS", "ENABLED", "COMMENT"]
            };
            write_output(out, cfg.output, headers, rows, &matchers)
        }
        ClusterNotificationsCommands::Test { target } => {
            if args.all {
                return Err(PvectlError::InvalidInput(
                    "--all is only supported for `cluster notifications targets` and `cluster notifications matchers`"
                        .to_string(),
                ));
            }
            let trimmed = target.trim();
            if trimmed.is_empty() {
                return Err(PvectlError::InvalidInput(
                    "notification target must not be empty".to_string(),
                ));
            }
            let target_owned = trimmed.to_string();
            run_cluster_write_op(cfg, |client| {
                let target_owned = target_owned.clone();
                async move { client.test_notification_target(&target_owned).await }
            })
            .await?;
            render_cluster_action(
                "notification-target",
                trimmed,
                "tested",
                None,
                cfg.output,
                out,
            )
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pve::models::ClusterMember;

    fn sample_clustered(quorate: bool) -> ClusterStatus {
        ClusterStatus {
            cluster_name: Some("homelab".to_string()),
            clustered: true,
            quorate: Some(quorate),
            version: Some(5),
            nodes_total: 3,
            nodes_online: if quorate { 2 } else { 1 },
            total_votes: 3,
            online_votes: if quorate { 2 } else { 1 },
            members: vec![
                ClusterMember {
                    name: "pve01".to_string(),
                    nodeid: Some(1),
                    ip: Some("192.0.2.11".to_string()),
                    online: true,
                    local: true,
                    votes: 1,
                },
                ClusterMember {
                    name: "pve02".to_string(),
                    nodeid: Some(2),
                    ip: Some("192.0.2.12".to_string()),
                    online: quorate,
                    local: false,
                    votes: 1,
                },
                ClusterMember {
                    name: "pve03".to_string(),
                    nodeid: Some(3),
                    ip: Some("192.0.2.13".to_string()),
                    online: false,
                    local: false,
                    votes: 1,
                },
            ],
        }
    }

    #[test]
    fn test_render_cluster_status_table_plain_json() {
        let quorate = sample_clustered(true);

        let mut table_out = Vec::new();
        render_cluster_status(&quorate, OutputFormat::Table, &mut table_out).unwrap();
        let table_str = String::from_utf8(table_out).unwrap();
        assert!(table_str.contains("Cluster: homelab"));
        assert!(table_str.contains("quorate"));
        assert!(table_str.contains("Nodes: 2/3"));
        assert!(table_str.contains("Votes: 2/3"));
        assert!(table_str.contains("Version: 5"));
        assert!(table_str.contains("pve01"));
        assert!(table_str.contains("192.0.2.13"));

        let mut plain_out = Vec::new();
        render_cluster_status(&quorate, OutputFormat::Plain, &mut plain_out).unwrap();
        let plain_str = String::from_utf8(plain_out).unwrap();
        assert!(plain_str.contains("homelab\tquorate\tpve01\t1\tonline\t1\tyes\t192.0.2.11"));
        assert!(plain_str.contains("homelab\tquorate\tpve03\t3\toffline\t1\tno\t192.0.2.13"));

        let mut json_out = Vec::new();
        render_cluster_status(&quorate, OutputFormat::Json, &mut json_out).unwrap();
        let parsed: serde_json::Value = serde_json::from_slice(&json_out).unwrap();
        assert_eq!(parsed["cluster_name"], "homelab");
        assert_eq!(parsed["quorate"], true);
        assert_eq!(parsed["online_votes"], 2);
        assert_eq!(parsed["total_votes"], 3);
        assert_eq!(parsed["members"].as_array().unwrap().len(), 3);
    }

    #[test]
    fn test_render_cluster_status_degraded_and_standalone() {
        let degraded = sample_clustered(false);
        let mut out = Vec::new();
        render_cluster_status(&degraded, OutputFormat::Table, &mut out).unwrap();
        let s = String::from_utf8(out).unwrap();
        assert!(s.contains("no-quorum"));
        assert!(s.contains("Votes: 1/3"));

        let standalone = ClusterStatus {
            cluster_name: None,
            clustered: false,
            quorate: None,
            version: None,
            nodes_total: 0,
            nodes_online: 0,
            total_votes: 0,
            online_votes: 0,
            members: vec![],
        };
        let mut plain_out = Vec::new();
        render_cluster_status(&standalone, OutputFormat::Plain, &mut plain_out).unwrap();
        assert_eq!(
            String::from_utf8(plain_out).unwrap().trim(),
            "standalone\tstandalone\t-\t-\t-\t-\t-\t-"
        );
    }

    #[test]
    fn test_cluster_tier2_payload_builders_and_validation() {
        let m = build_mapping_map(&ClusterMappingSetArgs {
            id: "gpu0".into(),
            map: vec!["node=pve04,path=0000:01:00.0".into()],
            description: Some("RTX".into()),
            extra: vec![],
        })
        .unwrap();
        assert_eq!(m["description"], "RTX");
        assert_eq!(m["map"].as_array().unwrap().len(), 1);

        let b_create = build_backup_create_payload(&ClusterBackupCreateArgs {
            schedule: "daily".into(),
            storage: "pbs".into(),
            vmid: None,
            all: true,
            target_node: Some("pve04".into()),
            mode: Some("snapshot".into()),
            compress: Some("zstd".into()),
            enabled: Some(true),
            comment: None,
            extra: vec![],
        })
        .unwrap();
        assert_eq!(b_create["all"], 1);
        assert_eq!(b_create["node"], "pve04");
        assert_eq!(b_create["enabled"], 1);

        assert!(build_backup_update_payload(&ClusterBackupUpdateArgs {
            id: "job1".into(),
            schedule: None,
            storage: None,
            vmid: None,
            all: None,
            target_node: None,
            mode: None,
            compress: None,
            enabled: None,
            comment: None,
            delete: None,
            extra: vec![],
        })
        .is_err());

        assert!(build_ha_update_payload(&ClusterHaUpdateArgs {
            sid: "vm:100".into(),
            state: None,
            group: None,
            max_restart: None,
            max_relocate: None,
            comment: None,
            delete: None,
            extra: vec![],
        })
        .is_err());

        let pool_u = build_pool_update_payload(&ClusterPoolUpdateArgs {
            poolid: "prod".into(),
            comment: None,
            vms: Some("101,102".into()),
            storage: None,
            delete: false,
            allow_move: true,
        })
        .unwrap();
        assert_eq!(pool_u["vms"], "101,102");
        assert_eq!(pool_u["allow-move"], 1);

        let rep_c = build_replication_create_payload(&ClusterReplicationCreateArgs {
            id: "101-0".into(),
            target: "pve02".into(),
            job_type: "local".into(),
            schedule: Some("*/15".into()),
            rate: Some(25.5),
            disable: false,
            comment: None,
            extra: vec![],
        })
        .unwrap();
        assert_eq!(rep_c["rate"], 25.5);
        assert_eq!(rep_c["type"], "local");
    }

    #[test]
    fn test_build_cluster_options_payload() {
        let opts = build_cluster_options_payload(&ClusterOptionsSetArgs {
            keyboard: Some("en-us".into()),
            language: Some("en".into()),
            console: Some("xtermjs".into()),
            email_from: Some("pve@example.com".into()),
            max_workers: Some(4),
            migration: None,
            description: None,
            delete: None,
            set: vec![],
        })
        .unwrap();
        assert_eq!(opts["keyboard"], "en-us");
        assert_eq!(opts["max_workers"], 4);
        assert!(build_cluster_options_payload(&ClusterOptionsSetArgs::default()).is_err());
    }

    #[test]
    fn test_build_ha_rule_update_payload_rejects_empty_fields() {
        let base = || ClusterHaRuleUpdateArgs {
            rule: "testrule".into(),
            rule_type: "node-affinity".into(),
            resources: None,
            nodes: None,
            affinity: None,
            strict: None,
            disable: None,
            comment: None,
            delete: None,
            extra: vec![],
        };

        for bad in ["", "   "] {
            assert!(matches!(
                build_ha_rule_update_payload(&ClusterHaRuleUpdateArgs {
                    resources: Some(bad.into()),
                    ..base()
                }),
                Err(PvectlError::InvalidInput(msg)) if msg.contains("--resources")
            ));
            assert!(matches!(
                build_ha_rule_update_payload(&ClusterHaRuleUpdateArgs {
                    nodes: Some(bad.into()),
                    ..base()
                }),
                Err(PvectlError::InvalidInput(msg)) if msg.contains("--nodes")
            ));
            assert!(matches!(
                build_ha_rule_update_payload(&ClusterHaRuleUpdateArgs {
                    delete: Some(bad.into()),
                    ..base()
                }),
                Err(PvectlError::InvalidInput(msg)) if msg.contains("--delete")
            ));
        }

        let ok = build_ha_rule_update_payload(&ClusterHaRuleUpdateArgs {
            resources: Some("  vm:100,ct:101  ".into()),
            nodes: Some("  pve01:2  ".into()),
            delete: Some("  comment  ".into()),
            ..base()
        })
        .unwrap();
        assert_eq!(ok["resources"], "vm:100,ct:101");
        assert_eq!(ok["nodes"], "pve01:2");
        assert_eq!(ok["delete"], "comment");
    }
}
