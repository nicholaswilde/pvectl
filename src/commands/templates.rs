use std::cmp::Ordering;
use std::collections::{BTreeMap, HashMap};
use std::future::Future;
use std::io::Write;
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use futures::future::join_all;
use globset::GlobBuilder;
use serde::Serialize;
use tokio::sync::Semaphore;

use crate::cli::{
    CtExportArgs, ExportCompress, TemplatesArgs, TemplatesCommands, TemplatesPruneArgs,
    TemplatesRefreshArgs, TemplatesUploadArgs,
};
use crate::config::{select_nodes, NodeConfig, OutputFormat, ResolvedConfig, ResolvedLxcDefaults};
use crate::error::{PvectlError, Result};
use crate::output::{format_bytes, style_status, write_output};
use crate::pve::client::ProxmoxClient;
use crate::pve::models::{ClusterStatus, GuestKind, TaskEntry, TemplateInfo};
use crate::pve::MultiNodeCoordinator;
use crate::ssh::SshOptions;

use super::ct::{
    self, build_net0_value, format_pct_display, natural_cmp, non_empty_ssh_err, pct_exec_vec,
    poll_dhcp_ipv4, resolve_expected_guest_fast_path, resolve_template_volid, rollback_ct,
    template_filename, verify_fast_path_guest_status, RemoteRunner, SshRunner, DHCP_POLL_ATTEMPTS,
    DHCP_POLL_INTERVAL,
};

#[derive(Debug, Clone, Serialize)]
pub struct TemplateExportResult {
    pub node: String,
    pub vmid: u64,
    pub dest: String,
    pub dumpdir: String,
    pub path: String,
    pub volid: String,
    pub compress: ExportCompress,
    pub status: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub skipped_reason: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub active_vzdump: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub command: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct TemplateRefreshResult {
    pub node: String,
    pub storage: String,
    pub builder_vmid: String,
    pub base: String,
    pub base_volid: String,
    pub dest: String,
    pub dumpdir: String,
    pub path: String,
    pub volid: String,
    pub compress: ExportCompress,
    pub status: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub skipped_reason: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub active_vzdump: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pct_create: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pruned: Option<Vec<TemplatePruneItem>>,
}

#[derive(Debug, Clone, Serialize)]
pub struct TemplateUploadResult {
    pub node: String,
    pub storage: String,
    pub filename: String,
    pub volid: String,
    pub size: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub upid: Option<String>,
    pub status: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct TemplatePrunePlan {
    pub kept: Vec<TemplateInfo>,
    pub to_delete: Vec<TemplateInfo>,
}

#[derive(Debug, Clone, Serialize)]
pub struct TemplatePruneItem {
    pub node: String,
    pub storage: String,
    pub volid: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ctime: Option<i64>,
    pub status: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct TemplatePruneSummary {
    pub keep: usize,
    #[serde(rename = "match", skip_serializing_if = "Option::is_none")]
    pub match_pattern: Option<String>,
    pub dry_run: bool,
    pub kept: Vec<String>,
    pub pruned: Vec<TemplatePruneItem>,
}

pub async fn run(args: TemplatesArgs, cfg: &ResolvedConfig, out: &mut dyn Write) -> Result<()> {
    match args.command {
        None => run_list(args.storage, cfg, out).await,
        Some(TemplatesCommands::Ls { storage }) => {
            run_list(storage.or(args.storage), cfg, out).await
        }
        Some(TemplatesCommands::Upload(upload_args)) => {
            if args.storage.is_some() {
                return Err(PvectlError::InvalidInput(
                    "pass --storage after 'templates upload'".to_string(),
                ));
            }
            run_upload(upload_args, cfg, out).await
        }
        Some(TemplatesCommands::Prune(prune_args)) => {
            if args.storage.is_some() {
                return Err(PvectlError::InvalidInput(
                    "pass --storage after 'templates prune'".to_string(),
                ));
            }
            run_prune(prune_args, cfg, out).await
        }
        Some(TemplatesCommands::Refresh(refresh_args)) => {
            if args.storage.is_some() {
                return Err(PvectlError::InvalidInput(
                    "pass --storage after 'templates refresh'".to_string(),
                ));
            }
            run_refresh(refresh_args, cfg, out).await
        }
    }
}

async fn fetch_templates(
    storage_filter: Option<String>,
    cfg: &ResolvedConfig,
) -> Result<Vec<TemplateInfo>> {
    let coord = MultiNodeCoordinator::from_config(cfg);
    let nodes = select_nodes(cfg, cfg.default_node.as_deref())?;
    let sem = Arc::new(Semaphore::new(cfg.concurrency.max(1)));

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
            Ok::<Vec<TemplateInfo>, PvectlError>(out_items)
        }
    });

    let results = join_all(tasks).await;
    let mut succeeded = 0usize;
    let mut templates = Vec::new();
    let mut errors = Vec::new();
    for res in results {
        match res {
            Ok(mut items) => {
                succeeded += 1;
                templates.append(&mut items);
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

    templates.sort_by(|a, b| a.node.cmp(&b.node).then_with(|| a.volid.cmp(&b.volid)));
    Ok(templates)
}

async fn run_list(
    storage_filter: Option<String>,
    cfg: &ResolvedConfig,
    out: &mut dyn Write,
) -> Result<()> {
    let templates = fetch_templates(storage_filter, cfg).await?;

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

/// Filter active Proxmox tasks for running `vzdump` backup/export jobs.
pub fn filter_active_vzdump_tasks(tasks: &[TaskEntry]) -> Vec<TaskEntry> {
    tasks
        .iter()
        .filter(|t| t.is_running() && t.task_type.eq_ignore_ascii_case("vzdump"))
        .cloned()
        .collect()
}

/// Filter active Proxmox tasks targeting a specific `vmid`.
pub(crate) fn filter_active_vmid_tasks(tasks: &[TaskEntry], vmid: u64) -> Vec<TaskEntry> {
    let vmid_str = vmid.to_string();
    tasks
        .iter()
        .filter(|t| t.is_running() && t.id.as_deref() == Some(vmid_str.as_str()))
        .cloned()
        .collect()
}

pub(crate) async fn find_active_vzdump_tasks(
    client: &ProxmoxClient,
    node: &str,
) -> Result<Vec<TaskEntry>> {
    let active = client
        .get_tasks(node, 100, false, None, Some("active"))
        .await?;
    Ok(filter_active_vzdump_tasks(&active))
}

pub(crate) fn format_active_vzdump_warning(node: &str, tasks: &[TaskEntry]) -> String {
    let first = &tasks[0];
    let user = first.user.as_deref().unwrap_or("unknown");
    let id = first.id.as_deref().unwrap_or("-");
    format!(
        "active vzdump task on node '{node}': {} (user: {user}, id: {id})",
        first.upid
    )
}

/// Ensure neither a node-wide `vzdump` task nor a VMID-scoped task is currently running.
pub(crate) async fn ensure_no_conflicting_backup_tasks(
    client: &ProxmoxClient,
    node: &str,
    vmid: u64,
) -> Result<()> {
    let active = client
        .get_tasks(node, 100, false, None, Some("active"))
        .await?;
    let vzdump = filter_active_vzdump_tasks(&active);
    if !vzdump.is_empty() {
        return Err(PvectlError::Other(format!(
            "{}; wait for active vzdump task to finish",
            format_active_vzdump_warning(node, &vzdump)
        )));
    }
    let vmid_tasks = filter_active_vmid_tasks(&active, vmid);
    if let Some(first) = vmid_tasks.first() {
        return Err(PvectlError::Other(format!(
            "active task '{}' ({}) already running for VMID {vmid} on node '{node}'",
            first.upid, first.task_type
        )));
    }
    Ok(())
}

/// Validate and normalize a destination template filename, appending the archive extension if omitted.
pub fn normalize_template_dest(dest: &str, compress: ExportCompress) -> Result<String> {
    let trimmed = dest.trim();
    if trimmed.is_empty() {
        return Err(PvectlError::InvalidInput(
            "destination template name must not be empty".to_string(),
        ));
    }
    if trimmed.contains('/') || trimmed.contains('\\') || trimmed.contains("..") {
        return Err(PvectlError::InvalidInput(format!(
            "destination template name '{trimmed}' must be a filename without path separators or '..'"
        )));
    }
    if !trimmed
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'+' | b'-'))
    {
        return Err(PvectlError::InvalidInput(format!(
            "destination template name '{trimmed}' contains unsupported characters"
        )));
    }

    let expected_ext = compress.archive_ext();
    for suffix in [".tar.zst", ".tar.gz", ".tar.lzo", ".tar"] {
        if let Some(stem) = trimmed.strip_suffix(suffix) {
            if stem.is_empty() {
                return Err(PvectlError::InvalidInput(format!(
                    "destination template name '{trimmed}' must include a filename before '{suffix}'"
                )));
            }
            if suffix == expected_ext {
                return Ok(trimmed.to_string());
            }
            return Err(PvectlError::InvalidInput(format!(
                "destination '{trimmed}' extension '{suffix}' does not match --compress ({expected_ext})"
            )));
        }
    }

    Ok(format!("{trimmed}{expected_ext}"))
}

/// Validate that `--dumpdir` is a clean absolute POSIX directory path without `..` segments.
pub fn validate_dumpdir(dumpdir: &str) -> Result<String> {
    let trimmed = dumpdir.trim();
    if trimmed.is_empty() || !trimmed.starts_with('/') {
        return Err(PvectlError::InvalidInput(format!(
            "--dumpdir '{trimmed}' must be an absolute path"
        )));
    }
    if trimmed.bytes().any(|b| matches!(b, b'\0' | b'\r' | b'\n')) {
        return Err(PvectlError::InvalidInput(
            "--dumpdir contains invalid control characters".to_string(),
        ));
    }
    if trimmed.split('/').any(|seg| seg == "..") {
        return Err(PvectlError::InvalidInput(format!(
            "--dumpdir '{trimmed}' must not contain '..'"
        )));
    }
    if trimmed == "/" {
        return Ok("/".to_string());
    }
    Ok(trimmed.trim_end_matches('/').to_string())
}

fn join_dumpdir_file(dumpdir: &str, filename: &str) -> String {
    let prefix = dumpdir.trim_end_matches('/');
    format!("{prefix}/{filename}")
}

fn validate_metadata_token(tok: &str, label: &str) -> Result<String> {
    if tok.is_empty()
        || tok.contains("..")
        || !tok
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'+' | b'-'))
    {
        return Err(PvectlError::Other(format!(
            "unexpected {label} in guest OS metadata: '{tok}'"
        )));
    }
    Ok(tok.to_string())
}

