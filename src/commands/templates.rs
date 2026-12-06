use std::io::Write;
use std::sync::Arc;

use futures::future::join_all;
use tokio::sync::Semaphore;

use crate::cli::TemplatesArgs;
use crate::config::{select_nodes, ResolvedConfig};
use crate::error::Result;
use crate::output::{format_bytes, write_output};
use crate::pve::models::TemplateInfo;
use crate::pve::MultiNodeCoordinator;

pub async fn run(args: TemplatesArgs, cfg: &ResolvedConfig, out: &mut dyn Write) -> Result<()> {
    let coord = MultiNodeCoordinator::from_config(cfg);
    let nodes = select_nodes(cfg, cfg.default_node.as_deref())?;
    let sem = Arc::new(Semaphore::new(cfg.concurrency.max(1)));
    let storage_filter = args.storage.clone();

    let tasks = nodes.into_iter().map(|node_cfg| {
        let sem = Arc::clone(&sem);
        let node_cfg = node_cfg.clone();
        let storage_filter = storage_filter.clone();
        let coord = &coord;
        async move {
            let _permit = sem.acquire().await.ok();
            let client = coord.client_for_node(&node_cfg)?;
            let storages = if let Some(ref s) = storage_filter {
                vec![s.clone()]
            } else {
                client
                    .get_storages(&node_cfg.name)
                    .await?
                    .into_iter()
                    .filter(|s| {
                        s.content
                            .as_deref()
                            .map(|c| c.split(',').any(|p| p.trim() == "vztmpl"))
                            .unwrap_or(true)
                    })
                    .map(|s| s.storage)
                    .collect()
            };

            let mut out_items = Vec::new();
            for st in storages {
                if let Ok(mut list) = client.get_templates(&node_cfg.name, &st).await {
                    out_items.append(&mut list);
                }
            }
            Ok::<Vec<TemplateInfo>, crate::error::PvectlError>(out_items)
        }
    });

    let results = join_all(tasks).await;
    let mut templates = Vec::new();
    let mut errors = Vec::new();
    for res in results {
        match res {
            Ok(mut items) => templates.append(&mut items),
            Err(e) => errors.push(e),
        }
    }

    if templates.is_empty() && !errors.is_empty() {
        return Err(errors.remove(0));
    }

    templates.sort_by(|a, b| a.node.cmp(&b.node).then_with(|| a.volid.cmp(&b.volid)));

    let rows: Vec<Vec<String>> = templates
        .iter()
        .map(|t| {
            vec![
                t.node.clone(),
                t.storage.clone(),
                t.volid.clone(),
                t.size.map(format_bytes).unwrap_or_else(|| "-".to_string()),
            ]
        })
        .collect();

    write_output(
        out,
        cfg.output,
        &["NODE", "STORAGE", "VOLID", "SIZE"],
        rows,
        &templates,
    )
}
