use std::process::Stdio;
use std::time::Duration;

use tokio::process::Command;

use crate::error::{PvectlError, Result};

/// Options controlling SSH subprocess invocations.
#[derive(Debug, Clone)]
pub struct SshOptions {
    pub timeout_secs: u64,
    pub control_master: bool,
}

impl Default for SshOptions {
    fn default() -> Self {
        Self {
            timeout_secs: 30,
            control_master: true,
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

/// Run a command on `ssh_host` over `ssh` with `BatchMode=yes` and timeout enforcement.
pub async fn run_ssh(host: &str, remote_cmd: &[String], opts: &SshOptions) -> Result<SshOutput> {
    let mut cmd = Command::new("ssh");
    cmd.arg("-o")
        .arg("BatchMode=yes")
        .arg("-o")
        .arg(format!("ConnectTimeout={}", opts.timeout_secs.min(15)));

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

    cmd.stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());

    let output = tokio::time::timeout(Duration::from_secs(opts.timeout_secs), cmd.output())
        .await
        .map_err(|_| PvectlError::Timeout {
            secs: opts.timeout_secs,
            context: format!("ssh command on '{host}'"),
        })?
        .map_err(|e| PvectlError::Ssh {
            host: host.to_string(),
            message: format!("failed spawning ssh: {e}"),
        })?;

    Ok(SshOutput {
        exit_code: output.status.code().unwrap_or(1),
        stdout: String::from_utf8_lossy(&output.stdout).to_string(),
        stderr: String::from_utf8_lossy(&output.stderr).to_string(),
    })
}

/// Execute a command inside an LXC container via `ssh <host> pct exec <vmid> -- <cmd...>`.
pub async fn run_pct_exec(
    host: &str,
    vmid: u64,
    guest_cmd: &[String],
    opts: &SshOptions,
) -> Result<SshOutput> {
    let mut remote = vec![
        "pct".to_string(),
        "exec".to_string(),
        vmid.to_string(),
        "--".to_string(),
    ];
    remote.extend(guest_cmd.iter().cloned());
    run_ssh(host, &remote, opts).await
}

/// Quick SSH connectivity check (`ssh <host> true`).
pub async fn check_ssh(host: &str, timeout_secs: u64) -> Result<()> {
    let opts = SshOptions {
        timeout_secs,
        control_master: false,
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
}
