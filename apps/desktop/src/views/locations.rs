use aether_core::countries::{find_country, CountryMethod, COUNTRIES};
use aether_core::engine::EngineState;
use dioxus::prelude::*;

use crate::format::format_rate;
use crate::state::{NavTab, UiState};
use crate::views::country_art::CountryArtwork;
use crate::views::flags::{CircularFlag, LiveTrafficWave, SignalBars};

/// Sleek Server / Country Selection screen with animated scenic country landmark artwork,
/// live Download / Ping / Upload + waveform hero card, signature pill action bar,
/// and clean grouped country rows with circular flags.
#[component]
pub fn LocationsView(state: UiState) -> Element {
    let mut query = use_signal(String::new);

    let eng = (state.engine_status)();
    let tun = (state.tun_status)();
    let profile = state.active_profile();
    let trace_res = (state.last_trace)();
    let history = (state.speed_history)();
    let is_connected = eng.state == EngineState::Connected;
    let is_busy = matches!(
        eng.state,
        EngineState::Starting
            | EngineState::Scanning
            | EngineState::Handshaking
            | EngineState::Validating
    );

    let active_country = find_country(&profile.selected_country);
    let exit_ip = trace_res
        .as_ref()
        .and_then(|r| r.trace.as_ref())
        .and_then(|t| t.ip.as_deref())
        .unwrap_or("—");

    let dl_display = if tun.rx_bps > 0 {
        format_rate(tun.rx_bps)
    } else if let Some(mbps) = trace_res.as_ref().and_then(|r| r.download_mbps) {
        format!("{mbps:.0}mbps")
    } else {
        "0mbps".to_string()
    };

    let ul_display = if tun.tx_bps > 0 {
        format_rate(tun.tx_bps)
    } else if let Some(mbps) = trace_res.as_ref().and_then(|r| r.upload_mbps) {
        format!("{mbps:.0}mbps")
    } else {
        "0mbps".to_string()
    };

    let ping_display = trace_res
        .as_ref()
        .and_then(|r| r.latency_median_ms)
        .map(|ms| format!("{ms:.0}ms"))
        .unwrap_or_else(|| "—".to_string());

    let q = query().to_ascii_lowercase();

    let fast_servers: Vec<_> = COUNTRIES
        .iter()
        .filter(|c| matches!(c.method, CountryMethod::Auto | CountryMethod::Nat64Fast))
        .filter(|c| {
            q.is_empty()
                || c.name.to_ascii_lowercase().contains(&q)
                || c.code.to_ascii_lowercase().contains(&q)
        })
        .copied()
        .collect();

    let world_servers: Vec<_> = COUNTRIES
        .iter()
        .filter(|c| c.method == CountryMethod::H3Handoff)
        .filter(|c| {
            q.is_empty()
                || c.name.to_ascii_lowercase().contains(&q)
                || c.code.to_ascii_lowercase().contains(&q)
        })
        .copied()
        .collect();

    rsx! {
        div { class: "flex flex-col h-full w-full overflow-hidden",
            // Top Bar: `<`   Server   `⚙`
            div { class: "flex items-center justify-between px-5 pt-5 pb-3 shrink-0",
                button {
                    class: "size-9 rounded-full flex items-center justify-center text-white/80 hover:text-white hover:bg-white/10 transition-colors cursor-pointer",
                    onclick: move |_| {
                        let mut s = state;
                        s.active_tab.set(NavTab::Home);
                    },
                    svg { class: "size-5", view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "2", stroke_linecap: "round", stroke_linejoin: "round",
                        path { d: "M15 18l-6-6 6-6" }
                    }
                }
                h1 { class: "text-[16px] font-semibold tracking-tight text-white", "Server" }
                button {
                    class: "size-9 rounded-full flex items-center justify-center text-white/80 hover:text-white hover:bg-white/10 transition-colors cursor-pointer",
                    onclick: move |_| {
                        let mut s = state;
                        s.active_tab.set(NavTab::Settings);
                    },
                    svg { class: "size-5", view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "1.9", stroke_linecap: "round", stroke_linejoin: "round",
                        circle { cx: "12", cy: "12", r: "3" }
                        path { d: "M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 1 1-2.83 2.83l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 0 1-4 0v-.09A1.65 1.65 0 0 0 9 19.4a1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 1 1-2.83-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 0 1 0-4h.09A1.65 1.65 0 0 0 4.6 9a1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 1 1 2.83-2.83l.06.06a1.65 1.65 0 0 0 1.82.33H9a1.65 1.65 0 0 0 1-1.51V3a2 2 0 0 1 4 0v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 1 1 2.83 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82V9c.26.6.85 1 1.51 1H21a2 2 0 0 1 0 4h-.09c-.66 0-1.25.4-1.51 1z" }
                    }
                }
            }

            // Scrollable Content
            div { class: "flex-1 overflow-y-auto px-5 pb-6 flex flex-col gap-5 [&>*]:shrink-0",
                // Active Server Hero Glass Card with Animated Landmark Artwork Backdrop!
                div { class: "relative overflow-hidden wp-glass rounded-[28px] p-5 flex flex-col gap-4",
                    // Scenic animated country illustration blended seamlessly across top-right
                    div { class: "absolute inset-0 opacity-45 pointer-events-none",
                        CountryArtwork { code: active_country.code, class: "w-full h-full" }
                    }
                    div {
                        class: "absolute inset-0 pointer-events-none",
                        style: "background: linear-gradient(180deg, rgba(6, 14, 28, 0.25) 0%, rgba(6, 14, 28, 0.82) 65%, rgba(6, 14, 28, 0.94) 100%);",
                    }

                    div { class: "relative z-10 flex items-center justify-between gap-3",
                        div { class: "flex items-center gap-3.5",
                            CircularFlag { code: active_country.code, size: 46 }
                            div {
                                div { class: "text-[18px] font-semibold text-white leading-tight drop-shadow", "{active_country.name}" }
                                div { class: "text-xs text-white/70 font-mono mt-1",
                                    if is_connected { "🌐 {exit_ip}" } else { "🌐 {active_country.subtitle}" }
                                }
                            }
                        }
                        if is_connected {
                            span { class: "px-2.5 py-1 rounded-full bg-emerald-500/20 border border-emerald-400/45 text-[10px] font-semibold text-emerald-300",
                                "LIVE"
                            }
                        }
                    }

                    // Live Traffic Wave Sparkline
                    div { class: "relative z-10 px-1",
                        LiveTrafficWave { samples: history, active: is_connected, height: 24 }
                    }

                    // 3 Clean Telemetry Columns: Download · Ping · Upload
                    div { class: "relative z-10 grid grid-cols-3 gap-2",
                        div { class: "flex items-center gap-2",
                            span { class: "text-emerald-300 text-xs", "↙" }
                            div {
                                div { class: "text-[11px] text-white/55", "Download" }
                                div { class: "text-[14px] font-semibold font-mono text-white", "{dl_display}" }
                            }
                        }
                        div { class: "flex items-center gap-2 justify-center",
                            SignalBars { active: is_connected }
                            div {
                                div { class: "text-[11px] text-white/55", "Ping" }
                                div { class: "text-[14px] font-semibold font-mono text-white", "{ping_display}" }
                            }
                        }
                        div { class: "flex items-center gap-2 justify-end",
                            span { class: "text-indigo-300 text-xs", "↗" }
                            div {
                                div { class: "text-[11px] text-white/55", "Upload" }
                                div { class: "text-[14px] font-semibold font-mono text-white", "{ul_display}" }
                            }
                        }
                    }

                    // Signature Pill Action Bar
                    button {
                        class: "relative z-10 w-full h-12 rounded-full bg-white/[0.08] hover:bg-white/[0.13] border border-white/15 px-1.5 flex items-center justify-between transition-all cursor-pointer active:scale-[0.985]",
                        onclick: move |_| {
                            if is_connected || is_busy {
                                state.disconnect_now();
                            } else {
                                state.connect_now();
                            }
                        },
                        div { class: "wp-brand-pill size-9 rounded-full flex items-center justify-center text-white shrink-0",
                            svg { class: "size-4", view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "2.3", stroke_linecap: "round", stroke_linejoin: "round",
                                line { x1: "5", y1: "12", x2: "19", y2: "12" }
                                polyline { points: "12 5 19 12 12 19" }
                            }
                        }
                        span { class: "text-sm font-semibold text-white",
                            if is_connected {
                                "Disconnect"
                            } else if is_busy {
                                "Connecting…"
                            } else {
                                "Connect"
                            }
                        }
                        div { class: "flex items-center pr-3 text-white/45 text-xs font-mono tracking-tighter",
                            span { class: "anim-chev-1", "›" }
                            span { class: "anim-chev-2", "›" }
                            span { class: "anim-chev-3", "›" }
                        }
                    }
                }

                // Slim Search Input
                input {
                    class: "w-full h-10 rounded-full bg-white/[0.06] border border-white/10 px-4 text-xs text-white placeholder:text-white/40 outline-none focus:border-indigo-400/60",
                    placeholder: "Search country (US, FR, GB, GR, DE, JP…)",
                    value: "{query()}",
                    oninput: move |e: FormEvent| query.set(e.value()),
                }

                // Group 1: Ultra Fast Servers (Auto + Direct NAT64)
                if !fast_servers.is_empty() {
                    div { class: "flex flex-col",
                        div { class: "text-[14px] font-semibold text-white/90 mb-2 px-1", "Fastest servers" }
                        div { class: "flex flex-col gap-2",
                            for c in fast_servers {
                                ServerRow {
                                    state,
                                    code: c.code,
                                    name: c.name,
                                    subtitle: c.subtitle,
                                    diamond: false,
                                    selected: profile.selected_country.eq_ignore_ascii_case(c.code),
                                    connected: is_connected && profile.selected_country.eq_ignore_ascii_case(c.code),
                                }
                            }
                        }
                    }
                }

                // Group 2: Global Locations (H3 Handoff)
                if !world_servers.is_empty() {
                    div { class: "flex flex-col",
                        div { class: "text-[14px] font-semibold text-white/90 mb-2 px-1", "Global servers" }
                        div { class: "flex flex-col gap-2",
                            for c in world_servers {
                                ServerRow {
                                    state,
                                    code: c.code,
                                    name: c.name,
                                    subtitle: c.subtitle,
                                    diamond: true,
                                    selected: profile.selected_country.eq_ignore_ascii_case(c.code),
                                    connected: is_connected && profile.selected_country.eq_ignore_ascii_case(c.code),
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn ServerRow(
    state: UiState,
    #[props(into)] code: String,
    #[props(into)] name: String,
    #[props(into)] subtitle: String,
    diamond: bool,
    selected: bool,
    connected: bool,
) -> Element {
    let target_code = code.clone();
    rsx! {
        div {
            class: format!(
                "relative overflow-hidden rounded-[22px] px-3.5 py-3 flex items-center justify-between gap-3 border transition-all {}",
                if connected {
                    "bg-emerald-500/[0.08] border-emerald-400/35"
                } else if selected {
                    "bg-indigo-500/[0.10] border-indigo-400/35"
                } else {
                    "bg-white/[0.035] border-white/[0.065] hover:bg-white/[0.065]"
                }
            ),
            // Mini landmark illustration softly peeking behind the right side of each country card
            div { class: "absolute right-0 top-0 bottom-0 w-28 opacity-25 pointer-events-none",
                CountryArtwork { code: code.clone(), class: "w-full h-full" }
            }
            div { class: "relative z-10 flex items-center gap-3.5 min-w-0",
                CircularFlag { code: code.clone(), size: 36 }
                div { class: "min-w-0",
                    div { class: "text-[14px] font-medium text-white truncate", "{name}" }
                    div { class: "text-[11px] text-white/50 truncate", "{subtitle}" }
                }
            }
            button {
                class: format!(
                    "relative z-10 shrink-0 px-4 py-1.5 rounded-full text-xs font-medium flex items-center gap-1.5 transition-all cursor-pointer active:scale-95 {}",
                    if connected {
                        "bg-emerald-500/25 border border-emerald-400/55 text-emerald-200"
                    } else if selected {
                        "wp-brand-pill text-white"
                    } else {
                        "bg-white/[0.08] hover:bg-white/[0.15] border border-white/12 text-white/90"
                    }
                ),
                onclick: move |_| {
                    state.mutate_active_profile(|p| p.selected_country = target_code.clone());
                    let mut s = state;
                    s.active_tab.set(NavTab::Home);
                    s.connect_now();
                },
                if diamond && !connected {
                    svg { class: "size-3 text-sky-300", view_box: "0 0 24 24", fill: "currentColor",
                        path { d: "M12 2L2 9l10 13L22 9 12 2z" }
                    }
                }
                if connected { "Connected" } else { "Connect" }
            }
        }
    }
}
