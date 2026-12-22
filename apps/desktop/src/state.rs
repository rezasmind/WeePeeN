use std::sync::Arc;

use aether_core::config::{AetherProfile, AppConfig};
use aether_core::engine::{AetherEngine, EngineState, EngineStatus, LogEntry};
use aether_core::identity::{self, IdentityInfo, LastConnInfo};
use aether_core::resolve_aether_binary;
use aether_core::routes;
use aether_core::scanner::{EndpointResult, ScanProgress};
use aether_core::speedtest::{run_speedtest, ProfileRaceEntry, SpeedTestResult};
use aether_core::sysproxy;
use aether_core::tun_client::{resolve_tun_helper, TunClient, TunState, TunStatus};
use dioxus::prelude::*;
use tokio_util::sync::CancellationToken;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NavTab {
    Home,
    Locations,
    Routing,
    Speed,
    Settings,
}

#[derive(Clone)]
pub struct AppServices {
    pub engine: Arc<AetherEngine>,
    pub tun: Arc<TunClient>,
}

impl AppServices {
    pub fn new() -> Self {
        Self {
            engine: Arc::new(AetherEngine::new()),
            tun: Arc::new(TunClient::new()),
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
pub struct UiState {
    pub services: Signal<AppServices>,
    pub config: Signal<AppConfig>,
    pub active_tab: Signal<NavTab>,
    pub dark_mode: Signal<bool>,
    pub show_advanced: Signal<bool>,
    pub engine_status: Signal<EngineStatus>,
    pub tun_status: Signal<TunStatus>,
    pub connect_gen: Signal<u64>,
    pub logs: Signal<Vec<LogEntry>>,
    pub last_trace: Signal<Option<SpeedTestResult>>,
    pub speedtest_running: Signal<bool>,
    pub scan_running: Signal<bool>,
    pub scan_progress: Signal<Option<ScanProgress>>,
    pub scan_results: Signal<Vec<EndpointResult>>,
    pub scan_cancel: Signal<Option<CancellationToken>>,
    pub race_running: Signal<bool>,
    pub race_results: Signal<Vec<ProfileRaceEntry>>,
    pub identities: Signal<Vec<IdentityInfo>>,
    pub lastconn: Signal<Option<LastConnInfo>>,
    pub sysproxy_active: Signal<Option<String>>,
    pub speed_history: Signal<Vec<(u64, u64)>>,
    pub banner_error: Signal<Option<String>>,
    pub banner_info: Signal<Option<String>>,
}

impl UiState {
    pub fn init() -> Self {
        let cfg = AppConfig::load().unwrap_or_default();
        #[cfg(windows)]
        let cfg = {
            let mut cfg = cfg;
            cfg.tun.enabled = false;
            cfg
        };
        let masque_path = cfg
            .active_profile()
            .map(|p| p.advanced.masque_config_path.clone())
            .unwrap_or_default();
        let ids = identity::discover_identities(&[]);
        let lc = identity::read_lastconn(&masque_path);

        Self {
            services: use_signal(AppServices::new),
            config: use_signal(move || cfg),
            active_tab: use_signal(|| NavTab::Home),
            dark_mode: use_signal(|| true),
            show_advanced: use_signal(|| false),
            engine_status: use_signal(EngineStatus::default),
            tun_status: use_signal(TunStatus::default),
            connect_gen: use_signal(|| 0u64),
            logs: use_signal(Vec::new),
            last_trace: use_signal(|| None),
            speedtest_running: use_signal(|| false),
            scan_running: use_signal(|| false),
            scan_progress: use_signal(|| None),
            scan_results: use_signal(Vec::new),
            scan_cancel: use_signal(|| None),
            race_running: use_signal(|| false),
            race_results: use_signal(Vec::new),
            identities: use_signal(move || ids),
            lastconn: use_signal(move || lc),
            sysproxy_active: use_signal(|| None),
            speed_history: use_signal(|| vec![(0, 0); 28]),
            banner_error: use_signal(|| None),
            banner_info: use_signal(|| None),
        }
    }

    pub fn save_config(mut self) {
        let cfg = self.config.read().clone();
        if let Err(e) = cfg.save() {
            self.banner_error
                .set(Some(format!("Could not save settings: {e}")));
        }
    }

    pub fn active_profile(&self) -> AetherProfile {
        self.config
            .read()
            .active_profile()
            .cloned()
            .unwrap_or_else(AetherProfile::preset_w1)
    }

    pub fn mutate_active_profile(mut self, f: impl FnOnce(&mut AetherProfile)) {
        {
            let mut cfg = self.config.write();
            let active_id = cfg.active_profile_id.clone();
            if let Some(p) = cfg.profiles.iter_mut().find(|p| p.id == active_id) {
                f(p);
            }
        }
        self.save_config();
    }

    pub fn refresh_identities(mut self) {
        let masque_path = self.active_profile().advanced.masque_config_path.clone();
        self.identities.set(identity::discover_identities(&[]));
        self.lastconn.set(identity::read_lastconn(&masque_path));
    }

    pub fn notify_info(mut self, msg: impl Into<String>) {
        self.banner_error.set(None);
        self.banner_info.set(Some(msg.into()));
    }

    pub fn notify_error(mut self, msg: impl Into<String>) {
        self.banner_info.set(None);
        self.banner_error.set(Some(msg.into()));
    }

    pub fn disconnect_now(mut self) {
        let next_gen = *self.connect_gen.read() + 1;
        self.connect_gen.set(next_gen);
        let services = self.services.read().clone();
        spawn(async move {
            if services.tun.is_running() || self.tun_status.read().state == TunState::Active {
                let _ = services.tun.stop().await;
            }
            let prev_svc = self.sysproxy_active.read().clone();
            if let Some(svc) = prev_svc {
                let _ = sysproxy::disable_socks_proxy(Some(&svc));
                self.sysproxy_active.set(None);
            }
            let _ = services.engine.stop().await;
            self.engine_status.set(services.engine.status());
            self.tun_status.set(services.tun.poll_status().await);
            self.speed_history.set(vec![(0, 0); 28]);
            self.banner_error.set(None);
        });
    }

    /// Starts sing-box TUN against the currently connected Aether proxy (used both after connect
    /// and by the 1-tap Retry TUN button if anything ever interrupted TUN activation).
    pub fn activate_tun_for_current_engine(mut self) {
        let services = self.services.read().clone();
        let prof = self.active_profile();
        let app_cfg = self.config.read().clone();
        let eng_status = services.engine.status();
        if eng_status.state != EngineState::Connected {
            return;
        }
        let actual_bind = eng_status.socks_addr.unwrap_or_else(|| prof.bind.clone());
        let Some(helper) = resolve_tun_helper(Some(&app_cfg.tun_helper_path)) else {
            self.notify_error("weepeen-helper binary not found.");
            return;
        };

        spawn(async move {
            let socks_url = format!("socks5://{actual_bind}");
            let mut bypass = routes::custom_direct_ipv4_cidrs(&prof.routing);
            if let Some(lc) = identity::read_lastconn(&prof.advanced.masque_config_path) {
                if let Some(peer) = lc.peer {
                    if let Some((ip, _)) = peer.rsplit_once(':') {
                        bypass.push(ip.to_string());
                    }
                }
            }
            if let Some(ref ap) = services.engine.status().active_peer {
                if let Some((ip, _)) = ap.rsplit_once(':') {
                    bypass.push(ip.to_string());
                }
            }
            match services
                .tun
                .start(
                    &helper,
                    &socks_url,
                    &app_cfg.tun,
                    &prof.routing,
                    &bypass,
                    |_| {},
                )
                .await
            {
                Ok(()) => {
                    self.tun_status.set(services.tun.poll_status().await);
                }
                Err(e) => {
                    self.notify_error(format!("TUN error: {e}"));
                }
            }
        });
    }

    pub fn connect_now(mut self) {
        let my_gen = *self.connect_gen.read() + 1;
        self.connect_gen.set(my_gen);

        let services = self.services.read().clone();
        let prof = self.active_profile();
        let app_cfg = self.config.read().clone();

        let Some(bin) = resolve_aether_binary(Some(&app_cfg.aether_binary_path)) else {
            self.notify_error("Aether engine binary not found.");
            return;
        };

        self.banner_error.set(None);
        self.banner_info.set(None);
        self.last_trace.set(None);

        spawn(async move {
            if services.tun.is_running() || self.tun_status.read().state == TunState::Active {
                let _ = services.tun.stop().await;
            }
            if *self.connect_gen.read() != my_gen {
                return;
            }

            if let Err(e) = services.engine.start(&bin, &prof, None, |_| {}).await {
                self.notify_error(format!("Failed starting WeePeeN: {e}"));
                return;
            }
            self.engine_status.set(services.engine.status());

            // Wait up to 180s (handles slow NAT64/Psiphon country handshakes cleanly)
            let engine_wait = services.engine.clone();
            let mut ready = false;
            for _ in 0..450 {
                if *self.connect_gen.read() != my_gen {
                    return;
                }
                let s = engine_wait.status().state;
                if s == EngineState::Connected {
                    ready = true;
                    break;
                }
                if s == EngineState::Stopped || s == EngineState::Error {
                    break;
                }
                tokio::time::sleep(std::time::Duration::from_millis(400)).await;
            }

            if *self.connect_gen.read() != my_gen {
                return;
            }

            if !ready {
                let err = engine_wait
                    .status()
                    .last_error
                    .unwrap_or_else(|| "Timed out connecting to server — please try again.".to_string());
                let _ = services.engine.stop().await;
                self.notify_error(err);
                return;
            }

            let actual_bind = engine_wait
                .status()
                .socks_addr
                .unwrap_or_else(|| prof.bind.clone());
            let proxy_url = format!("socks5h://{actual_bind}");

            let mut trace_state = self;
            let trace_proxy = proxy_url.clone();
            spawn(async move {
                let res =
                    run_speedtest(Some(&trace_proxy), 0, 0, 3, CancellationToken::new()).await;
                if res.error.is_none() {
                    trace_state.last_trace.set(Some(res));
                }
            });

            if app_cfg.tun.enabled {
                self.activate_tun_for_current_engine();
            } else if app_cfg.tun.enable_system_proxy_fallback {
                if let Ok(addr) = actual_bind.parse::<std::net::SocketAddr>() {
                    if let Ok(svc) =
                        sysproxy::enable_socks_proxy(&addr.ip().to_string(), addr.port())
                    {
                        self.sysproxy_active.set(Some(svc));
                    }
                }
            }
        });
    }
}