/// Parse `<os_id> <os_ver> <os_arch>` captured from the temporary builder container.
pub fn parse_os_metadata(stdout: &str) -> Result<(String, String, String)> {
    let parts: Vec<&str> = stdout.split_whitespace().collect();
    if parts.len() < 3 {
        return Err(PvectlError::Other(format!(
            "failed parsing guest OS metadata from '{}'",
            stdout.trim()
        )));
    }
    let os_id = validate_metadata_token(parts[0], "OS ID")?.to_ascii_lowercase();
    let os_ver = validate_metadata_token(parts[1], "OS version")?;
    let raw_arch = validate_metadata_token(parts[2], "architecture")?;
    let os_arch = ct::normalize_arch(&raw_arch)
        .map(str::to_string)
        .unwrap_or_else(|| raw_arch.to_ascii_lowercase());
    Ok((os_id, os_ver, os_arch))
}

/// Choose the next non-colliding Proxmox-style template filename (`<os>-<major>-standard_<ver>-<n>_<arch>.tar.*`).
pub fn next_template_filename(
    os_id: &str,
    os_ver: &str,
    os_arch: &str,
    compress: ExportCompress,
    existing_files: &[String],
) -> String {
    let major = os_ver.split('.').next().unwrap_or(os_ver);
    let ext = compress.archive_ext();
    let mut instance = 1u32;
    loop {
        let candidate = format!("{os_id}-{major}-standard_{os_ver}-{instance}_{os_arch}{ext}");
        if !existing_files.iter().any(|f| f == &candidate) {
            return candidate;
        }
        instance += 1;
    }
}

/// POSIX shell script run inside the builder container to upgrade packages and sanitize state.
pub fn render_sanitize_script() -> &'static str {
    "set -eu; \
     export DEBIAN_FRONTEND=noninteractive; \
     apt-get update && \
     apt-get -o Dpkg::Options::=\"--force-confdef\" -o Dpkg::Options::=\"--force-confold\" dist-upgrade -y && \
     apt-get autoremove -y && \
     apt-get clean && \
     rm -rf /var/lib/apt/lists/* /etc/ssh/ssh_host_* /var/lib/dbus/machine-id && \
     truncate -s 0 /etc/machine-id && \
     (truncate -s 0 /root/.bash_history 2>/dev/null || rm -f /root/.bash_history)"
}

/// POSIX shell script run inside the builder container to emit `<id> <version> <arch>`.
pub fn render_os_metadata_script() -> &'static str {
    ". /etc/os-release; \
     ver=\"${VERSION_ID:-unknown}\"; \
     if [ -f /etc/debian_version ]; then \
       dv=$(cat /etc/debian_version); \
       case \"$dv\" in [0-9]*) case \"$dv\" in */*) ;; *) ver=\"$dv\" ;; esac ;; esac; \
     fi; \
     arch=$(dpkg --print-architecture 2>/dev/null || uname -m); \
     printf '%s %s %s\\n' \"${ID:-linux}\" \"$ver\" \"$arch\""
}

/// Build host-side POSIX command to export `vmid` via `vzdump --mode stop` and rename cleanly.
pub fn build_vzdump_export_cmd(
    vmid: u64,
    compress: ExportCompress,
    dumpdir: &str,
    dest_filename: &str,
    force: bool,
) -> Vec<String> {
    let script = r#"set -eu
vmid="$1"
comp="$2"
dumpdir="$3"
ext="$4"
dest="$5"
force="$6"
dest_path="${dumpdir%/}/${dest}"
if [ "$force" != "1" ] && [ -e "$dest_path" ]; then
  echo "destination template already exists: $dest_path (pass --force to overwrite)" >&2
  exit 1
fi
mkdir -p -- "$dumpdir"
vzdump "$vmid" --mode stop --compress "$comp" --dumpdir "$dumpdir"
dump_file=$(ls -1t "${dumpdir%/}/vzdump-lxc-${vmid}-"*"${ext}" 2>/dev/null | head -n 1 || true)
if [ -z "$dump_file" ] || [ ! -f "$dump_file" ]; then
  echo "vzdump archive not found in $dumpdir for CT $vmid" >&2
  exit 1
fi
mv -f -- "$dump_file" "$dest_path"
stem="${dump_file%"$ext"}"
rm -f -- "${stem}.log" "${stem}.notes""#;

    vec![
        "sh".to_string(),
        "-c".to_string(),
        script.to_string(),
        "_".to_string(),
        vmid.to_string(),
        compress.vzdump_arg().to_string(),
        dumpdir.to_string(),
        compress.archive_ext().to_string(),
        dest_filename.to_string(),
        if force { "1" } else { "0" }.to_string(),
    ]
}

/// Build `pct create` arguments for the temporary template-builder container.
pub fn build_builder_pct_create_args(
    vmid: &str,
    base_template: &str,
    storage: &str,
    bridge: &str,
    defaults: &ResolvedLxcDefaults,
) -> Vec<String> {
    let net0 = build_net0_value(bridge, "dhcp", None, &defaults.ip6);
    let mut out = vec![
        "create".to_string(),
        vmid.to_string(),
        base_template.to_string(),
        "--hostname".to_string(),
        "template-builder".to_string(),
        "--storage".to_string(),
        storage.to_string(),
        "--rootfs".to_string(),
        format!("{storage}:{}", defaults.rootfs_gb),
        "--memory".to_string(),
        defaults.memory.to_string(),
        "--cores".to_string(),
        defaults.cores.to_string(),
        "--net0".to_string(),
        net0,
        "--unprivileged".to_string(),
        if defaults.unprivileged { "1" } else { "0" }.to_string(),
    ];

    if let Some(ns) = defaults.nameserver.as_deref() {
        if !ns.trim().is_empty() {
            out.push("--nameserver".to_string());
            out.push(ns.trim().to_string());
        }
    }

    if defaults.nesting {
        out.push("--features".to_string());
        out.push("nesting=1".to_string());
    }

    out
}

fn export_ssh_options(cfg: &ResolvedConfig) -> SshOptions {
    let timeout = if cfg.timeout_secs == 0 {
        0
    } else {
        cfg.timeout_secs.max(600)
    };
    SshOptions::from_config(cfg, timeout, false)
}

fn style_workflow_status(status: &str, format: OutputFormat) -> String {
    if format != OutputFormat::Table {
        return status.to_string();
    }
    match status {
        "exported" | "refreshed" | "uploaded" | "deleted" => {
            style_status("running").replace("running", status)
        }
        "skipped" => style_status("stopped").replace("stopped", status),
        _ => style_status(status),
    }
}

/// Export an existing LXC container into a reusable OS template archive (`pvectl ct export`).
pub async fn run_ct_export(
    args: CtExportArgs,
    cfg: &ResolvedConfig,
    out: &mut dyn Write,
) -> Result<()> {
    let dest_filename = normalize_template_dest(&args.dest, args.compress)?;
    let dumpdir = validate_dumpdir(&args.dumpdir)?;

    let coord = MultiNodeCoordinator::from_config(cfg);
    let (mut guest, node_cfg, client) =
        resolve_expected_guest_fast_path(&coord, cfg, &args.target, GuestKind::Lxc).await?;
    verify_fast_path_guest_status(&client, &mut guest, GuestKind::Lxc).await?;

    let dest_path = join_dumpdir_file(&dumpdir, &dest_filename);
    let volid = format!("{}:vztmpl/{dest_filename}", args.storage);

    let active_vzdump = find_active_vzdump_tasks(&client, &guest.node).await?;
    if !active_vzdump.is_empty() {
        let reason = format_active_vzdump_warning(&guest.node, &active_vzdump);
        eprintln!("warning: {reason}; skipping export");
        let res = TemplateExportResult {
            node: guest.node.clone(),
            vmid: guest.vmid,
            dest: dest_filename,
            dumpdir,
            path: dest_path,
            volid,
            compress: args.compress,
            status: "skipped".to_string(),
            skipped_reason: Some(reason),
            active_vzdump: Some(active_vzdump[0].upid.clone()),
            command: None,
        };
        return write_export_result(out, cfg.output, &res);
    }

    let cmd_preview = format!(
        "vzdump {} --mode stop --compress {} --dumpdir {} -> {}",
        guest.vmid,
        args.compress.vzdump_arg(),
        dumpdir,
        dest_path
    );

    if args.dry_run {
        let res = TemplateExportResult {
            node: guest.node.clone(),
            vmid: guest.vmid,
            dest: dest_filename,
            dumpdir,
            path: dest_path,
            volid,
            compress: args.compress,
            status: "dry-run".to_string(),
            skipped_reason: None,
            active_vzdump: None,
            command: Some(cmd_preview.clone()),
        };
        if cfg.output == OutputFormat::Json {
            serde_json::to_writer_pretty(&mut *out, &res)?;
            writeln!(out)?;
        } else {
            writeln!(
                out,
                "[dry-run node={} vmid={}] {cmd_preview}",
                res.node, res.vmid
            )?;
        }
        return Ok(());
    }

    let runner = SshRunner;
    let ssh_opts = export_ssh_options(cfg);
    let export_cmd = build_vzdump_export_cmd(
        guest.vmid,
        args.compress,
        &dumpdir,
        &dest_filename,
        args.force,
    );
    let ssh_out = runner
        .exec(node_cfg.effective_ssh_host(), &export_cmd, None, &ssh_opts)
        .await?;
    if ssh_out.exit_code != 0 {
        return Err(PvectlError::ExecFailed {
            exit_code: ssh_out.exit_code,
            message: non_empty_ssh_err(&ssh_out, "vzdump export"),
        });
    }

    if let Err(e) = client.get_templates(&guest.node, &args.storage).await {
        eprintln!(
            "warning: failed refreshing storage '{}' on '{}': {e}",
            args.storage, guest.node
        );
    }

    let res = TemplateExportResult {
        node: guest.node,
        vmid: guest.vmid,
        dest: dest_filename,
        dumpdir,
        path: dest_path,
        volid,
        compress: args.compress,
        status: "exported".to_string(),
        skipped_reason: None,
        active_vzdump: None,
        command: None,
    };
    write_export_result(out, cfg.output, &res)
}

