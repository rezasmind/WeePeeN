use std::net::{IpAddr, Ipv4Addr};
use std::path::Path;
use std::process::Command;

use anyhow::{bail, Context, Result};
use ipnet::IpNet;

use crate::backup::NetworkBackup;

/// Cloudflare WARP/API prefixes that must bypass the TUN interface when Aether runs on this host
/// so tunnel handshakes and device registration never loop back into utun.
pub const DEFAULT_LOOP_PREVENTION_CIDRS: &[&str] = &[
    "162.159.137.105/32",
    "162.159.138.105/32",
    "162.159.192.0/24",
    "162.159.193.0/24",
    "162.159.195.0/24",
    "162.159.198.0/24",
    "162.159.199.0/24",
    "188.114.96.0/24",
    "188.114.97.0/24",
    "188.114.98.0/24",
    "188.114.99.0/24",
    "104.18.0.6/32",
    "104.24.4.6/32",
];

#[derive(Debug, Clone)]
pub struct DefaultRoute {
    pub gateway: String,
    pub interface: String,
}

/// Finds the true physical macOS default gateway & interface (e.g. `en0` + `192.168.x.1`),
/// safely skipping `utun*` virtual VPN interfaces so TUN setup never fails or loops!
pub fn get_default_route() -> Result<DefaultRoute> {
    if let Ok(out) = Command::new("route").args(["-n", "get", "default"]).output() {
        if out.status.success() {
            let text = String::from_utf8_lossy(&out.stdout);
            let mut gateway = None;
            let mut interface = None;
            for line in text.lines() {
                let t = line.trim();
                if let Some(v) = t.strip_prefix("gateway:") {
                    let g = v.trim();
                    if g.parse::<Ipv4Addr>().is_ok() {
                        gateway = Some(g.to_string());
                    }
                } else if let Some(v) = t.strip_prefix("interface:") {
                    interface = Some(v.trim().to_string());
                }
            }
            if let (Some(gw), Some(iface)) = (gateway, interface) {
                if !iface.starts_with("utun") && !iface.starts_with("lo") {
                    return Ok(DefaultRoute {
                        gateway: gw,
                        interface: iface,
                    });
                }
            }
        }
    }

    if let Ok(out) = Command::new("netstat").args(["-rn", "-f", "inet"]).output() {
        if out.status.success() {
            let text = String::from_utf8_lossy(&out.stdout);
            for line in text.lines() {
                let cols: Vec<&str> = line.split_whitespace().collect();
                if cols.len() >= 4 && cols[0] == "default" {
                    let gw = cols[1];
                    let iface = cols[3];
                    if gw.parse::<Ipv4Addr>().is_ok()
                        && !iface.starts_with("utun")
                        && !iface.starts_with("lo")
                    {
                        return Ok(DefaultRoute {
                            gateway: gw.to_string(),
                            interface: iface.to_string(),
                        });
                    }
                }
            }
        }
    }

    let candidates = active_physical_interfaces();
    for iface in candidates {
        if let Ok(out) = Command::new("ipconfig")
            .args(["getoption", &iface, "router"])
            .output()
        {
            let gw = String::from_utf8_lossy(&out.stdout).trim().to_string();
            if gw.parse::<Ipv4Addr>().is_ok() {
                return Ok(DefaultRoute {
                    gateway: gw,
                    interface: iface,
                });
            }
        }
    }

    bail!("could not determine a physical default gateway (checked route, netstat, and ipconfig)")
}

/// Discovers the Mac's real physical IPv4 DNS server (e.g. DHCP nameserver from `scutil --dns`),
/// skipping virtual TUN DNS addresses (`198.18.*`, `172.19.*`, `127.*`) so direct/Iran DNS queries
/// always resolve cleanly.
pub fn get_active_physical_dns(fallback_gateway: &str) -> String {
    if let Ok(out) = Command::new("scutil").arg("--dns").output() {
        if out.status.success() {
            let text = String::from_utf8_lossy(&out.stdout);
            for line in text.lines() {
                let t = line.trim();
                if let Some((_, val)) = t.split_once(':') {
                    if t.starts_with("nameserver[") {
                        let ip_str = val.trim();
                        if let Ok(ip) = ip_str.parse::<Ipv4Addr>() {
                            let oct = ip.octets();
                            let is_virtual = oct[0] == 127
                                || (oct[0] == 198 && (oct[1] == 18 || oct[1] == 19))
                                || (oct[0] == 172 && oct[1] == 19);
                            if !is_virtual {
                                return ip.to_string();
                            }
                        }
                    }
                }
            }
        }
    }
    if fallback_gateway.parse::<Ipv4Addr>().is_ok() {
        fallback_gateway.to_string()
    } else {
        "8.8.8.8".to_string()
    }
}

