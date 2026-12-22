use std::net::{IpAddr, SocketAddr};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use anyhow::{Context, Result};
use parking_lot::Mutex;
use serde::{Deserialize, Serialize};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::UnixListener;
use tokio::task::JoinHandle;
use tokio_util::sync::CancellationToken;

use crate::backup::DEFAULT_BACKUP_PATH;
use crate::engine::{run_macos_tun, TunHelperEvent, TunRunConfig};
use crate::macos_net::emergency_cleanup;
use crate::singbox::{
    resolve_singbox_binary, run_singbox_tun, SingBoxRunConfig, TunRoutingPayload,
};

pub const DAEMON_SOCKET_PATH: &str = "/var/run/weepeen-helper.sock";
pub const DAEMON_VERSION: &str = "0.4.1";

#[derive(Debug, Deserialize)]
#[serde(tag = "cmd", rename_all = "snake_case")]
pub enum DaemonRequest {
    Ping,
    Status,
    Start {
        proxy: String,
        #[serde(default = "default_mtu")]
        mtu: u16,
        #[serde(default = "default_dns_strategy")]
        dns: String,
        #[serde(default = "default_dns_addr")]
        dns_addr: String,
        #[serde(default = "default_virtual_pool")]
        virtual_dns_pool: String,
        #[serde(default = "default_true")]
        set_system_dns: bool,
        #[serde(default)]
        ipv6: bool,
        #[serde(default = "default_tcp_timeout")]
        tcp_timeout: u64,
        #[serde(default = "default_udp_timeout")]
        udp_timeout: u64,
        #[serde(default = "default_max_sessions")]
        max_sessions: usize,
        #[serde(default)]
        bypass: Vec<String>,
        #[serde(default)]
        routing: TunRoutingPayload,
        #[serde(default = "default_engine")]
        engine: String,
        #[serde(default)]
        owner_pid: Option<u32>,
    },
    Stop,
    Cleanup,
}

fn default_mtu() -> u16 {
    9000
}
fn default_dns_strategy() -> String {
    "virtual".to_string()
}
fn default_dns_addr() -> String {
    "1.1.1.1".to_string()
}
fn default_virtual_pool() -> String {
    "198.18.0.0/15".to_string()
}
fn default_true() -> bool {
    true
}
fn default_tcp_timeout() -> u64 {
    600
}
fn default_udp_timeout() -> u64 {
    30
}
fn default_max_sessions() -> usize {
    512
}
fn default_engine() -> String {
    "sing-box".to_string()
}

#[derive(Debug, Clone, Serialize)]
pub struct DaemonResponse {
    pub ok: bool,
    pub version: String,
    pub engine: String,
    pub state: String,
    pub tun_name: Option<String>,
    pub tx_bytes: u64,
    pub rx_bytes: u64,
    pub message: Option<String>,
}

struct ActiveSession {
    cancel: CancellationToken,
    handle: JoinHandle<()>,
}

struct SharedState {
    engine: String,
    state: String,
    tun_name: Option<String>,
    tx_bytes: u64,
    rx_bytes: u64,
    last_error: Option<String>,
    active: Option<ActiveSession>,
}

impl SharedState {
    fn snapshot(&self, ok: bool, message: Option<String>) -> DaemonResponse {
        DaemonResponse {
            ok,
            version: DAEMON_VERSION.to_string(),
            engine: self.engine.clone(),
            state: self.state.clone(),
            tun_name: self.tun_name.clone(),
            tx_bytes: self.tx_bytes,
            rx_bytes: self.rx_bytes,
            message: message.or_else(|| self.last_error.clone()),
        }
    }
}

/// Runs the persistent privileged LaunchDaemon (`com.weepeen.helper`).
pub async fn run_daemon(socket_path: &Path, backup_path: PathBuf) -> Result<()> {
    let _ = std::process::Command::new("killall")
        .args(["-9", "aether-tun-helper"])
        .output();

    let _ = emergency_cleanup(&backup_path);

    if socket_path.exists() {
        let _ = std::fs::remove_file(socket_path);
    }
    if let Some(parent) = socket_path.parent() {
        std::fs::create_dir_all(parent)?;
    }

    let listener = UnixListener::bind(socket_path)
        .with_context(|| format!("failed binding unix socket {}", socket_path.display()))?;
    std::fs::set_permissions(socket_path, std::fs::Permissions::from_mode(0o666))?;

    let initial_engine = if resolve_singbox_binary().is_some() {
        "sing-box"
    } else {
        "tun2proxy"
    };

    log::info!(
        "WeePeeN helper daemon v{DAEMON_VERSION} ({initial_engine}) listening on {}",
        socket_path.display()
    );

    let shared = Arc::new(Mutex::new(SharedState {
        engine: initial_engine.to_string(),
        state: "stopped".to_string(),
        tun_name: None,
        tx_bytes: 0,
        rx_bytes: 0,
        last_error: None,
        active: None,
    }));

    let shutdown = CancellationToken::new();
    let sig_cancel = shutdown.clone();
    tokio::spawn(async move {
        let mut sigterm =
            tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
                .expect("SIGTERM");
        tokio::select! {
            _ = tokio::signal::ctrl_c() => {}
            _ = sigterm.recv() => {}
        }
        sig_cancel.cancel();
    });

    loop {
        tokio::select! {
            _ = shutdown.cancelled() => break,
            accept = listener.accept() => {
                match accept {
                    Ok((stream, _)) => {
                        let shared = shared.clone();
                        let backup = backup_path.clone();
                        tokio::spawn(async move {
                            let _ = handle_client(stream, shared, backup).await;
                        });
                    }
                    Err(e) => log::warn!("accept error: {e}"),
                }
            }
        }
    }

    stop_active_session(&shared).await;
    let _ = emergency_cleanup(&backup_path);
    let _ = std::fs::remove_file(socket_path);
    Ok(())
}

