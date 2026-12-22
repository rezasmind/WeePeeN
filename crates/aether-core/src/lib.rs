pub mod config;
pub mod countries;
pub mod engine;
pub mod identity;
pub mod routes;
pub mod scanner;
pub mod speedtest;
pub mod sysproxy;
pub mod tun_client;
#[cfg(any(windows, test))]
mod windows_config;
#[cfg(windows)]
pub mod windows_tun;

use std::net::{SocketAddr, TcpListener};
use std::path::PathBuf;

/// Returns the WeePeeN configuration/state directory:
/// `~/Library/Application Support/com.weepeen.app` on macOS, or XDG fallback.
pub fn app_data_dir() -> PathBuf {
    if let Some(dir) = dirs::data_dir() {
        dir.join("com.weepeen.app")
    } else if let Some(home) = dirs::home_dir() {
        home.join(".config").join("weepeen")
    } else {
        PathBuf::from(".weepeen")
    }
}

/// Ensures the app data directory exists.
pub fn ensure_app_data_dir() -> anyhow::Result<PathBuf> {
    let dir = app_data_dir();
    std::fs::create_dir_all(&dir)?;
    Ok(dir)
}

/// Returns `preferred` if its port is currently free, otherwise allocates an unused loopback port
/// so Aether never fails with `Address already in use (os error 48)`.
pub fn pick_available_bind_addr(preferred: &str) -> String {
    let trimmed = preferred.trim();
    if let Ok(addr) = trimmed.parse::<SocketAddr>() {
        if TcpListener::bind(addr).is_ok() {
            return addr.to_string();
        }
        // Try neighboring ports first for predictability, then OS ephemeral port.
        let ip = addr.ip();
        for offset in 1u16..=30 {
            if let Some(p) = addr.port().checked_add(offset) {
                let candidate = SocketAddr::new(ip, p);
                if TcpListener::bind(candidate).is_ok() {
                    return candidate.to_string();
                }
            }
        }
        if let Ok(l) = TcpListener::bind(SocketAddr::new(ip, 0)) {
            if let Ok(local) = l.local_addr() {
                return local.to_string();
            }
        }
    }
    if let Ok(l) = TcpListener::bind("127.0.0.1:0") {
        if let Ok(local) = l.local_addr() {
            return local.to_string();
        }
    }
    trimmed.to_string()
}

/// Finds the `aether` binary path (configured override, ~/.local/bin, ~/.local/share/aether, PATH, app bundle).
pub fn resolve_aether_binary(configured: Option<&str>) -> Option<PathBuf> {
    if let Some(p) = configured.map(str::trim).filter(|s| !s.is_empty()) {
        let pb = PathBuf::from(p);
        if pb.is_file() {
            return Some(pb);
        }
    }

    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            for c in [dir.join(format!("aether{}", std::env::consts::EXE_SUFFIX)), dir.join("../Resources/aether")] {
                if c.is_file() {
                    return Some(c);
                }
            }
        }
    }

    if let Some(home) = dirs::home_dir() {
        let candidates = [
            home.join(".local/bin/aether"),
            home.join(".local/share/aether/aether"),
            PathBuf::from("/opt/homebrew/bin/aether"),
            PathBuf::from("/usr/local/bin/aether"),
        ];
        for c in candidates {
            if c.is_file() {
                return Some(c);
            }
        }
    }

    if let Ok(path_var) = std::env::var("PATH") {
        for dir in std::env::split_paths(&path_var) {
            let candidate = dir.join("aether");
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }

    None
}
