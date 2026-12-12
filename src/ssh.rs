use std::io::ErrorKind;
use std::process::Stdio;
use std::time::Duration;

use tokio::io::AsyncWriteExt;
use tokio::process::Command;

use crate::config::{ResolvedConfig, DEFAULT_SSH_CONTROL_MASTER, DEFAULT_SSH_CONTROL_PERSIST_SECS};
use crate::error::{PvectlError, Result};

/// Options controlling SSH subprocess invocations.
#[derive(Debug, Clone)]
pub struct SshOptions {
    pub timeout_secs: u64,
    pub control_master: bool,
    pub control_persist_secs: u64,
    pub inherit_stdin: bool,
}

impl Default for SshOptions {
    fn default() -> Self {
        Self {
            timeout_secs: 30,
            control_master: DEFAULT_SSH_CONTROL_MASTER,
            control_persist_secs: DEFAULT_SSH_CONTROL_PERSIST_SECS,
            inherit_stdin: false,
        }
    }
}

impl SshOptions {
    /// Build SSH options inheriting multiplexing settings from resolved configuration.
    pub fn from_config(cfg: &ResolvedConfig, timeout_secs: u64, inherit_stdin: bool) -> Self {
        Self {
            timeout_secs,
            control_master: cfg.ssh_control_master,
            control_persist_secs: cfg.ssh_control_persist,
            inherit_stdin,
        }
    }
}

/// Captured SSH command execution output.
#[derive(Debug, Clone)]
pub struct SshOutput {
    pub exit_code: i32,
    pub stdout: String,
    pub stderr: String,
}

/// Captured SSH command execution output preserving raw stdout bytes.
#[derive(Debug, Clone)]
pub struct SshRawOutput {
    pub exit_code: i32,
    pub stdout: Vec<u8>,
    pub stderr: String,
}

/// Escape a single argument for POSIX `/bin/sh`.
pub fn shell_escape(arg: &str) -> String {
    if !arg.is_empty()
        && arg
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"-_./:=@,+".contains(&b))
    {
        return arg.to_string();
    }
    format!("'{}'", arg.replace('\'', "'\"'\"'"))
}

/// Return a short, per-user Unix directory path for SSH `ControlMaster` sockets.
#[cfg(unix)]
pub fn control_socket_dir() -> std::path::PathBuf {
    const MAX_DIR_LEN: usize = 55;
    if let Some(dirs) = directories::ProjectDirs::from("", "", "pvectl") {
        if let Some(runtime) = dirs.runtime_dir() {
            let candidate = runtime.join("ssh");
            if candidate.as_os_str().len() <= MAX_DIR_LEN {
                return candidate;
            }
        }
    }

    let user: String = std::env::var("USER")
        .ok()
        .map(|u| {
            u.chars()
                .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'))
                .take(24)
                .collect::<String>()
        })
        .filter(|u| !u.is_empty())
        .unwrap_or_else(|| "user".to_string());

    let candidate = std::env::temp_dir().join(format!("pvectl-ssh-{user}"));
    if candidate.as_os_str().len() <= MAX_DIR_LEN {
        candidate
    } else {
        std::path::PathBuf::from(format!("/tmp/pvectl-ssh-{user}"))
    }
}

#[cfg(unix)]
fn ensure_control_socket_dir() -> Option<String> {
    use std::os::unix::fs::PermissionsExt;

    let dir = control_socket_dir();
    std::fs::create_dir_all(&dir).ok()?;
    let _ = std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o700));
    Some(dir.join("%C").to_string_lossy().into_owned())
}

fn build_ssh_command(host: &str, remote_cmd: &[String], opts: &SshOptions) -> Command {
    // OpenSSH rejects ConnectTimeout=0, so unbounded execution keeps a 15s connect timeout.
    let connect_timeout = if opts.timeout_secs == 0 {
        15
    } else {
        opts.timeout_secs.min(15)
    };
    let mut cmd = Command::new("ssh");
    cmd.kill_on_drop(true);
    cmd.arg("-o")
        .arg("BatchMode=yes")
        .arg("-o")
        .arg(format!("ConnectTimeout={connect_timeout}"));

    #[cfg(unix)]
    if opts.control_master {
        if let Some(control_path) = ensure_control_socket_dir() {
            let persist = if opts.control_persist_secs == 0 {
                "no".to_string()
            } else {
                opts.control_persist_secs.to_string()
            };
            cmd.arg("-o")
                .arg("ControlMaster=auto")
                .arg("-o")
                .arg(format!("ControlPersist={persist}"))
                .arg("-o")
                .arg(format!("ControlPath={control_path}"));
        }
    }

    cmd.arg(host);
    for part in remote_cmd {
        cmd.arg(shell_escape(part));
    }
    cmd
}