fn active_physical_interfaces() -> Vec<String> {
    let mut found = Vec::new();
    if let Ok(out) = Command::new("scutil").arg("--nwi").output() {
        let text = String::from_utf8_lossy(&out.stdout);
        for line in text.lines() {
            if let Some(rest) = line.trim().strip_prefix("Network interfaces:") {
                for iface in rest.split_whitespace() {
                    if !iface.starts_with("utun")
                        && !iface.starts_with("lo")
                        && !iface.starts_with("awdl")
                    {
                        found.push(iface.to_string());
                    }
                }
            }
        }
    }
    for fallback in ["en0", "en1", "en2", "en3", "en4"] {
        if !found.iter().any(|x| x == fallback) {
            found.push(fallback.to_string());
        }
    }
    found
}

pub fn find_network_service_for_interface(iface: &str) -> Option<String> {
    let out = Command::new("networksetup")
        .arg("-listnetworkserviceorder")
        .output()
        .ok()?;
    let text = String::from_utf8_lossy(&out.stdout);
    let mut current: Option<String> = None;
    for line in text.lines() {
        let t = line.trim();
        if t.starts_with('(') && t.contains(')') && !t.starts_with("(Hardware Port:") {
            let name = t.split_once(')').map(|(_, r)| r.trim()).unwrap_or("");
            if !name.is_empty() && !name.starts_with('*') {
                current = Some(name.to_string());
            }
        } else if t.contains(&format!("Device: {iface}")) {
            return current.take();
        }
    }
    None
}

pub fn get_dns_servers(service: &str) -> Option<Vec<String>> {
    let out = Command::new("networksetup")
        .args(["-getdnsservers", service])
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if text.contains("There aren't any DNS Servers") {
        Some(vec!["Empty".to_string()])
    } else {
        let servers: Vec<String> = text
            .lines()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(String::from)
            .collect();
        if servers.is_empty() {
            Some(vec!["Empty".to_string()])
        } else {
            Some(servers)
        }
    }
}

pub fn set_dns_servers(service: &str, servers: &[String]) -> Result<()> {
    let mut args = vec!["-setdnsservers".to_string(), service.to_string()];
    if servers.is_empty() || (servers.len() == 1 && servers[0].eq_ignore_ascii_case("empty")) {
        args.push("Empty".to_string());
    } else {
        args.extend_from_slice(servers);
    }
    let out = Command::new("networksetup")
        .args(&args)
        .output()
        .context("failed running networksetup -setdnsservers")?;
    if !out.status.success() {
        bail!(
            "networksetup -setdnsservers failed: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        );
    }
    Ok(())
}

pub fn flush_dns_cache() {
    let _ = Command::new("dscacheutil").arg("-flushcache").output();
    let _ = Command::new("killall").args(["-HUP", "mDNSResponder"]).output();
}

/// Normalizes an IP or CIDR string into CIDR notation.
pub fn normalize_cidr(raw: &str) -> Option<String> {
    let s = raw.trim();
    if s.is_empty() {
        return None;
    }
    if let Ok(net) = s.parse::<IpNet>() {
        return Some(net.to_string());
    }
    if let Ok(ip) = s.parse::<IpAddr>() {
        return match ip {
            IpAddr::V4(_) => Some(format!("{ip}/32")),
            IpAddr::V6(_) => Some(format!("{ip}/128")),
        };
    }
    None
}

/// Saves a DNS-only rollback backup and points macOS system DNS to the `sing-box` TUN DNS IP
/// (`198.18.0.2`), guaranteeing that every browser DNS query enters `sing-box`'s `hijack-dns`
/// instead of leaking to the local ISP router (which poisons `x.com` & `youtube.com`).
pub fn setup_singbox_dns(
    tun_dns: &str,
    set_system_dns: bool,
    backup_path: &Path,
) -> Result<(NetworkBackup, DefaultRoute, String)> {
    if let Ok(Some(stale)) = NetworkBackup::load(backup_path) {
        log::warn!(
            "Found stale network backup for {}; restoring first",
            stale.tun_name
        );
        let _ = restore_from_backup(&stale, backup_path);
    }

    let def = get_default_route()?;
    let physical_dns = get_active_physical_dns(&def.gateway);
    let service = find_network_service_for_interface(&def.interface);
    let original_dns = if set_system_dns {
        service.as_deref().and_then(get_dns_servers)
    } else {
        None
    };

    let backup = NetworkBackup {
        created_at_epoch: std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0),
        tun_name: "sing-box-tun".to_string(),
        default_gateway: def.gateway.clone(),
        default_interface: def.interface.clone(),
        network_service: service.clone(),
        original_dns,
        bypass_routes: vec![],
        added_default_splits: vec![],
        ipv6_splits: vec![],
    };
    backup.save(backup_path)?;

    if set_system_dns {
        if let Some(ref svc) = service {
            let desired = vec![tun_dns.trim().to_string()];
            if let Err(e) = set_dns_servers(svc, &desired) {
                log::warn!("failed setting sing-box DNS on {svc}: {e}");
            }
            flush_dns_cache();
        }
    }

    Ok((backup, def, physical_dns))
}

