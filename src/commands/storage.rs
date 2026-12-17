use std::io::Write;
use std::sync::Arc;

use chrono::{DateTime, Utc};
use futures::future::join_all;
use serde::Serialize;
use serde_json::{Map, Value};
use tokio::sync::Semaphore;

use crate::cli::{
    StorageArgs, StorageCommands, StorageContentArgs, StorageDefAddArgs, StorageDefUpdateArgs,
    StorageDownloadArgs, StorageRmArgs,
};
use crate::commands::node::insert_extra_json_pairs;
use crate::config::{select_nodes, NodeConfig, OutputFormat, ResolvedConfig};
use crate::error::{PvectlError, Result};
use crate::output::{format_bytes, style_status, write_output};
use crate::pve::client::DownloadUrlOptions;
use crate::pve::models::StorageEntry;
use crate::pve::MultiNodeCoordinator;

/// Dispatch `pvectl storage` (pool overview by default, or `content` / `download` / `rm`).
pub async fn run(args: StorageArgs, cfg: &ResolvedConfig, out: &mut dyn Write) -> Result<()> {
    match args.command {
        None => run_list(args, cfg, out).await,
        Some(StorageCommands::Content(c)) => run_content(c, cfg, out).await,
        Some(StorageCommands::Download(d)) => run_download(d, cfg, out).await,
        Some(StorageCommands::Rm(r)) => run_rm(r, cfg, out).await,
        Some(StorageCommands::Add(a)) => run_def_add(a, cfg, out).await,
        Some(StorageCommands::Update(u)) => run_def_update(u, cfg, out).await,
        Some(StorageCommands::RmDef { storage }) => run_def_rm(&storage, cfg, out).await,
    }
}

fn resolve_single_node<'a>(cfg: &'a ResolvedConfig, cmd: &str) -> Result<&'a NodeConfig> {
    if let Some(default_name) = cfg.default_node.as_deref() {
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
        "{cmd} requires --node <NODE> when multiple nodes are configured"
    )))
}

