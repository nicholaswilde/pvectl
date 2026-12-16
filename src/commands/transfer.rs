use std::collections::BTreeSet;
use std::io::Write;
use std::path::{Component, Path, PathBuf};

use serde::Serialize;

use crate::cli::{GuestTypeFilter, PullArgs, PushArgs};
use crate::commands::ip::select_primary_ip;
use crate::config::{resolve_alias, NodeConfig, ResolvedConfig};
use crate::error::{PvectlError, Result};
use crate::output::write_output;
use crate::pve::client::ProxmoxClient;
use crate::pve::models::{GuestInfo, GuestKind};
use crate::pve::{
    resolve_target_with, try_fast_path_guest, MultiNodeCoordinator, TargetResolveOptions,
};
use crate::ssh::{run_ssh, run_ssh_raw, run_ssh_with_input, shell_escape, SshOptions};

/// Maximum UTF-8 payload size accepted by Proxmox `agent/file-write` (`encode=1`).
pub const AGENT_FILE_WRITE_MAX_BYTES: usize = 61_440;
/// Maximum raw binary payload size accepted by Proxmox `agent/file-write` when base64-encoded (`encode=0`).
pub const AGENT_FILE_WRITE_MAX_BINARY_BYTES: usize = 46_080;

#[derive(Debug, Clone, Serialize)]
pub struct TransferResult {
    pub direction: String,
    pub node: String,
    pub vmid: u64,
    pub name: String,
    pub local: String,
    pub remote: String,
    pub bytes: usize,
    pub mode: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlannedPushFile {
    pub local: PathBuf,
    pub remote_path: String,
    pub mode: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PushPlan {
    pub files: Vec<PlannedPushFile>,
    pub remote_dirs: Vec<String>,
    pub is_batch: bool,
}

/// Strip trailing slashes from a POSIX path, preserving `"/"`.
pub fn trim_trailing_slashes(path: &str) -> &str {
    let trimmed = path.trim_end_matches('/');
    if trimmed.is_empty() && path.starts_with('/') {
        "/"
    } else {
        trimmed
    }
}

/// Join a POSIX remote directory and relative child path without double slashes.
pub fn remote_join(dir: &str, child: &str) -> String {
    let base = trim_trailing_slashes(dir);
    let rel = child.trim_start_matches('/');
    if rel.is_empty() {
        base.to_string()
    } else if base == "/" {
        format!("/{rel}")
    } else if base.is_empty() {
        rel.to_string()
    } else {
        format!("{base}/{rel}")
    }
}

/// Return the remote parent directory for a POSIX file path, or `None` for root/bare filenames.
pub fn remote_parent_dir(remote_path: &str) -> Option<String> {
    let trimmed = trim_trailing_slashes(remote_path);
    let (parent, _) = trimmed.rsplit_once('/')?;
    let parent = trim_trailing_slashes(parent);
    if parent.is_empty() || parent == "/" {
        None
    } else {
        Some(parent.to_string())
    }
}

/// Split `<target>:<remote_path>` into `(target, remote_path)`.
pub fn parse_remote_spec(spec: &str) -> Result<(&str, &str)> {
    let Some((target, remote_path)) = spec.split_once(':') else {
        return Err(PvectlError::InvalidInput(format!(
            "invalid remote specification '{spec}': expected <target>:<remote_path>"
        )));
    };
    if target.trim().is_empty() || remote_path.is_empty() {
        return Err(PvectlError::InvalidInput(format!(
            "invalid remote specification '{spec}': target and remote path must be non-empty"
        )));
    }
    Ok((target, remote_path))
}

/// Validate and zero-pad an octal file mode (`755` -> `0755`, `0644` -> `0644`).
pub fn normalize_mode(raw: &str) -> Result<String> {
    let trimmed = raw.trim();
    if !(3..=4).contains(&trimmed.len()) || !trimmed.bytes().all(|b| (b'0'..=b'7').contains(&b)) {
        return Err(PvectlError::InvalidInput(format!(
            "invalid octal file mode '{raw}': expected 3 or 4 octal digits (e.g. 755 or 0755)"
        )));
    }
    if trimmed.len() == 3 {
        Ok(format!("0{trimmed}"))
    } else {
        Ok(trimmed.to_string())
    }
}

/// Resolve the target file mode from `--mode`/`--perms` or local Unix permissions.
pub fn resolve_push_mode(local_path: &Path, explicit_mode: Option<&str>) -> Result<Option<String>> {
    if let Some(raw) = explicit_mode {
        return Ok(Some(normalize_mode(raw)?));
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let meta = std::fs::metadata(local_path)?;
        let mode = meta.permissions().mode() & 0o7777;
        Ok(Some(format!("{mode:04o}")))
    }
    #[cfg(not(unix))]
    {
        let _ = local_path;
        Ok(None)
    }
}

/// Resolve the local destination file path for `pull` (expanding existing directories).
pub fn resolve_pull_dest(local: &Path, remote_path: &str) -> Result<PathBuf> {
    if remote_path.ends_with('/') {
        return Err(PvectlError::InvalidInput(format!(
            "remote path '{remote_path}' must name a file, not a directory"
        )));
    }
    if local.is_dir() {
        let file_name = Path::new(remote_path).file_name().ok_or_else(|| {
            PvectlError::InvalidInput(format!(
                "cannot derive filename from remote path '{remote_path}'"
            ))
        })?;
        Ok(local.join(file_name))
    } else {
        Ok(local.to_path_buf())
    }
}

fn collect_dir_entries(
    dir: &Path,
    dest_root: &str,
    normalized_mode: Option<&str>,
    files: &mut Vec<PlannedPushFile>,
    dirs: &mut BTreeSet<String>,
) -> Result<()> {
    let mut entries: Vec<_> = std::fs::read_dir(dir)?.collect::<std::io::Result<Vec<_>>>()?;
    entries.sort_by_key(|e| e.file_name());
    for entry in entries {
        let path = entry.path();
        let file_name = entry.file_name();
        let remote_child = remote_join(dest_root, &file_name.to_string_lossy());
        let ftype = entry.file_type()?;
        if ftype.is_dir() {
            dirs.insert(remote_child.clone());
            collect_dir_entries(&path, &remote_child, normalized_mode, files, dirs)?;
        } else if ftype.is_file() {
            let mode = resolve_push_mode(&path, normalized_mode)?;
            files.push(PlannedPushFile {
                local: path,
                remote_path: remote_child,
                mode,
            });
        } else if ftype.is_symlink() {
            let target_meta = std::fs::metadata(&path)?;
            if target_meta.is_file() {
                let mode = resolve_push_mode(&path, normalized_mode)?;
                files.push(PlannedPushFile {
                    local: path,
                    remote_path: remote_child,
                    mode,
                });
            } else if target_meta.is_dir() {
                eprintln!("warning: skipping symlink directory '{}'", path.display());
            }
        }
    }
    Ok(())
}

/// Plan file uploads and remote directory creations for `pvectl push`.
pub fn plan_push(
    sources: &[String],
    remote_path: &str,
    explicit_mode: Option<&str>,
    recursive: bool,
    mkdir: bool,
) -> Result<PushPlan> {
    if sources.is_empty() {
        return Err(PvectlError::InvalidInput(
            "push requires at least one local source".to_string(),
        ));
    }
    let normalized_mode = explicit_mode.map(normalize_mode).transpose()?;
    let is_batch = sources.len() > 1 || recursive;
    let mut files = Vec::new();
    let mut dirs = BTreeSet::new();

    for raw_src in sources {
        let src = Path::new(raw_src);
        let meta = std::fs::metadata(src).map_err(|e| {
            PvectlError::InvalidInput(format!("cannot read local path '{raw_src}': {e}"))
        })?;

        if meta.is_file() {
            let dest = if sources.len() == 1 && !remote_path.ends_with('/') {
                remote_path.to_string()
            } else {
                let fname = src
                    .file_name()
                    .ok_or_else(|| {
                        PvectlError::InvalidInput(format!(
                            "cannot derive filename from local path '{raw_src}'"
                        ))
                    })?
                    .to_string_lossy();
                remote_join(remote_path, &fname)
            };
            let mode = resolve_push_mode(src, normalized_mode.as_deref())?;
            files.push(PlannedPushFile {
                local: src.to_path_buf(),
                remote_path: dest,
                mode,
            });
        } else if meta.is_dir() {
            if !recursive {
                return Err(PvectlError::InvalidInput(format!(
                    "local path '{raw_src}' is a directory; pass -r/--recursive to copy directories"
                )));
            }
            let src_trailing_slash = raw_src.ends_with('/') || raw_src.ends_with('\\');
            let dest_root =
                if (sources.len() > 1 || remote_path.ends_with('/')) && !src_trailing_slash {
                    if let Some(dir_name) = src.file_name() {
                        remote_join(remote_path, &dir_name.to_string_lossy())
                    } else {
                        trim_trailing_slashes(remote_path).to_string()
                    }
                } else {
                    trim_trailing_slashes(remote_path).to_string()
                };
            if dest_root != "/" && !dest_root.is_empty() {
                dirs.insert(dest_root.clone());
            }
            collect_dir_entries(
                src,
                &dest_root,
                normalized_mode.as_deref(),
                &mut files,
                &mut dirs,
            )?;
        } else {
            return Err(PvectlError::InvalidInput(format!(
                "local path '{raw_src}' is not a regular file or directory"
            )));
        }
    }

    if is_batch && (mkdir || recursive) {
        for file in &files {
            if let Some(parent) = remote_parent_dir(&file.remote_path) {
                dirs.insert(parent);
            }
        }
    }

    Ok(PushPlan {
        files,
        remote_dirs: dirs.into_iter().collect(),
        is_batch,
    })
}

/// Build the node-host shell command that streams stdin into `pct push <vmid>`.
pub fn build_lxc_push_remote_cmd(
    vmid: u64,
    remote_path: &str,
    mode: Option<&str>,
    mkdir: bool,
) -> Vec<String> {
    let escaped_remote = shell_escape(remote_path);
    let perms_flag = mode
        .map(|m| format!(" --perms {}", shell_escape(m)))
        .unwrap_or_default();
    let mkdir_prefix = if mkdir {
        remote_parent_dir(remote_path)
            .map(|p| format!("pct exec {vmid} -- mkdir -p {} && ", shell_escape(&p)))
            .unwrap_or_default()
    } else {
        String::new()
    };
    let script = format!(
        "{mkdir_prefix}tmp=$(mktemp /tmp/pvectl-push.XXXXXX) && trap 'rm -f \"$tmp\"' EXIT && cat > \"$tmp\" && pct push {vmid} \"$tmp\" {escaped_remote}{perms_flag}"
    );
    vec!["sh".to_string(), "-c".to_string(), script]
}

/// Build the node-host shell command that pulls a file via `pct pull <vmid>` and streams bytes to stdout.
pub fn build_lxc_pull_remote_cmd(vmid: u64, remote_path: &str) -> Vec<String> {
    let escaped_remote = shell_escape(remote_path);
    let script = format!(
        "tmp=$(mktemp /tmp/pvectl-pull.XXXXXX) && trap 'rm -f \"$tmp\"' EXIT && pct pull {vmid} {escaped_remote} \"$tmp\" >&2 && cat \"$tmp\""
    );
    vec!["sh".to_string(), "-c".to_string(), script]
}

/// Build the guest shell command that writes stdin to `remote_path` and optionally applies `chmod`.
pub fn build_qemu_push_remote_cmd(
    remote_path: &str,
    mode: Option<&str>,
    mkdir: bool,
) -> Vec<String> {
    let escaped_remote = shell_escape(remote_path);
    let mkdir_prefix = if mkdir {
        remote_parent_dir(remote_path)
            .map(|p| format!("mkdir -p {} && ", shell_escape(&p)))
            .unwrap_or_default()
    } else {
        String::new()
    };
    let chmod_part = mode
        .map(|m| format!(" && chmod {} {escaped_remote}", shell_escape(m)))
        .unwrap_or_default();
    let script = format!("{mkdir_prefix}cat > {escaped_remote}{chmod_part}");
    vec!["sh".to_string(), "-c".to_string(), script]
}

/// Build the guest command that streams `remote_path` bytes to stdout.
pub fn build_qemu_pull_remote_cmd(remote_path: &str) -> Vec<String> {
    vec!["cat".to_string(), remote_path.to_string()]
}

/// Build the node-host command that creates directories inside an LXC container.
pub fn build_lxc_mkdir_remote_cmd(vmid: u64, dirs: &[String]) -> Vec<String> {
    let mut cmd = vec![
        "pct".to_string(),
        "exec".to_string(),
        vmid.to_string(),
        "--".to_string(),
        "mkdir".to_string(),
        "-p".to_string(),
    ];
    cmd.extend(dirs.iter().cloned());
    cmd
}

/// Build the guest command that creates directories on a QEMU VM.
pub fn build_qemu_mkdir_remote_cmd(dirs: &[String]) -> Vec<String> {
    let mut cmd = vec!["mkdir".to_string(), "-p".to_string()];
    cmd.extend(dirs.iter().cloned());
    cmd
}

/// Build the node-host command that streams a tar archive of `remote_path` from an LXC container.
pub fn build_lxc_pull_recursive_remote_cmd(vmid: u64, remote_path: &str) -> Vec<String> {
    vec![
        "pct".to_string(),
        "exec".to_string(),
        vmid.to_string(),
        "--".to_string(),
        "tar".to_string(),
        "-cf".to_string(),
        "-".to_string(),
        "-C".to_string(),
        trim_trailing_slashes(remote_path).to_string(),
        ".".to_string(),
    ]
}

/// Build the guest command that streams a tar archive of `remote_path` from a QEMU VM.
pub fn build_qemu_pull_recursive_remote_cmd(remote_path: &str) -> Vec<String> {
    vec![
        "tar".to_string(),
        "-cf".to_string(),
        "-".to_string(),
        "-C".to_string(),
        trim_trailing_slashes(remote_path).to_string(),
        ".".to_string(),
    ]
}

fn apply_tar_file_mode(path: &Path, raw_mode: Option<u32>) -> Result<Option<String>> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if let Some(m) = raw_mode.map(|v| v & 0o0777).filter(|&v| v != 0) {
            std::fs::set_permissions(path, std::fs::Permissions::from_mode(m))?;
            return Ok(Some(format!("{m:04o}")));
        }
        Ok(None)
    }
    #[cfg(not(unix))]
    {
        let _ = (path, raw_mode);
        Ok(None)
    }
}

