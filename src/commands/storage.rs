use std::io::Write;
use std::sync::Arc;

use futures::future::join_all;
use tokio::sync::Semaphore;

use crate::cli::StorageArgs;
use crate::config::{select_nodes, OutputFormat, ResolvedConfig};
use crate::error::{PvectlError, Result};
use crate::output::{format_bytes, style_status, write_output};
use crate::pve::models::StorageEntry;
use crate::pve::MultiNodeCoordinator;

/// List and inspect storage pools across configured Proxmox nodes.
pub async fn run(args: StorageArgs, cfg: &ResolvedConfig, out: &mut dyn Write) -> Result<()> {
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
