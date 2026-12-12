use std::io::Write;

use serde::Serialize;

use crate::cli::{GuestTypeFilter, IpArgs};
use crate::config::{resolve_alias, OutputFormat, ResolvedConfig};
use crate::error::{PvectlError, Result};
use crate::output::write_output;
use crate::pve::models::{GuestKind, InterfaceInfo};
use crate::pve::{try_fast_path_lxc, MultiNodeCoordinator, TargetResolveOptions};
use crate::ssh::{run_pct_exec, SshOptions};

#[derive(Debug, Serialize)]
struct IpResult {
    node: String,
    vmid: u64,
    name: String,
    ip: String,
    family: String,
}

pub async fn run(args: IpArgs, cfg: &ResolvedConfig, out: &mut dyn Write) -> Result<()> {
    let kind = args.guest_type.map(GuestTypeFilter::into_guest_kind);
    let (effective_node, effective_target) =
        resolve_alias(&cfg.aliases, &args.target, cfg.default_node.as_deref())?;

    let (guest, ifaces) = if let Some((guest, node_cfg)) =
        try_fast_path_lxc(cfg, effective_node, effective_target, kind, args.running)?
    {
        let ssh_opts = SshOptions::from_config(cfg, cfg.timeout_secs, false);
        let ssh_host = node_cfg.effective_ssh_host();
        let cmd = vec!["ip".to_string(), "addr".to_string(), "show".to_string()];
        let ssh_out = run_pct_exec(ssh_host, guest.vmid, &cmd, &ssh_opts).await?;
        if ssh_out.exit_code != 0 {
            let message = if ssh_out.stderr.trim().is_empty() {
                format!("pct exec {} exited with {}", guest.vmid, ssh_out.exit_code)
            } else {
                ssh_out.stderr.trim().to_string()
            };
            return Err(PvectlError::Ssh {
                host: ssh_host.to_string(),
                message,
            });
        }
        (guest, parse_ip_addr_show(&ssh_out.stdout))
    } else {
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

        if !guest.status.eq_ignore_ascii_case("running") {
            let label = match guest.kind {
                GuestKind::Lxc => "CT",
                GuestKind::Qemu => "VM",
            };
            return Err(PvectlError::Other(format!(
                "{label} {}/{} ({}) is not running (status: {})",
                guest.node, guest.vmid, guest.name, guest.status
            )));
        }
        let ifaces = match guest.kind {
            GuestKind::Lxc => client.get_lxc_interfaces(&guest.node, guest.vmid).await?,
            GuestKind::Qemu => client.get_qemu_interfaces(&guest.node, guest.vmid).await?,
        };
        (guest, ifaces)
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

fn push_inet_addr(addrs: &mut Vec<String>, rest: &str) {
    let Some(token) = rest.split_whitespace().next() else {
        return;
    };
    let addr = token.split('/').next().unwrap_or(token).trim();
    if !addr.is_empty() && !addrs.iter().any(|existing| existing == addr) {
        addrs.push(addr.to_string());
    }
}

/// Parse `ip addr show` (standard multi-line or `ip -o addr show` oneline) output into `InterfaceInfo` entries.
pub fn parse_ip_addr_show(output: &str) -> Vec<InterfaceInfo> {
    let mut ifaces: Vec<InterfaceInfo> = Vec::new();
    let mut current_idx: Option<usize> = None;

    for line in output.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }

        let body = if !line.starts_with(char::is_whitespace) {
            if let Some((idx_str, rest)) = line.split_once(':') {
                if !idx_str.is_empty()
                    && idx_str.bytes().all(|b| b.is_ascii_digit())
                    && rest.starts_with(char::is_whitespace)
                {
                    let rest = rest.trim_start();
                    let mut parts = rest.splitn(2, char::is_whitespace);
                    let raw_name = parts.next().unwrap_or("");
                    let after_name = parts.next().unwrap_or("").trim_start();
                    let iface_name = raw_name
                        .trim_end_matches(':')
                        .split('@')
                        .next()
                        .unwrap_or("")
                        .to_string();
                    if !iface_name.is_empty() {
                        let idx = if let Some(pos) =
                            ifaces.iter().position(|iface| iface.name == iface_name)
                        {
                            pos
                        } else {
                            ifaces.push(InterfaceInfo {
                                name: iface_name,
                                ipv4: Vec::new(),
                                ipv6: Vec::new(),
                                hwaddr: None,
                            });
                            ifaces.len() - 1
                        };
                        current_idx = Some(idx);
                    }
                    after_name
                } else {
                    trimmed
                }
            } else {
                trimmed
            }
        } else {
            trimmed
        };

        if let Some(idx) = current_idx {
            if let Some(after) = body.strip_prefix("inet ") {
                push_inet_addr(&mut ifaces[idx].ipv4, after);
            } else if let Some(after) = body.strip_prefix("inet6 ") {
                push_inet_addr(&mut ifaces[idx].ipv6, after);
            }
        }
    }

    ifaces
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
                if addr != "::1"
                    && !addr
                        .get(..5)
                        .is_some_and(|p| p.eq_ignore_ascii_case("fe80:"))
                {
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

    #[test]
    fn test_parse_ip_addr_show_multiline() {
        let sample = "\
1: lo: <LOOPBACK,UP,LOWER_UP> mtu 65536 qdisc noqueue state UNKNOWN group default qlen 1000
    link/loopback 00:00:00:00:00:00 brd 00:00:00:00:00:00
    inet 127.0.0.1/8 scope host lo
       valid_lft forever preferred_lft forever
    inet6 ::1/128 scope host
       valid_lft forever preferred_lft forever
12: eth0@if13: <BROADCAST,MULTICAST,UP,LOWER_UP> mtu 1500 qdisc noqueue state UP group default qlen 1000
    link/ether bc:24:11:aa:bb:cc brd ff:ff:ff:ff:ff:ff link-netnsid 0
    inet 192.168.1.50/24 brd 192.168.1.255 scope global eth0
       valid_lft forever preferred_lft forever
    inet 192.168.1.51/24 scope global secondary eth0
    inet6 fe80::be24:11ff:feaa:bbcc/64 scope link
    inet6 2001:db8::50/64 scope global dynamic mngtmpaddr noprefixroute
15: tun0: <POINTOPOINT,MULTICAST,NOARP,UP,LOWER_UP> mtu 1500 qdisc pfifo_fast state UNKNOWN qlen 500
    link/none
    inet 10.8.0.6 peer 10.8.0.5/32 scope global tun0
";

        let ifaces = parse_ip_addr_show(sample);
        assert_eq!(ifaces.len(), 3);
        assert_eq!(ifaces[0].name, "lo");
        assert_eq!(ifaces[0].ipv4, vec!["127.0.0.1"]);
        assert_eq!(ifaces[0].ipv6, vec!["::1"]);
        assert_eq!(ifaces[1].name, "eth0");
        assert_eq!(ifaces[1].ipv4, vec!["192.168.1.50", "192.168.1.51"]);
        assert_eq!(
            ifaces[1].ipv6,
            vec!["fe80::be24:11ff:feaa:bbcc", "2001:db8::50"]
        );
        assert_eq!(ifaces[2].name, "tun0");
        assert_eq!(ifaces[2].ipv4, vec!["10.8.0.6"]);

        assert_eq!(
            select_primary_ip(&ifaces, false).as_deref(),
            Some("192.168.1.50")
        );
        assert_eq!(
            select_primary_ip(&ifaces, true).as_deref(),
            Some("2001:db8::50")
        );
    }

    #[test]
    fn test_parse_ip_addr_show_oneline_and_empty() {
        let oneline = "\
1: lo    inet 127.0.0.1/8 scope host lo\\       valid_lft forever preferred_lft forever
1: lo    inet6 ::1/128 scope host\\       valid_lft forever preferred_lft forever
12: eth0@if13    inet 10.0.0.42/24 brd 10.0.0.255 scope global eth0\\       valid_lft forever preferred_lft forever
12: eth0@if13    inet6 2001:db8::42/64 scope global\\       valid_lft forever preferred_lft forever
";
        let ifaces = parse_ip_addr_show(oneline);
        assert_eq!(ifaces.len(), 2);
        assert_eq!(ifaces[1].name, "eth0");
        assert_eq!(ifaces[1].ipv4, vec!["10.0.0.42"]);
        assert_eq!(ifaces[1].ipv6, vec!["2001:db8::42"]);
        assert_eq!(
            select_primary_ip(&ifaces, false).as_deref(),
            Some("10.0.0.42")
        );
        assert_eq!(
            select_primary_ip(&ifaces, true).as_deref(),
            Some("2001:db8::42")
        );

        assert!(parse_ip_addr_show("").is_empty());
        let lo_only = parse_ip_addr_show(
            "1: lo: <LOOPBACK,UP>\n    inet 127.0.0.1/8 scope host lo\n    inet6 ::1/128 scope host\n",
        );
        assert_eq!(select_primary_ip(&lo_only, false), None);
        assert_eq!(select_primary_ip(&lo_only, true), None);
    }
}