/// Extract a tar byte stream safely into `dest_dir`, rejecting path traversal entries.
pub fn extract_tar_to_dir(
    archive_bytes: &[u8],
    dest_dir: &Path,
    target: &str,
    remote_root: &str,
    node: &str,
    vmid: u64,
    name: &str,
) -> Result<Vec<TransferResult>> {
    use std::io::Read;

    std::fs::create_dir_all(dest_dir)?;
    let mut archive = tar::Archive::new(std::io::Cursor::new(archive_bytes));
    let mut results = Vec::new();

    for entry_res in archive.entries()? {
        let mut entry = entry_res?;
        let raw_path = entry.path()?.into_owned();
        let mut rel = PathBuf::new();
        let mut rel_parts = Vec::new();
        for comp in raw_path.components() {
            match comp {
                Component::CurDir => {}
                Component::Normal(seg) => {
                    rel.push(seg);
                    rel_parts.push(seg.to_string_lossy().into_owned());
                }
                Component::ParentDir | Component::RootDir | Component::Prefix(_) => {
                    return Err(PvectlError::InvalidInput(format!(
                        "unsafe path '{}' in remote archive",
                        raw_path.display()
                    )));
                }
            }
        }

        if rel_parts.is_empty() {
            continue;
        }

        let out_path = dest_dir.join(&rel);
        match entry.header().entry_type() {
            tar::EntryType::Directory => {
                std::fs::create_dir_all(&out_path)?;
            }
            tar::EntryType::Regular | tar::EntryType::Continuous => {
                if let Some(parent) = out_path.parent() {
                    std::fs::create_dir_all(parent)?;
                }
                let mut buf = Vec::new();
                entry.read_to_end(&mut buf)?;
                std::fs::write(&out_path, &buf)?;
                let mode = apply_tar_file_mode(&out_path, entry.header().mode().ok())?;
                let remote_rel = rel_parts.join("/");
                results.push(TransferResult {
                    direction: "pull".to_string(),
                    node: node.to_string(),
                    vmid,
                    name: name.to_string(),
                    local: out_path.display().to_string(),
                    remote: format!("{target}:{}", remote_join(remote_root, &remote_rel)),
                    bytes: buf.len(),
                    mode,
                });
            }
            _ => {
                eprintln!(
                    "warning: skipping non-regular archive entry '{}'",
                    raw_path.display()
                );
            }
        }
    }

    Ok(results)
}

