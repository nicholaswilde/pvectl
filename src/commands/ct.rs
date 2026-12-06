use std::io::Write;

use serde::Serialize;

use crate::cli::{CtArgs, CtCommands, CtCreateArgs};
use crate::config::{OutputFormat, ResolvedConfig, ResolvedLxcDefaults};
use crate::error::{PvectlError, Result};
use crate::output::{style_status, write_output};
use crate::pve::models::GuestKind;
use crate::pve::MultiNodeCoordinator;
use crate::ssh::{run_pct_exec, run_ssh, SshOptions};

#[derive(Debug, Serialize)]
struct CtPlan {
    node: String,
    vmid: String,
    hostname: String,
    pct_create: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    bootstrap: Option<String>,
}

pub async fn run(args: CtArgs, cfg: &ResolvedConfig, out: &mut dyn Write) -> Result<()> {
    match args.command {
        CtCommands::Create(create_args) => run_create(create_args, cfg, out).await,
        CtCommands::Start { target } => {
            run_guest_power(&target, GuestKind::Lxc, "start", cfg, out).await
        }
        CtCommands::Stop { target } => {
            run_guest_power(&target, GuestKind::Lxc, "stop", cfg, out).await
        }
        CtCommands::Shutdown { target } => {
            run_guest_power(&target, GuestKind::Lxc, "shutdown", cfg, out).await
        }
        CtCommands::Restart { target } => {
            run_guest_power(&target, GuestKind::Lxc, "reboot", cfg, out).await
        }
        CtCommands::Status { target } => run_guest_status(&target, GuestKind::Lxc, cfg, out).await,
    }
}

async fn run_create(args: CtCreateArgs, cfg: &ResolvedConfig, out: &mut dyn Write) -> Result<()> {
    let target_node = cfg
        .default_node
        .as_deref()
        .ok_or_else(|| PvectlError::InvalidInput("ct create requires --node <NODE>".to_string()))?;

    let node_cfg = cfg
        .nodes
        .iter()
        .find(|n| n.name == target_node)
        .cloned()
        .ok_or_else(|| PvectlError::NotFound {
            target: format!("node '{target_node}' in config"),
        })?;

    let vmid_str = args
        .vmid
        .map(|v| v.to_string())
        .unwrap_or_else(|| "<next-vmid>".to_string());
    let template = args
        .template
        .as_deref()
        .unwrap_or(&cfg.lxc_defaults.template_match);

    let pct_args = build_pct_create_args(&vmid_str, template, &args, &cfg.lxc_defaults);
    let pct_cmd_str = format!("pct {}", pct_args.join(" "));
    let bootstrap_cmd = if args.bootstrap {
        Some(render_bootstrap_script())
    } else {
        None
    };

    if args.dry_run {
        let plan = CtPlan {
            node: target_node.to_string(),
            vmid: vmid_str,
            hostname: args.hostname,
            pct_create: pct_cmd_str.clone(),
            bootstrap: bootstrap_cmd.clone(),
        };
        if cfg.output == OutputFormat::Json {
            serde_json::to_writer_pretty(&mut *out, &plan)?;
            writeln!(out)?;
        } else {
            writeln!(out, "[dry-run node={}] {}", plan.node, plan.pct_create)?;
            if let Some(ref boot) = plan.bootstrap {
                writeln!(out, "[dry-run bootstrap] {boot}")?;
            }
        }
        return Ok(());
    }

    let vmid = args.vmid.ok_or_else(|| {
        PvectlError::InvalidInput("--vmid <ID> is required when creating a container".to_string())
    })?;
    let opts = SshOptions {
        timeout_secs: cfg.timeout_secs.max(120),
        control_master: true,
    };

    let mut full_pct = vec!["pct".to_string()];
    full_pct.extend(build_pct_create_args(
        &vmid.to_string(),
        template,
        &args,
        &cfg.lxc_defaults,
    ));
    let create_out = run_ssh(node_cfg.effective_ssh_host(), &full_pct, &opts).await?;
    if create_out.exit_code != 0 {
        return Err(PvectlError::ExecFailed {
            exit_code: create_out.exit_code,
            message: create_out.stderr.trim().to_string(),
        });
    }

    let start_out = run_ssh(
        node_cfg.effective_ssh_host(),
        &["pct".into(), "start".into(), vmid.to_string()],
        &opts,
    )
    .await?;
    if start_out.exit_code != 0 {
        return Err(PvectlError::ExecFailed {
            exit_code: start_out.exit_code,
            message: start_out.stderr.trim().to_string(),
        });
    }

    if let Some(ref script) = bootstrap_cmd {
        let boot_out = run_pct_exec(
            node_cfg.effective_ssh_host(),
            vmid,
            &["sh".into(), "-c".into(), script.clone()],
            &opts,
        )
        .await?;
        if boot_out.exit_code != 0 {
            return Err(PvectlError::ExecFailed {
                exit_code: boot_out.exit_code,
                message: boot_out.stderr.trim().to_string(),
            });
        }
    }

    let plan = CtPlan {
        node: target_node.to_string(),
        vmid: vmid.to_string(),
        hostname: args.hostname,
        pct_create: pct_cmd_str,
        bootstrap: bootstrap_cmd,
    };
    let rows = vec![vec![
        plan.node.clone(),
        plan.vmid.clone(),
        plan.hostname.clone(),
        "created".to_string(),
    ]];
    write_output(
        out,
        cfg.output,
        &["NODE", "VMID", "HOSTNAME", "STATUS"],
        rows,
        &plan,
    )
}