async fn await_ssh<T>(
    host: &str,
    timeout_secs: u64,
    fut: impl std::future::Future<Output = std::io::Result<T>>,
) -> Result<T> {
    let io_res = if timeout_secs == 0 {
        fut.await
    } else {
        tokio::time::timeout(Duration::from_secs(timeout_secs), fut)
            .await
            .map_err(|_| PvectlError::Timeout {
                secs: timeout_secs,
                context: format!("ssh command on '{host}'"),
            })?
    };
    io_res.map_err(|e| PvectlError::Ssh {
        host: host.to_string(),
        message: format!("failed spawning ssh: {e}"),
    })
}

fn pct_exec_remote_cmd(vmid: u64, guest_cmd: &[String]) -> Vec<String> {
    let mut remote = vec![
        "pct".to_string(),
        "exec".to_string(),
        vmid.to_string(),
        "--".to_string(),
    ];
    remote.extend(guest_cmd.iter().cloned());
    remote
}

/// Run a command on `ssh_host` over `ssh` with `BatchMode=yes`, preserving raw stdout bytes.
pub async fn run_ssh_raw(
    host: &str,
    remote_cmd: &[String],
    opts: &SshOptions,
) -> Result<SshRawOutput> {
    let mut cmd = build_ssh_command(host, remote_cmd, opts);
    cmd.stdin(if opts.inherit_stdin {
        Stdio::inherit()
    } else {
        Stdio::null()
    })
    .stdout(Stdio::piped())
    .stderr(Stdio::piped());

    let output = await_ssh(host, opts.timeout_secs, cmd.output()).await?;

    Ok(SshRawOutput {
        exit_code: output.status.code().unwrap_or(1),
        stdout: output.stdout,
        stderr: String::from_utf8_lossy(&output.stderr).to_string(),
    })
}

/// Run a command on `ssh_host` over `ssh` with `BatchMode=yes` and optional timeout enforcement.
pub async fn run_ssh(host: &str, remote_cmd: &[String], opts: &SshOptions) -> Result<SshOutput> {
    let raw = run_ssh_raw(host, remote_cmd, opts).await?;
    Ok(SshOutput {
        exit_code: raw.exit_code,
        stdout: String::from_utf8_lossy(&raw.stdout).into_owned(),
        stderr: raw.stderr,
    })
}

async fn write_stdin_all(
    stdin: Option<tokio::process::ChildStdin>,
    input: &[u8],
) -> std::io::Result<()> {
    if let Some(mut stdin) = stdin {
        if let Err(e) = stdin.write_all(input).await {
            if e.kind() != ErrorKind::BrokenPipe {
                return Err(e);
            }
            return Ok(());
        }
        if let Err(e) = stdin.shutdown().await {
            if e.kind() != ErrorKind::BrokenPipe {
                return Err(e);
            }
        }
    }
    Ok(())
}

/// Run a command on `ssh_host` over `ssh`, writing `input` to stdin concurrently with output collection.
pub async fn run_ssh_with_input(
    host: &str,
    remote_cmd: &[String],
    input: &[u8],
    opts: &SshOptions,
) -> Result<SshOutput> {
    let mut cmd = build_ssh_command(host, remote_cmd, opts);
    cmd.stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());

    let mut child = cmd.spawn().map_err(|e| PvectlError::Ssh {
        host: host.to_string(),
        message: format!("failed spawning ssh: {e}"),
    })?;

    let stdin = child.stdin.take();
    let (write_res, output) = await_ssh(host, opts.timeout_secs, async {
        let (write_res, out_res) =
            tokio::join!(write_stdin_all(stdin, input), child.wait_with_output());
        let output = out_res?;
        Ok((write_res, output))
    })
    .await?;

    if output.status.success() {
        if let Err(e) = write_res {
            return Err(PvectlError::Ssh {
                host: host.to_string(),
                message: format!("failed writing ssh stdin: {e}"),
            });
        }
    }

    Ok(SshOutput {
        exit_code: output.status.code().unwrap_or(1),
        stdout: String::from_utf8_lossy(&output.stdout).to_string(),
        stderr: String::from_utf8_lossy(&output.stderr).to_string(),
    })
}

