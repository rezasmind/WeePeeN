use std::collections::VecDeque;
use std::path::Path;
use std::process::Stdio;
use std::sync::Arc;

use anyhow::{Context, Result};
use parking_lot::Mutex;
use regex::Regex;
use serde::{Deserialize, Serialize};
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::{Child, Command};

use crate::config::AetherProfile;
use crate::pick_available_bind_addr;
use crate::routes::write_effective_routes_file;

const MAX_LOG_LINES: usize = 1500;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EngineState {
    Stopped,
    Starting,
    Scanning,
    Handshaking,
    Validating,
    Connected,
    Reconnecting,
    Stopping,
    Error,
}

impl Default for EngineState {
    fn default() -> Self {
        Self::Stopped
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LogEntry {
    pub seq: u64,
    pub timestamp: String,
    pub level: String,
    pub message: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct EngineStatus {
    pub state: EngineState,
    pub pid: Option<u32>,
    pub profile_id: Option<String>,
    pub profile_name: Option<String>,
    pub socks_addr: Option<String>,
    pub http_proxy_addr: Option<String>,
    pub active_peer: Option<String>,
    pub active_sni: Option<String>,
    pub active_opener: Option<String>,
    pub alpn: Option<String>,
    pub exit_country: Option<String>,
    pub tx_bytes: u64,
    pub rx_bytes: u64,
    pub uptime_secs: u64,
    pub started_at_epoch: Option<u64>,
    pub last_error: Option<String>,
}

struct Inner {
    child: Option<Child>,
    status: EngineStatus,
    logs: VecDeque<LogEntry>,
    next_seq: u64,
}

#[derive(Clone)]
pub struct AetherEngine {
    inner: Arc<Mutex<Inner>>,
}

impl Default for AetherEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl AetherEngine {
    pub fn new() -> Self {
        Self {
            inner: Arc::new(Mutex::new(Inner {
                child: None,
                status: EngineStatus::default(),
                logs: VecDeque::with_capacity(MAX_LOG_LINES),
                next_seq: 1,
            })),
        }
    }

    pub fn status(&self) -> EngineStatus {
        let mut s = self.inner.lock().status.clone();
        if let Some(started) = s.started_at_epoch {
            if s.state == EngineState::Connected {
                let now = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map(|d| d.as_secs())
                    .unwrap_or(started);
                s.uptime_secs = now.saturating_sub(started);
            }
        }
        s
    }

    pub fn logs(&self, since_seq: u64) -> Vec<LogEntry> {
        self.inner
            .lock()
            .logs
            .iter()
            .filter(|l| l.seq > since_seq)
            .cloned()
            .collect()
    }

    pub fn clear_logs(&self) {
        self.inner.lock().logs.clear();
    }

    pub fn push_log(&self, level: &str, message: impl Into<String>) -> LogEntry {
        let mut guard = self.inner.lock();
        let seq = guard.next_seq;
        guard.next_seq += 1;
        let entry = LogEntry {
            seq,
            timestamp: chrono::Local::now().format("%H:%M:%S").to_string(),
            level: level.to_string(),
            message: message.into(),
        };
        if guard.logs.len() >= MAX_LOG_LINES {
            guard.logs.pop_front();
        }
        guard.logs.push_back(entry.clone());
        entry
    }

    pub fn is_running(&self) -> bool {
        self.inner.lock().child.is_some()
    }

    /// Starts Aether on the requested bind address (auto-picking a free port if busy)
    /// and compiles `routes.conf` (Iran bypass + custom DIRECT/PROXY/BLOCK) automatically.
    pub async fn start<F>(
        &self,
        binary: &Path,
        profile: &AetherProfile,
        bind_override: Option<&str>,
        on_log: F,
    ) -> Result<()>
    where
        F: Fn(LogEntry) + Send + Sync + Clone + 'static,
    {
        if self.is_running() {
            let _ = self.stop().await;
        }

        let preferred_bind = bind_override.unwrap_or(&profile.bind).trim();
        let actual_bind = pick_available_bind_addr(preferred_bind);
        let port_changed = actual_bind != preferred_bind;

        let compiled_routes = write_effective_routes_file(&profile.routing)?;
        let mut args =
            profile.build_args_with_routes(Some(&actual_bind), compiled_routes.as_deref());

        let mut actual_http = None;
        if bind_override.is_none() && !profile.http_proxy.trim().is_empty() {
            let http_addr = pick_available_bind_addr(profile.http_proxy.trim());
            args.push("--http-proxy".to_string());
            args.push(http_addr.clone());
            actual_http = Some(http_addr);
        }

        let envs = profile.build_env();

        let mut cmd = Command::new(binary);
        #[cfg(windows)]
        cmd.creation_flags(0x08000000); // CREATE_NO_WINDOW
        cmd.args(&args)
            .envs(&envs)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .stdin(Stdio::null())
            .kill_on_drop(true);

        if let Some(home) = dirs::home_dir() {
            cmd.current_dir(home);
        }

        let mut child = cmd
            .spawn()
            .with_context(|| format!("failed to spawn {}", binary.display()))?;
        let pid = child.id();
        let stdout = child.stdout.take();
        let stderr = child.stderr.take();

        {
            let mut guard = self.inner.lock();
            guard.child = Some(child);
            guard.status = EngineStatus {
                state: EngineState::Starting,
                pid,
                profile_id: Some(profile.id.clone()),
                profile_name: Some(profile.remarks.clone()),
                socks_addr: Some(actual_bind.clone()),
                http_proxy_addr: actual_http,
                active_sni: if profile.tls.masque_sni.trim().is_empty() {
                    None
                } else {
                    Some(profile.tls.masque_sni.trim().to_string())
                },
                exit_country: if profile.selected_country.is_empty()
                    || profile.selected_country.eq_ignore_ascii_case("AUTO")
                {
                    None
                } else {
                    Some(profile.selected_country.to_ascii_uppercase())
                },
                ..Default::default()
            };
        }

        let route_note = if profile.routing.bypass_iran {
            " · Iran Direct ON"
        } else {
            ""
        };
        let msg = if port_changed {
            format!(
                "Launching {} ({}) on {actual_bind} (preferred {preferred_bind} was busy){route_note}",
                profile.remarks,
                profile.protocol.label()
            )
        } else {
            format!(
                "Launching {} ({}) on {actual_bind}{route_note}",
                profile.remarks,
                profile.protocol.label()
            )
        };
        let start_entry = self.push_log("info", msg);
        on_log(start_entry);

        if let Some(out) = stdout {
            let engine = self.clone();
            let cb = on_log.clone();
            tokio::spawn(async move {
                let mut lines = BufReader::new(out).lines();
                while let Ok(Some(line)) = lines.next_line().await {
                    let entry = engine.ingest_line(&line);
                    cb(entry);
                }
            });
        }

        if let Some(err) = stderr {
            let engine = self.clone();
            let cb = on_log.clone();
            tokio::spawn(async move {
                let mut lines = BufReader::new(err).lines();
                while let Ok(Some(line)) = lines.next_line().await {
                    let entry = engine.ingest_line(&line);
                    cb(entry);
                }
            });
        }

        let engine = self.clone();
        let expected_pid = pid;
        tokio::spawn(async move {
            loop {
                tokio::time::sleep(std::time::Duration::from_millis(250)).await;
                let exited = {
                    let mut guard = engine.inner.lock();
                    if guard.status.pid != expected_pid {
                        break;
                    }
                    match guard.child.as_mut() {
                        Some(child) => match child.try_wait() {
                            Ok(Some(st)) => {
                                guard.child = None;
                                Some(st)
                            }
                            Ok(None) => None,
                            Err(_) => {
                                guard.child = None;
                                None
                            }
                        },
                        None => break,
                    }
                };

                if let Some(exit_status) = exited {
                    let mut guard = engine.inner.lock();
                    if guard.status.state != EngineState::Stopping {
                        if !exit_status.success() {
                            guard.status.state = EngineState::Error;
                            guard.status.last_error =
                                Some(format!("aether exited with {exit_status}"));
                        } else {
                            guard.status.state = EngineState::Stopped;
                        }
                    } else {
                        guard.status.state = EngineState::Stopped;
                    }
                    guard.status.pid = None;
                    drop(guard);
                    let entry = engine.push_log("info", format!("aether exited ({exit_status})"));
                    on_log(entry);
                    break;
                }
            }
        });

        Ok(())
    }

    pub async fn stop(&self) -> Result<()> {
        let mut child_opt = {
            let mut guard = self.inner.lock();
            guard.status.state = EngineState::Stopping;
            guard.child.take()
        };

        if let Some(ref mut child) = child_opt {
            #[cfg(unix)]
            if let Some(pid) = child.id() {
                unsafe {
                    libc::kill(pid as i32, libc::SIGTERM);
                }
            }

            #[cfg(windows)]
            let _ = child.start_kill();
            let waited =
                tokio::time::timeout(std::time::Duration::from_secs(3), child.wait()).await;

            if waited.is_err() {
                let _ = child.kill().await;
                let _ = child.wait().await;
            }
        }

        let mut guard = self.inner.lock();
        guard.status.state = EngineState::Stopped;
        guard.status.pid = None;
        guard.status.started_at_epoch = None;
        guard.status.uptime_secs = 0;
        Ok(())
    }

    pub fn ingest_line(&self, line: &str) -> LogEntry {
        let level = detect_level(line);
        {
            let mut guard = self.inner.lock();
            update_status_from_line(&mut guard.status, line);
        }
        self.push_log(level, line)
    }
}

fn detect_level(line: &str) -> &'static str {
    let up = line.to_ascii_uppercase();
    if up.contains(" ERROR ")
        || up.starts_with("ERROR:")
        || (up.contains("[!]") && up.contains("FAILED"))
    {
        "error"
    } else if up.contains(" WARN ") || up.contains("[!]") || up.contains("[-]") {
        "warn"
    } else if up.contains(" DEBUG ") {
        "debug"
    } else if up.contains(" TRACE ") {
        "trace"
    } else {
        "info"
    }
}

fn update_status_from_line(status: &mut EngineStatus, line: &str) {
    let lower = line.to_ascii_lowercase();

    if lower.contains("scanning") || lower.contains("probing") {
        if status.state != EngineState::Connected {
            status.state = EngineState::Scanning;
        }
    } else if lower.contains("quic handshake established") {
        status.state = EngineState::Validating;
        if let Some(idx) = lower.find("alpn=") {
            let val = line[idx + 5..]
                .split_whitespace()
                .next()
                .unwrap_or("")
                .trim_matches(|c: char| c == ',' || c == ';');
            if !val.is_empty() {
                status.alpn = Some(val.to_string());
            }
        }
    } else if lower.contains("validating") || lower.contains("connect-ip request sent") {
        if status.state != EngineState::Connected {
            status.state = EngineState::Validating;
        }
    } else if lower.contains("tunnel validated")
        || lower.contains("exposing socks5")
        || lower.contains("socks5 listening")
        || lower.contains("socks5 proxy listening")
        || lower.contains("inner wireguard tunnel established")
        || lower.contains("gool tunnel ready")
        || lower.contains("proxy listening")
    {
        status.state = EngineState::Connected;
        status.last_error = None;
        if status.started_at_epoch.is_none() {
            status.started_at_epoch = Some(
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map(|d| d.as_secs())
                    .unwrap_or(0),
            );
        }
    } else if lower.contains("reconnecting") {
        status.state = EngineState::Reconnecting;
        status.started_at_epoch = None;
        status.uptime_secs = 0;
    } else if lower.contains("handshaking") || lower.contains("connecting to") {
        if status.state != EngineState::Connected {
            status.state = EngineState::Handshaking;
        }
    }

    static PEER_RE: std::sync::OnceLock<Regex> = std::sync::OnceLock::new();
    let re = PEER_RE
        .get_or_init(|| Regex::new(r"(\d{1,3}(?:\.\d{1,3}){3}:\d{2,5})").expect("valid regex"));
    if (lower.contains("peer")
        || lower.contains("endpoint")
        || lower.contains("gateway")
        || lower.contains("tunnel to"))
        && !lower.contains("127.0.0.1")
    {
        if let Some(cap) = re.captures(line) {
            status.active_peer = Some(cap[1].to_string());
        }
    }

    if let Some(idx) = lower.find("sni=") {
        let sni = line[idx + 4..]
            .split_whitespace()
            .next()
            .unwrap_or("")
            .trim_matches(|c: char| c == ',' || c == ';' || c == '"');
        if !sni.is_empty() {
            status.active_sni = Some(sni.to_string());
        }
    }
    if let Some(idx) = lower.find("opener=") {
        let op = line[idx + 7..]
            .split_whitespace()
            .next()
            .unwrap_or("")
            .trim_matches(|c: char| c == ',' || c == ';' || c == '"');
        if !op.is_empty() {
            status.active_opener = Some(op.to_string());
        }
    }

    if (lower.contains(" error ") || lower.starts_with("error:")) && !lower.contains("0 error") {
        status.last_error = Some(line.to_string());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_aether_log_lines_into_state() {
        let engine = AetherEngine::new();
        engine.ingest_line(
            "[2026-12-22T11:02:37Z INFO aether::quic] quic handshake established; alpn=h3",
        );
        assert_eq!(engine.status().state, EngineState::Validating);
        assert_eq!(engine.status().alpn.as_deref(), Some("h3"));

        engine.ingest_line(
            "[2026-12-22T11:02:38Z INFO aether::quic] [+] masque tunnel validated (end-to-end data confirmed); exposing socks5",
        );
        assert_eq!(engine.status().state, EngineState::Connected);

        engine.ingest_line(
            "[2026-12-22T11:03:48Z WARN aether::modes::masque] [-] MASQUE tunnel ended: timeout; reconnecting",
        );
        assert_eq!(engine.status().state, EngineState::Reconnecting);
    }

    #[test]
    fn extracts_peer_ip_port_ignoring_loopback() {
        let engine = AetherEngine::new();
        engine.ingest_line(
            "INFO connecting to peer 162.159.198.2:443 sni=www.chess.com opener=stun+quic-v2",
        );
        let st = engine.status();
        assert_eq!(st.active_peer.as_deref(), Some("162.159.198.2:443"));
        assert_eq!(st.active_sni.as_deref(), Some("www.chess.com"));
        assert_eq!(st.active_opener.as_deref(), Some("stun+quic-v2"));

        engine.ingest_line("WARN upstream gateway 127.0.0.1:55272 timed out");
        assert_eq!(
            engine.status().active_peer.as_deref(),
            Some("162.159.198.2:443")
        );
    }

    #[test]
    fn auto_picks_alternate_port_when_busy() {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let busy = listener.local_addr().unwrap().to_string();
        let picked = pick_available_bind_addr(&busy);
        assert_ne!(picked, busy);
    }
}
