use std::io::Write;
use std::net::IpAddr;
use std::path::{Path, PathBuf};

use anyhow::Result;
use clap::{Parser, Subcommand};
use parking_lot::Mutex;
use tokio_util::sync::CancellationToken;

use aether_tun::backup::DEFAULT_BACKUP_PATH;
use aether_tun::daemon::{run_daemon, DAEMON_SOCKET_PATH};
use aether_tun::engine::{run_macos_tun, TunHelperEvent, TunRunConfig};
use aether_tun::macos_net::emergency_cleanup;

#[derive(Parser)]
#[command(
    name = "weepeen-helper",
    about = "Privileged macOS utun helper & LaunchDaemon for WeePeeN"
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Run as persistent LaunchDaemon listening on a local Unix socket (install once, zero prompts after!).
    Daemon {
        #[arg(long, default_value = DAEMON_SOCKET_PATH)]
        socket: PathBuf,
        #[arg(long, default_value = DEFAULT_BACKUP_PATH)]
        backup_file: PathBuf,
    },
    /// Create utun directly in foreground, configure routes/DNS with rollback journal, and bridge to SOCKS5.
    Run {
        #[arg(long)]
        proxy: String,
        #[arg(long, default_value_t = 1350)]
        mtu: u16,
        #[arg(long, default_value = "virtual")]
        dns: String,
        #[arg(long, default_value = "1.1.1.1")]
        dns_addr: IpAddr,
        #[arg(long, default_value = "198.18.0.0/15")]
        virtual_dns_pool: String,
        #[arg(long)]
        set_system_dns: bool,
        #[arg(long)]
        ipv6: bool,
        #[arg(long, default_value_t = 600)]
        tcp_timeout: u64,
        #[arg(long, default_value_t = 30)]
        udp_timeout: u64,
        #[arg(long, default_value_t = 512)]
        max_sessions: usize,
        #[arg(long)]
        bypass: Vec<String>,
        #[arg(long, default_value = DEFAULT_BACKUP_PATH)]
        backup_file: PathBuf,
        #[arg(long)]
        json_events: bool,
        #[arg(long)]
        event_file: Option<PathBuf>,
        #[arg(long)]
        pid_file: Option<PathBuf>,
    },
    /// Emergency restore of routes and DNS from the rollback journal.
    Cleanup {
        #[arg(long, default_value = DEFAULT_BACKUP_PATH)]
        backup_file: PathBuf,
    },
}

fn emit_json(evt: &TunHelperEvent, json_stdout: bool, file: &Option<Mutex<std::fs::File>>) {
    let Ok(line) = serde_json::to_string(evt) else {
        return;
    };
    if json_stdout {
        let mut out = std::io::stdout();
        let _ = writeln!(out, "{line}");
        let _ = out.flush();
    }
    if let Some(f) = file {
        let mut guard = f.lock();
        let _ = writeln!(guard, "{line}");
        let _ = guard.flush();
    }
}

#[tokio::main]
async fn main() -> Result<()> {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();
    let cli = Cli::parse();

    match cli.command {
        Commands::Daemon {
            socket,
            backup_file,
        } => run_daemon(&socket, backup_file).await,
        Commands::Cleanup { backup_file } => {
            let msg = emergency_cleanup(&backup_file)?;
            println!("{msg}");
            Ok(())
        }
        Commands::Run {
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
            backup_file,
            json_events,
            event_file,
            pid_file,
        } => {
            if let Some(ref pf) = pid_file {
                write_pid_file(pf);
            }

            let file_sink = event_file.as_ref().and_then(|p| {
                std::fs::OpenOptions::new()
                    .create(true)
                    .append(true)
                    .open(p)
                    .ok()
                    .map(Mutex::new)
            });

            let sink = std::sync::Arc::new(file_sink);
            let emit = move |evt: TunHelperEvent| {
                emit_json(&evt, json_events, &sink);
            };

            let shutdown = CancellationToken::new();
            let sig_cancel = shutdown.clone();
            tokio::spawn(async move {
                #[cfg(unix)]
                {
                    let mut sigterm =
                        tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
                            .expect("install SIGTERM handler");
                    tokio::select! {
                        _ = tokio::signal::ctrl_c() => {}
                        _ = sigterm.recv() => {}
                    }
                }
                #[cfg(not(unix))]
                {
                    let _ = tokio::signal::ctrl_c().await;
                }
                sig_cancel.cancel();
            });

            let cfg = TunRunConfig {
                proxy_url: proxy,
                mtu,
                dns_strategy: dns,
                dns_addr,
                virtual_dns_pool,
                set_system_dns,
                ipv6_enabled: ipv6,
                tcp_timeout_secs: tcp_timeout,
                udp_timeout_secs: udp_timeout,
                max_sessions,
                bypass,
                backup_path: backup_file,
            };

            let res = run_macos_tun(cfg, shutdown, emit.clone()).await;
            if let Some(ref pf) = pid_file {
                let _ = std::fs::remove_file(pf);
            }
            if let Err(ref e) = res {
                emit(TunHelperEvent::Error {
                    message: e.to_string(),
                });
            }
            res
        }
    }
}

fn write_pid_file(path: &Path) {
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let _ = std::fs::write(path, std::process::id().to_string());
}
