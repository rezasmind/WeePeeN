use std::path::{Path, PathBuf};
use std::sync::Arc;

use anyhow::{bail, Context, Result};
use parking_lot::Mutex;
use serde::{Deserialize, Serialize};
use serde_json::json;
#[cfg(unix)]
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
#[cfg(unix)]
use tokio::net::UnixStream;
use tokio::process::Command;

use crate::config::{RoutingSettings, TunSettings};
use crate::routes::{load_iran_cidrs, preset_block_ads, IRAN_DOMAINS};

pub const DAEMON_SOCKET_PATH: &str = "/var/run/weepeen-helper.sock";
pub const INSTALLED_HELPER_PATH: &str = "/Library/PrivilegedHelperTools/com.weepeen.helper";
pub const INSTALLED_SINGBOX_PATH: &str = "/Library/PrivilegedHelperTools/com.weepeen.sing-box";
pub const LAUNCH_DAEMON_PLIST: &str = "/Library/LaunchDaemons/com.weepeen.helper.plist";
pub const LAUNCH_DAEMON_LABEL: &str = "com.weepeen.helper";
pub const REQUIRED_DAEMON_VERSION: &str = "0.4.1";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TunState {
    Stopped,
    Starting,
    Active,
    Stopping,
    Error,
}

impl Default for TunState {
    fn default() -> Self {
        Self::Stopped
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TunStatus {
    pub state: TunState,
    pub engine: String,
    pub daemon_ready: bool,
    pub daemon_version: Option<String>,
    pub tun_name: Option<String>,
    pub tx_bytes: u64,
    pub rx_bytes: u64,
    pub tx_bps: u64,
    pub rx_bps: u64,
    pub last_error: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct DaemonResponse {
    pub ok: bool,
    pub version: String,
    #[serde(default)]
    pub engine: String,
    pub state: String,
    pub tun_name: Option<String>,
    pub tx_bytes: u64,
    pub rx_bytes: u64,
    pub message: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum HelperEvent {
    Ready { tun_name: String },
    Stats { tx_bytes: u64, rx_bytes: u64 },
    Log { level: String, message: String },
    Error { message: String },
    Stopped,
}

struct Inner {
    status: TunStatus,
    prev_tx: u64,
    prev_rx: u64,
    prev_at: Option<std::time::Instant>,
}

#[derive(Clone)]
pub struct TunClient {
    inner: Arc<Mutex<Inner>>,
}

impl Default for TunClient {
    fn default() -> Self {
        Self::new()
    }
}

/// Resolves the bundled `weepeen-helper` / `aether-tun-helper` binary location.
pub fn resolve_tun_helper(configured: Option<&str>) -> Option<PathBuf> {
    if cfg!(windows) { return std::env::current_exe().ok(); }
    if let Some(p) = configured.map(str::trim).filter(|s| !s.is_empty()) {
        let pb = PathBuf::from(p);
        if pb.is_file() {
            return Some(pb);
        }
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            for candidate in [
                dir.join("weepeen-helper"),
                dir.join("aether-tun-helper"),
                dir.join("../Resources/weepeen-helper"),
                dir.join("../Resources/aether-tun-helper"),
            ] {
                if candidate.is_file() {
                    return Some(candidate);
                }
            }
        }
    }
    for c in [
        PathBuf::from("target/release/aether-tun-helper"),
        PathBuf::from("target/debug/aether-tun-helper"),
        PathBuf::from(INSTALLED_HELPER_PATH),
    ] {
        if c.is_file() {
            return Some(c);
        }
    }
    None
}

/// Resolves the bundled `sing-box` binary to install alongside the privileged helper.
pub fn resolve_singbox_binary(helper_path: Option<&Path>) -> Option<PathBuf> {
    if let Some(hp) = helper_path {
        if let Some(dir) = hp.parent() {
            for c in [dir.join("sing-box"), dir.join("../Resources/sing-box")] {
                if c.is_file() {
                    return Some(c);
                }
            }
        }
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            for c in [dir.join("sing-box"), dir.join("../Resources/sing-box")] {
                if c.is_file() {
                    return Some(c);
                }
            }
        }
    }
    for c in [
        PathBuf::from("apps/desktop/assets/sing-box"),
        PathBuf::from(INSTALLED_SINGBOX_PATH),
        PathBuf::from("/opt/homebrew/bin/sing-box"),
        PathBuf::from("/usr/local/bin/sing-box"),
    ] {
        if c.is_file() {
            return Some(c);
        }
    }
    None
}

#[cfg(windows)]
use crate::windows_tun::request as send_daemon_rpc;

#[cfg(unix)]
async fn send_daemon_rpc(payload: serde_json::Value) -> Result<DaemonResponse> {
    let stream = tokio::time::timeout(
        std::time::Duration::from_secs(3),
        UnixStream::connect(DAEMON_SOCKET_PATH),
    )
    .await
    .context("timed out connecting to WeePeeN helper daemon")?
    .context("WeePeeN helper daemon is not running")?;

    let (read_half, mut write_half) = stream.into_split();
    let mut line = serde_json::to_string(&payload)?;
    line.push('\n');
    write_half.write_all(line.as_bytes()).await?;
    write_half.shutdown().await?;

    let mut reader = BufReader::new(read_half);
    let mut resp_line = String::new();
    tokio::time::timeout(
        std::time::Duration::from_secs(14),
        reader.read_line(&mut resp_line),
    )
    .await
    .context("timed out waiting for WeePeeN helper reply")??;

    let resp: DaemonResponse = serde_json::from_str(resp_line.trim())
        .with_context(|| format!("invalid daemon JSON: {resp_line}"))?;
    Ok(resp)
}

/// Returns true only if the daemon is running, matches v0.4.1, AND has `sing-box` installed.
pub async fn is_daemon_ready() -> bool {
    send_daemon_rpc(json!({"cmd": "ping"}))
        .await
        .map(|r| r.ok && r.version == REQUIRED_DAEMON_VERSION && r.engine == "sing-box")
        .unwrap_or(false)
}

/// Installs/updates the persistent macOS LaunchDaemon AND bundled `sing-box` engine ONCE
/// with a single admin password prompt.
pub async fn install_daemon_once(source_helper: &Path) -> Result<()> {
    let singbox_install_lines = if let Some(sb) = resolve_singbox_binary(Some(source_helper)) {
        format!(
            r#"cp -f {sb_src} "{INSTALLED_SINGBOX_PATH}"
xattr -dr com.apple.quarantine "{INSTALLED_SINGBOX_PATH}" 2>/dev/null || true
chmod 755 "{INSTALLED_SINGBOX_PATH}"
chown root:wheel "{INSTALLED_SINGBOX_PATH}""#,
            sb_src = shell_quote(&sb.to_string_lossy()),
        )
    } else {
        String::new()
    };

    let install_script = format!(
        r#"#!/bin/bash
set -e
pkill -TERM -f "com.weepeen.sing-box" 2>/dev/null || true
killall -9 aether-tun-helper 2>/dev/null || true
pkill -9 -f "aether-tun-helper" 2>/dev/null || true
launchctl bootout "system/{LAUNCH_DAEMON_LABEL}" 2>/dev/null || true
sleep 0.4
mkdir -p /Library/PrivilegedHelperTools /Library/LaunchDaemons
cp -f {src} "{INSTALLED_HELPER_PATH}"
xattr -dr com.apple.quarantine "{INSTALLED_HELPER_PATH}" 2>/dev/null || true
chmod 755 "{INSTALLED_HELPER_PATH}"
chown root:wheel "{INSTALLED_HELPER_PATH}"
{singbox_install_lines}
cat > "{LAUNCH_DAEMON_PLIST}" <<'PLIST'
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>Disabled</key>
  <false/>
  <key>Label</key>
  <string>{LAUNCH_DAEMON_LABEL}</string>
  <key>ProgramArguments</key>
  <array>
    <string>{INSTALLED_HELPER_PATH}</string>
    <string>daemon</string>
  </array>
  <key>RunAtLoad</key>
  <true/>
  <key>KeepAlive</key>
  <true/>
  <key>StandardOutPath</key>
  <string>/var/log/weepeen-helper.log</string>
  <key>StandardErrorPath</key>
  <string>/var/log/weepeen-helper.log</string>
</dict>
</plist>
PLIST
chmod 644 "{LAUNCH_DAEMON_PLIST}"
chown root:wheel "{LAUNCH_DAEMON_PLIST}"
launchctl enable "system/{LAUNCH_DAEMON_LABEL}" 2>/dev/null || true
if ! launchctl bootstrap system "{LAUNCH_DAEMON_PLIST}" 2>/tmp/weepeen-install.err; then
  launchctl load -w "{LAUNCH_DAEMON_PLIST}" 2>>/tmp/weepeen-install.err || true
fi
launchctl kickstart -k "system/{LAUNCH_DAEMON_LABEL}" 2>/dev/null || true
"#,
        src = shell_quote(&source_helper.to_string_lossy()),
    );

    let script_path = PathBuf::from("/tmp/weepeen-install-helper.sh");
    std::fs::write(&script_path, install_script)
        .context("failed writing /tmp/weepeen-install-helper.sh")?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(&script_path, std::fs::Permissions::from_mode(0o755));
    }

    let osa = "do shell script \"/bin/bash /tmp/weepeen-install-helper.sh\" with prompt \"WeePeeN needs one-time permission to update its sing-box VPN engine (fixes macOS loopback routing).\" with administrator privileges";

    let out = Command::new("osascript")
        .args(["-e", osa])
        .output()
        .await
        .context("failed invoking macOS authorization dialog")?;

    let _ = std::fs::remove_file(&script_path);

    if !out.status.success() {
        let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
        let stdout = String::from_utf8_lossy(&out.stdout).trim().to_string();
        let detail = if !stderr.is_empty() {
            stderr
        } else if !stdout.is_empty() {
            stdout
        } else {
            format!("exit code {:?}", out.status.code())
        };
        bail!("Helper setup failed: {detail}");
    }

    for _ in 0..30 {
        if send_daemon_rpc(json!({"cmd": "ping"}))
            .await
            .map(|r| r.ok && r.version == REQUIRED_DAEMON_VERSION)
            .unwrap_or(false)
        {
            return Ok(());
        }
        tokio::time::sleep(std::time::Duration::from_millis(150)).await;
    }

    let extra = std::fs::read_to_string("/tmp/weepeen-install.err")
        .ok()
        .or_else(|| std::fs::read_to_string("/var/log/weepeen-helper.log").ok())
        .unwrap_or_default();
    bail!(
        "Helper installed but did not respond with v{REQUIRED_DAEMON_VERSION}. {}",
        extra.trim()
    )
}

/// Uninstalls the persistent LaunchDaemon and sing-box binary cleanly (restores network first).
pub async fn uninstall_daemon() -> Result<()> {
    let _ = send_daemon_rpc(json!({"cmd": "cleanup"})).await;
    let script = format!(
        "pkill -TERM -f com.weepeen.sing-box 2>/dev/null || true; \
         killall -9 aether-tun-helper 2>/dev/null || true; \
         launchctl bootout system/{LAUNCH_DAEMON_LABEL} 2>/dev/null || true; \
         rm -f {LAUNCH_DAEMON_PLIST} {INSTALLED_HELPER_PATH} {INSTALLED_SINGBOX_PATH} {DAEMON_SOCKET_PATH}"
    );
    let escaped = script.replace('\\', "\\\\").replace('"', "\\\"");
    let osa = format!(
        "do shell script \"{escaped}\" with prompt \"Remove WeePeeN background VPN helper?\" with administrator privileges"
    );
    let out = Command::new("osascript").args(["-e", &osa]).output().await?;
    if !out.status.success() {
        let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
        bail!("Uninstall failed: {stderr}");
    }
    Ok(())
}

impl TunClient {
    pub fn new() -> Self {
        Self {
            inner: Arc::new(Mutex::new(Inner {
                status: TunStatus::default(),
                prev_tx: 0,
                prev_rx: 0,
                prev_at: None,
            })),
        }
    }