const B64_TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

/// Standard RFC 4648 base64 encoder without extra crate dependencies.
pub(crate) fn base64_encode(input: &[u8]) -> String {
    let mut out = String::with_capacity(input.len().div_ceil(3) * 4);
    for chunk in input.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = if chunk.len() > 1 { chunk[1] as u32 } else { 0 };
        let b2 = if chunk.len() > 2 { chunk[2] as u32 } else { 0 };
        let n = (b0 << 16) | (b1 << 8) | b2;
        out.push(B64_TABLE[((n >> 18) & 63) as usize] as char);
        out.push(B64_TABLE[((n >> 12) & 63) as usize] as char);
        out.push(if chunk.len() > 1 {
            B64_TABLE[((n >> 6) & 63) as usize] as char
        } else {
            '='
        });
        out.push(if chunk.len() > 2 {
            B64_TABLE[(n & 63) as usize] as char
        } else {
            '='
        });
    }
    out
}

/// Encode file bytes for Proxmox `agent/file-write` (`(content, encode_flag)`).
///
/// UTF-8 text without NUL bytes uses `encode=true` up to `61_440` bytes; binary payloads
/// are base64-encoded with `encode=false` up to `46_080` raw bytes.
pub fn encode_agent_write_payload(bytes: &[u8]) -> Result<(String, bool)> {
    if !bytes.contains(&0) {
        if let Ok(text) = std::str::from_utf8(bytes) {
            if bytes.len() <= AGENT_FILE_WRITE_MAX_BYTES {
                return Ok((text.to_string(), true));
            }
            return Err(PvectlError::InvalidInput(format!(
                "file size {} bytes exceeds Proxmox QEMU guest-agent file-write limit ({AGENT_FILE_WRITE_MAX_BYTES} bytes UTF-8 / {AGENT_FILE_WRITE_MAX_BINARY_BYTES} bytes binary); omit --agent to use SSH",
                bytes.len()
            )));
        }
    }
    if bytes.len() <= AGENT_FILE_WRITE_MAX_BINARY_BYTES {
        return Ok((base64_encode(bytes), false));
    }
    Err(PvectlError::InvalidInput(format!(
        "binary file size {} bytes exceeds Proxmox QEMU guest-agent file-write limit ({AGENT_FILE_WRITE_MAX_BINARY_BYTES} bytes binary / {AGENT_FILE_WRITE_MAX_BYTES} bytes UTF-8); omit --agent to use SSH",
        bytes.len()
    )))
}

async fn resolve_guest_and_node(
    target: &str,
    cfg: &ResolvedConfig,
    running: bool,
    fuzzy: bool,
    guest_type: Option<GuestTypeFilter>,
) -> Result<(GuestInfo, NodeConfig)> {
    let node_filter = cfg.default_node.as_deref();
    let (effective_node, effective_target) = resolve_alias(&cfg.aliases, target, node_filter)?;
    let guest_kind = guest_type.map(GuestTypeFilter::into_guest_kind);

    let fast_path = match guest_kind {
        Some(kind) if !running => try_fast_path_guest(cfg, effective_node, effective_target, kind)?,
        _ => None,
    };
    if let Some((guest, node_cfg)) = fast_path {
        return Ok((guest, node_cfg.clone()));
    }

    let coord = MultiNodeCoordinator::from_config(cfg);
    let (all_guests, warnings, from_cache) = coord
        .list_guests_cached(cfg, effective_node, guest_kind)
        .await?;
    for warn in warnings {
        eprintln!("warning: {warn}");
    }
    let opts = TargetResolveOptions {
        running_only: running,
        fuzzy,
        kind: guest_kind,
    };
    let guest = match resolve_target_with(effective_target, effective_node, &all_guests, opts) {
        Ok(g) => g,
        Err(PvectlError::NotFound { .. }) if from_cache => {
            let (fresh_guests, fresh_warnings) = coord
                .list_guests_by_kind(cfg, effective_node, guest_kind)
                .await?;
            for warn in fresh_warnings {
                eprintln!("warning: {warn}");
            }
            resolve_target_with(effective_target, effective_node, &fresh_guests, opts)?
        }
        Err(err) => return Err(err),
    };
    let node_cfg = cfg
        .nodes
        .iter()
        .find(|n| n.name == guest.node)
        .cloned()
        .ok_or_else(|| PvectlError::NotFound {
            target: guest.node.clone(),
        })?;
    Ok((guest, node_cfg))
}

async fn resolve_ssh_host_for_guest(
    guest: &GuestInfo,
    node_cfg: &NodeConfig,
    cfg: &ResolvedConfig,
) -> Result<String> {
    match guest.kind {
        GuestKind::Lxc => Ok(node_cfg.effective_ssh_host().to_string()),
        GuestKind::Qemu => {
            let coord = MultiNodeCoordinator::from_config(cfg);
            let client = coord.client_for_node(node_cfg)?;
            Ok(resolve_qemu_ssh_host(guest, &client).await)
        }
    }
}

fn is_ssh_unreachable_error(err: &PvectlError) -> bool {
    matches!(
        err,
        PvectlError::Ssh { .. } | PvectlError::ExecFailed { exit_code: 255, .. }
    )
}

/// Resolve the SSH host for a QEMU VM via Guest Agent primary IP (IPv4 preferred, then IPv6),
/// falling back to `guest.name`.
pub async fn resolve_qemu_ssh_host(guest: &GuestInfo, client: &ProxmoxClient) -> String {
    match client.get_qemu_interfaces(&guest.node, guest.vmid).await {
        Ok(ifaces) => select_primary_ip(&ifaces, false)
            .or_else(|| select_primary_ip(&ifaces, true))
            .unwrap_or_else(|| guest.name.clone()),
        Err(_) => guest.name.clone(),
    }
}