fn ensure_guest_kind(name: &str, actual: GuestKind, expected: GuestKind) -> Result<()> {
    if actual == expected {
        return Ok(());
    }
    let msg = match expected {
        GuestKind::Lxc => format!("target '{name}' is a QEMU VM, not an LXC container"),
        GuestKind::Qemu => format!("target '{name}' is an LXC container, not a QEMU VM"),
    };
    Err(PvectlError::InvalidInput(msg))
}

pub(crate) async fn run_guest_power(
    target: &str,
    expected_kind: GuestKind,
    action: &str,
    cfg: &ResolvedConfig,
    out: &mut dyn Write,
) -> Result<()> {
    let coord = MultiNodeCoordinator::from_config(cfg);
    let (guest, _node, client) = coord
        .resolve_guest(cfg, target, cfg.default_node.as_deref())
        .await?;

    ensure_guest_kind(&guest.name, guest.kind, expected_kind)?;

    let upid = client
        .guest_power_action(&guest.node, guest.kind, guest.vmid, action)
        .await?;

    #[derive(Serialize)]
    struct PowerResult {
        node: String,
        vmid: u64,
        name: String,
        action: String,
        upid: serde_json::Value,
    }
    let res = PowerResult {
        node: guest.node,
        vmid: guest.vmid,
        name: guest.name,
        action: action.to_string(),
        upid,
    };
    let rows = vec![vec![
        res.node.clone(),
        res.vmid.to_string(),
        res.name.clone(),
        res.action.clone(),
    ]];
    write_output(
        out,
        cfg.output,
        &["NODE", "VMID", "NAME", "ACTION"],
        rows,
        &res,
    )
}

pub(crate) async fn run_guest_status(
    target: &str,
    expected_kind: GuestKind,
    cfg: &ResolvedConfig,
    out: &mut dyn Write,
) -> Result<()> {
    let coord = MultiNodeCoordinator::from_config(cfg);
    let (guest, _node, client) = coord
        .resolve_guest(cfg, target, cfg.default_node.as_deref())
        .await?;

    ensure_guest_kind(&guest.name, guest.kind, expected_kind)?;

    let val = client
        .get_guest_status(&guest.node, guest.kind, guest.vmid)
        .await?;
    let status = val
        .get("status")
        .and_then(|v| v.as_str())
        .unwrap_or(&guest.status)
        .to_string();
    let styled = if cfg.output == OutputFormat::Table {
        style_status(&status)
    } else {
        status
    };
    let rows = vec![vec![
        guest.node.clone(),
        guest.vmid.to_string(),
        guest.name.clone(),
        styled,
    ]];
    write_output(
        out,
        cfg.output,
        &["NODE", "VMID", "NAME", "STATUS"],
        rows,
        &val,
    )
}

