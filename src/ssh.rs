use std::io::ErrorKind;
use std::process::Stdio;
use std::time::Duration;

use tokio::io::AsyncWriteExt;
use tokio::process::Command;

use crate::error::{PvectlError, Result};

/// Options controlling SSH subprocess invocations.
#[derive(Debug, Clone)]
pub struct SshOptions {
    pub timeout_secs: u64,
    pub control_master: bool,
    pub inherit_stdin: bool,
}

impl Default for SshOptions {
    fn default() -> Self {
        Self {
            timeout_secs: 30,
            control_master: true,
            inherit_stdin: false,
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

    if opts.control_master {
        cmd.arg("-o")
            .arg("ControlMaster=auto")
            .arg("-o")
            .arg("ControlPersist=60")
            .arg("-o")
            .arg("ControlPath=/tmp/pvectl-ssh-%r@%h:%p");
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
    let write_fut = async move {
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
    };

    let (write_res, output) = await_ssh(host, opts.timeout_secs, async {
        let (write_res, out_res) = tokio::join!(write_fut, child.wait_with_output());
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

/// Quick SSH connectivity check (`ssh <host> true`).
pub async fn check_ssh(host: &str, timeout_secs: u64) -> Result<()> {
    let opts = SshOptions {
        timeout_secs,
        control_master: false,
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
        assert!(!SshOptions::default().inherit_stdin);
    }
}
