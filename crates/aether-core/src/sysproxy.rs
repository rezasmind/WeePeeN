use anyhow::{bail, Context, Result};
use std::process::Command;

/// Detects the primary macOS network service (e.g. "Wi-Fi" or "Ethernet").
pub fn detect_primary_service() -> Result<String> {
    let iface = detect_default_interface()?;
    let out = Command::new("networksetup")
        .arg("-listnetworkserviceorder")
        .output()
        .context("failed running networksetup")?;
    let text = String::from_utf8_lossy(&out.stdout);
    let mut current_service: Option<String> = None;
    for line in text.lines() {
        let t = line.trim();
        if t.starts_with('(') && t.contains(')') && !t.starts_with("(Hardware Port:") {
            let name = t.split_once(')').map(|(_, r)| r.trim()).unwrap_or("");
            if !name.is_empty() && !name.starts_with('*') {
                current_service = Some(name.to_string());
            }
        } else if t.contains(&format!("Device: {iface}")) {
            if let Some(svc) = current_service.take() {
                return Ok(svc);
            }
        }
    }
    Ok("Wi-Fi".to_string())
}

pub fn detect_default_interface() -> Result<String> {
    let out = Command::new("route")
        .args(["-n", "get", "default"])
        .output()
        .context("failed running route -n get default")?;
    let text = String::from_utf8_lossy(&out.stdout);
    for line in text.lines() {
        let t = line.trim();
        if let Some(rest) = t.strip_prefix("interface:") {
            return Ok(rest.trim().to_string());
        }
    }
    bail!("could not determine default macOS interface")
}

/// Enables macOS system SOCKS5 proxy (optional non-root fallback to TUN mode).
pub fn enable_socks_proxy(host: &str, port: u16) -> Result<String> {
    let svc = detect_primary_service()?;
    run_networksetup(&["-setsocksfirewallproxy", &svc, host, &port.to_string()])?;
    run_networksetup(&["-setsocksfirewallproxystate", &svc, "on"])?;
    Ok(svc)
}

/// Disables macOS system SOCKS5 proxy.
pub fn disable_socks_proxy(service: Option<&str>) -> Result<()> {
    let svc = match service {
        Some(s) => s.to_string(),
        None => detect_primary_service()?,
    };
    run_networksetup(&["-setsocksfirewallproxystate", &svc, "off"])?;
    Ok(())
}

/// Enables macOS system HTTP/HTTPS proxy.
pub fn enable_http_proxy(host: &str, port: u16) -> Result<String> {
    let svc = detect_primary_service()?;
    run_networksetup(&["-setwebproxy", &svc, host, &port.to_string()])?;
    run_networksetup(&["-setsecurewebproxy", &svc, host, &port.to_string()])?;
    run_networksetup(&["-setwebproxystate", &svc, "on"])?;
    run_networksetup(&["-setsecurewebproxystate", &svc, "on"])?;
    Ok(svc)
}

/// Disables macOS system HTTP/HTTPS proxy.
pub fn disable_http_proxy(service: Option<&str>) -> Result<()> {
    let svc = match service {
        Some(s) => s.to_string(),
        None => detect_primary_service()?,
    };
    run_networksetup(&["-setwebproxystate", &svc, "off"])?;
    run_networksetup(&["-setsecurewebproxystate", &svc, "off"])?;
    Ok(())
}

fn run_networksetup(args: &[&str]) -> Result<()> {
    let out = Command::new("networksetup")
        .args(args)
        .output()
        .context("failed running networksetup")?;
    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr);
        bail!("networksetup {:?} failed: {}", args, err.trim());
    }
    Ok(())
}
