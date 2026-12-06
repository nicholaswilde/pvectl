use std::io::Write;

use serde::Serialize;

use crate::cli::{GuestTypeFilter, ResolveArgs};
use crate::commands::ip::select_primary_ip;
use crate::config::{OutputFormat, ResolvedConfig};
use crate::error::{PvectlError, Result};
use crate::output::{style_status, write_output};
use crate::pve::models::GuestKind;
use crate::pve::{MultiNodeCoordinator, TargetResolveOptions};

/// Resolved guest target payload emitted by `pvectl resolve`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ResolveResult {
    pub kind: String,
    pub node: String,
    pub vmid: u64,
    pub name: String,
    pub status: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ip: Option<String>,
}

/// Resolve a guest target (VMID or hostname) to its owning node and metadata.
pub async fn run(args: ResolveArgs, cfg: &ResolvedConfig, out: &mut dyn Write) -> Result<()> {
    let kind = args.guest_type.map(|t| match t {
        GuestTypeFilter::Lxc => GuestKind::Lxc,
        GuestTypeFilter::Vm => GuestKind::Qemu,
    });

    let coord = MultiNodeCoordinator::from_config(cfg);
    let (guest, _node_cfg, client) = coord
        .resolve_guest_with(
            cfg,
            &args.target,
            cfg.default_node.as_deref(),
            TargetResolveOptions {
                running_only: args.running,
                fuzzy: args.fuzzy,
                kind,
            },
        )
        .await?;

    let ip = if args.with_ip && guest.status.eq_ignore_ascii_case("running") {
        let ifaces_res = match guest.kind {
            GuestKind::Lxc => client.get_lxc_interfaces(&guest.node, guest.vmid).await,
            GuestKind::Qemu => client.get_qemu_interfaces(&guest.node, guest.vmid).await,
        };
        match ifaces_res {
            Ok(ifaces) => {
                select_primary_ip(&ifaces, false).or_else(|| select_primary_ip(&ifaces, true))
            }
            Err(PvectlError::Api { message, .. }) => {
                eprintln!(
                    "warning: failed to fetch IP for {}/{}: {message}",
                    guest.node, guest.vmid
                );
                None
            }
            Err(err) => return Err(err),
        }
    } else {
        None
    };

    let res = ResolveResult {
        kind: guest.kind.label().to_string(),
        node: guest.node,
        vmid: guest.vmid,
        name: guest.name,
        status: guest.status,
        ip,
    };

    write_resolve_output(&res, args.with_ip, cfg.output, out)
}

/// Format and write a `ResolveResult` in `json`, `plain`, or `table` format.
pub fn write_resolve_output(
    res: &ResolveResult,
    with_ip: bool,
    format: OutputFormat,
    out: &mut dyn Write,
) -> Result<()> {
    let status = if format == OutputFormat::Table {
        style_status(&res.status)
    } else {
        res.status.clone()
    };

    let mut row = vec![
        res.kind.clone(),
        res.node.clone(),
        res.vmid.to_string(),
        res.name.clone(),
        status,
    ];
    let headers: &[&str] = if with_ip {
        row.push(res.ip.as_deref().unwrap_or("-").to_string());
        &["TYPE", "NODE", "VMID", "NAME", "STATUS", "IP"]
    } else {
        &["TYPE", "NODE", "VMID", "NAME", "STATUS"]
    };

    write_output(out, format, headers, vec![row], res)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_result(ip: Option<&str>) -> ResolveResult {
        ResolveResult {
            kind: "lxc".to_string(),
            node: "pve04".to_string(),
            vmid: 101,
            name: "caddy".to_string(),
            status: "running".to_string(),
            ip: ip.map(str::to_string),
        }
    }

    #[test]
    fn test_write_resolve_output_without_ip() {
        let res = sample_result(None);

        let mut json_buf = Vec::new();
        write_resolve_output(&res, false, OutputFormat::Json, &mut json_buf).unwrap();
        let v: serde_json::Value = serde_json::from_slice(&json_buf).unwrap();
        assert_eq!(v["kind"], "lxc");
        assert_eq!(v["node"], "pve04");
        assert_eq!(v["vmid"], 101);
        assert_eq!(v["name"], "caddy");
        assert_eq!(v["status"], "running");
        assert!(v.get("ip").is_none());

        let mut plain_buf = Vec::new();
        write_resolve_output(&res, false, OutputFormat::Plain, &mut plain_buf).unwrap();
        assert_eq!(
            String::from_utf8(plain_buf).unwrap(),
            "lxc\tpve04\t101\tcaddy\trunning\n"
        );

        let mut table_buf = Vec::new();
        write_resolve_output(&res, false, OutputFormat::Table, &mut table_buf).unwrap();
        let table = String::from_utf8(table_buf).unwrap();
        assert!(table.contains("TYPE"));
        assert!(table.contains("STATUS"));
        assert!(!table.contains("IP"));
        assert!(table.contains("caddy"));
    }

    #[test]
    fn test_write_resolve_output_with_ip_present_and_missing() {
        let with_ip = sample_result(Some("10.0.0.101"));

        let mut json_buf = Vec::new();
        write_resolve_output(&with_ip, true, OutputFormat::Json, &mut json_buf).unwrap();
        let v: serde_json::Value = serde_json::from_slice(&json_buf).unwrap();
        assert_eq!(v["ip"], "10.0.0.101");

        let mut plain_buf = Vec::new();
        write_resolve_output(&with_ip, true, OutputFormat::Plain, &mut plain_buf).unwrap();
        assert_eq!(
            String::from_utf8(plain_buf).unwrap(),
            "lxc\tpve04\t101\tcaddy\trunning\t10.0.0.101\n"
        );

        let mut table_buf = Vec::new();
        write_resolve_output(&with_ip, true, OutputFormat::Table, &mut table_buf).unwrap();
        let table = String::from_utf8(table_buf).unwrap();
        assert!(table.contains("IP"));
        assert!(table.contains("10.0.0.101"));

        let without_ip = sample_result(None);

        let mut json_none = Vec::new();
        write_resolve_output(&without_ip, true, OutputFormat::Json, &mut json_none).unwrap();
        let v_none: serde_json::Value = serde_json::from_slice(&json_none).unwrap();
        assert!(v_none.get("ip").is_none());

        let mut plain_none = Vec::new();
        write_resolve_output(&without_ip, true, OutputFormat::Plain, &mut plain_none).unwrap();
        assert_eq!(
            String::from_utf8(plain_none).unwrap(),
            "lxc\tpve04\t101\tcaddy\trunning\t-\n"
        );

        let mut table_none = Vec::new();
        write_resolve_output(&without_ip, true, OutputFormat::Table, &mut table_none).unwrap();
        let t_none = String::from_utf8(table_none).unwrap();
        assert!(t_none.contains("IP"));
        assert!(t_none.contains("-"));
    }
}