/// Render `pct create` arguments from CLI overrides and `lxc_defaults`.
pub fn build_pct_create_args(
    vmid: &str,
    template: &str,
    args: &CtCreateArgs,
    defaults: &ResolvedLxcDefaults,
) -> Vec<String> {
    let storage = args.storage.as_deref().unwrap_or(&defaults.storage);
    let memory = args.memory.unwrap_or(defaults.memory);
    let cores = args.cores.unwrap_or(defaults.cores);
    let rootfs_gb = args.rootfs_gb.unwrap_or(defaults.rootfs_gb);
    let bridge = args.bridge.as_deref().unwrap_or(&defaults.bridge);

    let mut out = vec![
        "create".to_string(),
        vmid.to_string(),
        template.to_string(),
        "--hostname".to_string(),
        args.hostname.clone(),
        "--storage".to_string(),
        storage.to_string(),
        "--rootfs".to_string(),
        format!("{storage}:{rootfs_gb}"),
        "--memory".to_string(),
        memory.to_string(),
        "--cores".to_string(),
        cores.to_string(),
        "--net0".to_string(),
        format!(
            "name=eth0,bridge={bridge},ip={},ip6={}",
            defaults.ip, defaults.ip6
        ),
        "--unprivileged".to_string(),
        if defaults.unprivileged { "1" } else { "0" }.to_string(),
    ];

    if defaults.nesting {
        out.push("--features".to_string());
        out.push("nesting=1".to_string());
    }
    out
}

/// Idempotent post-create container bootstrap script.
pub fn render_bootstrap_script() -> String {
    "apt-get update -y && \
     DEBIAN_FRONTEND=noninteractive apt-get install -y openssh-server syncthing && \
     (dpkg -s cloud-init >/dev/null 2>&1 && apt-get purge -y cloud-init || true) && \
     grep -q '^PermitRootLogin yes' /etc/ssh/sshd_config || echo 'PermitRootLogin yes' >> /etc/ssh/sshd_config && \
     systemctl enable --now ssh"
        .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_render_pct_create_and_bootstrap() {
        let args = CtCreateArgs {
            hostname: "app01".to_string(),
            vmid: Some(210),
            template: Some("local:vztmpl/debian-13-standard_13.0-1_amd64.tar.zst".to_string()),
            storage: None,
            memory: Some(2048),
            cores: Some(4),
            rootfs_gb: Some(16),
            bridge: None,
            dry_run: true,
            bootstrap: true,
        };
        let defaults = ResolvedLxcDefaults::default();
        let rendered =
            build_pct_create_args("210", args.template.as_deref().unwrap(), &args, &defaults)
                .join(" ");
        assert!(
            rendered.contains("create 210 local:vztmpl/debian-13-standard_13.0-1_amd64.tar.zst")
        );
        assert!(rendered.contains("--hostname app01"));
        assert!(rendered.contains("--rootfs local-lvm:16"));
        assert!(rendered.contains("--memory 2048"));
        assert!(rendered.contains("--cores 4"));
        assert!(rendered.contains("name=eth0,bridge=vmbr0,ip=dhcp,ip6=slaac"));
        assert!(rendered.contains("--features nesting=1"));

        let boot = render_bootstrap_script();
        assert!(boot.contains("openssh-server"));
        assert!(boot.contains("syncthing"));
        assert!(boot.contains("cloud-init"));
        assert!(boot.contains("PermitRootLogin yes"));
    }
}
