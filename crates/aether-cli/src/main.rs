use std::path::PathBuf;

use anyhow::{Context, Result};
use clap::{Parser, Subcommand};
use tokio_util::sync::CancellationToken;

use aether_core::config::{AetherProfile, AppConfig};
use aether_core::engine::AetherEngine;
use aether_core::identity;
use aether_core::resolve_aether_binary;
use aether_core::scanner::{scan_endpoints, ProbeKind, ScanOptions};
use aether_core::speedtest::{race_profiles, run_speedtest};
use aether_core::tun_client::{resolve_tun_helper, TunClient};

#[derive(Parser)]
#[command(name = "aether-vpn-cli", about = "Headless CLI for Aether VPN (macOS)")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// List configured profiles and active profile.
    Profiles,
    /// Show the exact `aether` command generated for a profile.
    Preview {
        #[arg(long)]
        profile: Option<String>,
    },
    /// Scan Cloudflare WARP/MASQUE edges for fastest QUIC/TCP RTT & jitter.
    Scan {
        #[arg(long, default_value_t = 60)]
        max_candidates: usize,
        #[arg(long, default_value_t = 32)]
        concurrency: usize,
        #[arg(long, default_value_t = 2)]
        samples: usize,
        #[arg(long, default_value_t = 900)]
        timeout_ms: u64,
        #[arg(long, default_value = "both")]
        probe: String,
        #[arg(long)]
        json: bool,
    },
    /// Run a speed test directly or through a SOCKS5/HTTP proxy.
    Speedtest {
        #[arg(long)]
        proxy: Option<String>,
        #[arg(long, default_value_t = 10)]
        download_mb: usize,
        #[arg(long, default_value_t = 2)]
        upload_mb: usize,
        #[arg(long, default_value_t = 5)]
        latency_samples: usize,
        #[arg(long)]
        json: bool,
    },
    /// Race profiles on isolated local ports to find the fastest combination.
    Race {
        #[arg(long, default_value_t = 5)]
        download_mb: usize,
        #[arg(long, default_value_t = 1)]
        upload_mb: usize,
        #[arg(long, default_value_t = 35)]
        connect_timeout: u64,
        #[arg(long)]
        json: bool,
    },
    /// List discovered Aether identities and lastconn metadata.
    Identities,
    /// Start a profile (optionally with macOS TUN).
    Connect {
        #[arg(long)]
        profile: Option<String>,
        #[arg(long)]
        tun: bool,
    },
    /// Emergency restore of macOS routes and DNS.
    RestoreNetwork,
}

fn pick_profile(cfg: &AppConfig, selector: Option<&str>) -> Result<AetherProfile> {
    if let Some(sel) = selector {
        cfg.profiles
            .iter()
            .find(|p| p.id == sel || p.remarks.eq_ignore_ascii_case(sel))
            .cloned()
            .with_context(|| format!("profile '{sel}' not found"))
    } else {
        cfg.active_profile()
            .cloned()
            .context("no profiles configured")
    }
}

