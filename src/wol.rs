use std::net::{IpAddr, Ipv4Addr, SocketAddr, UdpSocket};
use std::time::{Duration, Instant};

use tokio::net::TcpStream;

use crate::error::{PvectlError, Result};
use crate::ssh::{run_ssh, SshOptions};

/// Parse a MAC address (`aa:bb:cc:dd:ee:ff` or `aa-bb-cc-dd-ee-ff`) into 6 bytes.
pub fn parse_mac(mac: &str) -> Result<[u8; 6]> {
    let sep = if mac.contains(':') {
        ':'
    } else if mac.contains('-') {
        '-'
    } else {
        return Err(PvectlError::InvalidMac {
            mac: mac.to_string(),
        });
    };

    let parts: Vec<&str> = mac.split(sep).collect();
    if parts.len() != 6 {
        return Err(PvectlError::InvalidMac {
            mac: mac.to_string(),
        });
    }

    let mut bytes = [0u8; 6];
    for (idx, part) in parts.iter().enumerate() {
        if part.len() != 2 {
            return Err(PvectlError::InvalidMac {
                mac: mac.to_string(),
            });
        }
        bytes[idx] = u8::from_str_radix(part, 16).map_err(|_| PvectlError::InvalidMac {
            mac: mac.to_string(),
        })?;
    }
    Ok(bytes)
}

/// Build a standard 102-byte Wake-on-LAN magic packet (6x `0xFF` followed by 16x MAC).
pub fn build_magic_packet(mac: [u8; 6]) -> [u8; 102] {
    let mut packet = [0xFFu8; 102];
    for chunk in packet[6..].as_chunks_mut::<6>().0 {
        chunk.copy_from_slice(&mac);
    }
    packet
}

/// Send a Wake-on-LAN magic packet over UDP port 9 to `broadcast` (defaults to `255.255.255.255`).
pub fn send_magic_packet(mac_str: &str, broadcast: Option<&str>) -> Result<()> {
    let mac = parse_mac(mac_str)?;
    let packet = build_magic_packet(mac);
    let target_ip: IpAddr = broadcast
        .unwrap_or("255.255.255.255")
        .parse()
        .map_err(|_| {
            PvectlError::InvalidInput(format!("invalid broadcast address '{broadcast:?}'"))
        })?;

    let socket = UdpSocket::bind(SocketAddr::from((Ipv4Addr::UNSPECIFIED, 0)))?;
    socket.set_broadcast(true)?;
    socket.send_to(&packet, SocketAddr::new(target_ip, 9))?;
    Ok(())
}

/// Dispatch Wake-on-LAN via an SSH relay host (`wakeonlan` or `etherwake`, with Python3 UDP fallback).
pub async fn send_via_ssh_relay(
    relay_host: &str,
    mac_str: &str,
    broadcast: Option<&str>,
    timeout_secs: u64,
) -> Result<()> {
    let mac = parse_mac(mac_str)?;
    let normalized_mac = format!(
        "{:02x}:{:02x}:{:02x}:{:02x}:{:02x}:{:02x}",
        mac[0], mac[1], mac[2], mac[3], mac[4], mac[5]
    );
    let bcast = broadcast.unwrap_or("255.255.255.255");
    let script = format!(
        "if command -v wakeonlan >/dev/null 2>&1; then wakeonlan -i {bcast} {normalized_mac}; \
         elif command -v etherwake >/dev/null 2>&1; then etherwake {normalized_mac}; \
         else python3 -c \"import socket; s=socket.socket(socket.AF_INET,socket.SOCK_DGRAM); s.setsockopt(socket.SOL_SOCKET,socket.SO_BROADCAST,1); s.sendto(b'\\xff'*6 + bytes.fromhex('{hex_mac}')*16, ('{bcast}', 9))\"; fi",
        hex_mac = normalized_mac.replace(':', "")
    );

    let opts = SshOptions {
        timeout_secs,
        control_master: false,
        control_persist_secs: 0,
        inherit_stdin: false,
    };
    let out = run_ssh(relay_host, &["sh".into(), "-c".into(), script], &opts).await?;
    if out.exit_code != 0 {
        return Err(PvectlError::Ssh {
            host: relay_host.to_string(),
            message: format!("WoL relay failed: {}", out.stderr.trim()),
        });
    }
    Ok(())
}