    pub fn status(&self) -> TunStatus {
        self.inner.lock().status.clone()
    }

    pub fn is_running(&self) -> bool {
        matches!(
            self.inner.lock().status.state,
            TunState::Active | TunState::Starting
        )
    }

    /// Polls live status & TX/RX rates from the persistent LaunchDaemon (zero privileges needed!).
    pub async fn poll_status(&self) -> TunStatus {
        match send_daemon_rpc(json!({"cmd": "status"})).await {
            Ok(resp) => {
                self.apply_daemon_response(&resp);
            }
            Err(_) => {
                let mut g = self.inner.lock();
                g.status.daemon_ready = false;
                g.status.daemon_version = None;
                if g.status.state == TunState::Active {
                    g.status.state = TunState::Stopped;
                    g.status.tun_name = None;
                    g.status.tx_bps = 0;
                    g.status.rx_bps = 0;
                }
            }
        }
        self.status()
    }

    fn apply_daemon_response(&self, resp: &DaemonResponse) {
        let mut g = self.inner.lock();
        g.status.daemon_version = Some(resp.version.clone());
        g.status.engine = if resp.engine.is_empty() {
            "tun2proxy".to_string()
        } else {
            resp.engine.clone()
        };
        g.status.daemon_ready =
            resp.ok && resp.version == REQUIRED_DAEMON_VERSION && resp.engine == "sing-box";
        g.status.state = match resp.state.as_str() {
            "active" => TunState::Active,
            "starting" => TunState::Starting,
            "stopping" => TunState::Stopping,
            "error" => TunState::Error,
            _ => TunState::Stopped,
        };
        g.status.tun_name = resp.tun_name.clone();
        if !resp.ok {
            g.status.last_error = resp.message.clone();
        } else if g.status.state == TunState::Active {
            g.status.last_error = None;
        }

        let now = std::time::Instant::now();
        if g.status.state == TunState::Active {
            if let Some(prev_at) = g.prev_at {
                let dt = now.duration_since(prev_at).as_secs_f64();
                if dt >= 0.25 {
                    g.status.tx_bps =
                        (resp.tx_bytes.saturating_sub(g.prev_tx) as f64 / dt) as u64;
                    g.status.rx_bps =
                        (resp.rx_bytes.saturating_sub(g.prev_rx) as f64 / dt) as u64;
                    g.prev_tx = resp.tx_bytes;
                    g.prev_rx = resp.rx_bytes;
                    g.prev_at = Some(now);
                }
            } else {
                g.prev_tx = resp.tx_bytes;
                g.prev_rx = resp.rx_bytes;
                g.prev_at = Some(now);
            }
            g.status.tx_bytes = resp.tx_bytes;
            g.status.rx_bytes = resp.rx_bytes;
        } else {
            g.status.tx_bps = 0;
            g.status.rx_bps = 0;
            g.prev_tx = 0;
            g.prev_rx = 0;
            g.prev_at = None;
        }
    }