#[tokio::main]
async fn main() -> Result<()> {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();
    let cli = Cli::parse();
    let cfg = AppConfig::load()?;

    match cli.command {
        Commands::Profiles => {
            for p in &cfg.profiles {
                let mark = if p.id == cfg.active_profile_id {
                    "*"
                } else {
                    " "
                };
                println!(
                    "{mark} {} [{}] — {} {:?} (sni={}, bind={})",
                    p.remarks,
                    p.id,
                    p.protocol.label(),
                    p.transport,
                    p.tls.masque_sni,
                    p.bind
                );
            }
        }
        Commands::Preview { profile } => {
            let p = pick_profile(&cfg, profile.as_deref())?;
            let bin = resolve_aether_binary(Some(&cfg.aether_binary_path))
                .map(|b| b.to_string_lossy().to_string())
                .unwrap_or_else(|| "aether".to_string());
            println!("{}", p.to_command_preview(&bin));
        }
        Commands::Scan {
            max_candidates,
            concurrency,
            samples,
            timeout_ms,
            probe,
            json,
        } => {
            let probe_kind = match probe.to_ascii_lowercase().as_str() {
                "tcp" => ProbeKind::Tcp,
                "quic" | "udp" => ProbeKind::QuicUdp,
                _ => ProbeKind::Both,
            };
            let opts = ScanOptions {
                max_candidates,
                concurrency,
                samples_per_endpoint: samples,
                timeout_ms,
                probe_kind,
                ..Default::default()
            };
            let cancel = CancellationToken::new();
            let results = scan_endpoints(opts, cancel, move |prog| {
                if !json && (prog.completed % 10 == 0 || prog.completed == prog.total) {
                    eprintln!(
                        "scan {}/{} ({} responsive, best={})",
                        prog.completed,
                        prog.total,
                        prog.responsive,
                        prog.best_addr.as_deref().unwrap_or("-")
                    );
                }
            })
            .await;

            if json {
                println!("{}", serde_json::to_string_pretty(&results)?);
            } else {
                println!(
                    "{:<22} {:>9} {:>9} {:>8} {:>7} {:>7}",
                    "ENDPOINT", "QUIC ms", "TCP ms", "JITTER", "LOSS%", "SCORE"
                );
                for r in results.iter().take(20) {
                    println!(
                        "{:<22} {:>9} {:>9} {:>8.1} {:>6.0}% {:>7.1}",
                        r.addr,
                        r.quic_rtt_ms
                            .map(|v| format!("{v:.1}"))
                            .unwrap_or_else(|| "-".into()),
                        r.tcp_rtt_ms
                            .map(|v| format!("{v:.1}"))
                            .unwrap_or_else(|| "-".into()),
                        r.jitter_ms,
                        r.loss_pct,
                        r.score
                    );
                }
            }
        }
        Commands::Speedtest {
            proxy,
            download_mb,
            upload_mb,
            latency_samples,
            json,
        } => {
            let cancel = CancellationToken::new();
            let res = run_speedtest(
                proxy.as_deref(),
                download_mb,
                upload_mb,
                latency_samples,
                cancel,
            )
            .await;
            if json {
                println!("{}", serde_json::to_string_pretty(&res)?);
            } else if let Some(err) = res.error {
                println!("ERROR: {err}");
            } else {
                if let Some(t) = res.trace {
                    println!(
                        "Exit: ip={} colo={} loc={} warp={} http={}",
                        t.ip.as_deref().unwrap_or("-"),
                        t.colo.as_deref().unwrap_or("-"),
                        t.loc.as_deref().unwrap_or("-"),
                        t.warp.as_deref().unwrap_or("-"),
                        t.http.as_deref().unwrap_or("-"),
                    );
                }
                println!(
                    "Latency: min={}ms median={}ms p95={}ms jitter={}ms",
                    fmt_opt(res.latency_min_ms),
                    fmt_opt(res.latency_median_ms),
                    fmt_opt(res.latency_p95_ms),
                    fmt_opt(res.jitter_ms),
                );
                println!(
                    "Download: {} Mbps ({} bytes) | Upload: {} Mbps ({} bytes) | Score: {:.1}",
                    fmt_opt(res.download_mbps),
                    res.download_bytes,
                    fmt_opt(res.upload_mbps),
                    res.upload_bytes,
                    res.score
                );
            }
        }
        Commands::Race {
            download_mb,
            upload_mb,
            connect_timeout,
            json,
        } => {
            let bin = resolve_aether_binary(Some(&cfg.aether_binary_path))
                .context("could not locate `aether` binary")?;
            let cancel = CancellationToken::new();
            let results = race_profiles(
                &bin,
                cfg.profiles.clone(),
                download_mb,
                upload_mb,
                connect_timeout,
                cancel,
                |entry| {
                    if !json {
                        eprintln!(
                            "tested {:<20} ok={:<5} dl={} Mbps lat={} ms score={:.1}",
                            entry.remarks,
                            entry.ok,
                            fmt_opt(entry.speedtest.download_mbps),
                            fmt_opt(entry.speedtest.latency_median_ms),
                            entry.speedtest.score
                        );
                    }
                },
            )
            .await;
            if json {
                println!("{}", serde_json::to_string_pretty(&results)?);
            } else {
                println!(
                    "\n{:<20} {:<10} {:>6} {:>10} {:>10} {:>9} {:>7}",
                    "PROFILE", "PROTO", "TRANS", "DL Mbps", "UL Mbps", "LAT ms", "SCORE"
                );
                for r in &results {
                    println!(
                        "{:<20} {:<10} {:>6} {:>10} {:>10} {:>9} {:>7.1}",
                        r.remarks,
                        r.protocol,
                        r.transport,
                        fmt_opt(r.speedtest.download_mbps),
                        fmt_opt(r.speedtest.upload_mbps),
                        fmt_opt(r.speedtest.latency_median_ms),
                        r.speedtest.score
                    );
                }
            }
        }
        Commands::Identities => {
            let list = identity::discover_identities(&[]);
            for id in list {
                println!(
                    "{} [{}] dev={} v4={} ep={}",
                    id.path,
                    id.kind,
                    id.device_id.as_deref().unwrap_or("-"),
                    id.ipv4.as_deref().unwrap_or("-"),
                    id.endpoint.as_deref().unwrap_or("-")
                );
            }
            if let Some(lc) = identity::read_lastconn("") {
                println!(
                    "\nlastconn ({}): peer={} profile={} carrier={} sni={} opener={}",
                    lc.path,
                    lc.peer.as_deref().unwrap_or("-"),
                    lc.profile.as_deref().unwrap_or("-"),
                    lc.carrier.as_deref().unwrap_or("-"),
                    lc.sni.as_deref().unwrap_or("-"),
                    lc.opener.as_deref().unwrap_or("-"),
                );
            }
        }
        Commands::Connect { profile, tun } => {
            let p = pick_profile(&cfg, profile.as_deref())?;
            let bin = resolve_aether_binary(Some(&cfg.aether_binary_path))
                .context("could not locate `aether` binary")?;
            let engine = AetherEngine::new();
            engine
                .start(&bin, &p, None, |entry| {
                    println!("[{} {}] {}", entry.timestamp, entry.level, entry.message);
                })
                .await?;

            let tun_client = TunClient::new();
            if tun {
                let helper = resolve_tun_helper(Some(&cfg.tun_helper_path))
                    .unwrap_or_else(|| PathBuf::from("aether-tun-helper"));
                let socks_url = format!("socks5://{}", p.bind);
                let mut bypass = Vec::new();
                if let Some(lc) = identity::read_lastconn(&p.advanced.masque_config_path) {
                    if let Some(peer) = lc.peer {
                        if let Some((ip, _)) = peer.rsplit_once(':') {
                            bypass.push(ip.to_string());
                        }
                    }
                }
                tun_client
                    .start(&helper, &socks_url, &cfg.tun, &p.routing, &bypass, |evt| {
                        println!("[TUN] {evt:?}");
                    })
                    .await?;
            }

            println!("Press Ctrl+C to disconnect...");
            tokio::signal::ctrl_c().await?;
            if tun {
                let _ = tun_client.stop().await;
            }
            let _ = engine.stop().await;
        }
        Commands::RestoreNetwork => {
            let helper = resolve_tun_helper(Some(&cfg.tun_helper_path))
                .context("could not locate `aether-tun-helper`")?;
            let out = TunClient::restore_network_emergency(&helper).await?;
            println!("{out}");
        }
    }

    Ok(())
}

fn fmt_opt(v: Option<f64>) -> String {
    v.map(|x| format!("{x:.1}"))
        .unwrap_or_else(|| "-".to_string())
}