fn write_export_result(
    out: &mut dyn Write,
    format: OutputFormat,
    res: &TemplateExportResult,
) -> Result<()> {
    let rows = vec![vec![
        res.node.clone(),
        res.vmid.to_string(),
        res.dest.clone(),
        res.volid.clone(),
        style_workflow_status(&res.status, format),
    ]];
    write_output(
        out,
        format,
        &["NODE", "VMID", "DEST", "VOLID", "STATUS"],
        rows,
        res,
    )
}

/// Derive a prune pattern matching the refreshed template family (e.g. `debian-13-standard_`).
pub fn derive_refresh_prune_pattern(base_raw: &str, base_volid: &str) -> String {
    let trimmed = base_raw.trim();
    if !trimmed.is_empty() && !ct::is_explicit_template_ref(trimmed) {
        return trimmed.to_string();
    }
    let filename = template_filename(if !base_volid.is_empty() {
        base_volid
    } else {
        trimmed
    });
    if let Some((prefix, _)) = filename.split_once('_') {
        if !prefix.is_empty() {
            return format!("{prefix}_");
        }
    }
    for ext in UPLOAD_ARCHIVE_EXTS {
        if let Some(stem) = filename.strip_suffix(ext) {
            if !stem.is_empty() {
                return stem.to_string();
            }
        }
    }
    filename.to_string()
}

async fn delete_template_item(
    client: &ProxmoxClient,
    item: &TemplateInfo,
    timeout_secs: u64,
) -> Result<TemplatePruneItem> {
    let upid_val = client
        .delete_storage_content(&item.node, &item.storage, &item.volid)
        .await?;
    if let Some(upid) = upid_val.as_str().map(str::trim).filter(|s| !s.is_empty()) {
        client.wait_for_task(&item.node, upid, timeout_secs).await?;
    }
    Ok(TemplatePruneItem {
        node: item.node.clone(),
        storage: item.storage.clone(),
        volid: item.volid.clone(),
        size: item.size,
        ctime: item.ctime,
        status: "deleted".to_string(),
    })
}

async fn run_refresh(
    args: TemplatesRefreshArgs,
    cfg: &ResolvedConfig,
    out: &mut dyn Write,
) -> Result<()> {
    if args.prune_keep == Some(0) {
        return Err(PvectlError::InvalidInput(
            "--prune-keep must be at least 1".to_string(),
        ));
    }

    let targets: Vec<NodeConfig> = if args.all {
        if cfg.default_node.is_some() {
            return Err(PvectlError::InvalidInput(
                "cannot specify both --node and --all".to_string(),
            ));
        }
        if args.vmid.is_some() {
            return Err(PvectlError::InvalidInput(
                "cannot specify both --vmid and --all".to_string(),
            ));
        }
        select_nodes(cfg, None)?.into_iter().cloned().collect()
    } else {
        let target_node = cfg.default_node.as_deref().ok_or_else(|| {
            PvectlError::InvalidInput(
                "templates refresh requires --node <NODE> or --all".to_string(),
            )
        })?;
        select_nodes(cfg, Some(target_node))?
            .into_iter()
            .cloned()
            .collect()
    };

    let dumpdir = validate_dumpdir(&args.dumpdir)?;
    let dest_override = args
        .dest
        .as_deref()
        .map(|d| normalize_template_dest(d, args.compress))
        .transpose()?;
    let storage = args
        .storage
        .as_deref()
        .unwrap_or(&cfg.lxc_defaults.storage)
        .to_string();
    let bridge = args
        .bridge
        .as_deref()
        .unwrap_or(&cfg.lxc_defaults.bridge)
        .to_string();
    let base_raw = args
        .base
        .as_deref()
        .unwrap_or(&cfg.lxc_defaults.template_match)
        .to_string();

    let sem = Arc::new(Semaphore::new(cfg.concurrency.max(1)));

    if args.dry_run {
        let tasks = targets.into_iter().map(|node_cfg| {
            let sem = Arc::clone(&sem);
            let args = &args;
            let dumpdir = &dumpdir;
            let dest_override = dest_override.as_deref();
            let storage = &storage;
            let bridge = &bridge;
            let base_raw = &base_raw;
            async move {
                let _permit = sem
                    .acquire()
                    .await
                    .map_err(|e| PvectlError::Other(e.to_string()))?;
                build_refresh_dry_run_plan(
                    args,
                    cfg,
                    &node_cfg,
                    dumpdir,
                    dest_override,
                    storage,
                    bridge,
                    base_raw,
                )
                .await
            }
        });

        let mut plans: Vec<TemplateRefreshResult> = join_all(tasks)
            .await
            .into_iter()
            .collect::<Result<Vec<_>>>()?;
        plans.sort_by(|a, b| a.node.cmp(&b.node));

        if cfg.output == OutputFormat::Json {
            if !args.all && plans.len() == 1 {
                serde_json::to_writer_pretty(&mut *out, &plans[0])?;
            } else {
                serde_json::to_writer_pretty(&mut *out, &plans)?;
            }
            writeln!(out)?;
        } else {
            for plan in &plans {
                let pct_create = plan.pct_create.as_deref().unwrap_or_default();
                writeln!(out, "[dry-run node={}] {pct_create}", plan.node)?;
                writeln!(
                    out,
                    "[dry-run sanitize] pct exec {} -- sh -c '{}'",
                    plan.builder_vmid,
                    render_sanitize_script()
                )?;
                writeln!(
                    out,
                    "[dry-run export] pct stop {} && vzdump {} --mode stop --compress {} --dumpdir {} -> {} && pct destroy {} --purge",
                    plan.builder_vmid,
                    plan.builder_vmid,
                    args.compress.vzdump_arg(),
                    dumpdir,
                    plan.path,
                    plan.builder_vmid,
                )?;
                if let Some(ref pruned) = plan.pruned {
                    if pruned.is_empty() {
                        writeln!(
                            out,
                            "[dry-run prune node={}] none (keep={})",
                            plan.node,
                            args.prune_keep.unwrap_or_default()
                        )?;
                    } else {
                        for item in pruned {
                            writeln!(
                                out,
                                "[dry-run prune node={}] delete {}",
                                plan.node, item.volid
                            )?;
                        }
                    }
                }
            }
        }
        return Ok(());
    }

    let coord = MultiNodeCoordinator::from_config(cfg);
    let cluster_statuses = probe_cluster_statuses(&coord, &targets, &sem).await;
    let groups = group_nodes_by_cluster(targets, &cluster_statuses);
    let outcomes = execute_cluster_grouped(groups, Arc::clone(&sem), |node_cfg| {
        let coord = &coord;
        let args = &args;
        let dumpdir = &dumpdir;
        let dest_override = dest_override.as_deref();
        let storage = &storage;
        let bridge = &bridge;
        let base_raw = &base_raw;
        async move {
            refresh_single_node(
                coord,
                args,
                cfg,
                &node_cfg,
                dumpdir,
                dest_override,
                storage,
                bridge,
                base_raw,
            )
            .await
        }
    })
    .await;

    let mut succeeded = 0usize;
    let mut results = Vec::new();
    let mut errors = Vec::new();
    for (node_name, res) in outcomes {
        match res {
            Ok(item) => {
                succeeded += 1;
                results.push(item);
            }
            Err(err) => errors.push((node_name, err)),
        }
    }

    errors.sort_by(|a, b| a.0.cmp(&b.0));
    if succeeded == 0 && !errors.is_empty() {
        if errors.len() == 1 {
            return Err(errors.remove(0).1);
        }
        for (node_name, err) in &errors {
            eprintln!("warning: refresh on '{node_name}' failed: {err}");
        }
        return Err(partial_batch_failure_error("template refresh", 0, &errors));
    }

    for (node_name, err) in &errors {
        eprintln!("warning: refresh on '{node_name}' failed: {err}");
    }
    results.sort_by(|a, b| a.node.cmp(&b.node));

    write_refresh_results(
        out,
        cfg.output,
        args.all,
        args.prune_keep.is_some(),
        &results,
    )?;

    if !errors.is_empty() {
        return Err(partial_batch_failure_error(
            "template refresh",
            results.len(),
            &errors,
        ));
    }
    Ok(())
}

async fn probe_cluster_statuses(
    coord: &MultiNodeCoordinator,
    targets: &[NodeConfig],
    sem: &Arc<Semaphore>,
) -> HashMap<String, ClusterStatus> {
    if targets.len() <= 1 {
        return HashMap::new();
    }
    let futs = targets.iter().map(|node_cfg| {
        let sem = Arc::clone(sem);
        async move {
            let _permit = sem.acquire().await.ok()?;
            let client = coord.client_for_node(node_cfg).ok()?;
            let entries = client.get_cluster_status().await.ok()?;
            Some((node_cfg.name.clone(), ClusterStatus::from_entries(&entries)))
        }
    });
    join_all(futs).await.into_iter().flatten().collect()
}

/// Group nodes by Proxmox cluster membership so clustered peers run sequentially
/// (preventing concurrent `cluster/nextid` collisions) while standalone/distinct clusters run concurrently.
fn group_nodes_by_cluster(
    targets: Vec<NodeConfig>,
    cluster_statuses: &HashMap<String, ClusterStatus>,
) -> Vec<Vec<NodeConfig>> {
    let mut member_to_cluster: HashMap<String, String> = HashMap::new();
    for (queried_node, status) in cluster_statuses {
        if !status.clustered {
            continue;
        }
        let cluster_key = match status
            .cluster_name
            .as_deref()
            .map(str::trim)
            .filter(|name| !name.is_empty())
        {
            Some(name) => format!("cluster:{name}"),
            None => {
                let mut names: Vec<&str> = status.members.iter().map(|m| m.name.as_str()).collect();
                if names.is_empty() {
                    names.push(queried_node.as_str());
                }
                names.sort_unstable();
                names.dedup();
                format!("cluster:{}", names.join(","))
            }
        };
        member_to_cluster
            .entry(queried_node.clone())
            .or_insert_with(|| cluster_key.clone());
        for member in &status.members {
            member_to_cluster
                .entry(member.name.clone())
                .or_insert_with(|| cluster_key.clone());
        }
    }

    let mut groups: Vec<Vec<NodeConfig>> = Vec::new();
    let mut key_to_idx: HashMap<String, usize> = HashMap::new();
    for node_cfg in targets {
        let key = member_to_cluster
            .get(&node_cfg.name)
            .cloned()
            .unwrap_or_else(|| format!("url:{}", node_cfg.api_url.trim_end_matches('/')));
        if let Some(&idx) = key_to_idx.get(&key) {
            groups[idx].push(node_cfg);
        } else {
            key_to_idx.insert(key, groups.len());
            groups.push(vec![node_cfg]);
        }
    }
    groups
}