fn check_ssh_exit(
    exit_code: i32,
    stderr: &str,
    action: &str,
    node: &str,
    name: &str,
) -> Result<()> {
    if exit_code == 0 {
        return Ok(());
    }
    let msg = if stderr.trim().is_empty() {
        format!("{action} {node}/{name} exited with {exit_code}")
    } else {
        stderr.trim().to_string()
    };
    Err(PvectlError::ExecFailed {
        exit_code,
        message: msg,
    })
}

async fn push_single_file_via_agent(
    guest: &GuestInfo,
    client: &ProxmoxClient,
    target: &str,
    file: &PlannedPushFile,
) -> Result<TransferResult> {
    let payload = std::fs::read(&file.local)?;
    let (content, encode) = encode_agent_write_payload(&payload)?;
    client
        .agent_file_write(
            &guest.node,
            guest.vmid,
            &file.remote_path,
            &content,
            Some(encode),
        )
        .await?;

    Ok(TransferResult {
        direction: "push".to_string(),
        node: guest.node.clone(),
        vmid: guest.vmid,
        name: guest.name.clone(),
        local: file.local.display().to_string(),
        remote: format!("{target}:{}", file.remote_path),
        bytes: payload.len(),
        mode: None,
    })
}

async fn pull_single_file_via_agent(
    guest: &GuestInfo,
    client: &ProxmoxClient,
    remote_path: &str,
    dest_path: &Path,
    remote_spec: &str,
) -> Result<TransferResult> {
    let resp = client
        .agent_file_read(&guest.node, guest.vmid, remote_path)
        .await?;
    if resp.truncated == Some(true) {
        return Err(PvectlError::Other(format!(
            "QEMU guest-agent file-read truncated '{}' on {}/{} (exceeds 16 MiB guest-agent limit); omit --agent to use SSH",
            remote_path, guest.node, guest.vmid
        )));
    }
    let bytes = resp.content.into_bytes();
    std::fs::write(dest_path, &bytes)?;

    Ok(TransferResult {
        direction: "pull".to_string(),
        node: guest.node.clone(),
        vmid: guest.vmid,
        name: guest.name.clone(),
        local: dest_path.display().to_string(),
        remote: remote_spec.to_string(),
        bytes: bytes.len(),
        mode: None,
    })
}

async fn push_single_file(
    guest: &GuestInfo,
    ssh_host: &str,
    target: &str,
    file: &PlannedPushFile,
    mkdir: bool,
    ssh_opts: &SshOptions,
) -> Result<TransferResult> {
    let payload = std::fs::read(&file.local)?;
    let output = match guest.kind {
        GuestKind::Lxc => {
            let remote_cmd = build_lxc_push_remote_cmd(
                guest.vmid,
                &file.remote_path,
                file.mode.as_deref(),
                mkdir,
            );
            run_ssh_with_input(ssh_host, &remote_cmd, &payload, ssh_opts).await?
        }
        GuestKind::Qemu => {
            let remote_cmd =
                build_qemu_push_remote_cmd(&file.remote_path, file.mode.as_deref(), mkdir);
            run_ssh_with_input(ssh_host, &remote_cmd, &payload, ssh_opts).await?
        }
    };

    check_ssh_exit(
        output.exit_code,
        &output.stderr,
        "push to",
        &guest.node,
        &guest.name,
    )?;

    Ok(TransferResult {
        direction: "push".to_string(),
        node: guest.node.clone(),
        vmid: guest.vmid,
        name: guest.name.clone(),
        local: file.local.display().to_string(),
        remote: format!("{target}:{}", file.remote_path),
        bytes: payload.len(),
        mode: file.mode.clone(),
    })
}

pub async fn run_push(args: PushArgs, cfg: &ResolvedConfig, out: &mut dyn Write) -> Result<()> {
    if args.agent && args.recursive {
        return Err(PvectlError::InvalidInput(
            "--agent cannot be used with --recursive".to_string(),
        ));
    }

    let (sources, remote_spec) = args.split_sources_and_remote()?;
    let (target, remote_path) = parse_remote_spec(remote_spec)?;
    let plan = plan_push(
        sources,
        remote_path,
        args.mode.as_deref(),
        args.recursive,
        args.mkdir,
    )?;

    let (guest, node_cfg) =
        resolve_guest_and_node(target, cfg, args.running, args.fuzzy, args.guest_type).await?;

    if args.agent {
        if guest.kind != GuestKind::Qemu {
            return Err(PvectlError::InvalidInput(format!(
                "--agent is only supported for QEMU VMs (target '{target}' is LXC)"
            )));
        }
        let coord = MultiNodeCoordinator::from_config(cfg);
        let client = coord.client_for_node(&node_cfg)?;
        if !plan.is_batch {
            let result =
                push_single_file_via_agent(&guest, &client, target, &plan.files[0]).await?;
            return render_transfer_result(&result, cfg.output, out);
        }
        let mut results = Vec::with_capacity(plan.files.len());
        for file in &plan.files {
            results.push(push_single_file_via_agent(&guest, &client, target, file).await?);
        }
        return render_transfer_results(&results, cfg.output, out);
    }

    let ssh_host = resolve_ssh_host_for_guest(&guest, &node_cfg, cfg).await?;
    let ssh_opts = SshOptions::from_config(cfg, cfg.timeout_secs, false);

    if !plan.is_batch {
        match push_single_file(
            &guest,
            &ssh_host,
            target,
            &plan.files[0],
            args.mkdir,
            &ssh_opts,
        )
        .await
        {
            Ok(result) => return render_transfer_result(&result, cfg.output, out),
            Err(err)
                if guest.kind == GuestKind::Qemu
                    && !args.mkdir
                    && args.mode.is_none()
                    && is_ssh_unreachable_error(&err) =>
            {
                let coord = MultiNodeCoordinator::from_config(cfg);
                let client = coord.client_for_node(&node_cfg)?;
                if let Ok(result) =
                    push_single_file_via_agent(&guest, &client, target, &plan.files[0]).await
                {
                    return render_transfer_result(&result, cfg.output, out);
                }
                return Err(err);
            }
            Err(err) => return Err(err),
        }
    }

    if !plan.remote_dirs.is_empty() {
        for chunk in plan.remote_dirs.chunks(100) {
            let cmd = match guest.kind {
                GuestKind::Lxc => build_lxc_mkdir_remote_cmd(guest.vmid, chunk),
                GuestKind::Qemu => build_qemu_mkdir_remote_cmd(chunk),
            };
            let mkdir_out = run_ssh(&ssh_host, &cmd, &ssh_opts).await?;
            check_ssh_exit(
                mkdir_out.exit_code,
                &mkdir_out.stderr,
                "mkdir on",
                &guest.node,
                &guest.name,
            )?;
        }
    }

    let mut results = Vec::with_capacity(plan.files.len());
    for file in &plan.files {
        results.push(push_single_file(&guest, &ssh_host, target, file, false, &ssh_opts).await?);
    }
    render_transfer_results(&results, cfg.output, out)
}

