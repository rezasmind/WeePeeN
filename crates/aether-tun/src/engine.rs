use std::net::IpAddr;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use anyhow::{Context, Result};
use serde::Serialize;
use socks5_impl::ProxyParameters;
use tokio_util::sync::CancellationToken;
use tproxy_config::{IpCidr, TUN_GATEWAY, TUN_IPV4, TUN_NETMASK};
use tun::AbstractDevice;
use tun2proxy::{ArgDns, Args, TrafficStatus};

use crate::backup::NetworkBackup;
use crate::macos_net::{restore_from_backup, setup_macos_routes};

static LAST_TX: AtomicU64 = AtomicU64::new(0);
static LAST_RX: AtomicU64 = AtomicU64::new(0);

#[derive(Debug, Clone)]
pub struct TunRunConfig {
    pub proxy_url: String,
    pub mtu: u16,
    pub dns_strategy: String,
    pub dns_addr: IpAddr,
    pub virtual_dns_pool: String,
    pub set_system_dns: bool,
    pub ipv6_enabled: bool,
    pub tcp_timeout_secs: u64,
    pub udp_timeout_secs: u64,
    pub max_sessions: usize,
    pub bypass: Vec<String>,
    pub backup_path: PathBuf,
}

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum TunHelperEvent {
    Ready { tun_name: String },
    Stats { tx_bytes: u64, rx_bytes: u64 },
    Log { level: String, message: String },
    Error { message: String },
    Stopped,
}

unsafe extern "C" fn traffic_cb(status: *const TrafficStatus, _ctx: *mut std::ffi::c_void) {
    if !status.is_null() {
        let s = unsafe { *status };
        LAST_TX.store(s.tx, Ordering::Relaxed);
        LAST_RX.store(s.rx, Ordering::Relaxed);
    }
}

/// Runs the macOS `utun` packet forwarder with automatic route/DNS setup and guaranteed rollback.
pub async fn run_macos_tun<F>(
    cfg: TunRunConfig,
    shutdown: CancellationToken,
    emit: F,
) -> Result<()>
where
    F: Fn(TunHelperEvent) + Send + Sync + Clone + 'static,
{
    LAST_TX.store(0, Ordering::Relaxed);
    LAST_RX.store(0, Ordering::Relaxed);

    unsafe {
        tun2proxy::tun2proxy_set_traffic_status_callback(1, Some(traffic_cb), std::ptr::null_mut());
    }

    let proxy = ProxyParameters::try_from(cfg.proxy_url.as_str())
        .map_err(|e| anyhow::anyhow!("invalid proxy URL '{}': {e}", cfg.proxy_url))?;

    let dns = match cfg.dns_strategy.to_ascii_lowercase().as_str() {
        "virtual" => ArgDns::Virtual,
        "over-tcp" | "over_tcp" => ArgDns::OverTcp,
        "direct" => ArgDns::Direct,
        other => {
            log::warn!("unknown dns strategy '{other}', defaulting to virtual");
            ArgDns::Virtual
        }
    };

    let virtual_dns_pool: IpCidr = cfg
        .virtual_dns_pool
        .parse()
        .unwrap_or_else(|_| "198.18.0.0/15".parse().expect("valid default cidr"));

    let mtu = cfg.mtu.clamp(1280, 1500);
    // Crucial macOS performance tweak: advertise TCP MSS = MTU - 40 so macOS doesn't fall back to 512.
    let tcp_mss = mtu.saturating_sub(40);

    let mut tun_config = tun::Configuration::default();
    tun_config
        .address(TUN_IPV4)
        .netmask(TUN_NETMASK)
        .destination(TUN_GATEWAY)
        .mtu(mtu)
        .up();

    // CRITICAL FOR MACOS: macOS utun ALWAYS includes the 4-byte AF_INET/AF_INET6 PI header.
    // `tun` crate MUST have `packet_information(true)` on macOS (matching tun2proxy's main.rs:
    // `cfg!(target_os = "macos")`) so `tun` strips/prepends the 4-byte header cleanly for ipstack!
    #[cfg(any(target_os = "macos", target_os = "ios"))]
    tun_config.platform_config(|p| {
        p.packet_information(true);
    });

    let device = tun::create_as_async(&tun_config)
        .context("failed creating utun device (are you running with administrator privileges?)")?;
    let tun_name = device
        .tun_name()
        .unwrap_or_else(|_| "utun?".to_string());

    emit(TunHelperEvent::Log {
        level: "info".to_string(),
        message: format!(
            "Created {tun_name} (MTU={mtu}, MSS={tcp_mss}, PI=true, DNS={})",
            cfg.dns_strategy
        ),
    });

    // Apply macOS routes & DNS with crash-safe rollback journal.
    let backup: NetworkBackup = setup_macos_routes(
        &tun_name,
        &cfg.bypass,
        &cfg.dns_addr.to_string(),
        cfg.set_system_dns,
        cfg.ipv6_enabled,
        &cfg.backup_path,
    )?;

    emit(TunHelperEvent::Ready {
        tun_name: tun_name.clone(),
    });

    let args = Args {
        proxy,
        tun: Some(tun_name.clone()),
        tun_fd: None,
        close_fd_on_drop: None,
        ipv6_enabled: cfg.ipv6_enabled,
        setup: false,
        dns,
        dns_addr: cfg.dns_addr,
        virtual_dns_pool,
        bypass: vec![],
        mtu,
        tcp_timeout: cfg.tcp_timeout_secs,
        tcp_mss: Some(tcp_mss),
        udp_timeout: cfg.udp_timeout_secs,
        exit_on_fatal_error: false,
        max_sessions: cfg.max_sessions,
        udpgw_server: None,
        udpgw_connections: Some(1),
        udpgw_keepalive: Some(60),
        verbosity: log::LevelFilter::Info,
    };

    // Spawn stats reporter
    let stats_cancel = shutdown.clone();
    let emit_stats = emit.clone();
    let stats_task = tokio::spawn(async move {
        let mut interval = tokio::time::interval(std::time::Duration::from_secs(1));
        loop {
            tokio::select! {
                _ = stats_cancel.cancelled() => break,
                _ = interval.tick() => {
                    emit_stats(TunHelperEvent::Stats {
                        tx_bytes: LAST_TX.load(Ordering::Relaxed),
                        rx_bytes: LAST_RX.load(Ordering::Relaxed),
                    });
                }
            }
        }
    });

    let run_res = tun2proxy::run(device, mtu, args, shutdown.clone()).await;

    shutdown.cancel();
    let _ = stats_task.await;

    // ALWAYS restore routes & DNS before exiting.
    if let Err(e) = restore_from_backup(&backup, &cfg.backup_path) {
        log::error!("failed restoring network configuration: {e}");
    }
    emit(TunHelperEvent::Stopped);

    run_res
        .map(|_| ())
        .map_err(|e| anyhow::anyhow!("tun2proxy exited with error: {e}"))
}
