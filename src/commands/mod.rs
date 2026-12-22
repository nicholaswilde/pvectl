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

use crate::config::{run_secret_cmd, NodeConfig, ResolvedConfig};
use crate::error::{PvectlError, Result};
use crate::pve::client::ProxmoxClient;
use crate::pve::MultiNodeCoordinator;

/// Emit warnings to stderr using the repository's standard `warning: ...` prefix.
pub(crate) fn emit_warnings(warnings: &[String]) {
    for warn in warnings {
        eprintln!("warning: {warn}");
    }
}

/// Ensure `--all` is not combined with `-n/--node`.
pub(crate) fn ensure_all_compatible(all: bool, cfg: &ResolvedConfig) -> Result<()> {
    if all && cfg.default_node.is_some() {
        return Err(PvectlError::InvalidInput(
            "cannot specify both --node and --all".to_string(),
        ));
    }
    Ok(())
}

/// Run a cluster-scoped list operation either once with failover or fanned out across
/// all discovered clusters/standalone nodes when `all` is true.
pub(crate) async fn run_cluster_list_op<T, K, F, Fut, KeyFn, SetClusterFn>(
    all: bool,
    cfg: &ResolvedConfig,
    op: F,
    key_fn: KeyFn,
    set_cluster: SetClusterFn,
) -> Result<Vec<T>>
where
    K: Eq + std::hash::Hash,
    F: Fn(ProxmoxClient) -> Fut,
    Fut: std::future::Future<Output = Result<Vec<T>>>,
    KeyFn: Fn(&T) -> K,
    SetClusterFn: Fn(&mut T, String),
{
    ensure_all_compatible(all, cfg)?;
    if all {
        let coord = MultiNodeCoordinator::from_config(cfg);
        let (batches, warnings) = coord.fanout_clusters(cfg, |client, _| op(client)).await?;
        emit_warnings(&warnings);
        let mut seen = std::collections::HashSet::new();
        let mut merged = Vec::new();
        for (target, batch) in batches {
            for mut item in batch {
                if seen.insert((target.key.clone(), key_fn(&item))) {
                    set_cluster(&mut item, target.label.clone());
                    merged.push(item);
                }
            }
        }
        Ok(merged)
    } else {
        run_cluster_op(cfg, op).await
    }
}

/// Run a cluster-scoped operation with sequential failover across configured nodes
/// (or pinned to `-n/--node` when set), returning the result alongside the node and client used.
pub(crate) async fn run_cluster_op_with_client<T, F, Fut>(
    cfg: &ResolvedConfig,
    op: F,
) -> Result<(T, NodeConfig, ProxmoxClient)>
where
    F: FnMut(ProxmoxClient, NodeConfig) -> Fut,
    Fut: std::future::Future<Output = Result<T>>,
{
    let coord = MultiNodeCoordinator::from_config(cfg);
    let (val, node_cfg, client, warnings) = coord.run_with_failover(cfg, None, op).await?;
    emit_warnings(&warnings);
    Ok((val, node_cfg, client))
}

/// Run a cluster-scoped operation with sequential failover across configured nodes
/// (or pinned to `-n/--node` when set).
pub(crate) async fn run_cluster_op<T, F, Fut>(cfg: &ResolvedConfig, mut op: F) -> Result<T>
where
    F: FnMut(ProxmoxClient) -> Fut,
    Fut: std::future::Future<Output = Result<T>>,
{
    let (val, _, _) = run_cluster_op_with_client(cfg, |client, _| op(client)).await?;
    Ok(val)
}

/// Run a mutating cluster-scoped operation with cluster-boundary-safe failover
/// (or pinned to `-n/--node` when set), returning the result alongside the node and client used.
pub(crate) async fn run_cluster_write_op_with_client<T, F, Fut>(
    cfg: &ResolvedConfig,
    op: F,
) -> Result<(T, NodeConfig, ProxmoxClient)>
where
    F: FnMut(ProxmoxClient, NodeConfig) -> Fut,
    Fut: std::future::Future<Output = Result<T>>,
{
    let coord = MultiNodeCoordinator::from_config(cfg);
    let (val, node_cfg, client, warnings) = coord.run_write_with_failover(cfg, None, op).await?;
    emit_warnings(&warnings);
    Ok((val, node_cfg, client))
}

/// Run a mutating cluster-scoped operation with cluster-boundary-safe failover
/// (or pinned to `-n/--node` when set).
pub(crate) async fn run_cluster_write_op<T, F, Fut>(cfg: &ResolvedConfig, mut op: F) -> Result<T>
where
    F: FnMut(ProxmoxClient) -> Fut,
    Fut: std::future::Future<Output = Result<T>>,
{
    let (val, _, _) = run_cluster_write_op_with_client(cfg, |client, _| op(client)).await?;
    Ok(val)
}

/// Require `-f`/`--force` (or `-y`/`--yes`) before executing a destructive command.
pub(crate) fn require_force_action(force: bool, command: &str, action: &str) -> Result<()> {
    if !force {
        return Err(PvectlError::InvalidInput(format!(
            "{command} requires --force/--yes to confirm {action}"
        )));
    }
    Ok(())
}

/// Require `-f`/`--force` (or `-y`/`--yes`) before executing a destructive deletion command.
pub(crate) fn require_force(force: bool, command: &str) -> Result<()> {
    require_force_action(force, command, "deletion")
}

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
    fn test_require_force() {
        assert!(require_force(true, "sdn zones rm").is_ok());
        let err = require_force(false, "sdn zones rm").unwrap_err();
        assert!(
            matches!(err, PvectlError::InvalidInput(ref msg) if msg.contains("sdn zones rm requires --force/--yes to confirm deletion")),
            "unexpected error: {err:?}"
        );
    }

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