/// Applies bypass routes + split default routes (`0.0.0.0/1`, `128.0.0.0/1`) + explicit DNS route + DNS,
/// saving a rollback journal to `backup_path` BEFORE modifying the routing table.
pub fn setup_macos_routes(
    tun_name: &str,
    extra_bypass: &[String],
    dns_addr: &str,
    set_system_dns: bool,
    ipv6_enabled: bool,
    backup_path: &Path,
) -> Result<NetworkBackup> {
    if let Ok(Some(stale)) = NetworkBackup::load(backup_path) {
        log::warn!(
            "Found stale network backup for {}; restoring first",
            stale.tun_name
        );
        let _ = restore_from_backup(&stale, backup_path);
    }

    let def = get_default_route()?;
    let service = find_network_service_for_interface(&def.interface);
    let original_dns = if set_system_dns {
        service.as_deref().and_then(get_dns_servers)
    } else {
        None
    };

    let mut bypass_set = std::collections::BTreeSet::new();
    for c in DEFAULT_LOOP_PREVENTION_CIDRS {
        bypass_set.insert((*c).to_string());
    }
    if let Some(gw_cidr) = normalize_cidr(&def.gateway) {
        bypass_set.insert(gw_cidr);
    }
    for raw in extra_bypass {
        if let Some(norm) = normalize_cidr(raw) {
            bypass_set.insert(norm);
        }
    }
    let bypass_routes: Vec<String> = bypass_set.into_iter().collect();

    let mut added_default_splits = vec![
        "0.0.0.0/1".to_string(),
        "128.0.0.0/1".to_string(),
        "198.18.0.0/15".to_string(),
    ];
    if let Some(dns_cidr) = normalize_cidr(dns_addr) {
        if !dns_cidr.contains(':') && !added_default_splits.contains(&dns_cidr) {
            added_default_splits.push(dns_cidr);
        }
    }

    let ipv6_splits = if ipv6_enabled {
        vec!["::/1".to_string(), "8000::/1".to_string()]
    } else {
        vec![]
    };

    let backup = NetworkBackup {
        created_at_epoch: std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0),
        tun_name: tun_name.to_string(),
        default_gateway: def.gateway.clone(),
        default_interface: def.interface.clone(),
        network_service: service.clone(),
        original_dns,
        bypass_routes: bypass_routes.clone(),
        added_default_splits: added_default_splits.clone(),
        ipv6_splits: ipv6_splits.clone(),
    };
    backup.save(backup_path)?;

    for cidr in &bypass_routes {
        if cidr.contains(':') {
            continue;
        }
        let _ = run_route(&["-n", "delete", "-net", cidr]);
        let _ = run_route(&["-n", "add", "-net", cidr, &def.gateway]);
    }

    for split in &added_default_splits {
        let _ = run_route(&["-n", "delete", "-net", split]);
        if let Err(e) = run_route(&["-n", "add", "-net", split, "-interface", tun_name]) {
            let _ = restore_from_backup(&backup, backup_path);
            return Err(e);
        }
    }

    for split in &ipv6_splits {
        let _ = run_route(&["-n", "delete", "-inet6", split]);
        let _ = run_route(&["-n", "add", "-inet6", split, "-interface", tun_name]);
    }

    if set_system_dns {
        if let Some(ref svc) = service {
            let desired = vec![dns_addr.trim().to_string()];
            if let Err(e) = set_dns_servers(svc, &desired) {
                log::warn!("failed setting DNS on {svc}: {e}");
            }
            flush_dns_cache();
        }
    }

    Ok(backup)
}

