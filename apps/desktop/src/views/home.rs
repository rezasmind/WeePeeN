use aether_core::countries::find_country;
use aether_core::engine::EngineState;
use aether_core::tun_client::{install_daemon_once, resolve_tun_helper, TunState};
use dioxus::prelude::*;

use crate::format::{format_rate, format_uptime_hms};
use crate::state::{NavTab, UiState};
use crate::views::country_art::CountryArtwork;
use crate::views::flags::{
    CircularFlag, LiveTrafficWave, SignalBars, WorldGlobeBackdrop,
};

/// Sleek dark-navy liquid-glass VPN Home screen with animated aurora atmosphere,
/// orbital power sphere, live sing-box traffic waveform, 3D dotted world globe,
/// and animated country landmark preview pill.
#[component]
pub fn HomeView(state: UiState) -> Element {
    let eng = (state.engine_status)();
    let tun = (state.tun_status)();
    let profile = state.active_profile();
    let cfg = state.config.read().clone();
    let trace_res = (state.last_trace)();
    let history = (state.speed_history)();
    let mut installing = use_signal(|| false);

    let is_connected = eng.state == EngineState::Connected;
    let is_busy = matches!(
        eng.state,
        EngineState::Starting
            | EngineState::Scanning
            | EngineState::Handshaking
            | EngineState::Validating
            | EngineState::Reconnecting
            | EngineState::Stopping
    );
    let tun_active = tun.state == TunState::Active;
    let tun_stuck_stopped =
        is_connected && cfg.tun.enabled && tun.daemon_ready && !tun_active && eng.uptime_secs >= 6;

    let display_code = if is_connected && profile.selected_country.eq_ignore_ascii_case("AUTO") {
        trace_res
            .as_ref()
            .and_then(|r| r.trace.as_ref())
            .and_then(|t| t.loc.as_deref())
            .unwrap_or("AUTO")
            .to_string()
    } else {
        profile.selected_country.clone()
    };
    let country = find_country(&display_code);

    let exit_ip = trace_res
        .as_ref()
        .and_then(|r| r.trace.as_ref())
        .and_then(|t| t.ip.as_deref())
        .unwrap_or("—");

    let ping_text = trace_res
        .as_ref()
        .and_then(|r| r.latency_median_ms)
        .map(|ms| format!("{ms:.0} ms"))
        .unwrap_or_else(|| {
            if is_connected {
                "live".to_string()
            } else {
                "Choose location".to_string()
            }
        });

    let on_power = move |_| {
        let cur = state.engine_status.read().state;
        if cur != EngineState::Stopped && cur != EngineState::Error {
            state.disconnect_now();
        } else {
            state.connect_now();
        }
    };

    let on_install_once = move |_| {
        let mut s = state;
        let Some(helper) = resolve_tun_helper(Some(&s.config.read().tun_helper_path)) else {
            s.notify_error("weepeen-helper binary not found.");
            return;
        };
        installing.set(true);
        spawn(async move {
            match install_daemon_once(&helper).await {
                Ok(()) => {
                    let services = s.services.read().clone();
                    s.tun_status.set(services.tun.poll_status().await);
                    s.notify_info(
                        "sing-box TUN v0.4.1 ready — X.com, YouTube & all apps fly at full speed!",
                    );
                }
                Err(e) => s.notify_error(format!("{e}")),
            }
            installing.set(false);
        });
    };

    let helper_label = if tun.daemon_version.is_some() && !tun.daemon_ready {
        "Update sing-box TUN v0.4.1 (fixes macOS loopback)"
    } else {
        "Enable sing-box TUN once (zero password prompts after)"
    };

    let aurora_top = if is_connected && tun_active {
        "background: radial-gradient(circle, rgba(16, 185, 129, 0.24) 0%, rgba(56, 189, 248, 0.14) 45%, transparent 72%);"
    } else if is_busy {
        "background: radial-gradient(circle, rgba(99, 102, 241, 0.28) 0%, rgba(56, 189, 248, 0.16) 45%, transparent 72%);"
    } else {
        "background: radial-gradient(circle, rgba(79, 141, 255, 0.20) 0%, rgba(109, 93, 252, 0.12) 45%, transparent 72%);"
    };

    rsx! {
        div { class: "relative flex flex-col justify-between min-h-0 flex-1 w-full overflow-y-auto overflow-x-hidden",
            // Ambient Drifting Aurora Blobs
            div {
                class: "absolute -top-24 left-1/2 -translate-x-1/2 w-[380px] h-[300px] rounded-full blur-3xl pointer-events-none anim-aurora-1",
                style: "{aurora_top}",
            }
            div {
                class: "absolute top-40 -right-24 w-[240px] h-[240px] rounded-full blur-3xl pointer-events-none anim-aurora-2",
                style: "background: radial-gradient(circle, rgba(139, 92, 246, 0.16) 0%, transparent 72%);",
            }

            // Top Minimal Header Bar
            div { class: "relative z-20 flex items-center justify-between px-5 pt-1 pb-1 shrink-0",
                div { class: "flex items-center gap-1.5",
                    button {
                        class: "size-9 rounded-full flex items-center justify-center text-white/80 hover:text-white hover:bg-white/10 transition-colors cursor-pointer",
                        title: "Settings",
                        onclick: move |_| {
                            let mut s = state;
                            s.active_tab.set(NavTab::Settings);
                        },
                        svg { class: "size-5", view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "2", stroke_linecap: "round",
                            line { x1: "4", y1: "7", x2: "20", y2: "7" }
                            line { x1: "4", y1: "12", x2: "15", y2: "12" }
                            line { x1: "4", y1: "17", x2: "11", y2: "17" }
                        }
                    }
                    button {
                        class: "px-3 py-1.5 rounded-full bg-white/[0.065] hover:bg-white/[0.13] border border-white/10 flex items-center gap-1.5 text-[11px] font-medium text-white/90 transition-all cursor-pointer",
                        title: "Iran & Custom Routing (DIRECT / PROXY / BLOCK)",
                        onclick: move |_| {
                            let mut s = state;
                            s.active_tab.set(NavTab::Routing);
                        },
                        if profile.routing.bypass_iran {
                            CircularFlag { code: "IR", size: 14 }
                            span { "Iran Direct" }
                        } else {
                            span { "Routing" }
                        }
                    }
                }

                button {
                    class: "bg-white/5 border border-white/10 px-3 py-1.5 rounded-full flex items-center gap-2 text-xs font-semibold text-white hover:scale-[1.03] active:scale-95 transition-transform cursor-pointer",
                    title: "Speed Test & Optimizer",
                    onclick: move |_| {
                        let mut s = state;
                        s.active_tab.set(NavTab::Speed);
                    },
                    svg { width: "18", height: "18", view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "2", stroke_linecap: "round",
                        path { d: "M3 18a10 10 0 1 1 18 0M12 14l5-6" }
                    }
                    span { "Speed" }
                }
            }

            if cfg!(target_os = "macos") && cfg.tun.enabled && !tun.daemon_ready {
                div { class: "relative z-20 mx-5 my-1 wp-glass rounded-2xl px-3.5 py-2 flex items-center justify-between gap-2 shrink-0",
                    div { class: "text-[11px] text-white/85 leading-snug", "{helper_label}" }
                    button {
                        class: "wp-brand-pill shrink-0 px-3 py-1 rounded-full text-[11px] font-semibold text-white cursor-pointer disabled:opacity-50",
                        disabled: installing(),
                        onclick: on_install_once,
                        if installing() { "…" } else { "Enable" }
                    }
                }
            }

            // Upper Hero: Timer + Secured Connection + Orbital Power Sphere + Live Telemetry
            div { class: "relative z-20 flex flex-col items-center pt-1.5 px-6 shrink-0",
                div { class: "text-[34px] font-bold tracking-tight tabular-nums leading-none text-white",
                    "{format_uptime_hms(eng.uptime_secs)}"
                }

                div { class: "flex items-center gap-2 mt-2 text-xs font-medium",
                    div { class: "flex items-center gap-1.5",
                        svg {
                            class: format!(
                                "size-3.5 {}",
                                if is_connected && tun_active { "text-emerald-400" } else if is_connected || is_busy { "text-sky-400 animate-pulse" } else { "text-slate-400" }
                            ),
                            view_box: "0 0 24 24",
                            fill: "currentColor",
                            path { d: "M12 2L4 5v6.09c0 5.05 3.41 9.76 8 10.91 4.59-1.15 8-5.86 8-10.91V5l-8-3zm-1.06 13.54L7.4 12l1.41-1.41 2.12 2.12 4.24-4.24 1.41 1.41-5.64 5.66z" }
                        }
                        span {
                            class: if is_connected && tun_active {
                                "text-emerald-400"
                            } else if is_connected || is_busy {
                                "text-sky-300"
                            } else {
                                "text-slate-400"
                            },
                            if is_connected && tun_active {
                                "Secured Connection"
                            } else if is_connected && !cfg.tun.enabled {
                                "Proxy Active"
                            } else if is_connected && !matches!(tun.state, TunState::Starting) && tun_stuck_stopped {
                                "VPN inactive · Local proxy only"
                            } else if is_connected {
                                "Activating sing-box TUN…"
                            } else if is_busy {
                                "Securing Connection…"
                            } else {
                                "Not Protected"
                            }
                        }
                    }
                    if tun_active && !tun.engine.is_empty() {
                        span { class: "px-2 py-0.5 rounded-full bg-emerald-400/12 border border-emerald-400/30 text-[10px] font-mono text-emerald-300",
                            "{tun.engine}"
                        }
                    } else if tun_stuck_stopped {
                        button {
                            class: "px-2.5 py-0.5 rounded-full bg-sky-500/20 hover:bg-sky-500/35 border border-sky-400/40 text-[10px] font-semibold text-sky-200 cursor-pointer",
                            onclick: move |_| state.activate_tun_for_current_engine(),
                            "Retry TUN"
                        }
                    }
                }

                // Giant Matte-Glass Power Orb with Orbital Satellites & Sonar Ripples
                div { class: "relative flex items-center justify-center mt-9 mb-9",
                    div { class: "absolute size-52 rounded-full border border-white/[0.05] pointer-events-none" }
                    div { class: "absolute size-42 rounded-full border border-white/[0.075] pointer-events-none" }

                    div { class: "absolute size-42 pointer-events-none anim-orbit",
                        div {
                            class: format!(
                                "absolute -top-1 left-1/2 -translate-x-1/2 size-2 rounded-full {}",
                                if is_connected { "bg-emerald-400 shadow-[0_0_12px_#4ade80]" } else { "bg-sky-400/70 shadow-[0_0_10px_#38bdf8]" }
                            )
                        }
                    }
                    div { class: "absolute size-52 pointer-events-none anim-orbit-rev",
                        div {
                            class: format!(
                                "absolute -bottom-0.5 left-1/2 size-1.5 rounded-full {}",
                                if is_connected { "bg-sky-300 shadow-[0_0_10px_#7dd3fc]" } else { "bg-indigo-400/60" }
                            )
                        }
                    }

                    if is_connected || is_busy {
                        div {
                            class: format!(
                                "absolute size-34 rounded-full border pointer-events-none anim-radar-1 {}",
                                if is_connected { "border-emerald-400/60" } else { "border-indigo-400/65" }
                            )
                        }
                        div {
                            class: format!(
                                "absolute size-34 rounded-full border pointer-events-none anim-radar-2 {}",
                                if is_connected { "border-sky-400/45" } else { "border-sky-400/50" }
                            )
                        }
                    }

                    button {
                        class: format!(
                            "relative size-34 rounded-full flex items-center justify-center transition-all duration-300 cursor-pointer hover:scale-[1.04] active:scale-95 {}",
                            if is_connected {
                                "wp-power-btn wp-power-btn-on"
                            } else if is_busy {
                                "wp-power-btn wp-power-btn-busy"
                            } else {
                                "wp-power-btn"
                            }
                        ),
                        onclick: on_power,
                        svg {
                            class: format!(
                                "size-11 text-white transition-transform drop-shadow-[0_2px_10px_rgba(255,255,255,0.35)] {}",
                                if is_busy { "animate-pulse" } else { "" }
                            ),
                            view_box: "0 0 24 24",
                            fill: "none",
                            stroke: "currentColor",
                            stroke_width: "2.3",
                            stroke_linecap: "round",
                            stroke_linejoin: "round",
                            path { d: "M12 2.5v9.5" }
                            path { d: "M18.36 6.64a9 9 0 1 1-12.73 0" }
                        }
                    }
                }

                div { class: "flex flex-col items-center gap-1",
                    div {
                        class: format!(
                            "text-[18px] font-semibold tracking-tight {}",
                            if is_connected {
                                "text-emerald-400"
                            } else if is_busy {
                                "text-sky-300"
                            } else {
                                "text-white/75"
                            }
                        ),
                        if is_connected {
                            "Connected"
                        } else if is_busy {
                            "Connecting…"
                        } else {
                            "Disconnected"
                        }
                    }
                    div { class: "flex items-center gap-1.5 text-xs text-white/65 font-mono",
                        svg { class: "size-3 text-indigo-400", view_box: "0 0 24 24", fill: "currentColor",
                            path { d: "M12 2L2 9l10 13L22 9 12 2z" }
                        }
                        if is_connected && !cfg.tun.enabled {
                            "SOCKS5 {eng.socks_addr.as_deref().unwrap_or_default()}"
                        } else if is_connected {
                            "{exit_ip}"
                        } else {
                            "{country.name}"
                        }
                    }

                    if is_connected && tun_active {
                        div { class: "flex items-center gap-3 mt-1.5 px-3 py-1 rounded-full bg-white/[0.05] border border-white/[0.08] text-[10px] font-mono",
                            span { class: "text-emerald-300", "↓ {format_rate(tun.rx_bps)}" }
                            div { class: "w-14",
                                LiveTrafficWave { samples: history.clone(), active: true, height: 14 }
                            }
                            span { class: "text-indigo-300", "↑ {format_rate(tun.tx_bps)}" }
                        }
                    }
                }
            }

            // Lower Half: Vivid 3D Dotted World Globe + Floating Glass Pin Card + Landmark Selector Pill
            div { class: "relative w-full min-h-[205px] flex-1 flex flex-col justify-end",
                div {
                    class: "absolute inset-0 z-0 cursor-pointer overflow-hidden",
                    onclick: move |_| {
                        let mut s = state;
                        s.active_tab.set(NavTab::Locations);
                    },
                    WorldGlobeBackdrop { country_code: country.code, connected: is_connected }
                }

                div { class: "relative z-20 px-5 pb-5",
                    button {
                        class: "relative overflow-hidden wp-glass-pill w-full rounded-[26px] px-4 py-3 flex items-center justify-between gap-3 hover:bg-white/[0.12] active:scale-[0.985] transition-all cursor-pointer",
                        onclick: move |_| {
                            let mut s = state;
                            s.active_tab.set(NavTab::Locations);
                        },
                        div { class: "absolute right-0 top-0 bottom-0 w-36 opacity-30 pointer-events-none",
                            CountryArtwork { code: country.code, class: "w-full h-full" }
                        }
                        div { class: "relative z-10 flex items-center gap-3.5",
                            CircularFlag { code: country.code, size: 42 }
                            div { class: "text-left",
                                div { class: "text-[15px] font-semibold text-white leading-tight", "{country.name}" }
                                div { class: "text-[11px] text-white/65 font-mono mt-0.5",
                                    if is_connected {
                                        "IP {exit_ip}"
                                    } else {
                                        "{country.subtitle}"
                                    }
                                }
                                div { class: "flex items-center gap-1.5 mt-1 text-[11px] text-white/85",
                                    if is_connected { SignalBars { active: true } }
                                    span { class: "font-mono", "{ping_text}" }
                                }
                            }
                        }
                        svg { class: "relative z-10 size-5 text-white/75 shrink-0", view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "2", stroke_linecap: "round", stroke_linejoin: "round",
                            path { d: "M9 18l6-6-6-6" }
                        }
                    }
                }
            }
        }
    }
}