pub async fn run_pull(args: PullArgs, cfg: &ResolvedConfig, out: &mut dyn Write) -> Result<()> {
    if args.agent && args.recursive {
        return Err(PvectlError::InvalidInput(
            "--agent cannot be used with --recursive".to_string(),
        ));
    }

    let (target, remote_path) = parse_remote_spec(&args.remote)?;
    if args.recursive {
        if args.local.exists() && !args.local.is_dir() {
            return Err(PvectlError::InvalidInput(format!(
                "local destination '{}' exists and is not a directory",
                args.local.display()
            )));
        }
        let (guest, node_cfg) =
            resolve_guest_and_node(target, cfg, args.running, args.fuzzy, args.guest_type).await?;
        let ssh_host = resolve_ssh_host_for_guest(&guest, &node_cfg, cfg).await?;
        let ssh_opts = SshOptions::from_config(cfg, cfg.timeout_secs, false);
        let remote_cmd = match guest.kind {
            GuestKind::Lxc => build_lxc_pull_recursive_remote_cmd(guest.vmid, remote_path),
            GuestKind::Qemu => build_qemu_pull_recursive_remote_cmd(remote_path),
        };
        let raw = run_ssh_raw(&ssh_host, &remote_cmd, &ssh_opts).await?;
        check_ssh_exit(
            raw.exit_code,
            &raw.stderr,
            "pull from",
            &guest.node,
            &guest.name,
        )?;
        let results = extract_tar_to_dir(
            &raw.stdout,
            &args.local,
            target,
            trim_trailing_slashes(remote_path),
            &guest.node,
            guest.vmid,
            &guest.name,
        )?;
        return render_transfer_results(&results, cfg.output, out);
    }

    let dest_path = resolve_pull_dest(&args.local, remote_path)?;
    let (guest, node_cfg) =
        resolve_guest_and_node(target, cfg, args.running, args.fuzzy, args.guest_type).await?;

    if args.agent {
        if guest.kind != GuestKind::Qemu {
            return Err(PvectlError::InvalidInput(format!(
                "--agent is only supported for QEMU VMs (target '{target}' is LXC)"
            )));
        }
        let coord = MultiNodeCoordinator::from_config(cfg);
        let client = coord.client_for_node(&node_cfg)?;
        let result =
            pull_single_file_via_agent(&guest, &client, remote_path, &dest_path, &args.remote)
                .await?;
        return render_transfer_result(&result, cfg.output, out);
    }

    let ssh_host = resolve_ssh_host_for_guest(&guest, &node_cfg, cfg).await?;
    let ssh_opts = SshOptions::from_config(cfg, cfg.timeout_secs, false);

    let remote_cmd = match guest.kind {
        GuestKind::Lxc => build_lxc_pull_remote_cmd(guest.vmid, remote_path),
        GuestKind::Qemu => build_qemu_pull_remote_cmd(remote_path),
    };
    let raw = match run_ssh_raw(&ssh_host, &remote_cmd, &ssh_opts).await {
        Ok(raw) => raw,
        Err(err) if guest.kind == GuestKind::Qemu && is_ssh_unreachable_error(&err) => {
            let coord = MultiNodeCoordinator::from_config(cfg);
            let client = coord.client_for_node(&node_cfg)?;
            if let Ok(result) =
                pull_single_file_via_agent(&guest, &client, remote_path, &dest_path, &args.remote)
                    .await
            {
                return render_transfer_result(&result, cfg.output, out);
            }
            return Err(err);
        }
        Err(err) => return Err(err),
    };

    if let Err(err) = check_ssh_exit(
        raw.exit_code,
        &raw.stderr,
        "pull from",
        &guest.node,
        &guest.name,
    ) {
        if guest.kind == GuestKind::Qemu && is_ssh_unreachable_error(&err) {
            let coord = MultiNodeCoordinator::from_config(cfg);
            let client = coord.client_for_node(&node_cfg)?;
            if let Ok(result) =
                pull_single_file_via_agent(&guest, &client, remote_path, &dest_path, &args.remote)
                    .await
            {
                return render_transfer_result(&result, cfg.output, out);
            }
        }
        return Err(err);
    }

    std::fs::write(&dest_path, &raw.stdout)?;

    let result = TransferResult {
        direction: "pull".to_string(),
        node: guest.node,
        vmid: guest.vmid,
        name: guest.name,
        local: dest_path.display().to_string(),
        remote: args.remote,
        bytes: raw.stdout.len(),
        mode: None,
    };
    render_transfer_result(&result, cfg.output, out)
}

const TRANSFER_HEADERS: &[&str] = &[
    "DIRECTION",
    "NODE",
    "VMID",
    "TARGET",
    "BYTES",
    "MODE",
    "LOCAL",
    "REMOTE",
];

fn transfer_result_row(result: &TransferResult) -> Vec<String> {
    vec![
        result.direction.clone(),
        result.node.clone(),
        result.vmid.to_string(),
        result.name.clone(),
        result.bytes.to_string(),
        result.mode.clone().unwrap_or_else(|| "-".to_string()),
        result.local.clone(),
        result.remote.clone(),
    ]
}

fn render_transfer_result(
    result: &TransferResult,
    format: crate::config::OutputFormat,
    out: &mut dyn Write,
) -> Result<()> {
    write_output(
        out,
        format,
        TRANSFER_HEADERS,
        vec![transfer_result_row(result)],
        result,
    )
}

fn render_transfer_results(
    results: &[TransferResult],
    format: crate::config::OutputFormat,
    out: &mut dyn Write,
) -> Result<()> {
    let rows = results.iter().map(transfer_result_row).collect();
    write_output(out, format, TRANSFER_HEADERS, rows, &results)
}

#[cfg(test)]
mod tests {
    use super::*;

    async fn resolve_guest_and_ssh_host(
        target: &str,
        cfg: &ResolvedConfig,
        running: bool,
        fuzzy: bool,
        guest_type: Option<GuestTypeFilter>,
    ) -> Result<(GuestInfo, String)> {
        let (guest, node_cfg) =
            resolve_guest_and_node(target, cfg, running, fuzzy, guest_type).await?;
        let ssh_host = resolve_ssh_host_for_guest(&guest, &node_cfg, cfg).await?;
        Ok((guest, ssh_host))
    }

    #[test]
    fn test_parse_remote_spec() {
        assert_eq!(
            parse_remote_spec("caddy:/etc/webhook/hooks.json").unwrap(),
            ("caddy", "/etc/webhook/hooks.json")
        );
        assert_eq!(
            parse_remote_spec("101:/tmp/a:b").unwrap(),
            ("101", "/tmp/a:b")
        );
        for bad in ["caddy", ":path", "caddy:", "   :/path", ""] {
            assert!(
                matches!(parse_remote_spec(bad), Err(PvectlError::InvalidInput(_))),
                "expected InvalidInput for {bad:?}"
            );
        }
    }

    #[test]
    fn test_normalize_mode() {
        assert_eq!(normalize_mode("755").unwrap(), "0755");
        assert_eq!(normalize_mode("0755").unwrap(), "0755");
        assert_eq!(normalize_mode(" 644 ").unwrap(), "0644");
        assert_eq!(normalize_mode("4755").unwrap(), "4755");
        for bad in ["", "75", "00755", "888", "rwx", "0759"] {
            assert!(
                matches!(normalize_mode(bad), Err(PvectlError::InvalidInput(_))),
                "expected InvalidInput for {bad:?}"
            );
        }
    }

    #[cfg(unix)]
    #[test]
    fn test_resolve_push_mode_preserves_exec_bit_and_allows_override() {
        use std::os::unix::fs::PermissionsExt;

        let dir = tempfile::tempdir().unwrap();
        let script = dir.path().join("update.sh");
        std::fs::write(&script, "#!/bin/sh\necho hi\n").unwrap();
        std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();

        assert_eq!(
            resolve_push_mode(&script, None).unwrap().as_deref(),
            Some("0755")
        );
        assert_eq!(
            resolve_push_mode(&script, Some("644")).unwrap().as_deref(),
            Some("0644")
        );
    }

    #[test]
    fn test_resolve_pull_dest() {
        let dir = tempfile::tempdir().unwrap();
        assert_eq!(
            resolve_pull_dest(dir.path(), "/etc/webhook/hooks.json").unwrap(),
            dir.path().join("hooks.json")
        );
        let file_dest = dir.path().join("custom.json");
        assert_eq!(
            resolve_pull_dest(&file_dest, "/etc/webhook/hooks.json").unwrap(),
            file_dest
        );
        assert!(matches!(
            resolve_pull_dest(dir.path(), "/etc/webhook/"),
            Err(PvectlError::InvalidInput(_))
        ));
    }