/// Run a command on `ssh_host` over `ssh`, writing `input` to stdin and inheriting stdout/stderr for live streaming.
pub async fn run_ssh_stream_with_input(
    host: &str,
    remote_cmd: &[String],
    input: &[u8],
    opts: &SshOptions,
) -> Result<i32> {
    let mut cmd = build_ssh_command(host, remote_cmd, opts);
    cmd.stdin(Stdio::piped())
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit());

    let mut child = cmd.spawn().map_err(|e| PvectlError::Ssh {
        host: host.to_string(),
        message: format!("failed spawning ssh: {e}"),
    })?;

    let stdin = child.stdin.take();
    let (write_res, status) = await_ssh(host, opts.timeout_secs, async {
        let (write_res, status_res) = tokio::join!(write_stdin_all(stdin, input), child.wait());
        let status = status_res?;
        Ok((write_res, status))
    })
    .await?;

    if status.success() {
        if let Err(e) = write_res {
            return Err(PvectlError::Ssh {
                host: host.to_string(),
                message: format!("failed writing ssh stdin: {e}"),
            });
        }
    }

    Ok(status.code().unwrap_or(1))
}

/// Run a command on `ssh_host` over `ssh`, inheriting stdout/stderr for live streaming.
pub async fn run_ssh_stream(host: &str, remote_cmd: &[String], opts: &SshOptions) -> Result<i32> {
    let mut cmd = build_ssh_command(host, remote_cmd, opts);
    cmd.stdin(if opts.inherit_stdin {
        Stdio::inherit()
    } else {
        Stdio::null()
    })
    .stdout(Stdio::inherit())
    .stderr(Stdio::inherit());

    let status = await_ssh(host, opts.timeout_secs, cmd.status()).await?;
    Ok(status.code().unwrap_or(1))
}

/// Execute a command inside an LXC container via `ssh <host> pct exec <vmid> -- <cmd...>`.
pub async fn run_pct_exec(
    host: &str,
    vmid: u64,
    guest_cmd: &[String],
    opts: &SshOptions,
) -> Result<SshOutput> {
    let remote = pct_exec_remote_cmd(vmid, guest_cmd);
    run_ssh(host, &remote, opts).await
}

/// Execute a command inside an LXC container with live stdout/stderr streaming.
pub async fn run_pct_exec_stream(
    host: &str,
    vmid: u64,
    guest_cmd: &[String],
    opts: &SshOptions,
) -> Result<i32> {
    let remote = pct_exec_remote_cmd(vmid, guest_cmd);
    run_ssh_stream(host, &remote, opts).await
}

/// Execute a command inside an LXC container, writing `input` to stdin.
pub async fn run_pct_exec_with_input(
    host: &str,
    vmid: u64,
    guest_cmd: &[String],
    input: &[u8],
    opts: &SshOptions,
) -> Result<SshOutput> {
    let remote = pct_exec_remote_cmd(vmid, guest_cmd);
    run_ssh_with_input(host, &remote, input, opts).await
}

/// Execute a command inside an LXC container with live stdout/stderr streaming and `input` on stdin.
pub async fn run_pct_exec_stream_with_input(
    host: &str,
    vmid: u64,
    guest_cmd: &[String],
    input: &[u8],
    opts: &SshOptions,
) -> Result<i32> {
    let remote = pct_exec_remote_cmd(vmid, guest_cmd);
    run_ssh_stream_with_input(host, &remote, input, opts).await
}

