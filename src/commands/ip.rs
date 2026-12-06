use std::io::Write;

use serde::Serialize;

use crate::cli::IpArgs;
use crate::config::{OutputFormat, ResolvedConfig};
use crate::error::{PvectlError, Result};
use crate::output::write_output;
use crate::pve::models::{GuestKind, InterfaceInfo};
use crate::pve::{MultiNodeCoordinator, TargetResolveOptions};

#[derive(Debug, Serialize)]
struct IpResult {
    node: String,
    vmid: u64,
    name: String,
    ip: String,
    family: String,
}

pub async fn run(args: IpArgs, cfg: &ResolvedConfig, out: &mut dyn Write) -> Result<()> {
    let coord = MultiNodeCoordinator::from_config(cfg);
    let (guest, _node_cfg, client) = coord
        .resolve_guest_with(
            cfg,
            &args.target,
            cfg.default_node.as_deref(),
            TargetResolveOptions {
                running_only: args.running,
                fuzzy: args.fuzzy,
                kind: None,
            },
        )
        .await?;

    let ifaces = match guest.kind {
        GuestKind::Lxc => client.get_lxc_interfaces(&guest.node, guest.vmid).await?,
        GuestKind::Qemu => client.get_qemu_interfaces(&guest.node, guest.vmid).await?,
    };

    let ip = select_primary_ip(&ifaces, args.ipv6).ok_or_else(|| PvectlError::NotFound {
        target: format!(
            "{} address for {}/{}",
            if args.ipv6 { "IPv6" } else { "IPv4" },
            guest.node,
            guest.name
        ),
    })?;

    match cfg.output {
        OutputFormat::Plain => {
            writeln!(out, "{ip}")?;
            Ok(())
        }
        OutputFormat::Json | OutputFormat::Table => {
            let res = IpResult {
                node: guest.node,
                vmid: guest.vmid,
                name: guest.name,
                ip: ip.clone(),
                family: if args.ipv6 {
                    "ipv6".to_string()
                } else {
                    "ipv4".to_string()
                },
            };
            let rows = vec![vec![
                res.node.clone(),
                res.vmid.to_string(),
                res.name.clone(),
                res.family.clone(),
                res.ip.clone(),
            ]];
            write_output(
                out,
                cfg.output,
                &["NODE", "VMID", "NAME", "FAMILY", "IP"],
                rows,
                &res,
            )
        }
    }
}

/// Extract the first non-loopback IPv4 or IPv6 address across guest interfaces.
pub fn select_primary_ip(ifaces: &[InterfaceInfo], ipv6: bool) -> Option<String> {
    for iface in ifaces {
        if iface.name == "lo" {
            continue;
        }
        let addrs = if ipv6 { &iface.ipv6 } else { &iface.ipv4 };
        for addr in addrs {
            if ipv6 {
                if addr != "::1" && !addr.starts_with("fe80:") {
                    return Some(addr.clone());
                }
            } else if addr != "127.0.0.1" {
                return Some(addr.clone());
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_select_primary_ip() {
        let ifaces = vec![
            InterfaceInfo {
                name: "lo".to_string(),
                ipv4: vec!["127.0.0.1".to_string()],
                ipv6: vec!["::1".to_string()],
                hwaddr: None,
            },
            InterfaceInfo {
                name: "eth0".to_string(),
                ipv4: vec!["192.168.1.50".to_string()],
                ipv6: vec!["fe80::1".to_string(), "2001:db8::50".to_string()],
                hwaddr: None,
            },
        ];

        assert_eq!(
            select_primary_ip(&ifaces, false).as_deref(),
            Some("192.168.1.50")
        );
        assert_eq!(
            select_primary_ip(&ifaces, true).as_deref(),
            Some("2001:db8::50")
        );
    }
}