async fn run_content(
    args: StorageContentArgs,
    cfg: &ResolvedConfig,
    out: &mut dyn Write,
) -> Result<()> {
    let storage = args.storage.trim();
    if storage.is_empty() {
        return Err(PvectlError::InvalidInput(
            "storage name must not be empty".to_string(),
        ));
    }
    if args.content.as_deref().is_some_and(|c| c.trim().is_empty()) {
        return Err(PvectlError::InvalidInput(
            "--content cannot be empty".to_string(),
        ));
    }
    let content_filter = args.content.as_deref().map(str::trim);

    let coord = MultiNodeCoordinator::from_config(cfg);
    let nodes = select_nodes(cfg, cfg.default_node.as_deref())?;
    let sem = Arc::new(Semaphore::new(cfg.concurrency.max(1)));

    let futures = nodes.into_iter().map(|node_cfg| {
        let sem = Arc::clone(&sem);
        let node_cfg = node_cfg.clone();
        let coord = &coord;
        async move {
            let _permit = sem.acquire().await.ok();
            let client = coord.client_for_node(&node_cfg)?;
            client
                .get_storage_content(&node_cfg.name, storage, content_filter)
                .await
        }
    });

    let results = join_all(futures).await;
    let mut entries = Vec::new();
    let mut errors = Vec::new();
    let mut succeeded = 0usize;

    for res in results {
        match res {
            Ok(list) => {
                succeeded += 1;
                entries.extend(list);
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

    entries.sort_by(|a, b| a.node.cmp(&b.node).then_with(|| a.volid.cmp(&b.volid)));

    let rows: Vec<Vec<String>> = entries
        .iter()
        .map(|e| {
            let content = e
                .content
                .as_deref()
                .filter(|s| !s.trim().is_empty())
                .unwrap_or("-")
                .to_string();
            let format = e
                .format
                .as_deref()
                .filter(|s| !s.trim().is_empty())
                .unwrap_or("-")
                .to_string();
            let size = e.size.map(format_bytes).unwrap_or_else(|| "-".to_string());
            let vmid = e
                .vmid
                .map(|id| id.to_string())
                .unwrap_or_else(|| "-".to_string());
            let created = e
                .ctime
                .and_then(|ts| DateTime::<Utc>::from_timestamp(ts, 0))
                .map(|dt| dt.format("%Y-%m-%d %H:%M:%S UTC").to_string())
                .unwrap_or_else(|| "-".to_string());
            vec![
                e.node.clone(),
                e.volid.clone(),
                content,
                format,
                size,
                vmid,
                created,
            ]
        })
        .collect();

    write_output(
        out,
        cfg.output,
        &[
            "NODE", "VOLID", "CONTENT", "FORMAT", "SIZE", "VMID", "CREATED",
        ],
        rows,
        &entries,
    )
}

async fn run_download(
    args: StorageDownloadArgs,
    cfg: &ResolvedConfig,
    out: &mut dyn Write,
) -> Result<()> {
    let storage = args.storage.trim();
    if storage.is_empty() {
        return Err(PvectlError::InvalidInput(
            "storage name must not be empty".to_string(),
        ));
    }
    let url = args.url.trim();
    if !(url.starts_with("http://") || url.starts_with("https://")) {
        return Err(PvectlError::InvalidInput(format!(
            "invalid download URL '{url}': expected http:// or https://"
        )));
    }
    let filename = args.filename.trim();
    if filename.is_empty()
        || filename.contains('/')
        || filename.contains('\\')
        || filename.contains("..")
    {
        return Err(PvectlError::InvalidInput(format!(
            "invalid filename '{}': must be a plain filename without path separators",
            args.filename
        )));
    }
    let content_lower = args.content.trim().to_ascii_lowercase();
    if !matches!(content_lower.as_str(), "iso" | "vztmpl") {
        return Err(PvectlError::InvalidInput(format!(
            "invalid --content '{}': expected 'iso' or 'vztmpl'",
            args.content
        )));
    }
    let checksum = args
        .checksum
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());
    let checksum_algo = args
        .checksum_algorithm
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());
    if checksum_algo.is_some() && checksum.is_none() {
        return Err(PvectlError::InvalidInput(
            "--checksum-algorithm requires --checksum".to_string(),
        ));
    }

    let node_cfg = resolve_single_node(cfg, "storage download")?;
    let coord = MultiNodeCoordinator::from_config(cfg);
    let client = coord.client_for_node(node_cfg)?;

    let upid = client
        .download_storage_url(
            &node_cfg.name,
            storage,
            &DownloadUrlOptions {
                url,
                filename,
                content: &content_lower,
                checksum,
                checksum_algorithm: checksum_algo,
            },
        )
        .await?;

    let task_status = if args.wait {
        let st = client
            .wait_for_upid_value(&node_cfg.name, &upid, cfg.timeout_secs)
            .await?;
        Some(st.exitstatus.unwrap_or_else(|| "OK".to_string()))
    } else {
        None
    };

    #[derive(Serialize)]
    struct StorageDownloadResult {
        node: String,
        storage: String,
        url: String,
        filename: String,
        content: String,
        upid: Value,
        #[serde(skip_serializing_if = "Option::is_none")]
        task_status: Option<String>,
    }

    let res = StorageDownloadResult {
        node: node_cfg.name.clone(),
        storage: storage.to_string(),
        url: url.to_string(),
        filename: filename.to_string(),
        content: content_lower,
        upid,
        task_status: task_status.clone(),
    };

    if let Some(status) = task_status {
        let styled = if cfg.output == OutputFormat::Table {
            style_status(&status)
        } else {
            status
        };
        let rows = vec![vec![
            res.node.clone(),
            res.storage.clone(),
            res.filename.clone(),
            res.content.clone(),
            styled,
        ]];
        write_output(
            out,
            cfg.output,
            &["NODE", "STORAGE", "FILENAME", "CONTENT", "STATUS"],
            rows,
            &res,
        )
    } else {
        let upid_col = res.upid.as_str().unwrap_or("-").to_string();
        let rows = vec![vec![
            res.node.clone(),
            res.storage.clone(),
            res.filename.clone(),
            res.content.clone(),
            upid_col,
        ]];
        write_output(
            out,
            cfg.output,
            &["NODE", "STORAGE", "FILENAME", "CONTENT", "UPID"],
            rows,
            &res,
        )
    }
}

async fn run_rm(args: StorageRmArgs, cfg: &ResolvedConfig, out: &mut dyn Write) -> Result<()> {
    if !args.force {
        return Err(PvectlError::InvalidInput(
            "storage rm requires --force/--yes to confirm deletion".to_string(),
        ));
    }
    let volid = args.volid.trim();
    let (storage, rest) = volid.split_once(':').ok_or_else(|| {
        PvectlError::InvalidInput(format!(
            "invalid volume ID '{volid}': expected '<storage>:<volume>' (e.g. 'local:iso/debian.iso')"
        ))
    })?;
    if storage.trim().is_empty() || rest.trim().is_empty() {
        return Err(PvectlError::InvalidInput(format!(
            "invalid volume ID '{volid}': expected '<storage>:<volume>'"
        )));
    }

    let node_cfg = resolve_single_node(cfg, "storage rm")?;
    let coord = MultiNodeCoordinator::from_config(cfg);
    let client = coord.client_for_node(node_cfg)?;

    let result = client
        .delete_storage_content(&node_cfg.name, storage.trim(), volid)
        .await?;

    let task_status = if args.wait {
        if let Some(s) = result.as_str().filter(|s| s.trim().starts_with("UPID:")) {
            let st = client
                .wait_for_task(&node_cfg.name, s.trim(), cfg.timeout_secs)
                .await?;
            Some(st.exitstatus.unwrap_or_else(|| "OK".to_string()))
        } else {
            Some("deleted".to_string())
        }
    } else {
        None
    };

    #[derive(Serialize)]
    struct StorageRmResult {
        node: String,
        storage: String,
        volid: String,
        result: Value,
        #[serde(skip_serializing_if = "Option::is_none")]
        task_status: Option<String>,
    }

    let res = StorageRmResult {
        node: node_cfg.name.clone(),
        storage: storage.trim().to_string(),
        volid: volid.to_string(),
        result,
        task_status: task_status.clone(),
    };
    let status_col = task_status.unwrap_or_else(|| "deleted".to_string());
    let rows = vec![vec![
        res.node.clone(),
        res.storage.clone(),
        res.volid.clone(),
        status_col,
    ]];
    write_output(
        out,
        cfg.output,
        &["NODE", "STORAGE", "VOLID", "STATUS"],
        rows,
        &res,
    )
}

pub(crate) fn build_storage_def_add_payload(args: &StorageDefAddArgs) -> Result<Value> {
    let storage = args.storage.trim();
    let storage_type = args.storage_type.trim();
    if storage.is_empty() || storage_type.is_empty() {
        return Err(PvectlError::InvalidInput(
            "storage ID and --type must not be empty".to_string(),
        ));
    }
    let mut map = Map::new();
    map.insert("storage".to_string(), Value::String(storage.to_string()));
    map.insert("type".to_string(), Value::String(storage_type.to_string()));
    if let Some(c) = &args.content {
        map.insert("content".to_string(), Value::String(c.clone()));
    }
    if let Some(n) = &args.nodes {
        map.insert("nodes".to_string(), Value::String(n.clone()));
    }
    if let Some(e) = args.enable {
        map.insert("disable".to_string(), Value::from(u8::from(!e)));
    }
    insert_extra_json_pairs(&args.extra, &mut map)?;
    Ok(Value::Object(map))
}

pub(crate) fn build_storage_def_update_payload(args: &StorageDefUpdateArgs) -> Result<Value> {
    let mut map = Map::new();
    if let Some(c) = &args.content {
        map.insert("content".to_string(), Value::String(c.clone()));
    }
    if let Some(n) = &args.nodes {
        map.insert("nodes".to_string(), Value::String(n.clone()));
    }
    if let Some(e) = args.enable {
        map.insert("disable".to_string(), Value::from(u8::from(!e)));
    }
    if let Some(d) = &args.delete {
        map.insert("delete".to_string(), Value::String(d.clone()));
    }
    insert_extra_json_pairs(&args.extra, &mut map)?;
    if map.is_empty() {
        return Err(PvectlError::InvalidInput(
            "storage update requires at least one field to update".to_string(),
        ));
    }
    Ok(Value::Object(map))
}

fn render_storage_def_action(
    storage: &str,
    action: &str,
    detail: Option<&str>,
    format: OutputFormat,
    out: &mut dyn Write,
) -> Result<()> {
    #[derive(Serialize)]
    struct StorageDefResult {
        storage: String,
        action: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        detail: Option<String>,
    }
    let res = StorageDefResult {
        storage: storage.to_string(),
        action: action.to_string(),
        detail: detail.map(ToString::to_string),
    };
    let rows = vec![vec![
        res.storage.clone(),
        res.action.clone(),
        detail.unwrap_or("-").to_string(),
    ]];
    write_output(out, format, &["STORAGE", "ACTION", "DETAIL"], rows, &res)
}

async fn run_def_add(
    args: StorageDefAddArgs,
    cfg: &ResolvedConfig,
    out: &mut dyn Write,
) -> Result<()> {
    let payload = build_storage_def_add_payload(&args)?;
    let nodes = select_nodes(cfg, cfg.default_node.as_deref())?;
    let coord = MultiNodeCoordinator::from_config(cfg);
    let client = coord.client_for_node(nodes[0])?;
    client.add_storage_definition(&payload).await?;
    render_storage_def_action(
        args.storage.trim(),
        "created",
        Some(args.storage_type.trim()),
        cfg.output,
        out,
    )
}

async fn run_def_update(
    args: StorageDefUpdateArgs,
    cfg: &ResolvedConfig,
    out: &mut dyn Write,
) -> Result<()> {
    let storage = args.storage.trim();
    if storage.is_empty() {
        return Err(PvectlError::InvalidInput(
            "storage ID must not be empty".to_string(),
        ));
    }
    let payload = build_storage_def_update_payload(&args)?;
    let nodes = select_nodes(cfg, cfg.default_node.as_deref())?;
    let coord = MultiNodeCoordinator::from_config(cfg);
    let client = coord.client_for_node(nodes[0])?;
    client.update_storage_definition(storage, &payload).await?;
    render_storage_def_action(storage, "updated", None, cfg.output, out)
}

async fn run_def_rm(storage: &str, cfg: &ResolvedConfig, out: &mut dyn Write) -> Result<()> {
    let trimmed = storage.trim();
    if trimmed.is_empty() {
        return Err(PvectlError::InvalidInput(
            "storage ID must not be empty".to_string(),
        ));
    }
    let nodes = select_nodes(cfg, cfg.default_node.as_deref())?;
    let coord = MultiNodeCoordinator::from_config(cfg);
    let client = coord.client_for_node(nodes[0])?;
    client.delete_storage_definition(trimmed).await?;
    render_storage_def_action(trimmed, "deleted", None, cfg.output, out)
}

/// List and inspect storage pools across configured Proxmox nodes.
async fn run_list(args: StorageArgs, cfg: &ResolvedConfig, out: &mut dyn Write) -> Result<()> {
    if args.content.as_deref().is_some_and(|c| c.trim().is_empty()) {
        return Err(PvectlError::InvalidInput(
            "--content cannot be empty".to_string(),
        ));
    }

    let coord = MultiNodeCoordinator::from_config(cfg);
    let nodes = select_nodes(cfg, cfg.default_node.as_deref())?;
    let sem = Arc::new(Semaphore::new(cfg.concurrency.max(1)));

    let futures = nodes.into_iter().map(|node_cfg| {
        let sem = Arc::clone(&sem);
        let node_cfg = node_cfg.clone();
        let coord = &coord;
        async move {
            let _permit = sem.acquire().await.ok();
            let client = coord.client_for_node(&node_cfg)?;
            client.get_storages(&node_cfg.name).await
        }
    });

    let results = join_all(futures).await;
    let mut storages = Vec::new();
    let mut errors = Vec::new();
    let mut succeeded: usize = 0;

    for res in results {
        match res {
            Ok(entries) => {
                succeeded += 1;
                storages.extend(filter_storages(
                    &entries,
                    args.content.as_deref(),
                    args.active,
                ));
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

    storages.sort_by(|a, b| a.node.cmp(&b.node).then_with(|| a.storage.cmp(&b.storage)));

    let rows: Vec<Vec<String>> = storages
        .iter()
        .map(|s| {
            let status_raw = s.display_status();
            let status = if cfg.output == OutputFormat::Table {
                style_status(status_raw)
            } else {
                status_raw.to_string()
            };
            let used = s.used.map(format_bytes).unwrap_or_else(|| "-".to_string());
            let avail = s.avail.map(format_bytes).unwrap_or_else(|| "-".to_string());
            let total = s.total.map(format_bytes).unwrap_or_else(|| "-".to_string());
            let pct = s
                .usage_percent()
                .map(|p| format!("{p:.1}%"))
                .unwrap_or_else(|| "-".to_string());
            let st_type = s.storage_type.clone().unwrap_or_else(|| "-".to_string());
            let content = s
                .content
                .as_deref()
                .filter(|c| !c.trim().is_empty())
                .unwrap_or("-")
                .to_string();
            vec![
                s.node.clone(),
                s.storage.clone(),
                st_type,
                status,
                used,
                avail,
                total,
                pct,
                content,
            ]
        })
        .collect();

    write_output(
        out,
        cfg.output,
        &[
            "NODE", "STORAGE", "TYPE", "STATUS", "USED", "AVAIL", "TOTAL", "USE%", "CONTENT",
        ],
        rows,
        &storages,
    )
}

/// Filter Proxmox storage entries by content type and/or active state.
pub fn filter_storages(
    entries: &[StorageEntry],
    content: Option<&str>,
    active_only: bool,
) -> Vec<StorageEntry> {
    let needle = content.map(str::trim).filter(|s| !s.is_empty());
    entries
        .iter()
        .filter(|entry| {
            (!active_only || entry.is_active()) && needle.is_none_or(|c| entry.has_content(c))
        })
        .cloned()
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(
        storage: &str,
        active: Option<u8>,
        enabled: Option<u8>,
        content: Option<&str>,
        used: Option<u64>,
        total: Option<u64>,
        used_fraction: Option<f64>,
    ) -> StorageEntry {
        StorageEntry {
            node: "pve04".to_string(),
            storage: storage.to_string(),
            storage_type: Some("dir".to_string()),
            content: content.map(ToString::to_string),
            active,
            enabled,
            used,
            avail: total.zip(used).map(|(t, u)| t.saturating_sub(u)),
            total,
            used_fraction,
            shared: Some(0),
        }
    }

    #[test]
    fn test_storage_entry_status_and_usage() {
        let active = entry(
            "local",
            Some(1),
            Some(1),
            Some("iso,vztmpl"),
            Some(25),
            Some(100),
            None,
        );
        assert!(active.is_active());
        assert_eq!(active.display_status(), "active");
        assert_eq!(active.usage_percent(), Some(25.0));

        let inactive = entry("nfs", Some(0), Some(1), None, None, Some(0), Some(0.42));
        assert!(!inactive.is_active());
        assert_eq!(inactive.display_status(), "inactive");
        assert!((inactive.usage_percent().unwrap() - 42.0).abs() < 1e-6);

        let disabled = entry("old", Some(1), Some(0), None, None, None, None);
        assert_eq!(disabled.display_status(), "disabled");
        assert_eq!(disabled.usage_percent(), None);

        let unknown = entry("unk", None, None, None, None, None, None);
        assert_eq!(unknown.display_status(), "unknown");
    }

    #[test]
    fn test_storage_entry_has_content_and_filter() {
        let local = entry(
            "local",
            Some(1),
            Some(1),
            Some("backup, iso , vztmpl"),
            None,
            None,
            None,
        );
        let lvm = entry(
            "local-lvm",
            Some(1),
            Some(1),
            Some("images,rootdir"),
            None,
            None,
            None,
        );
        let nfs = entry(
            "nfs-bak",
            Some(0),
            Some(1),
            Some("backup,iso"),
            None,
            None,
            None,
        );
        let empty = entry("empty", Some(1), Some(1), None, None, None, None);

        assert!(local.has_content("ISO"));
        assert!(local.has_content("  vztmpl "));
        assert!(!local.has_content("images"));
        assert!(!local.has_content("  "));
        assert!(!empty.has_content("iso"));

        let all = vec![local, lvm, nfs, empty];
        assert_eq!(filter_storages(&all, None, false).len(), 4);
        assert_eq!(
            filter_storages(&all, Some("iso"), false)
                .into_iter()
                .map(|s| s.storage)
                .collect::<Vec<_>>(),
            vec!["local", "nfs-bak"]
        );
        assert_eq!(
            filter_storages(&all, None, true)
                .into_iter()
                .map(|s| s.storage)
                .collect::<Vec<_>>(),
            vec!["local", "local-lvm", "empty"]
        );
        assert_eq!(
            filter_storages(&all, Some("ISO"), true)
                .into_iter()
                .map(|s| s.storage)
                .collect::<Vec<_>>(),
            vec!["local"]
        );
        assert!(filter_storages(&all, Some("snippets"), false).is_empty());
    }
}