async fn execute_cluster_grouped<T, F, Fut>(
    groups: Vec<Vec<NodeConfig>>,
    sem: Arc<Semaphore>,
    f: F,
) -> Vec<(String, Result<T>)>
where
    F: Fn(NodeConfig) -> Fut + Sync,
    Fut: Future<Output = Result<T>>,
{
    let group_futs = groups.into_iter().map(|group| {
        let sem = Arc::clone(&sem);
        let f = &f;
        async move {
            let mut out = Vec::with_capacity(group.len());
            for node_cfg in group {
                let node_name = node_cfg.name.clone();
                let res = async {
                    let _permit = sem
                        .acquire()
                        .await
                        .map_err(|e| PvectlError::Other(e.to_string()))?;
                    f(node_cfg).await
                }
                .await;
                out.push((node_name, res));
            }
            out
        }
    });
    join_all(group_futs).await.into_iter().flatten().collect()
}

fn partial_batch_failure_error(
    action: &str,
    succeeded: usize,
    errors: &[(String, PvectlError)],
) -> PvectlError {
    let total = succeeded + errors.len();
    let failed_nodes: Vec<&str> = errors.iter().map(|(node, _)| node.as_str()).collect();
    PvectlError::Other(format!(
        "{action} failed on {} of {total} node(s): {}",
        errors.len(),
        failed_nodes.join(", ")
    ))
}

#[allow(clippy::too_many_arguments)]
async fn refresh_single_node(
    coord: &MultiNodeCoordinator,
    args: &TemplatesRefreshArgs,
    cfg: &ResolvedConfig,
    node_cfg: &NodeConfig,
    dumpdir: &str,
    dest_override: Option<&str>,
    storage: &str,
    bridge: &str,
    base_raw: &str,
) -> Result<TemplateRefreshResult> {
    let target_node = node_cfg.name.as_str();
    let client = coord.client_for_node(node_cfg)?;

    let active_vzdump = find_active_vzdump_tasks(&client, target_node).await?;
    if !active_vzdump.is_empty() {
        let reason = format_active_vzdump_warning(target_node, &active_vzdump);
        eprintln!("warning: {reason}; skipping template refresh");
        let dest_label = dest_override
            .map(ToString::to_string)
            .unwrap_or_else(|| "-".to_string());
        return Ok(TemplateRefreshResult {
            node: target_node.to_string(),
            storage: args.template_storage.clone(),
            builder_vmid: args
                .vmid
                .map(|id| id.to_string())
                .unwrap_or_else(|| "-".to_string()),
            base: base_raw.to_string(),
            base_volid: base_raw.to_string(),
            dest: dest_label,
            dumpdir: dumpdir.to_string(),
            path: "-".to_string(),
            volid: "-".to_string(),
            compress: args.compress,
            status: "skipped".to_string(),
            skipped_reason: Some(reason),
            active_vzdump: Some(active_vzdump[0].upid.clone()),
            pct_create: None,
            pruned: args.prune_keep.map(|_| Vec::new()),
        });
    }

    let vmid = match args.vmid {
        Some(id) => id,
        None => client.get_next_vmid().await?,
    };

    let runner = SshRunner;
    let ssh_host = node_cfg.effective_ssh_host();
    let ssh_opts = export_ssh_options(cfg);

    let base_volid = if ct::is_explicit_template_ref(base_raw) {
        base_raw.to_string()
    } else {
        resolve_template_volid(
            &client,
            target_node,
            base_raw,
            Some((&runner, ssh_host, &ssh_opts)),
        )
        .await?
    };

    let vmid_str = vmid.to_string();
    let create_args =
        build_builder_pct_create_args(&vmid_str, &base_volid, storage, bridge, &cfg.lxc_defaults);

    let dest_filename = execute_template_refresh_lifecycle(
        &runner,
        ssh_host,
        &ssh_opts,
        vmid,
        &create_args,
        dumpdir,
        dest_override,
        args.compress,
        args.force,
        DHCP_POLL_ATTEMPTS,
        DHCP_POLL_INTERVAL,
    )
    .await?;

    let path = join_dumpdir_file(dumpdir, &dest_filename);
    let volid = format!("{}:vztmpl/{dest_filename}", args.template_storage);

    let pruned = if let Some(keep) = args.prune_keep {
        let templates = client
            .get_templates(target_node, &args.template_storage)
            .await?;
        let prune_pattern = derive_refresh_prune_pattern(base_raw, &base_volid);
        let mut plan = plan_template_prune(&templates, keep, Some(&prune_pattern))?;
        plan.to_delete.retain(|t| t.volid != volid);
        let mut pruned_items = Vec::with_capacity(plan.to_delete.len());
        for item in &plan.to_delete {
            pruned_items.push(delete_template_item(&client, item, cfg.timeout_secs).await?);
        }
        Some(pruned_items)
    } else {
        if let Err(e) = client
            .get_templates(target_node, &args.template_storage)
            .await
        {
            eprintln!(
                "warning: failed refreshing storage '{}' on '{}': {e}",
                args.template_storage, target_node
            );
        }
        None
    };

    Ok(TemplateRefreshResult {
        node: target_node.to_string(),
        storage: args.template_storage.clone(),
        builder_vmid: vmid_str,
        base: base_volid.clone(),
        base_volid,
        dest: dest_filename,
        dumpdir: dumpdir.to_string(),
        path,
        volid,
        compress: args.compress,
        status: "refreshed".to_string(),
        skipped_reason: None,
        active_vzdump: None,
        pct_create: None,
        pruned,
    })
}

#[allow(clippy::too_many_arguments)]
async fn build_refresh_dry_run_plan(
    args: &TemplatesRefreshArgs,
    cfg: &ResolvedConfig,
    node_cfg: &NodeConfig,
    dumpdir: &str,
    dest_override: Option<&str>,
    storage: &str,
    bridge: &str,
    base_raw: &str,
) -> Result<TemplateRefreshResult> {
    let target_node = node_cfg.name.as_str();
    let fallback_vmid = args
        .vmid
        .map(|id| id.to_string())
        .unwrap_or_else(|| "<next-vmid>".to_string());

    let dry_client = crate::config::resolve_node_token(node_cfg)
        .ok()
        .and_then(|tok| {
            let dry_timeout = if cfg.timeout_secs == 0 {
                2
            } else {
                cfg.timeout_secs.min(2)
            };
            ProxmoxClient::new(
                &node_cfg.name,
                &node_cfg.api_url,
                node_cfg.is_insecure(cfg.insecure),
                dry_timeout,
            )
            .ok()
            .map(|c| c.with_api_token(tok))
        });

    let (vmid_str, base_resolved, active_vzdump, existing_templates) = match dry_client {
        Some(ref client) => {
            let vmid_fut = async {
                match args.vmid {
                    Some(id) => id.to_string(),
                    None => client
                        .get_next_vmid()
                        .await
                        .map(|id| id.to_string())
                        .unwrap_or_else(|_| fallback_vmid.clone()),
                }
            };
            let tpl_fut = async {
                if ct::is_explicit_template_ref(base_raw) {
                    base_raw.to_string()
                } else {
                    resolve_template_volid::<SshRunner>(client, target_node, base_raw, None)
                        .await
                        .unwrap_or_else(|_| base_raw.to_string())
                }
            };
            let vzdump_fut = async {
                find_active_vzdump_tasks(client, target_node)
                    .await
                    .unwrap_or_default()
            };
            let list_fut = async {
                if args.prune_keep.is_some() {
                    client
                        .get_templates(target_node, &args.template_storage)
                        .await
                        .unwrap_or_default()
                } else {
                    Vec::new()
                }
            };
            tokio::time::timeout(Duration::from_secs(2), async {
                tokio::join!(vmid_fut, tpl_fut, vzdump_fut, list_fut)
            })
            .await
            .unwrap_or_else(|_| {
                (
                    fallback_vmid.clone(),
                    base_raw.to_string(),
                    Vec::new(),
                    Vec::new(),
                )
            })
        }
        None => (fallback_vmid, base_raw.to_string(), Vec::new(), Vec::new()),
    };

    let skipped_reason = (!active_vzdump.is_empty())
        .then(|| format_active_vzdump_warning(target_node, &active_vzdump));
    if let Some(ref reason) = skipped_reason {
        eprintln!("warning: {reason}");
    }

    let pruned = match args.prune_keep {
        Some(keep) if active_vzdump.is_empty() => {
            let prune_pattern = derive_refresh_prune_pattern(base_raw, &base_resolved);
            let plan = plan_template_prune(
                &existing_templates,
                keep.saturating_sub(1),
                Some(&prune_pattern),
            )?;
            Some(
                plan.to_delete
                    .into_iter()
                    .map(|item| TemplatePruneItem {
                        node: item.node,
                        storage: item.storage,
                        volid: item.volid,
                        size: item.size,
                        ctime: item.ctime,
                        status: "dry-run".to_string(),
                    })
                    .collect(),
            )
        }
        Some(_) => Some(Vec::new()),
        None => None,
    };

    let create_args = build_builder_pct_create_args(
        &vmid_str,
        &base_resolved,
        storage,
        bridge,
        &cfg.lxc_defaults,
    );
    let pct_create = format_pct_display(&create_args);
    let dest_label = dest_override
        .map(ToString::to_string)
        .unwrap_or_else(|| format!("<os>-<ver>-standard_<arch>{}", args.compress.archive_ext()));
    let path = join_dumpdir_file(dumpdir, &dest_label);
    let volid = format!("{}:vztmpl/{dest_label}", args.template_storage);

    Ok(TemplateRefreshResult {
        node: target_node.to_string(),
        storage: args.template_storage.clone(),
        builder_vmid: vmid_str,
        base: base_resolved.clone(),
        base_volid: base_resolved,
        dest: dest_label,
        dumpdir: dumpdir.to_string(),
        path,
        volid,
        compress: args.compress,
        status: "dry-run".to_string(),
        skipped_reason,
        active_vzdump: active_vzdump.first().map(|t| t.upid.clone()),
        pct_create: Some(pct_create),
        pruned,
    })
}