    /// Starts sing-box TUN via the persistent daemon — asks admin password ONCE on install/update,
    /// then ZERO prompts on all subsequent On/Off toggles!
    pub async fn start<F>(
        &self,
        helper_path: &Path,
        socks_proxy_url: &str,
        settings: &TunSettings,
        routing: &RoutingSettings,
        bypass_ips: &[String],
        on_event: F,
    ) -> Result<()>
    where
        F: Fn(HelperEvent) + Send + Sync + Clone + 'static,
    {
        if cfg!(target_os = "macos") && !is_daemon_ready().await {
            install_daemon_once(helper_path).await?;
        }

        {
            let mut g = self.inner.lock();
            g.status.state = TunState::Starting;
            g.status.last_error = None;
            g.prev_tx = 0;
            g.prev_rx = 0;
            g.prev_at = Some(std::time::Instant::now());
        }

        let mut bypass: Vec<String> = settings
            .bypass_cidrs
            .iter()
            .chain(bypass_ips.iter())
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();
        bypass.sort();
        bypass.dedup();

        let iran_domains: Vec<String> = if routing.bypass_iran {
            IRAN_DOMAINS.iter().map(|s| (*s).to_string()).collect()
        } else {
            vec![]
        };
        let iran_cidrs: Vec<String> = if routing.bypass_iran {
            load_iran_cidrs()
        } else {
            vec![]
        };
        let ad_rules: Vec<String> = if routing.block_ads {
            preset_block_ads()
        } else {
            vec![]
        };

        let resp = send_daemon_rpc(json!({
            "cmd": "start",
            "engine": "sing-box",
            "proxy": socks_proxy_url,
            "mtu": settings.mtu,
            "dns": settings.dns_strategy.as_str(),
            "dns_addr": settings.dns_addr,
            "virtual_dns_pool": settings.virtual_dns_pool,
            "set_system_dns": settings.set_system_dns,
            "ipv6": settings.ipv6_enabled,
            "tcp_timeout": settings.tcp_timeout_secs,
            "udp_timeout": settings.udp_timeout_secs,
            "max_sessions": settings.max_sessions,
            "bypass": bypass,
            "routing": {
                "bypass_iran": routing.bypass_iran,
                "bypass_private": routing.bypass_private,
                "block_ads": routing.block_ads,
                "iran_domains": iran_domains,
                "iran_cidrs": iran_cidrs,
                "ad_rules": ad_rules,
                "direct": routing.direct,
                "proxy": routing.proxy,
                "block": routing.block,
            },
            "owner_pid": std::process::id(),
        }))
        .await?;

        self.apply_daemon_response(&resp);
        if !resp.ok {
            let msg = resp
                .message
                .unwrap_or_else(|| "failed starting sing-box TUN".to_string());
            on_event(HelperEvent::Error {
                message: msg.clone(),
            });
            bail!("{msg}");
        }

        if let Some(name) = resp.tun_name {
            on_event(HelperEvent::Ready { tun_name: name });
        }
        Ok(())
    }