/// Probe TCP port readiness with a short connection timeout.
pub async fn check_tcp_port(host: &str, port: u16, timeout: Duration) -> bool {
    let clean_host = host.trim_matches(|c| c == '[' || c == ']');
    matches!(
        tokio::time::timeout(timeout, TcpStream::connect((clean_host, port))).await,
        Ok(Ok(_))
    )
}

/// Poll TCP port 22 (SSH) and port 8006 (Proxmox API) until both accept connections or timeout expires.
pub async fn wait_for_node_ready(host: &str, timeout_secs: u64) -> Result<()> {
    let deadline = (timeout_secs > 0).then(|| Instant::now() + Duration::from_secs(timeout_secs));
    while deadline.is_none_or(|d| Instant::now() < d) {
        let ssh_ok = check_tcp_port(host, 22, Duration::from_secs(2)).await;
        let api_ok = check_tcp_port(host, 8006, Duration::from_secs(2)).await;
        if ssh_ok && api_ok {
            return Ok(());
        }
        tokio::time::sleep(Duration::from_secs(2)).await;
    }
    Err(PvectlError::Timeout {
        secs: timeout_secs,
        context: format!("waiting for '{host}' ports 22 and 8006"),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_mac_formats() {
        assert_eq!(
            parse_mac("aa:bb:cc:dd:ee:ff").unwrap(),
            [0xaa, 0xbb, 0xcc, 0xdd, 0xee, 0xff]
        );
        assert_eq!(
            parse_mac("AA-BB-CC-DD-EE-FF").unwrap(),
            [0xaa, 0xbb, 0xcc, 0xdd, 0xee, 0xff]
        );
        assert!(parse_mac("aa:bb:cc:dd:ee").is_err());
        assert!(parse_mac("zz:bb:cc:dd:ee:ff").is_err());
        assert!(parse_mac("aabbccddeeff").is_err());
    }

    #[test]
    fn test_build_magic_packet_102_bytes() {
        let mac = [0xaa, 0xbb, 0xcc, 0xdd, 0xee, 0xff];
        let packet = build_magic_packet(mac);
        assert_eq!(packet.len(), 102);
        assert_eq!(&packet[..6], &[0xFF; 6]);
        for i in 0..16 {
            let start = 6 + i * 6;
            assert_eq!(&packet[start..start + 6], &mac);
        }
    }

    #[tokio::test]
    async fn test_check_tcp_port_open_closed_and_ipv6() {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let open_port = listener.local_addr().unwrap().port();
        assert!(check_tcp_port("127.0.0.1", open_port, Duration::from_millis(500)).await);

        drop(listener);

        // Hold an ephemeral port via a bound, non-listening socket so parallel tests
        // cannot rebind it and TCP simultaneous-open cannot self-connect.
        let closed_sock = tokio::net::TcpSocket::new_v4().unwrap();
        closed_sock.bind("127.0.0.1:0".parse().unwrap()).unwrap();
        let closed_port = closed_sock.local_addr().unwrap().port();
        assert!(!check_tcp_port("127.0.0.1", closed_port, Duration::from_millis(200)).await);
        drop(closed_sock);

        if let Ok(v6_listener) = tokio::net::TcpListener::bind("[::1]:0").await {
            let v6_port = v6_listener.local_addr().unwrap().port();
            assert!(check_tcp_port("::1", v6_port, Duration::from_millis(500)).await);
            assert!(check_tcp_port("[::1]", v6_port, Duration::from_millis(500)).await);
        }
    }
}