fn write_refresh_results(
    out: &mut dyn Write,
    format: OutputFormat,
    all: bool,
    show_pruned: bool,
    results: &[TemplateRefreshResult],
) -> Result<()> {
    let rows: Vec<Vec<String>> = results
        .iter()
        .map(|res| {
            let mut row = vec![
                res.node.clone(),
                res.base.clone(),
                res.dest.clone(),
                res.volid.clone(),
                style_workflow_status(&res.status, format),
            ];
            if show_pruned {
                row.push(res.pruned.as_ref().map_or(0, Vec::len).to_string());
            }
            row
        })
        .collect();
    let headers: &[&str] = if show_pruned {
        &["NODE", "BASE", "DEST", "VOLID", "STATUS", "PRUNED"]
    } else {
        &["NODE", "BASE", "DEST", "VOLID", "STATUS"]
    };
    if !all && results.len() == 1 {
        write_output(out, format, headers, rows, &results[0])
    } else {
        write_output(out, format, headers, rows, &results)
    }
}

const UPLOAD_ARCHIVE_EXTS: &[&str] = &[
    ".tar.zst", ".tar.xz", ".tar.gz", ".tar.lzo", ".tar.bz2", ".tar",
];

/// Validate a local LXC template archive path and return `(filename, byte_len)`.
pub fn validate_upload_template_file(path: &Path) -> Result<(String, u64)> {
    let meta = std::fs::metadata(path).map_err(|e| {
        PvectlError::InvalidInput(format!(
            "cannot access template file '{}': {e}",
            path.display()
        ))
    })?;
    if !meta.is_file() {
        return Err(PvectlError::InvalidInput(format!(
            "template path '{}' is not a regular file",
            path.display()
        )));
    }
    let filename = path
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or_else(|| {
            PvectlError::InvalidInput(format!(
                "template file '{}' must have a valid UTF-8 filename",
                path.display()
            ))
        })?
        .to_string();

    if !filename
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'+' | b'-'))
    {
        return Err(PvectlError::InvalidInput(format!(
            "template filename '{filename}' contains unsupported characters"
        )));
    }

    let lower = filename.to_ascii_lowercase();
    if !UPLOAD_ARCHIVE_EXTS.iter().any(|ext| lower.ends_with(ext)) {
        return Err(PvectlError::InvalidInput(format!(
            "template file '{filename}' must end with one of {}",
            UPLOAD_ARCHIVE_EXTS.join(", ")
        )));
    }

    Ok((filename, meta.len()))
}

async fn run_upload(
    args: TemplatesUploadArgs,
    cfg: &ResolvedConfig,
    out: &mut dyn Write,
) -> Result<()> {
    let (filename, size) = validate_upload_template_file(&args.file)?;

    let targets: Vec<NodeConfig> = if args.all {
        if cfg.default_node.is_some() {
            return Err(PvectlError::InvalidInput(
                "cannot specify both --node and --all".to_string(),
            ));
        }
        select_nodes(cfg, None)?.into_iter().cloned().collect()
    } else {
        let target_node = cfg.default_node.as_deref().ok_or_else(|| {
            PvectlError::InvalidInput(
                "templates upload requires --node <NODE> or --all".to_string(),
            )
        })?;
        select_nodes(cfg, Some(target_node))?
            .into_iter()
            .cloned()
            .collect()
    };

    let coord = MultiNodeCoordinator::from_config(cfg);
    let sem = Arc::new(Semaphore::new(cfg.concurrency.max(1)));
    let upload_timeout = if cfg.timeout_secs == 0 {
        0
    } else {
        cfg.timeout_secs.max(600)
    };

    let tasks = targets.into_iter().map(|node_cfg| {
        let sem = Arc::clone(&sem);
        let coord = &coord;
        let file = args.file.clone();
        let storage = args.storage.clone();
        let filename = filename.clone();
        let node_name = node_cfg.name.clone();
        async move {
            let res: Result<TemplateUploadResult> = async {
                let _permit = sem
                    .acquire()
                    .await
                    .map_err(|e| PvectlError::Other(e.to_string()))?;
                let client = coord.client_for_node(&node_cfg)?;
                let upid_val = client
                    .upload_template(&node_cfg.name, &storage, &file, &filename, upload_timeout)
                    .await?;
                let upid = upid_val
                    .as_str()
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .map(ToString::to_string);
                if upid.is_some() {
                    client
                        .wait_for_upid_value(&node_cfg.name, &upid_val, upload_timeout)
                        .await?;
                }
                if let Err(e) = client.get_templates(&node_cfg.name, &storage).await {
                    eprintln!(
                        "warning: failed refreshing storage '{}' on '{}': {e}",
                        storage, node_cfg.name
                    );
                }
                Ok(TemplateUploadResult {
                    node: node_cfg.name,
                    volid: format!("{storage}:vztmpl/{filename}"),
                    storage,
                    filename,
                    size,
                    upid,
                    status: "uploaded".to_string(),
                })
            }
            .await;
            (node_name, res)
        }
    });

    let mut succeeded = 0usize;
    let mut results = Vec::new();
    let mut errors = Vec::new();
    for (node_name, res) in join_all(tasks).await {
        match res {
            Ok(item) => {
                succeeded += 1;
                results.push(item);
            }
            Err(err) => errors.push((node_name, err)),
        }
    }

    errors.sort_by(|a, b| a.0.cmp(&b.0));
    if succeeded == 0 && !errors.is_empty() {
        if errors.len() == 1 {
            return Err(errors.remove(0).1);
        }
        for (node_name, err) in &errors {
            eprintln!("warning: upload to '{node_name}' failed: {err}");
        }
        return Err(partial_batch_failure_error("template upload", 0, &errors));
    }

    for (node_name, err) in &errors {
        eprintln!("warning: upload to '{node_name}' failed: {err}");
    }
    results.sort_by(|a, b| a.node.cmp(&b.node));

    let rows: Vec<Vec<String>> = results
        .iter()
        .map(|r| {
            vec![
                r.node.clone(),
                r.storage.clone(),
                r.volid.clone(),
                format_bytes(r.size),
                style_workflow_status(&r.status, cfg.output),
            ]
        })
        .collect();

    if !args.all && results.len() == 1 {
        write_output(
            out,
            cfg.output,
            &["NODE", "STORAGE", "VOLID", "SIZE", "STATUS"],
            rows,
            &results[0],
        )?;
    } else {
        write_output(
            out,
            cfg.output,
            &["NODE", "STORAGE", "VOLID", "SIZE", "STATUS"],
            rows,
            &results,
        )?;
    }

    if !errors.is_empty() {
        return Err(partial_batch_failure_error(
            "template upload",
            results.len(),
            &errors,
        ));
    }
    Ok(())
}

/// Match a `TemplateInfo` against a case-insensitive substring or glob (`*`, `?`, `[`, `{`).
pub fn template_matches_pattern(template: &TemplateInfo, pattern: &str) -> Result<bool> {
    let trimmed = pattern.trim();
    if trimmed.is_empty() {
        return Err(PvectlError::InvalidInput(
            "template match pattern must not be empty".to_string(),
        ));
    }
    let filename = template_filename(&template.volid);
    if trimmed.contains(['*', '?', '[', '{']) {
        let matcher = GlobBuilder::new(trimmed)
            .case_insensitive(true)
            .build()
            .map_err(|e| PvectlError::InvalidInput(format!("invalid glob '{trimmed}': {e}")))?
            .compile_matcher();
        Ok(matcher.is_match(filename) || matcher.is_match(&template.volid))
    } else {
        let pat_lower = trimmed.to_ascii_lowercase();
        Ok(filename.to_ascii_lowercase().contains(&pat_lower)
            || template.volid.to_ascii_lowercase().contains(&pat_lower))
    }
}

/// Sort templates newest-first by `ctime`, falling back to descending natural filename order.
pub fn cmp_templates_newest_first(a: &TemplateInfo, b: &TemplateInfo) -> Ordering {
    b.ctime
        .cmp(&a.ctime)
        .then_with(|| natural_cmp(template_filename(&b.volid), template_filename(&a.volid)))
        .then_with(|| natural_cmp(&b.volid, &a.volid))
}

/// Partition matching templates per `(node, storage)` into the newest `keep` and older deletions.
pub fn plan_template_prune(
    templates: &[TemplateInfo],
    keep: usize,
    match_pattern: Option<&str>,
) -> Result<TemplatePrunePlan> {
    let mut buckets: BTreeMap<(String, String), Vec<TemplateInfo>> = BTreeMap::new();
    for tpl in templates {
        if let Some(pat) = match_pattern {
            if !template_matches_pattern(tpl, pat)? {
                continue;
            }
        }
        buckets
            .entry((tpl.node.clone(), tpl.storage.clone()))
            .or_default()
            .push(tpl.clone());
    }

    let mut kept = Vec::new();
    let mut to_delete = Vec::new();
    for (_key, mut group) in buckets {
        group.sort_by(cmp_templates_newest_first);
        for (idx, item) in group.into_iter().enumerate() {
            if idx < keep {
                kept.push(item);
            } else {
                to_delete.push(item);
            }
        }
    }

    Ok(TemplatePrunePlan { kept, to_delete })
}

async fn run_prune(
    args: TemplatesPruneArgs,
    cfg: &ResolvedConfig,
    out: &mut dyn Write,
) -> Result<()> {
    if !args.dry_run && !args.force {
        return Err(PvectlError::InvalidInput(
            "templates prune requires --force/--yes (or --dry-run to preview)".to_string(),
        ));
    }
    let templates = fetch_templates(args.storage.clone(), cfg).await?;
    let plan = plan_template_prune(&templates, args.keep, args.match_pattern.as_deref())?;

    let mut pruned_items = Vec::with_capacity(plan.to_delete.len());
    if args.dry_run {
        for item in &plan.to_delete {
            pruned_items.push(TemplatePruneItem {
                node: item.node.clone(),
                storage: item.storage.clone(),
                volid: item.volid.clone(),
                size: item.size,
                ctime: item.ctime,
                status: "dry-run".to_string(),
            });
        }
    } else {
        let coord = MultiNodeCoordinator::from_config(cfg);
        for item in &plan.to_delete {
            let node_cfg = cfg
                .nodes
                .iter()
                .find(|n| n.name == item.node)
                .ok_or_else(|| PvectlError::NotFound {
                    target: format!("node '{}' in config", item.node),
                })?;
            let client = coord.client_for_node(node_cfg)?;
            pruned_items.push(delete_template_item(&client, item, cfg.timeout_secs).await?);
        }
    }

    let summary = TemplatePruneSummary {
        keep: args.keep,
        match_pattern: args.match_pattern,
        dry_run: args.dry_run,
        kept: plan.kept.into_iter().map(|t| t.volid).collect(),
        pruned: pruned_items,
    };

    let rows: Vec<Vec<String>> = summary
        .pruned
        .iter()
        .map(|p| {
            vec![
                p.node.clone(),
                p.storage.clone(),
                p.volid.clone(),
                p.size.map(format_bytes).unwrap_or_else(|| "-".to_string()),
                style_workflow_status(&p.status, cfg.output),
            ]
        })
        .collect();

    write_output(
        out,
        cfg.output,
        &["NODE", "STORAGE", "VOLID", "SIZE", "STATUS"],
        rows,
        &summary,
    )
}

