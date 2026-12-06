use std::io::Write;
use std::path::{Path, PathBuf};

use serde::Serialize;

use crate::cli::{PullArgs, PushArgs};
use crate::config::ResolvedConfig;
use crate::error::{PvectlError, Result};
use crate::output::write_output;
use crate::pve::models::GuestKind;
use crate::pve::{resolve_target, MultiNodeCoordinator};
use crate::ssh::{run_ssh_raw, run_ssh_with_input, shell_escape, SshOptions};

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

/// Build the node-host shell command that streams stdin into `pct push <vmid>`.
pub fn build_lxc_push_remote_cmd(vmid: u64, remote_path: &str, mode: Option<&str>) -> Vec<String> {
    let escaped_remote = shell_escape(remote_path);
    let perms_flag = mode
        .map(|m| format!(" --perms {}", shell_escape(m)))
        .unwrap_or_default();
    let script = format!(
        "tmp=$(mktemp /tmp/pvectl-push.XXXXXX) && trap 'rm -f \"$tmp\"' EXIT && cat > \"$tmp\" && pct push {vmid} \"$tmp\" {escaped_remote}{perms_flag}"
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
pub fn build_qemu_push_remote_cmd(remote_path: &str, mode: Option<&str>) -> Vec<String> {
    let escaped_remote = shell_escape(remote_path);
    let chmod_part = mode
        .map(|m| format!(" && chmod {} {escaped_remote}", shell_escape(m)))
        .unwrap_or_default();
    let script = format!("cat > {escaped_remote}{chmod_part}");
    vec!["sh".to_string(), "-c".to_string(), script]
}

/// Build the guest command that streams `remote_path` bytes to stdout.
pub fn build_qemu_pull_remote_cmd(remote_path: &str) -> Vec<String> {
    vec!["cat".to_string(), remote_path.to_string()]
}

pub async fn run_push(args: PushArgs, cfg: &ResolvedConfig, out: &mut dyn Write) -> Result<()> {
    let (target, remote_path) = parse_remote_spec(&args.remote)?;
    let meta = std::fs::metadata(&args.local).map_err(|e| {
        PvectlError::InvalidInput(format!(
            "cannot read local file '{}': {e}",
            args.local.display()
        ))
    })?;
    if !meta.is_file() {
        return Err(PvectlError::InvalidInput(format!(
            "local path '{}' is not a regular file",
            args.local.display()
        )));
    }
    let mode = resolve_push_mode(&args.local, args.mode.as_deref())?;
    let payload = std::fs::read(&args.local)?;

    let coord = MultiNodeCoordinator::from_config(cfg);
    let node_filter = cfg.default_node.as_deref();
    let (all_guests, warnings) = coord.list_guests(cfg, node_filter).await?;
    for warn in warnings {
        eprintln!("warning: {warn}");
    }
    let guest = resolve_target(target, node_filter, &all_guests)?;
    let node_cfg = cfg
        .nodes
        .iter()
        .find(|n| n.name == guest.node)
        .ok_or_else(|| PvectlError::NotFound {
            target: guest.node.clone(),
        })?;

    let ssh_opts = SshOptions {
        timeout_secs: cfg.timeout_secs,
        control_master: true,
        inherit_stdin: false,
    };

    let output = match guest.kind {
        GuestKind::Lxc => {
            let remote_cmd = build_lxc_push_remote_cmd(guest.vmid, remote_path, mode.as_deref());
            run_ssh_with_input(
                node_cfg.effective_ssh_host(),
                &remote_cmd,
                &payload,
                &ssh_opts,
            )
            .await?
        }
        GuestKind::Qemu => {
            let remote_cmd = build_qemu_push_remote_cmd(remote_path, mode.as_deref());
            run_ssh_with_input(&guest.name, &remote_cmd, &payload, &ssh_opts).await?
        }
    };

    if output.exit_code != 0 {
        let msg = if output.stderr.trim().is_empty() {
            format!(
                "push to {}/{} exited with {}",
                guest.node, guest.name, output.exit_code
            )
        } else {
            output.stderr.trim().to_string()
        };
        return Err(PvectlError::ExecFailed {
            exit_code: output.exit_code,
            message: msg,
        });
    }

    let result = TransferResult {
        direction: "push".to_string(),
        node: guest.node,
        vmid: guest.vmid,
        name: guest.name,
        local: args.local.display().to_string(),
        remote: args.remote,
        bytes: payload.len(),
        mode,
    };
    render_transfer_result(&result, cfg.output, out)
}

pub async fn run_pull(args: PullArgs, cfg: &ResolvedConfig, out: &mut dyn Write) -> Result<()> {
    let (target, remote_path) = parse_remote_spec(&args.remote)?;
    let dest_path = resolve_pull_dest(&args.local, remote_path)?;

    let coord = MultiNodeCoordinator::from_config(cfg);
    let node_filter = cfg.default_node.as_deref();
    let (all_guests, warnings) = coord.list_guests(cfg, node_filter).await?;
    for warn in warnings {
        eprintln!("warning: {warn}");
    }
    let guest = resolve_target(target, node_filter, &all_guests)?;
    let node_cfg = cfg
        .nodes
        .iter()
        .find(|n| n.name == guest.node)
        .ok_or_else(|| PvectlError::NotFound {
            target: guest.node.clone(),
        })?;

    let ssh_opts = SshOptions {
        timeout_secs: cfg.timeout_secs,
        control_master: true,
        inherit_stdin: false,
    };

    let raw = match guest.kind {
        GuestKind::Lxc => {
            let remote_cmd = build_lxc_pull_remote_cmd(guest.vmid, remote_path);
            run_ssh_raw(node_cfg.effective_ssh_host(), &remote_cmd, &ssh_opts).await?
        }
        GuestKind::Qemu => {
            let remote_cmd = build_qemu_pull_remote_cmd(remote_path);
            run_ssh_raw(&guest.name, &remote_cmd, &ssh_opts).await?
        }
    };

    if raw.exit_code != 0 {
        let msg = if raw.stderr.trim().is_empty() {
            format!(
                "pull from {}/{} exited with {}",
                guest.node, guest.name, raw.exit_code
            )
        } else {
            raw.stderr.trim().to_string()
        };
        return Err(PvectlError::ExecFailed {
            exit_code: raw.exit_code,
            message: msg,
        });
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

fn render_transfer_result(
    result: &TransferResult,
    format: crate::config::OutputFormat,
    out: &mut dyn Write,
) -> Result<()> {
    let rows = vec![vec![
        result.direction.clone(),
        result.node.clone(),
        result.vmid.to_string(),
        result.name.clone(),
        result.bytes.to_string(),
        result.mode.clone().unwrap_or_else(|| "-".to_string()),
        result.local.clone(),
        result.remote.clone(),
    ]];
    write_output(
        out,
        format,
        &[
            "DIRECTION",
            "NODE",
            "VMID",
            "TARGET",
            "BYTES",
            "MODE",
            "LOCAL",
            "REMOTE",
        ],
        rows,
        result,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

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
    fn test_build_lxc_push_remote_cmd() {
        let cmd = build_lxc_push_remote_cmd(101, "/usr/local/bin/update.sh", Some("0755"));
        assert_eq!(cmd[0], "sh");
        assert_eq!(cmd[1], "-c");
        assert!(cmd[2].contains("pct push 101 \"$tmp\" /usr/local/bin/update.sh --perms 0755"));

        let quoted = build_lxc_push_remote_cmd(102, "/tmp/it's file.txt", None);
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
        let push_cmd = build_qemu_push_remote_cmd("/tmp/my file.sh", Some("0755"));
        assert_eq!(push_cmd[0], "sh");
        assert_eq!(push_cmd[1], "-c");
        assert_eq!(
            push_cmd[2],
            "cat > '/tmp/my file.sh' && chmod 0755 '/tmp/my file.sh'"
        );

        let push_no_mode = build_qemu_push_remote_cmd("/tmp/data.txt", None);
        assert_eq!(push_no_mode[2], "cat > /tmp/data.txt");

        let pull_cmd = build_qemu_pull_remote_cmd("/etc/hosts");
        assert_eq!(pull_cmd, vec!["cat", "/etc/hosts"]);
    }
}