    #[test]
    fn test_posix_path_helpers() {
        assert_eq!(trim_trailing_slashes("/etc/app/"), "/etc/app");
        assert_eq!(trim_trailing_slashes("/etc/app///"), "/etc/app");
        assert_eq!(trim_trailing_slashes("/"), "/");
        assert_eq!(trim_trailing_slashes("///"), "/");

        assert_eq!(remote_join("/", "a.txt"), "/a.txt");
        assert_eq!(remote_join("/etc/app/", "a.yml"), "/etc/app/a.yml");
        assert_eq!(remote_join("/etc/app", "sub/b.yml"), "/etc/app/sub/b.yml");
        assert_eq!(remote_join("/etc/app/", ""), "/etc/app");

        assert_eq!(remote_parent_dir("foo.txt"), None);
        assert_eq!(remote_parent_dir("/foo.txt"), None);
        assert_eq!(remote_parent_dir("/"), None);
        assert_eq!(
            remote_parent_dir("/etc/app/foo.txt").as_deref(),
            Some("/etc/app")
        );
        assert_eq!(
            remote_parent_dir("/etc/app//foo.txt").as_deref(),
            Some("/etc/app")
        );
        assert_eq!(remote_parent_dir("sub/foo.txt").as_deref(), Some("sub"));
    }

    #[test]
    fn test_build_lxc_push_remote_cmd() {
        let cmd = build_lxc_push_remote_cmd(101, "/usr/local/bin/update.sh", Some("0755"), false);
        assert_eq!(cmd[0], "sh");
        assert_eq!(cmd[1], "-c");
        assert!(cmd[2].contains("pct push 101 \"$tmp\" /usr/local/bin/update.sh --perms 0755"));
        assert!(!cmd[2].contains("mkdir -p"));

        let with_mkdir =
            build_lxc_push_remote_cmd(101, "/etc/my app/hooks.json", Some("0644"), true);
        assert!(with_mkdir[2].starts_with("pct exec 101 -- mkdir -p '/etc/my app' && tmp="));
        assert!(
            with_mkdir[2].contains("pct push 101 \"$tmp\" '/etc/my app/hooks.json' --perms 0644")
        );

        let root_mkdir = build_lxc_push_remote_cmd(101, "/top.txt", None, true);
        assert!(!root_mkdir[2].contains("mkdir -p"));

        let quoted = build_lxc_push_remote_cmd(102, "/tmp/it's file.txt", None, false);
        assert!(quoted[2].contains("pct push 102 \"$tmp\" '"));
        assert!(!quoted[2].contains("--perms"));
    }

    #[test]
    fn test_build_lxc_pull_remote_cmd() {
        let cmd = build_lxc_pull_remote_cmd(101, "/etc/my app/hooks.json");
        assert_eq!(cmd[0], "sh");
        assert_eq!(cmd[1], "-c");
        assert!(
            cmd[2].contains("pct pull 101 '/etc/my app/hooks.json' \"$tmp\" >&2 && cat \"$tmp\"")
        );
    }

    #[test]
    fn test_build_qemu_push_and_pull_remote_cmd() {
        let push_cmd = build_qemu_push_remote_cmd("/tmp/my file.sh", Some("0755"), false);
        assert_eq!(push_cmd[0], "sh");
        assert_eq!(push_cmd[1], "-c");
        assert_eq!(
            push_cmd[2],
            "cat > '/tmp/my file.sh' && chmod 0755 '/tmp/my file.sh'"
        );

        let push_mkdir = build_qemu_push_remote_cmd("/etc/app dir/app.conf", Some("0640"), true);
        assert_eq!(
            push_mkdir[2],
            "mkdir -p '/etc/app dir' && cat > '/etc/app dir/app.conf' && chmod 0640 '/etc/app dir/app.conf'"
        );

        let push_root_mkdir = build_qemu_push_remote_cmd("/top.conf", None, true);
        assert_eq!(push_root_mkdir[2], "cat > /top.conf");

        let push_no_mode = build_qemu_push_remote_cmd("/tmp/data.txt", None, false);
        assert_eq!(push_no_mode[2], "cat > /tmp/data.txt");

        let pull_cmd = build_qemu_pull_remote_cmd("/etc/hosts");
        assert_eq!(pull_cmd, vec!["cat", "/etc/hosts"]);
    }

    #[test]
    fn test_build_mkdir_and_recursive_pull_cmds() {
        let dirs = vec!["/etc/app".to_string(), "/etc/app/sub".to_string()];
        assert_eq!(
            build_lxc_mkdir_remote_cmd(101, &dirs),
            vec![
                "pct",
                "exec",
                "101",
                "--",
                "mkdir",
                "-p",
                "/etc/app",
                "/etc/app/sub"
            ]
        );
        assert_eq!(
            build_qemu_mkdir_remote_cmd(&dirs),
            vec!["mkdir", "-p", "/etc/app", "/etc/app/sub"]
        );
        assert_eq!(
            build_lxc_pull_recursive_remote_cmd(101, "/etc/traefik/conf.d/"),
            vec![
                "pct",
                "exec",
                "101",
                "--",
                "tar",
                "-cf",
                "-",
                "-C",
                "/etc/traefik/conf.d",
                "."
            ]
        );
        assert_eq!(
            build_qemu_pull_recursive_remote_cmd("/etc/myapp/"),
            vec!["tar", "-cf", "-", "-C", "/etc/myapp", "."]
        );
    }