#[allow(clippy::too_many_arguments)]
async fn execute_template_refresh_lifecycle<R: RemoteRunner>(
    runner: &R,
    ssh_host: &str,
    opts: &SshOptions,
    vmid: u64,
    create_args: &[String],
    dumpdir: &str,
    dest_override: Option<&str>,
    compress: ExportCompress,
    force: bool,
    dhcp_poll_attempts: usize,
    dhcp_poll_interval: Duration,
) -> Result<String> {
    let mut pct_create_cmd = vec!["pct".to_string()];
    pct_create_cmd.extend(create_args.iter().cloned());
    let create_res = runner.exec(ssh_host, &pct_create_cmd, None, opts).await;
    match create_res {
        Ok(out) if out.exit_code == 0 => {}
        Ok(out) => {
            rollback_ct(runner, ssh_host, opts, vmid).await;
            return Err(PvectlError::ExecFailed {
                exit_code: out.exit_code,
                message: non_empty_ssh_err(&out, "pct create"),
            });
        }
        Err(err) => {
            rollback_ct(runner, ssh_host, opts, vmid).await;
            return Err(err);
        }
    }

    let body_res = execute_refresh_body(
        runner,
        ssh_host,
        opts,
        vmid,
        dumpdir,
        dest_override,
        compress,
        force,
        dhcp_poll_attempts,
        dhcp_poll_interval,
    )
    .await;

    let dest_filename = match body_res {
        Ok(name) => name,
        Err(err) => {
            rollback_ct(runner, ssh_host, opts, vmid).await;
            return Err(err);
        }
    };

    let destroy_cmd = vec![
        "pct".to_string(),
        "destroy".to_string(),
        vmid.to_string(),
        "--purge".to_string(),
    ];
    let destroy_out = runner
        .exec(ssh_host, &destroy_cmd, None, opts)
        .await
        .map_err(|e| {
            PvectlError::Other(format!(
                "template exported to '{}' but failed purging builder CT {vmid}: {e}",
                join_dumpdir_file(dumpdir, &dest_filename)
            ))
        })?;
    if destroy_out.exit_code != 0 {
        return Err(PvectlError::ExecFailed {
            exit_code: destroy_out.exit_code,
            message: format!(
                "template exported to '{}' but failed purging builder CT {vmid}: {}",
                join_dumpdir_file(dumpdir, &dest_filename),
                non_empty_ssh_err(&destroy_out, "pct destroy")
            ),
        });
    }

    Ok(dest_filename)
}