/// Quick SSH connectivity check (`ssh <host> true`).
pub async fn check_ssh(host: &str, timeout_secs: u64) -> Result<()> {
    let opts = SshOptions {
        timeout_secs,
        control_master: false,
        control_persist_secs: 0,
        inherit_stdin: false,
    };
    let out = run_ssh(host, &["true".to_string()], &opts).await?;
    if out.exit_code != 0 {
        return Err(PvectlError::Ssh {
            host: host.to_string(),
            message: if out.stderr.trim().is_empty() {
                format!("ssh exited with {}", out.exit_code)
            } else {
                out.stderr.trim().to_string()
            },
        });
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_shell_escape() {
        assert_eq!(shell_escape("uname"), "uname");
        assert_eq!(shell_escape("-a"), "-a");
        assert_eq!(shell_escape("hello world"), "'hello world'");
        assert_eq!(shell_escape("it's"), "'it'\"'\"'s'");
    }

    #[test]
    fn test_build_ssh_command_connect_timeout() {
        let cases = [
            (0, "ConnectTimeout=15"),
            (5, "ConnectTimeout=5"),
            (30, "ConnectTimeout=15"),
        ];
        for (timeout_secs, expected) in cases {
            let opts = SshOptions {
                timeout_secs,
                control_master: false,
                control_persist_secs: 0,
                inherit_stdin: false,
            };
            let cmd = build_ssh_command("pve04", &["true".to_string()], &opts);
            let args: Vec<_> = cmd
                .as_std()
                .get_args()
                .map(|a| a.to_string_lossy().into_owned())
                .collect();
            assert!(
                args.contains(&expected.to_string()),
                "timeout_secs={timeout_secs} args={args:?}"
            );
        }
    }

    #[test]
    fn test_pct_exec_remote_cmd() {
        assert_eq!(
            pct_exec_remote_cmd(101, &["apt".into(), "update".into()]),
            vec!["pct", "exec", "101", "--", "apt", "update"]
        );
    }

    #[test]
    fn test_ssh_options_default_inherit_stdin() {
        let def = SshOptions::default();
        assert!(!def.inherit_stdin);
        assert!(def.control_master);
        assert_eq!(def.control_persist_secs, DEFAULT_SSH_CONTROL_PERSIST_SECS);
    }

    #[cfg(unix)]
    #[test]
    fn test_build_ssh_command_control_master_options() {
        let opts = SshOptions {
            timeout_secs: 10,
            control_master: true,
            control_persist_secs: 60,
            inherit_stdin: false,
        };
        let cmd = build_ssh_command("pve04", &["true".to_string()], &opts);
        let args: Vec<_> = cmd
            .as_std()
            .get_args()
            .map(|a| a.to_string_lossy().into_owned())
            .collect();
        assert!(args.contains(&"ControlMaster=auto".to_string()), "{args:?}");
        assert!(args.contains(&"ControlPersist=60".to_string()), "{args:?}");
        assert!(
            args.iter()
                .any(|a| a.starts_with("ControlPath=") && a.ends_with("/%C")),
            "{args:?}"
        );

        let no_persist = SshOptions {
            control_persist_secs: 0,
            ..opts
        };
        let cmd_np = build_ssh_command("pve04", &["true".to_string()], &no_persist);
        let args_np: Vec<_> = cmd_np
            .as_std()
            .get_args()
            .map(|a| a.to_string_lossy().into_owned())
            .collect();
        assert!(args_np.contains(&"ControlPersist=no".to_string()));

        let disabled = SshOptions {
            control_master: false,
            ..no_persist
        };
        let cmd_off = build_ssh_command("pve04", &["true".to_string()], &disabled);
        let args_off: Vec<_> = cmd_off
            .as_std()
            .get_args()
            .map(|a| a.to_string_lossy().into_owned())
            .collect();
        assert!(!args_off.iter().any(|a| a.starts_with("ControlMaster=")));
        assert!(!args_off.iter().any(|a| a.starts_with("ControlPersist=")));
        assert!(!args_off.iter().any(|a| a.starts_with("ControlPath=")));
    }

    #[test]
    fn test_ssh_options_from_config() {
        let cfg = ResolvedConfig {
            output: crate::config::OutputFormat::Table,
            concurrency: 4,
            timeout_secs: 30,
            insecure: false,
            logs_since: crate::config::DEFAULT_LOGS_SINCE.to_string(),
            ssh_control_master: false,
            ssh_control_persist: 120,
            guest_cache_ttl: crate::config::DEFAULT_GUEST_CACHE_TTL_SECS,
            default_node: None,
            default_token_id: None,
            lxc_defaults: Default::default(),
            nodes: vec![],
            aliases: Default::default(),
            loaded_paths: vec![],
        };
        let opts = SshOptions::from_config(&cfg, 12, true);
        assert_eq!(opts.timeout_secs, 12);
        assert!(!opts.control_master);
        assert_eq!(opts.control_persist_secs, 120);
        assert!(opts.inherit_stdin);
    }
}