async fn handle_client(
    stream: tokio::net::UnixStream,
    shared: Arc<Mutex<SharedState>>,
    backup_path: PathBuf,
) -> Result<()> {
    let (read_half, mut write_half) = stream.into_split();
    let mut reader = BufReader::new(read_half);
    let mut line = String::new();
    if reader.read_line(&mut line).await? == 0 {
        return Ok(());
    }

    let response = match serde_json::from_str::<DaemonRequest>(line.trim()) {
        Ok(DaemonRequest::Ping) | Ok(DaemonRequest::Status) => {
            shared.lock().snapshot(true, None)
        }
        Ok(DaemonRequest::Stop) => {
            log::info!("Received Stop request");
            stop_active_session(&shared).await;
            let _ = emergency_cleanup(&backup_path);
            shared
                .lock()
                .snapshot(true, Some("TUN stopped and network restored.".to_string()))
        }
        Ok(DaemonRequest::Cleanup) => {
            log::info!("Received Cleanup request");
            stop_active_session(&shared).await;
            match emergency_cleanup(&backup_path) {
                Ok(msg) => shared.lock().snapshot(true, Some(msg)),
                Err(e) => shared.lock().snapshot(false, Some(e.to_string())),
            }
        }
        Ok(DaemonRequest::Start {
            proxy,
            mtu,
            dns,
            dns_addr,
            virtual_dns_pool,
            set_system_dns,
            ipv6,
            tcp_timeout,
            udp_timeout,
            max_sessions,
            bypass,
            routing,
            engine,
            owner_pid,
        }) => {
            log::info!("Received Start request (proxy={proxy}, engine={engine})");
            stop_active_session(&shared).await;

            let _ = std::process::Command::new("killall")
                .args(["-9", "aether-tun-helper"])
                .output();

            let socks_probe_addr: Option<SocketAddr> = proxy
                .strip_prefix("socks5://")
                .or_else(|| proxy.strip_prefix("socks5h://"))
                .and_then(|s| s.parse().ok());

            let singbox_bin = if engine.eq_ignore_ascii_case("tun2proxy") {
                None
            } else {
                resolve_singbox_binary()
            };
            let use_singbox = singbox_bin.is_some() && socks_probe_addr.is_some();

            let cancel = CancellationToken::new();
            let (ready_tx, ready_rx) =
                tokio::sync::oneshot::channel::<std::result::Result<String, String>>();
            let ready_tx = Arc::new(Mutex::new(Some(ready_tx)));

            {
                let mut g = shared.lock();
                g.engine = if use_singbox {
                    "sing-box".to_string()
                } else {
                    "tun2proxy".to_string()
                };
                g.state = "starting".to_string();
                g.tun_name = None;
                g.tx_bytes = 0;
                g.rx_bytes = 0;
                g.last_error = None;
            }

            let wd_cancel = cancel.clone();
            tokio::spawn(async move {
                let mut socks_failures = 0u32;
                tokio::time::sleep(std::time::Duration::from_secs(3)).await;
                loop {
                    tokio::select! {
                        _ = wd_cancel.cancelled() => break,
                        _ = tokio::time::sleep(std::time::Duration::from_secs(2)) => {
                            if let Some(pid) = owner_pid {
                                let alive = unsafe { libc::kill(pid as i32, 0) == 0 };
                                if !alive {
                                    log::warn!("Owner GUI PID {pid} exited; auto-restoring network.");
                                    wd_cancel.cancel();
                                    break;
                                }
                            }
                            if let Some(addr) = socks_probe_addr {
                                let reachable = tokio::time::timeout(
                                    std::time::Duration::from_millis(800),
                                    tokio::net::TcpStream::connect(addr),
                                )
                                .await
                                .map(|r| r.is_ok())
                                .unwrap_or(false);
                                if reachable {
                                    socks_failures = 0;
                                } else {
                                    socks_failures += 1;
                                    if socks_failures >= 3 {
                                        log::warn!("Local proxy {addr} unreachable for 6s; auto-restoring network.");
                                        wd_cancel.cancel();
                                        break;
                                    }
                                }
                            }
                        }
                    }
                }
            });

            let shared_cb = shared.clone();
            let ready_cb = ready_tx.clone();
            let run_cancel = cancel.clone();
            let shared_end = shared.clone();

            let handle = tokio::spawn(async move {
                let on_evt = move |evt: TunHelperEvent| {
                    let mut g = shared_cb.lock();
                    match evt {
                        TunHelperEvent::Ready { tun_name } => {
                            g.state = "active".to_string();
                            g.tun_name = Some(tun_name.clone());
                            g.last_error = None;
                            if let Some(tx) = ready_cb.lock().take() {
                                let _ = tx.send(Ok(tun_name));
                            }
                        }
                        TunHelperEvent::Stats { tx_bytes, rx_bytes } => {
                            g.tx_bytes = tx_bytes;
                            g.rx_bytes = rx_bytes;
                        }
                        TunHelperEvent::Error { message } => {
                            g.state = "error".to_string();
                            g.last_error = Some(message.clone());
                            if let Some(tx) = ready_cb.lock().take() {
                                let _ = tx.send(Err(message));
                            }
                        }
                        TunHelperEvent::Stopped => {
                            g.state = "stopped".to_string();
                            g.tun_name = None;
                        }
                        TunHelperEvent::Log { .. } => {}
                    }
                };

                let res = if let (Some(sb_bin), Some(socks_addr)) = (singbox_bin, socks_probe_addr) {
                    let sb_cfg = SingBoxRunConfig {
                        singbox_bin: sb_bin,
                        socks_addr,
                        mtu,
                        set_system_dns,
                        ipv6_enabled: ipv6,
                        bypass_cidrs: bypass,
                        routing,
                        backup_path: backup_path.clone(),
                    };
                    run_singbox_tun(sb_cfg, run_cancel, on_evt).await
                } else {
                    let parsed_dns: IpAddr = dns_addr
                        .parse()
                        .unwrap_or_else(|_| IpAddr::V4(std::net::Ipv4Addr::new(1, 1, 1, 1)));
                    let cfg = TunRunConfig {
                        proxy_url: proxy,
                        mtu,
                        dns_strategy: dns,
                        dns_addr: parsed_dns,
                        virtual_dns_pool,
                        set_system_dns,
                        ipv6_enabled: ipv6,
                        tcp_timeout_secs: tcp_timeout,
                        udp_timeout_secs: udp_timeout,
                        max_sessions,
                        bypass,
                        backup_path: backup_path.clone(),
                    };
                    run_macos_tun(cfg, run_cancel, on_evt).await
                };

                let mut g = shared_end.lock();
                if let Err(e) = res {
                    log::error!("TUN session ended with error: {e}");
                    g.state = "error".to_string();
                    g.last_error = Some(e.to_string());
                    if let Some(tx) = ready_tx.lock().take() {
                        let _ = tx.send(Err(e.to_string()));
                    }
                } else {
                    g.state = "stopped".to_string();
                    g.tun_name = None;
                }
                g.active = None;
            });

            shared.lock().active = Some(ActiveSession { cancel, handle });

            match tokio::time::timeout(std::time::Duration::from_secs(12), ready_rx).await {
                Ok(Ok(Ok(tun_name))) => shared
                    .lock()
                    .snapshot(true, Some(format!("Connected on {tun_name}"))),
                Ok(Ok(Err(err))) => shared.lock().snapshot(false, Some(err)),
                _ => shared
                    .lock()
                    .snapshot(false, Some("Timed out starting sing-box TUN".to_string())),
            }
        }
        Err(e) => shared
            .lock()
            .snapshot(false, Some(format!("Invalid request: {e}"))),
    };

    let mut payload = serde_json::to_string(&response)?;
    payload.push('\n');
    write_half.write_all(payload.as_bytes()).await?;
    let _ = write_half.shutdown().await;
    Ok(())
}

async fn stop_active_session(shared: &Arc<Mutex<SharedState>>) {
    let active = { shared.lock().active.take() };
    if let Some(sess) = active {
        sess.cancel.cancel();
        let _ = tokio::time::timeout(std::time::Duration::from_secs(5), sess.handle).await;
    }
    let mut g = shared.lock();
    g.state = "stopped".to_string();
    g.tun_name = None;
    g.tx_bytes = 0;
    g.rx_bytes = 0;
}

pub fn default_backup_path() -> PathBuf {
    PathBuf::from(DEFAULT_BACKUP_PATH)
}