    pub async fn stop(&self) -> Result<()> {
        {
            let mut g = self.inner.lock();
            g.status.state = TunState::Stopping;
        }
        if let Ok(resp) = send_daemon_rpc(json!({"cmd": "stop"})).await {
            self.apply_daemon_response(&resp);
        } else {
            let mut g = self.inner.lock();
            g.status.state = TunState::Stopped;
            g.status.tun_name = None;
            g.status.tx_bps = 0;
            g.status.rx_bps = 0;
        }
        Ok(())
    }

    pub async fn restore_network_emergency(helper_path: &Path) -> Result<String> {
        if let Ok(resp) = send_daemon_rpc(json!({"cmd": "cleanup"})).await {
            return Ok(resp
                .message
                .unwrap_or_else(|| "Network restored cleanly.".to_string()));
        }
        let cmd = format!(
            "pkill -TERM -f com.weepeen.sing-box 2>/dev/null || true; killall -9 aether-tun-helper 2>/dev/null || true; {} cleanup",
            shell_quote(&helper_path.to_string_lossy())
        );
        let escaped = cmd.replace('\\', "\\\\").replace('"', "\\\"");
        let osa = format!(
            "do shell script \"{escaped}\" with prompt \"Restore macOS network routes and DNS?\" with administrator privileges"
        );
        let out = Command::new("osascript").args(["-e", &osa]).output().await?;
        let combined = format!(
            "{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
        if !out.status.success() {
            bail!("Restore failed: {combined}");
        }
        Ok(combined)
    }
}

fn shell_quote(s: &str) -> String {
    format!("'{}'", s.replace('\'', "'\\''"))
}
