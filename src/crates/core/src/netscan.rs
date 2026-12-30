use std::net::{IpAddr, Ipv4Addr, SocketAddr, TcpStream, UdpSocket};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiscoveredEndpoint {
    pub ip: String,
    pub port: u16,
}

/// Detects the machine's primary local IPv4 address using a non-transmitting UDP connect.
pub fn local_ipv4() -> Option<Ipv4Addr> {
    let sock = UdpSocket::bind("0.0.0.0:0").ok()?;
    let _ = sock.connect("8.8.8.8:80");
    match sock.local_addr().ok()?.ip() {
        IpAddr::V4(v4) if !v4.is_loopback() => Some(v4),
        _ => None,
    }
}

/// Scans the local `/24` subnet for open ADB TCP/IP ports (e.g., 5555 and custom port).
pub fn scan_local_adb_ports(extra_port: u16) -> Result<Vec<DiscoveredEndpoint>, String> {
    let local = local_ipv4().ok_or_else(|| "Yerel IPv4 ağı algılanamadı.".to_string())?;
    let oct = local.octets();
    let prefix = format!("{}.{}.{}", oct[0], oct[1], oct[2]);

    let mut ports = vec![5555u16];
    if extra_port > 0 && extra_port != 5555 {
        ports.push(extra_port);
    }

    let found: Arc<Mutex<Vec<DiscoveredEndpoint>>> = Arc::new(Mutex::new(Vec::new()));
    let timeout = Duration::from_millis(260);

    // Scan in 4 concurrent batches so ~254 hosts finish in ~1–2 seconds.
    let mut handles = Vec::new();
    for chunk_start in (1u8..=254).step_by(32) {
        let end = chunk_start.saturating_add(31).min(254);
        let pref = prefix.clone();
        let ports_c = ports.clone();
        let found_c = Arc::clone(&found);
        handles.push(thread::spawn(move || {
            for host in chunk_start..=end {
                let ip_str = format!("{}.{}", pref, host);
                let Ok(ip_addr) = ip_str.parse::<IpAddr>() else {
                    continue;
                };
                for &port in &ports_c {
                    let addr = SocketAddr::new(ip_addr, port);
                    if TcpStream::connect_timeout(&addr, timeout).is_ok() {
                        if let Ok(mut list) = found_c.lock() {
                            list.push(DiscoveredEndpoint {
                                ip: ip_str.clone(),
                                port,
                            });
                        }
                    }
                }
            }
        }));
    }

    for h in handles {
        let _ = h.join();
    }

    let mut result = found.lock().map(|v| v.clone()).unwrap_or_default();
    result.sort_by(|a, b| a.ip.cmp(&b.ip).then(a.port.cmp(&b.port)));
    Ok(result)
}