    #[test]
    fn test_plan_push_single_multi_and_recursive() {
        let dir = tempfile::tempdir().unwrap();
        let file_a = dir.path().join("a.json");
        let file_b = dir.path().join("b.sh");
        let sub_dir = dir.path().join("conf.d");
        let nested_dir = sub_dir.join("nested");
        let empty_dir = sub_dir.join("empty");
        std::fs::create_dir_all(&nested_dir).unwrap();
        std::fs::create_dir_all(&empty_dir).unwrap();
        std::fs::write(&file_a, "{}").unwrap();
        std::fs::write(&file_b, "#!/bin/sh\n").unwrap();
        let f1 = sub_dir.join("01.yml");
        let f2 = nested_dir.join("02.yml");
        std::fs::write(&f1, "a: 1\n").unwrap();
        std::fs::write(&f2, "b: 2\n").unwrap();

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&file_a, std::fs::Permissions::from_mode(0o644)).unwrap();
            std::fs::set_permissions(&file_b, std::fs::Permissions::from_mode(0o755)).unwrap();
        }

        // Single file to explicit target
        let single = plan_push(
            &[file_a.to_string_lossy().into_owned()],
            "/etc/webhook/a.json",
            None,
            false,
            true,
        )
        .unwrap();
        assert!(!single.is_batch);
        assert_eq!(single.files.len(), 1);
        assert_eq!(single.files[0].remote_path, "/etc/webhook/a.json");

        // Single file into trailing-slash dir
        let single_dir = plan_push(
            &[file_a.to_string_lossy().into_owned()],
            "/etc/webhook/",
            None,
            false,
            false,
        )
        .unwrap();
        assert!(!single_dir.is_batch);
        assert_eq!(single_dir.files[0].remote_path, "/etc/webhook/a.json");

        // Multi-file without and with --mkdir
        let multi_no_mkdir = plan_push(
            &[
                file_a.to_string_lossy().into_owned(),
                file_b.to_string_lossy().into_owned(),
            ],
            "/etc/webhook/",
            None,
            false,
            false,
        )
        .unwrap();
        assert!(multi_no_mkdir.is_batch);
        assert!(multi_no_mkdir.remote_dirs.is_empty());
        assert_eq!(multi_no_mkdir.files.len(), 2);
        assert_eq!(multi_no_mkdir.files[0].remote_path, "/etc/webhook/a.json");
        assert_eq!(multi_no_mkdir.files[1].remote_path, "/etc/webhook/b.sh");
        #[cfg(unix)]
        {
            assert_eq!(multi_no_mkdir.files[0].mode.as_deref(), Some("0644"));
            assert_eq!(multi_no_mkdir.files[1].mode.as_deref(), Some("0755"));
        }

        let multi_mkdir = plan_push(
            &[
                file_a.to_string_lossy().into_owned(),
                file_b.to_string_lossy().into_owned(),
            ],
            "/etc/webhook",
            Some("640"),
            false,
            true,
        )
        .unwrap();
        assert_eq!(multi_mkdir.remote_dirs, vec!["/etc/webhook"]);
        assert_eq!(multi_mkdir.files[0].mode.as_deref(), Some("0640"));
        assert_eq!(multi_mkdir.files[1].mode.as_deref(), Some("0640"));

        // Directory without -r fails
        assert!(matches!(
            plan_push(
                &[sub_dir.to_string_lossy().into_owned()],
                "/etc/traefik/",
                None,
                false,
                false
            ),
            Err(PvectlError::InvalidInput(_))
        ));

        // Recursive dir without trailing slash on source + trailing slash on remote nests dir name
        let rec_nested = plan_push(
            &[sub_dir.to_string_lossy().into_owned()],
            "/etc/traefik/",
            Some("0644"),
            true,
            true,
        )
        .unwrap();
        assert!(rec_nested.is_batch);
        assert_eq!(
            rec_nested.remote_dirs,
            vec![
                "/etc/traefik/conf.d",
                "/etc/traefik/conf.d/empty",
                "/etc/traefik/conf.d/nested",
            ]
        );
        assert_eq!(
            rec_nested
                .files
                .iter()
                .map(|f| f.remote_path.as_str())
                .collect::<Vec<_>>(),
            vec![
                "/etc/traefik/conf.d/01.yml",
                "/etc/traefik/conf.d/nested/02.yml",
            ]
        );
        assert!(rec_nested
            .files
            .iter()
            .all(|f| f.mode.as_deref() == Some("0644")));

        // Recursive dir with trailing slash on source copies contents directly
        let src_with_slash = format!("{}/", sub_dir.display());
        let rec_contents =
            plan_push(&[src_with_slash], "/etc/traefik/conf.d/", None, true, false).unwrap();
        assert_eq!(
            rec_contents
                .files
                .iter()
                .map(|f| f.remote_path.as_str())
                .collect::<Vec<_>>(),
            vec![
                "/etc/traefik/conf.d/01.yml",
                "/etc/traefik/conf.d/nested/02.yml",
            ]
        );

        // Mixed file + dir
        let mixed = plan_push(
            &[
                file_a.to_string_lossy().into_owned(),
                sub_dir.to_string_lossy().into_owned(),
            ],
            "/etc/app/",
            None,
            true,
            true,
        )
        .unwrap();
        assert_eq!(mixed.files.len(), 3);
        assert_eq!(mixed.files[0].remote_path, "/etc/app/a.json");
        assert_eq!(mixed.files[1].remote_path, "/etc/app/conf.d/01.yml");
        assert_eq!(mixed.files[2].remote_path, "/etc/app/conf.d/nested/02.yml");

        // Invalid octal mode fails fast
        assert!(matches!(
            plan_push(
                &[file_a.to_string_lossy().into_owned()],
                "/tmp/a.json",
                Some("999"),
                false,
                false
            ),
            Err(PvectlError::InvalidInput(_))
        ));
    }

    #[test]
    fn test_extract_tar_to_dir_and_rejects_traversal() {
        let mut tar_buf = Vec::new();
        {
            let mut builder = tar::Builder::new(&mut tar_buf);
            let mut dir_hdr = tar::Header::new_gnu();
            dir_hdr.set_entry_type(tar::EntryType::Directory);
            dir_hdr.set_mode(0o755);
            dir_hdr.set_size(0);
            dir_hdr.set_cksum();
            builder
                .append_data(&mut dir_hdr, "./empty", std::io::empty())
                .unwrap();

            let data1 = b"http:\n  routers: {}\n";
            let mut hdr1 = tar::Header::new_gnu();
            hdr1.set_mode(0o4755);
            hdr1.set_size(data1.len() as u64);
            hdr1.set_cksum();
            builder
                .append_data(&mut hdr1, "./sub/routers.yml", &data1[..])
                .unwrap();
            builder.finish().unwrap();
        }

        let dest = tempfile::tempdir().unwrap();
        let results = extract_tar_to_dir(
            &tar_buf,
            dest.path(),
            "caddy",
            "/etc/traefik/conf.d",
            "pve04",
            101,
            "caddy",
        )
        .unwrap();
        assert!(dest.path().join("empty").is_dir());
        assert_eq!(
            std::fs::read(dest.path().join("sub/routers.yml")).unwrap(),
            b"http:\n  routers: {}\n"
        );
        assert_eq!(results.len(), 1);
        assert_eq!(
            results[0].remote,
            "caddy:/etc/traefik/conf.d/sub/routers.yml"
        );
        assert_eq!(results[0].bytes, 20);
        #[cfg(unix)]
        assert_eq!(results[0].mode.as_deref(), Some("0755"));

        // Reject path traversal
        for bad_path in ["../escape.txt", "/etc/passwd"] {
            let mut bad_tar = Vec::new();
            {
                let mut builder = tar::Builder::new(&mut bad_tar);
                let mut hdr = tar::Header::new_gnu();
                hdr.set_mode(0o644);
                hdr.set_size(3);
                hdr.set_cksum();
                let bytes = hdr.as_mut_bytes();
                let name_bytes = bad_path.as_bytes();
                bytes[..name_bytes.len()].copy_from_slice(name_bytes);
                bytes[name_bytes.len()] = 0;
                hdr.set_cksum();
                builder.append(&hdr, &b"bad"[..]).unwrap();
                builder.finish().unwrap();
            }
            let err_dest = tempfile::tempdir().unwrap();
            assert!(
                matches!(
                    extract_tar_to_dir(
                        &bad_tar,
                        err_dest.path(),
                        "caddy",
                        "/etc/app",
                        "pve04",
                        101,
                        "caddy"
                    ),
                    Err(PvectlError::InvalidInput(_))
                ),
                "expected InvalidInput for {bad_path}"
            );
        }
    }

    #[tokio::test]
    async fn test_resolve_guest_and_ssh_host_qemu_fast_path() {
        use std::collections::BTreeMap;
        use wiremock::matchers::{method, path};
        use wiremock::{Mock, MockServer, ResponseTemplate};

        let env_name = "PVECTL_TEST_TRANSFER_VM_FAST_PATH_TOK";
        unsafe { std::env::set_var(env_name, "root@pam!pvectl=secret") };

        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/api2/json/nodes/pve04/lxc"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "data": []
            })))
            .expect(0)
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/api2/json/nodes/pve04/qemu"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "data": []
            })))
            .expect(0)
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path(
                "/api2/json/nodes/pve04/qemu/201/agent/network-get-interfaces",
            ))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "data": {
                    "result": [{
                        "name": "ens18",
                        "ip-addresses": [{
                            "ip-address": "192.168.1.201",
                            "ip-address-type": "ipv4",
                            "prefix": 24
                        }]
                    }]
                }
            })))
            .expect(2)
            .mount(&server)
            .await;

        let base_node_pve04 = crate::config::NodeConfig {
            name: "pve04".to_string(),
            api_url: server.uri(),
            ssh_host: Some("pve04-ssh".to_string()),
            token_id: None,
            token_env: Some(env_name.to_string()),
            token_cmd: None,
            keyring_user: None,
            mac: None,
            broadcast: None,
            wol_relay: None,
            insecure: Some(true),
        };
        let unreachable_pve03 = crate::config::NodeConfig {
            name: "pve03".to_string(),
            api_url: "http://127.0.0.1:1".to_string(),
            ssh_host: Some("pve03-ssh".to_string()),
            token_id: None,
            token_env: Some(env_name.to_string()),
            token_cmd: None,
            keyring_user: None,
            mac: None,
            broadcast: None,
            wol_relay: None,
            insecure: Some(true),
        };
        let mut aliases = BTreeMap::new();
        aliases.insert("k3s".to_string(), "pve04/201".to_string());

        let base_cfg = ResolvedConfig {
            output: crate::config::OutputFormat::Plain,
            concurrency: 2,
            timeout_secs: 5,
            insecure: true,
            logs_since: crate::config::DEFAULT_LOGS_SINCE.to_string(),
            ssh_control_master: crate::config::DEFAULT_SSH_CONTROL_MASTER,
            ssh_control_persist: crate::config::DEFAULT_SSH_CONTROL_PERSIST_SECS,
            guest_cache_ttl: crate::config::DEFAULT_GUEST_CACHE_TTL_SECS,
            default_node: Some("pve04".to_string()),
            default_token_id: None,
            lxc_defaults: crate::config::ResolvedLxcDefaults::default(),
            nodes: vec![base_node_pve04.clone(), unreachable_pve03.clone()],
            aliases: aliases.clone(),
            loaded_paths: vec![],
        };

        // 1. Explicit node + --type vm + numeric vmid skips /lxc and /qemu discovery
        let (guest, ssh_host) =
            resolve_guest_and_ssh_host("201", &base_cfg, false, false, Some(GuestTypeFilter::Vm))
                .await
                .unwrap();
        assert_eq!(guest.node, "pve04");
        assert_eq!(guest.vmid, 201);
        assert_eq!(guest.kind, GuestKind::Qemu);
        assert_eq!(ssh_host, "192.168.1.201");

        // 2. Alias k3s = "pve04/201" without default_node also hits QEMU VM fast-path
        let mut cfg_no_default_node = base_cfg.clone();
        cfg_no_default_node.default_node = None;
        let (guest, ssh_host) = resolve_guest_and_ssh_host(
            "k3s",
            &cfg_no_default_node,
            false,
            false,
            Some(GuestTypeFilter::Vm),
        )
        .await
        .unwrap();
        assert_eq!(guest.node, "pve04");
        assert_eq!(guest.vmid, 201);
        assert_eq!(ssh_host, "192.168.1.201");

        // 3. Zero-token LXC fast-path still works without token configured
        let mut cfg_no_tok = base_cfg.clone();
        cfg_no_tok.nodes[0].token_env = None;
        let (guest, ssh_host) = resolve_guest_and_ssh_host(
            "101",
            &cfg_no_tok,
            false,
            false,
            Some(GuestTypeFilter::Lxc),
        )
        .await
        .unwrap();
        assert_eq!(guest.kind, GuestKind::Lxc);
        assert_eq!(ssh_host, "pve04-ssh");

        // 4. Unknown node returns NotFound
        let mut cfg_missing_node = base_cfg.clone();
        cfg_missing_node.default_node = Some("missing".to_string());
        let err = resolve_guest_and_ssh_host(
            "201",
            &cfg_missing_node,
            false,
            false,
            Some(GuestTypeFilter::Vm),
        )
        .await
        .unwrap_err();
        assert!(matches!(err, PvectlError::NotFound { .. }), "{err:?}");

        drop(server);

        // 5. running = true bypasses fast-path and queries /qemu discovery
        let server2 = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/api2/json/nodes/pve04/lxc"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "data": []
            })))
            .expect(0)
            .mount(&server2)
            .await;
        Mock::given(method("GET"))
            .and(path("/api2/json/nodes/pve04/qemu"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "data": [{ "vmid": 201, "name": "k3s-node1", "status": "running" }]
            })))
            .expect(1)
            .mount(&server2)
            .await;
        Mock::given(method("GET"))
            .and(path(
                "/api2/json/nodes/pve04/qemu/201/agent/network-get-interfaces",
            ))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "data": {
                    "result": [{
                        "name": "ens18",
                        "ip-addresses": [{
                            "ip-address": "192.168.1.201",
                            "ip-address-type": "ipv4",
                            "prefix": 24
                        }]
                    }]
                }
            })))
            .expect(1)
            .mount(&server2)
            .await;

        let mut cfg_running = base_cfg;
        cfg_running.nodes = vec![crate::config::NodeConfig {
            api_url: server2.uri(),
            ..base_node_pve04
        }];
        let (guest, ssh_host) =
            resolve_guest_and_ssh_host("201", &cfg_running, true, false, Some(GuestTypeFilter::Vm))
                .await
                .unwrap();
        assert_eq!(guest.name, "k3s-node1");
        assert_eq!(ssh_host, "192.168.1.201");

        unsafe { std::env::remove_var(env_name) };
    }

    #[test]
    fn test_base64_encode_and_agent_payload_limits() {
        // RFC 4648 test vectors
        assert_eq!(base64_encode(b""), "");
        assert_eq!(base64_encode(b"f"), "Zg==");
        assert_eq!(base64_encode(b"fo"), "Zm8=");
        assert_eq!(base64_encode(b"foo"), "Zm9v");
        assert_eq!(base64_encode(b"foob"), "Zm9vYg==");
        assert_eq!(base64_encode(b"fooba"), "Zm9vYmE=");
        assert_eq!(base64_encode(b"foobar"), "Zm9vYmFy");
        assert_eq!(base64_encode(&[0xff, 0x00, 0xfe]), "/wD+");

        let (text, enc) = encode_agent_write_payload(b"hello world\n").unwrap();
        assert_eq!(text, "hello world\n");
        assert!(enc);

        let exact_utf8 = vec![b'a'; AGENT_FILE_WRITE_MAX_BYTES];
        let (t_max, enc_max) = encode_agent_write_payload(&exact_utf8).unwrap();
        assert_eq!(t_max.len(), AGENT_FILE_WRITE_MAX_BYTES);
        assert!(enc_max);

        let too_big_utf8 = vec![b'a'; AGENT_FILE_WRITE_MAX_BYTES + 1];
        assert!(matches!(
            encode_agent_write_payload(&too_big_utf8).unwrap_err(),
            PvectlError::InvalidInput(_)
        ));

        let bin = vec![0x00, 0x01, 0x80, 0xff];
        let (b64, enc_bin) = encode_agent_write_payload(&bin).unwrap();
        assert_eq!(b64, "AAGA/w==");
        assert!(!enc_bin);

        let exact_bin = vec![0x00_u8; AGENT_FILE_WRITE_MAX_BINARY_BYTES];
        assert!(encode_agent_write_payload(&exact_bin).is_ok());

        let too_big_bin = vec![0x00_u8; AGENT_FILE_WRITE_MAX_BINARY_BYTES + 1];
        assert!(matches!(
            encode_agent_write_payload(&too_big_bin).unwrap_err(),
            PvectlError::InvalidInput(_)
        ));
    }
}
