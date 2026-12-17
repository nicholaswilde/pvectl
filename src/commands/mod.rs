pub mod access;
pub mod auth;
pub mod ceph;
pub mod cluster;
pub mod completions;
pub mod ct;
pub mod doctor;
pub mod exec;
pub mod firewall;
pub mod init;
pub mod ip;
pub mod logs;
pub mod ls;
pub mod node;
pub mod resolve;
pub mod sdn;
pub mod snap;
pub mod storage;
pub mod tasks;
pub mod templates;
pub mod transfer;
pub mod update;
pub mod vm;
pub mod wake;

use crate::config::run_secret_cmd;
use crate::error::{PvectlError, Result};

/// Resolve a secret (password or token) from a direct flag, an environment variable, or a shell command.
/// Enforces mutual exclusion across the three sources and never echoes resolved secrets.
pub(crate) fn resolve_secret_input(
    direct: Option<&str>,
    env_var: Option<&str>,
    cmd: Option<&str>,
    label: &str,
) -> Result<Option<String>> {
    let provided = [
        direct.filter(|s| !s.is_empty()).is_some(),
        env_var.filter(|s| !s.trim().is_empty()).is_some(),
        cmd.filter(|s| !s.trim().is_empty()).is_some(),
    ]
    .into_iter()
    .filter(|b| *b)
    .count();
    if provided > 1 {
        return Err(PvectlError::InvalidInput(format!(
            "specify at most one of --{label}, --{label}-env, or --{label}-cmd"
        )));
    }

    if let Some(val) = direct {
        if val.is_empty() {
            return Err(PvectlError::InvalidInput(format!(
                "--{label} must not be empty"
            )));
        }
        return Ok(Some(val.to_string()));
    }
    if let Some(var) = env_var {
        let var = var.trim();
        if var.is_empty() {
            return Err(PvectlError::InvalidInput(format!(
                "--{label}-env must not be empty"
            )));
        }
        let val = std::env::var(var).map_err(|_| {
            PvectlError::InvalidInput(format!(
                "environment variable '{var}' for --{label}-env is not set"
            ))
        })?;
        if val.trim().is_empty() {
            return Err(PvectlError::InvalidInput(format!(
                "environment variable '{var}' for --{label}-env is empty"
            )));
        }
        return Ok(Some(val));
    }
    if let Some(command) = cmd {
        let val = run_secret_cmd(command, &format!("{label}_cmd"))?;
        return Ok(Some(val));
    }
    Ok(None)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_resolve_secret_input_sources_and_exclusion() {
        assert_eq!(
            resolve_secret_input(None, None, None, "password").unwrap(),
            None
        );
        assert_eq!(
            resolve_secret_input(Some("direct-secret"), None, None, "password").unwrap(),
            Some("direct-secret".to_string())
        );
        assert!(resolve_secret_input(Some(""), None, None, "password").is_err());
        assert!(resolve_secret_input(Some("a"), Some("VAR"), None, "password").is_err());
        assert!(resolve_secret_input(None, Some("VAR"), Some("echo x"), "token").is_err());

        let env_name = "PVECTL_TEST_SECRET_INPUT";
        unsafe { std::env::set_var(env_name, "env-secret-val") };
        assert_eq!(
            resolve_secret_input(None, Some(env_name), None, "token").unwrap(),
            Some("env-secret-val".to_string())
        );
        unsafe { std::env::remove_var(env_name) };
        assert!(
            resolve_secret_input(None, Some("PVECTL_MISSING_SECRET_VAR"), None, "token").is_err()
        );
    }
}