#[allow(clippy::too_many_arguments)]
async fn execute_refresh_body<R: RemoteRunner>(
    runner: &R,
    ssh_host: &str,
    opts: &SshOptions,
    vmid: u64,
    dumpdir: &str,
    dest_override: Option<&str>,
    compress: ExportCompress,
    force: bool,
    dhcp_poll_attempts: usize,
    dhcp_poll_interval: Duration,
) -> Result<String> {
    let vmid_str = vmid.to_string();
    let start_cmd = vec!["pct".to_string(), "start".to_string(), vmid_str.clone()];
    let start_out = runner.exec(ssh_host, &start_cmd, None, opts).await?;
    if start_out.exit_code != 0 {
        return Err(PvectlError::ExecFailed {
            exit_code: start_out.exit_code,
            message: non_empty_ssh_err(&start_out, "pct start"),
        });
    }

    poll_dhcp_ipv4(
        runner,
        ssh_host,
        opts,
        vmid,
        dhcp_poll_attempts,
        dhcp_poll_interval,
    )
    .await?;

    let sanitize_cmd = pct_exec_vec(vmid, &["sh", "-c", render_sanitize_script()]);
    let sanitize_out = runner.exec(ssh_host, &sanitize_cmd, None, opts).await?;
    if sanitize_out.exit_code != 0 {
        return Err(PvectlError::ExecFailed {
            exit_code: sanitize_out.exit_code,
            message: non_empty_ssh_err(&sanitize_out, "template sanitize"),
        });
    }

    let dest_filename = match dest_override {
        Some(name) => name.to_string(),
        None => {
            let meta_cmd = pct_exec_vec(vmid, &["sh", "-c", render_os_metadata_script()]);
            let meta_out = runner.exec(ssh_host, &meta_cmd, None, opts).await?;
            if meta_out.exit_code != 0 {
                return Err(PvectlError::ExecFailed {
                    exit_code: meta_out.exit_code,
                    message: non_empty_ssh_err(&meta_out, "OS metadata probe"),
                });
            }
            let (os_id, os_ver, os_arch) = parse_os_metadata(&meta_out.stdout)?;

            let list_cmd = vec![
                "sh".to_string(),
                "-c".to_string(),
                "ls -1 -- \"$1\" 2>/dev/null || true".to_string(),
                "_".to_string(),
                dumpdir.to_string(),
            ];
            let list_out = runner.exec(ssh_host, &list_cmd, None, opts).await?;
            let existing: Vec<String> = if list_out.exit_code == 0 {
                list_out
                    .stdout
                    .lines()
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .map(ToString::to_string)
                    .collect()
            } else {
                Vec::new()
            };
            next_template_filename(&os_id, &os_ver, &os_arch, compress, &existing)
        }
    };

    let stop_cmd = vec!["pct".to_string(), "stop".to_string(), vmid_str];
    let stop_out = runner.exec(ssh_host, &stop_cmd, None, opts).await?;
    if stop_out.exit_code != 0 {
        return Err(PvectlError::ExecFailed {
            exit_code: stop_out.exit_code,
            message: non_empty_ssh_err(&stop_out, "pct stop"),
        });
    }

    let export_cmd = build_vzdump_export_cmd(vmid, compress, dumpdir, &dest_filename, force);
    let export_out = runner.exec(ssh_host, &export_cmd, None, opts).await?;
    if export_out.exit_code != 0 {
        return Err(PvectlError::ExecFailed {
            exit_code: export_out.exit_code,
            message: non_empty_ssh_err(&export_out, "vzdump export"),
        });
    }

    Ok(dest_filename)
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex};

    use super::*;
    use crate::ssh::SshOutput;

    #[derive(Clone, Debug)]
    struct RecordedCall {
        cmd: Vec<String>,
    }

    type MockResponder = Arc<dyn Fn(&[String]) -> Result<SshOutput> + Send + Sync>;

    #[derive(Clone)]
    struct MockRunner {
        calls: Arc<Mutex<Vec<RecordedCall>>>,
        responder: MockResponder,
    }

    impl MockRunner {
        fn new(responder: impl Fn(&[String]) -> Result<SshOutput> + Send + Sync + 'static) -> Self {
            Self {
                calls: Arc::new(Mutex::new(Vec::new())),
                responder: Arc::new(responder),
            }
        }

        fn cmds(&self) -> Vec<Vec<String>> {
            self.calls
                .lock()
                .unwrap()
                .iter()
                .map(|c| c.cmd.clone())
                .collect()
        }
    }

    impl RemoteRunner for MockRunner {
        async fn exec<'a>(
            &'a self,
            _host: &'a str,
            remote_cmd: &'a [String],
            _input: Option<&'a [u8]>,
            _opts: &'a SshOptions,
        ) -> Result<SshOutput> {
            self.calls.lock().unwrap().push(RecordedCall {
                cmd: remote_cmd.to_vec(),
            });
            (self.responder)(remote_cmd)
        }
    }

    fn ok_out(stdout: &str) -> Result<SshOutput> {
        Ok(SshOutput {
            exit_code: 0,
            stdout: stdout.to_string(),
            stderr: String::new(),
        })
    }

    fn err_out(code: i32, stderr: &str) -> Result<SshOutput> {
        Ok(SshOutput {
            exit_code: code,
            stdout: String::new(),
            stderr: stderr.to_string(),
        })
    }

    #[test]
    fn test_normalize_template_dest() {
        assert_eq!(
            normalize_template_dest("debian-13-custom", ExportCompress::Zstd).unwrap(),
            "debian-13-custom.tar.zst"
        );
        assert_eq!(
            normalize_template_dest("debian-13-custom.tar.zst", ExportCompress::Zstd).unwrap(),
            "debian-13-custom.tar.zst"
        );
        assert_eq!(
            normalize_template_dest("ubuntu-24.04", ExportCompress::Gzip).unwrap(),
            "ubuntu-24.04.tar.gz"
        );
        assert_eq!(
            normalize_template_dest("raw-image", ExportCompress::None).unwrap(),
            "raw-image.tar"
        );

        assert!(normalize_template_dest("", ExportCompress::Zstd).is_err());
        assert!(normalize_template_dest("../evil", ExportCompress::Zstd).is_err());
        assert!(normalize_template_dest("foo/bar", ExportCompress::Zstd).is_err());
        assert!(normalize_template_dest(".tar.zst", ExportCompress::Zstd).is_err());
        assert!(normalize_template_dest("custom.tar.gz", ExportCompress::Zstd).is_err());
    }

    #[test]
    fn test_validate_dumpdir() {
        assert_eq!(
            validate_dumpdir("/var/lib/vz/template/cache/").unwrap(),
            "/var/lib/vz/template/cache"
        );
        assert_eq!(validate_dumpdir("/").unwrap(), "/");
        assert!(validate_dumpdir("relative/dir").is_err());
        assert!(validate_dumpdir("/var/lib/../etc").is_err());
        assert!(validate_dumpdir("").is_err());
    }

    #[test]
    fn test_parse_os_metadata_and_next_filename() {
        let (id, ver, arch) = parse_os_metadata("debian 13.4 x86_64\n").unwrap();
        assert_eq!(
            (id.as_str(), ver.as_str(), arch.as_str()),
            ("debian", "13.4", "amd64")
        );

        let existing = vec![
            "debian-13-standard_13.4-1_amd64.tar.zst".to_string(),
            "other.tar.zst".to_string(),
        ];
        assert_eq!(
            next_template_filename(&id, &ver, &arch, ExportCompress::Zstd, &existing),
            "debian-13-standard_13.4-2_amd64.tar.zst"
        );
        assert_eq!(
            next_template_filename(&id, &ver, &arch, ExportCompress::Gzip, &existing),
            "debian-13-standard_13.4-1_amd64.tar.gz"
        );
        assert!(parse_os_metadata("debian 13.4").is_err());
    }

    #[test]
    fn test_filter_active_vzdump_tasks() {
        let tasks = vec![
            TaskEntry {
                upid: "UPID:pve04:1:1:1:vzdump:101:root@pam:".to_string(),
                node: "pve04".to_string(),
                task_type: "vzdump".to_string(),
                id: Some("101".to_string()),
                user: Some("root@pam".to_string()),
                status: None,
                starttime: Some(1000),
                endtime: None,
            },
            TaskEntry {
                upid: "UPID:pve04:2:2:2:vzdump:102:root@pam:".to_string(),
                node: "pve04".to_string(),
                task_type: "vzdump".to_string(),
                id: Some("102".to_string()),
                user: Some("root@pam".to_string()),
                status: Some("OK".to_string()),
                starttime: Some(900),
                endtime: Some(950),
            },
            TaskEntry {
                upid: "UPID:pve04:3:3:3:vzstart:103:root@pam:".to_string(),
                node: "pve04".to_string(),
                task_type: "vzstart".to_string(),
                id: Some("103".to_string()),
                user: Some("root@pam".to_string()),
                status: None,
                starttime: Some(1001),
                endtime: None,
            },
        ];

        let active = filter_active_vzdump_tasks(&tasks);
        assert_eq!(active.len(), 1);
        assert_eq!(active[0].upid, "UPID:pve04:1:1:1:vzdump:101:root@pam:");
    }

    #[test]
    fn test_build_vzdump_export_cmd_and_builder_args() {
        let cmd = build_vzdump_export_cmd(
            101,
            ExportCompress::None,
            "/var/lib/vz/template/cache",
            "custom.tar",
            true,
        );
        assert_eq!(cmd[0], "sh");
        assert_eq!(cmd[4], "101");
        assert_eq!(cmd[5], "0");
        assert_eq!(cmd[6], "/var/lib/vz/template/cache");
        assert_eq!(cmd[7], ".tar");
        assert_eq!(cmd[8], "custom.tar");
        assert_eq!(cmd[9], "1");

        let defaults = ResolvedLxcDefaults::default();
        let create = build_builder_pct_create_args(
            "999",
            "local:vztmpl/debian-13-standard_13.0-1_amd64.tar.zst",
            "local-lvm",
            "vmbr0",
            &defaults,
        );
        assert!(create
            .windows(2)
            .any(|w| w == ["--hostname", "template-builder"]));
        assert!(create.windows(2).any(|w| w == ["--storage", "local-lvm"]));
        assert!(!create.iter().any(|a| a == "--password"));
    }

    #[tokio::test]
    async fn test_execute_template_refresh_lifecycle_happy_path_and_collision() {
        let runner = MockRunner::new(|cmd| {
            let joined = cmd.join(" ");
            if joined.contains("ip -4 -o addr") {
                return ok_out(
                    "2: eth0    inet 192.168.1.99/24 brd 192.168.1.255 scope global eth0\n",
                );
            }
            if joined.contains("VERSION_ID") {
                return ok_out("debian 13.4 amd64\n");
            }
            if joined.starts_with("sh -c ls -1") {
                return ok_out("debian-13-standard_13.4-1_amd64.tar.zst\n");
            }
            ok_out("")
        });

        let defaults = ResolvedLxcDefaults::default();
        let create_args = build_builder_pct_create_args(
            "999",
            "local:vztmpl/debian-13-standard_13.0-1_amd64.tar.zst",
            "local-lvm",
            "vmbr0",
            &defaults,
        );
        let opts = SshOptions::default();

        let dest = execute_template_refresh_lifecycle(
            &runner,
            "pve04",
            &opts,
            999,
            &create_args,
            "/var/lib/vz/template/cache",
            None,
            ExportCompress::Zstd,
            false,
            2,
            Duration::from_millis(0),
        )
        .await
        .unwrap();

        assert_eq!(dest, "debian-13-standard_13.4-2_amd64.tar.zst");

        let cmds = runner.cmds();
        assert_eq!(cmds[0][0..3], ["pct", "create", "999"]);
        assert_eq!(cmds[1], ["pct", "start", "999"]);
        assert!(cmds[2].join(" ").contains("ip -4 -o addr"));
        assert!(cmds[3].join(" ").contains("apt-get update"));
        assert!(cmds[4].join(" ").contains("VERSION_ID"));
        assert!(cmds[5].join(" ").starts_with("sh -c ls -1"));
        assert_eq!(cmds[6], ["pct", "stop", "999"]);
        assert!(cmds[7].join(" ").contains("vzdump"));
        assert_eq!(cmds[7][8], "debian-13-standard_13.4-2_amd64.tar.zst");
        assert_eq!(cmds[8], ["pct", "destroy", "999", "--purge"]);
    }

    #[tokio::test]
    async fn test_execute_template_refresh_lifecycle_rollback_on_create_sanitize_and_vzdump() {
        let defaults = ResolvedLxcDefaults::default();
        let create_args = build_builder_pct_create_args(
            "999",
            "local:vztmpl/debian-13-standard_13.0-1_amd64.tar.zst",
            "local-lvm",
            "vmbr0",
            &defaults,
        );
        let opts = SshOptions::default();

        // 1. Failure during pct create
        let runner_create_fail = MockRunner::new(|cmd| {
            if cmd.starts_with(&["pct".into(), "create".into()]) {
                return err_out(255, "create boom");
            }
            ok_out("")
        });
        let err = execute_template_refresh_lifecycle(
            &runner_create_fail,
            "pve04",
            &opts,
            999,
            &create_args,
            "/var/lib/vz/template/cache",
            Some("out.tar.zst"),
            ExportCompress::Zstd,
            false,
            1,
            Duration::from_millis(0),
        )
        .await
        .unwrap_err();
        assert!(err.to_string().contains("create boom"));
        let cmds = runner_create_fail.cmds();
        assert!(cmds.iter().any(|c| c == &["pct", "status", "999"]));
        assert!(cmds.iter().any(|c| c == &["pct", "stop", "999"]));
        assert!(cmds
            .iter()
            .any(|c| c == &["pct", "destroy", "999", "--purge"]));

        // 2. Failure during sanitize
        let runner_sanitize_fail = MockRunner::new(|cmd| {
            let joined = cmd.join(" ");
            if joined.contains("ip -4 -o addr") {
                return ok_out("2: eth0    inet 192.168.1.99/24 scope global eth0\n");
            }
            if joined.contains("apt-get update") {
                return err_out(100, "apt mirror unreachable");
            }
            ok_out("")
        });
        let err = execute_template_refresh_lifecycle(
            &runner_sanitize_fail,
            "pve04",
            &opts,
            999,
            &create_args,
            "/var/lib/vz/template/cache",
            Some("out.tar.zst"),
            ExportCompress::Zstd,
            false,
            1,
            Duration::from_millis(0),
        )
        .await
        .unwrap_err();
        assert!(err.to_string().contains("apt mirror unreachable"));
        let cmds = runner_sanitize_fail.cmds();
        assert!(cmds.iter().any(|c| c == &["pct", "stop", "999"]));
        assert!(cmds
            .iter()
            .any(|c| c == &["pct", "destroy", "999", "--purge"]));

        // 3. Failure during vzdump
        let runner_vzdump_fail = MockRunner::new(|cmd| {
            let joined = cmd.join(" ");
            if joined.contains("ip -4 -o addr") {
                return ok_out("2: eth0    inet 192.168.1.99/24 scope global eth0\n");
            }
            if joined.contains("vzdump") {
                return err_out(2, "vzdump failed");
            }
            ok_out("")
        });
        let err = execute_template_refresh_lifecycle(
            &runner_vzdump_fail,
            "pve04",
            &opts,
            999,
            &create_args,
            "/var/lib/vz/template/cache",
            Some("out.tar.zst"),
            ExportCompress::Zstd,
            false,
            1,
            Duration::from_millis(0),
        )
        .await
        .unwrap_err();
        assert!(err.to_string().contains("vzdump failed"));
        let cmds = runner_vzdump_fail.cmds();
        assert!(cmds
            .iter()
            .any(|c| c == &["pct", "destroy", "999", "--purge"]));
    }

    #[test]
    fn test_validate_upload_template_file() {
        let dir = tempfile::tempdir().unwrap();

        let zst = dir.path().join("debian-13-custom_13.4-1_amd64.tar.zst");
        std::fs::write(&zst, b"fake-zst").unwrap();
        let (name, size) = validate_upload_template_file(&zst).unwrap();
        assert_eq!(name, "debian-13-custom_13.4-1_amd64.tar.zst");
        assert_eq!(size, 8);

        let xz = dir.path().join("debian-13-rootfs.tar.xz");
        std::fs::write(&xz, b"fake-xz").unwrap();
        let (name, _) = validate_upload_template_file(&xz).unwrap();
        assert_eq!(name, "debian-13-rootfs.tar.xz");

        let gz = dir.path().join("alpine-3.20.tar.gz");
        std::fs::write(&gz, b"fake-gz").unwrap();
        assert!(validate_upload_template_file(&gz).is_ok());

        let bad_ext = dir.path().join("notes.txt");
        std::fs::write(&bad_ext, b"nope").unwrap();
        assert!(validate_upload_template_file(&bad_ext).is_err());

        let missing = dir.path().join("missing.tar.zst");
        assert!(validate_upload_template_file(&missing).is_err());
        assert!(validate_upload_template_file(dir.path()).is_err());
    }

    #[test]
    fn test_plan_template_prune_retention_sorting() {
        let make = |node: &str, storage: &str, volid: &str, ctime: Option<i64>| TemplateInfo {
            node: node.to_string(),
            storage: storage.to_string(),
            volid: volid.to_string(),
            format: Some("tzst".to_string()),
            size: Some(100),
            ctime,
        };

        let items = vec![
            make(
                "pve04",
                "local",
                "local:vztmpl/debian-13-standard_13.4-1_amd64.tar.zst",
                Some(100),
            ),
            make(
                "pve04",
                "local",
                "local:vztmpl/debian-13-standard_13.4-3_amd64.tar.zst",
                Some(300),
            ),
            make(
                "pve04",
                "local",
                "local:vztmpl/debian-13-standard_13.4-2_amd64.tar.zst",
                Some(200),
            ),
            make(
                "pve04",
                "local",
                "local:vztmpl/ubuntu-24.04-standard_24.04-1_amd64.tar.zst",
                Some(50),
            ),
            make(
                "pve03",
                "local",
                "local:vztmpl/debian-13-standard_13.4-1_amd64.tar.zst",
                None,
            ),
            make(
                "pve03",
                "local",
                "local:vztmpl/debian-13-standard_13.4-10_amd64.tar.zst",
                None,
            ),
        ];

        // Glob match scoped to debian-13-* with keep=1 across two nodes:
        let plan = plan_template_prune(&items, 1, Some("debian-13-*")).unwrap();
        let kept_refs: Vec<(&str, &str)> = plan
            .kept
            .iter()
            .map(|t| (t.node.as_str(), t.volid.as_str()))
            .collect();
        assert_eq!(
            kept_refs,
            vec![
                (
                    "pve03",
                    "local:vztmpl/debian-13-standard_13.4-10_amd64.tar.zst"
                ),
                (
                    "pve04",
                    "local:vztmpl/debian-13-standard_13.4-3_amd64.tar.zst"
                ),
            ]
        );
        let del_refs: Vec<(&str, &str)> = plan
            .to_delete
            .iter()
            .map(|t| (t.node.as_str(), t.volid.as_str()))
            .collect();
        assert_eq!(
            del_refs,
            vec![
                (
                    "pve03",
                    "local:vztmpl/debian-13-standard_13.4-1_amd64.tar.zst"
                ),
                (
                    "pve04",
                    "local:vztmpl/debian-13-standard_13.4-2_amd64.tar.zst"
                ),
                (
                    "pve04",
                    "local:vztmpl/debian-13-standard_13.4-1_amd64.tar.zst"
                ),
            ]
        );

        // keep=0 deletes all matching items, keep >= len deletes none
        let plan_zero = plan_template_prune(&items, 0, Some("ubuntu")).unwrap();
        assert!(plan_zero.kept.is_empty());
        assert_eq!(plan_zero.to_delete.len(), 1);

        let plan_all = plan_template_prune(&items, 10, None).unwrap();
        assert_eq!(plan_all.kept.len(), items.len());
        assert!(plan_all.to_delete.is_empty());
    }

    #[test]
    fn test_derive_refresh_prune_pattern() {
        assert_eq!(derive_refresh_prune_pattern("debian-13", ""), "debian-13");
        assert_eq!(
            derive_refresh_prune_pattern(
                "local:vztmpl/debian-13-standard_13.0-1_amd64.tar.zst",
                "local:vztmpl/debian-13-standard_13.0-1_amd64.tar.zst",
            ),
            "debian-13-standard_"
        );
        assert_eq!(
            derive_refresh_prune_pattern(
                "local:vztmpl/my-custom-template.tar.zst",
                "local:vztmpl/my-custom-template.tar.zst",
            ),
            "my-custom-template"
        );
    }

    #[test]
    fn test_template_refresh_result_json_fields() {
        let mut res = TemplateRefreshResult {
            node: "pve04".to_string(),
            storage: "local".to_string(),
            builder_vmid: "999".to_string(),
            base: "local:vztmpl/debian-13-standard_13.0-1_amd64.tar.zst".to_string(),
            base_volid: "local:vztmpl/debian-13-standard_13.0-1_amd64.tar.zst".to_string(),
            dest: "debian-13-standard_13.4-1_amd64.tar.zst".to_string(),
            dumpdir: "/var/lib/vz/template/cache".to_string(),
            path: "/var/lib/vz/template/cache/debian-13-standard_13.4-1_amd64.tar.zst".to_string(),
            volid: "local:vztmpl/debian-13-standard_13.4-1_amd64.tar.zst".to_string(),
            compress: ExportCompress::Zstd,
            status: "refreshed".to_string(),
            skipped_reason: None,
            active_vzdump: None,
            pct_create: None,
            pruned: None,
        };
        let v = serde_json::to_value(&res).unwrap();
        assert_eq!(v["node"], "pve04");
        assert_eq!(v["storage"], "local");
        assert_eq!(
            v["volid"],
            "local:vztmpl/debian-13-standard_13.4-1_amd64.tar.zst"
        );
        assert_eq!(
            v["path"],
            "/var/lib/vz/template/cache/debian-13-standard_13.4-1_amd64.tar.zst"
        );
        assert_eq!(
            v["base_volid"],
            "local:vztmpl/debian-13-standard_13.0-1_amd64.tar.zst"
        );
        assert_eq!(v["base"], v["base_volid"]);
        assert!(v.get("pruned").is_none());

        res.pruned = Some(vec![TemplatePruneItem {
            node: "pve04".to_string(),
            storage: "local".to_string(),
            volid: "local:vztmpl/debian-13-standard_13.4-1_amd64.tar.zst".to_string(),
            size: Some(1024),
            ctime: Some(100),
            status: "deleted".to_string(),
        }]);
        let v_pruned = serde_json::to_value(&res).unwrap();
        assert_eq!(v_pruned["pruned"].as_array().unwrap().len(), 1);
        assert_eq!(v_pruned["pruned"][0]["status"], "deleted");
    }

    fn test_node(name: &str, api_url: &str) -> NodeConfig {
        NodeConfig {
            name: name.to_string(),
            api_url: api_url.to_string(),
            ssh_host: None,
            token_id: None,
            token_env: None,
            token_cmd: None,
            keyring_user: None,
            mac: None,
            broadcast: None,
            wol_relay: None,
            insecure: None,
        }
    }

    fn test_cluster_status(cluster_name: Option<&str>, members: &[&str]) -> ClusterStatus {
        ClusterStatus {
            cluster_name: cluster_name.map(ToString::to_string),
            clustered: cluster_name.is_some() || members.len() > 1,
            quorate: Some(true),
            version: Some(1),
            nodes_total: members.len() as u64,
            nodes_online: members.len() as u64,
            total_votes: members.len() as u64,
            online_votes: members.len() as u64,
            members: members
                .iter()
                .enumerate()
                .map(|(idx, name)| crate::pve::models::ClusterMember {
                    name: (*name).to_string(),
                    nodeid: Some((idx + 1) as u64),
                    ip: None,
                    online: true,
                    local: idx == 0,
                    votes: 1,
                })
                .collect(),
        }
    }

    #[test]
    fn test_group_nodes_by_cluster_groups_peers_and_falls_back() {
        let targets = vec![
            test_node("pve01", "https://pve01:8006"),
            test_node("pve04", "https://pve04:8006"),
            test_node("pve03", "https://pve03:8006"),
        ];

        // 1. Clustered peers (even when only pve01 answered cluster/status) + standalone pve04
        let mut statuses = HashMap::new();
        statuses.insert(
            "pve01".to_string(),
            test_cluster_status(Some("pxe01"), &["pve01", "pve03"]),
        );
        statuses.insert("pve04".to_string(), test_cluster_status(None, &["pve04"]));
        let groups = group_nodes_by_cluster(targets.clone(), &statuses);
        assert_eq!(groups.len(), 2);
        assert_eq!(
            groups[0]
                .iter()
                .map(|n| n.name.as_str())
                .collect::<Vec<_>>(),
            vec!["pve01", "pve03"]
        );
        assert_eq!(
            groups[1]
                .iter()
                .map(|n| n.name.as_str())
                .collect::<Vec<_>>(),
            vec!["pve04"]
        );

        // 2. Fallback to normalized api_url when cluster status is unavailable
        let shared_url_targets = vec![
            test_node("pve01", "https://cluster.local:8006/"),
            test_node("pve04", "https://pve04.local:8006"),
            test_node("pve03", "https://cluster.local:8006"),
        ];
        let fallback_groups = group_nodes_by_cluster(shared_url_targets, &HashMap::new());
        assert_eq!(fallback_groups.len(), 2);
        assert_eq!(
            fallback_groups[0]
                .iter()
                .map(|n| n.name.as_str())
                .collect::<Vec<_>>(),
            vec!["pve01", "pve03"]
        );
        assert_eq!(
            fallback_groups[1]
                .iter()
                .map(|n| n.name.as_str())
                .collect::<Vec<_>>(),
            vec!["pve04"]
        );
    }

    #[tokio::test]
    async fn test_execute_cluster_grouped_serializes_cluster_and_continues_on_error() {
        use std::sync::atomic::{AtomicUsize, Ordering};

        let groups = vec![
            vec![
                test_node("pve01", "https://pve01:8006"),
                test_node("pve03", "https://pve03:8006"),
            ],
            vec![test_node("pve04", "https://pve04:8006")],
        ];

        let in_cluster = Arc::new(AtomicUsize::new(0));
        let max_in_cluster = Arc::new(AtomicUsize::new(0));
        let in_total = Arc::new(AtomicUsize::new(0));
        let max_total = Arc::new(AtomicUsize::new(0));

        let sem = Arc::new(Semaphore::new(4));
        let outcomes = execute_cluster_grouped(groups, sem, |node_cfg| {
            let in_cluster = Arc::clone(&in_cluster);
            let max_in_cluster = Arc::clone(&max_in_cluster);
            let in_total = Arc::clone(&in_total);
            let max_total = Arc::clone(&max_total);
            async move {
                let total_now = in_total.fetch_add(1, Ordering::SeqCst) + 1;
                max_total.fetch_max(total_now, Ordering::SeqCst);

                let is_cluster = node_cfg.name == "pve01" || node_cfg.name == "pve03";
                if is_cluster {
                    let c_now = in_cluster.fetch_add(1, Ordering::SeqCst) + 1;
                    max_in_cluster.fetch_max(c_now, Ordering::SeqCst);
                }

                tokio::time::sleep(Duration::from_millis(25)).await;

                if is_cluster {
                    in_cluster.fetch_sub(1, Ordering::SeqCst);
                }
                in_total.fetch_sub(1, Ordering::SeqCst);

                if node_cfg.name == "pve01" {
                    Err(PvectlError::Other("boom on pve01".to_string()))
                } else {
                    Ok(node_cfg.name)
                }
            }
        })
        .await;

        assert_eq!(
            max_in_cluster.load(Ordering::SeqCst),
            1,
            "clustered peers must not overlap"
        );
        assert!(
            max_total.load(Ordering::SeqCst) >= 2,
            "standalone node should run concurrently with cluster group"
        );
        assert_eq!(outcomes.len(), 3);
        assert!(matches!(outcomes[0], (ref n, Err(_)) if n == "pve01"));
        assert!(matches!(outcomes[1], (ref n, Ok(ref v)) if n == "pve03" && v == "pve03"));
        assert!(matches!(outcomes[2], (ref n, Ok(ref v)) if n == "pve04" && v == "pve04"));
    }
}