/// Restores routes and DNS recorded in `backup` and removes the journal file.
pub fn restore_from_backup(backup: &NetworkBackup, backup_path: &Path) -> Result<()> {
    for split in &backup.added_default_splits {
        let _ = run_route(&["-n", "delete", "-net", split]);
    }
    for split in &backup.ipv6_splits {
        let _ = run_route(&["-n", "delete", "-inet6", split]);
    }
    for cidr in &backup.bypass_routes {
        if cidr.contains(':') {
            continue;
        }
        let _ = run_route(&["-n", "delete", "-net", cidr]);
    }
    if let (Some(svc), Some(dns)) = (&backup.network_service, &backup.original_dns) {
        if let Err(e) = set_dns_servers(svc, dns) {
            log::warn!("failed restoring DNS on {svc}: {e}");
        }
        flush_dns_cache();
    }
    NetworkBackup::remove(backup_path);
    Ok(())
}

/// Emergency cleanup from the persisted backup file (also kills any leftover sing-box TUN process).
pub fn emergency_cleanup(backup_path: &Path) -> Result<String> {
    let _ = Command::new("pkill")
        .args(["-TERM", "-f", "com.weepeen.sing-box"])
        .output();
    std::thread::sleep(std::time::Duration::from_millis(200));
    let _ = Command::new("pkill")
        .args(["-KILL", "-f", "com.weepeen.sing-box"])
        .output();

    let mut notes = Vec::new();
    if let Some(backup) = NetworkBackup::load(backup_path)? {
        restore_from_backup(&backup, backup_path)?;
        notes.push(format!(
            "Restored network & DNS cleanly ({}).",
            backup.tun_name
        ));
    } else {
        let _ = run_route(&["-n", "delete", "-net", "0.0.0.0/1"]);
        let _ = run_route(&["-n", "delete", "-net", "128.0.0.0/1"]);
        let _ = run_route(&["-n", "delete", "-net", "198.18.0.0/15"]);
        let _ = run_route(&["-n", "delete", "-net", "1.1.1.1/32"]);
        let _ = run_route(&["-n", "delete", "-inet6", "::/1"]);
        let _ = run_route(&["-n", "delete", "-inet6", "8000::/1"]);
        flush_dns_cache();
        notes.push("No stale backup found; cleared any leftover split routes & flushed DNS.".to_string());
    }
    Ok(notes.join("\n"))
}

fn run_route(args: &[&str]) -> Result<()> {
    let out = Command::new("route")
        .args(args)
        .output()
        .with_context(|| format!("failed running route {:?}", args))?;
    if !out.status.success() {
        let msg = String::from_utf8_lossy(&out.stderr);
        if !msg.contains("File exists") && !msg.contains("not in table") {
            bail!("route {:?} failed: {}", args, msg.trim());
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalize_cidr_handles_bare_and_prefix() {
        assert_eq!(normalize_cidr("1.2.3.4").as_deref(), Some("1.2.3.4/32"));
        assert_eq!(
            normalize_cidr("162.159.198.0/24").as_deref(),
            Some("162.159.198.0/24")
        );
        assert_eq!(
            normalize_cidr("2606:4700::1").as_deref(),
            Some("2606:4700::1/128")
        );
        assert_eq!(normalize_cidr("not-an-ip"), None);
    }

    #[test]
    fn detects_physical_default_route_on_macos() {
        let r = get_default_route();
        assert!(r.is_ok(), "failed detecting physical route: {r:?}");
        let route = r.unwrap();
        assert!(!route.interface.starts_with("utun"), "got utun: {route:?}");
        assert!(route.gateway.parse::<Ipv4Addr>().is_ok(), "bad gw: {route:?}");
    }
}
