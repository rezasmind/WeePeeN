use aether_core::engine::EngineState;
use aether_core::identity;
use aether_core::resolve_aether_binary;
use aether_core::speedtest::run_speedtest;
use aether_core::sysproxy;
use aether_core::tun_client::{resolve_tun_helper, TunClient, TunState};
use dioxus::prelude::*;
use tokio_util::sync::CancellationToken;

use crate::format::{fmt_opt_f64, format_bytes, format_rate, format_uptime};
use crate::state::{NavTab, UiState};
use crate::ui::badge::{Badge, BadgeVariant};
use crate::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::ui::card::{Card, CardContent, CardDescription, CardHeader, CardTitle};
use crate::ui::separator::Separator;
use crate::ui::status::{Status, StatusVariant};
use crate::ui::switch::Switch;

#[component]
pub fn DashboardView(state: UiState) -> Element {
    let eng = (state.engine_status)();
    let tun = (state.tun_status)();
    let profile = state.active_profile();
    let cfg = state.config.read().clone();
    let trace_res = (state.last_trace)();
    let history = (state.speed_history)();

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

    let (status_label, status_variant, badge_variant) = match eng.state {
        EngineState::Connected => ("Connected", StatusVariant::Active, BadgeVariant::Success),
        EngineState::Starting | EngineState::Scanning | EngineState::Handshaking | EngineState::Validating => {
            ("Connecting…", StatusVariant::Normal, BadgeVariant::Info)
        }
        EngineState::Reconnecting => ("Reconnecting…", StatusVariant::Inactive, BadgeVariant::Warning),
        EngineState::Stopping => ("Stopping…", StatusVariant::Inactive, BadgeVariant::Warning),
        EngineState::Error => ("Error", StatusVariant::Inactive, BadgeVariant::Destructive),
        EngineState::Stopped => ("Disconnected", StatusVariant::Default, BadgeVariant::Muted),
    };

    let tun_active = tun.state == TunState::Active;
    let tun_busy = matches!(tun.state, TunState::Starting | TunState::Stopping);

    let connect_action = move |_| {
        let mut st = state;
        let current = st.engine_status.read().state;
        let services = st.services.read().clone();

        if current != EngineState::Stopped && current != EngineState::Error {
            spawn(async move {
                if services.tun.is_running() || st.tun_status.read().state == TunState::Active {
                    let _ = services.tun.stop().await;
                }
                let prev_svc = st.sysproxy_active.read().clone();
                if let Some(svc) = prev_svc {
                    let _ = sysproxy::disable_socks_proxy(Some(&svc));
                    st.sysproxy_active.set(None);
                }
                let _ = services.engine.stop().await;
                st.engine_status.set(services.engine.status());
                st.tun_status.set(services.tun.status());
                st.notify_info("Disconnected cleanly.");
            });
        } else {
            let prof = st.active_profile();
            let app_cfg = st.config.read().clone();
            let Some(bin) = resolve_aether_binary(Some(&app_cfg.aether_binary_path)) else {
                st.notify_error("Could not find `aether` binary. Set its path in Settings → Advanced.");
                return;
            };
            spawn(async move {
                if let Err(e) = services.engine.start(&bin, &prof, None, |_| {}).await {
                    st.notify_error(format!("Failed starting Aether: {e}"));
                    return;
                }
                st.notify_info(format!("Connecting profile '{}'…", prof.remarks));
                st.engine_status.set(services.engine.status());

                if app_cfg.tun.enabled || app_cfg.tun.enable_system_proxy_fallback {
                    let engine_wait = services.engine.clone();
                    let mut ready = false;
                    for _ in 0..90 {
                        let s = engine_wait.status().state;
                        if s == EngineState::Connected {
                            ready = true;
                            break;
                        }
                        if s == EngineState::Stopped || s == EngineState::Error {
                            break;
                        }
                        tokio::time::sleep(std::time::Duration::from_millis(500)).await;
                    }
                    if ready {
                        if app_cfg.tun.enabled {
                            if let Some(helper) = resolve_tun_helper(Some(&app_cfg.tun_helper_path)) {
                                let socks_url = format!("socks5://{}", prof.bind);
                                let mut bypass = Vec::new();
                                if let Some(lc) = identity::read_lastconn(&prof.advanced.masque_config_path) {
                                    if let Some(peer) = lc.peer {
                                        if let Some((ip, _)) = peer.rsplit_once(':') {
                                            bypass.push(ip.to_string());
                                        }
                                    }
                                }
                                if let Some(ref ap) = engine_wait.status().active_peer {
                                    if let Some((ip, _)) = ap.rsplit_once(':') {
                                        bypass.push(ip.to_string());
                                    }
                                }
                                if let Err(e) = services.tun.start(&helper, &socks_url, &app_cfg.tun, &bypass, |_| {}).await {
                                    st.notify_error(format!("Tunnel is up, but TUN failed: {e}"));
                                }
                            } else {
                                st.notify_error("`aether-tun-helper` not found. Build it or set its path in Settings.");
                            }
                        } else if app_cfg.tun.enable_system_proxy_fallback {
                            if let Ok(addr) = prof.socks_addr() {
                                if let Ok(svc) = sysproxy::enable_socks_proxy(&addr.ip().to_string(), addr.port()) {
                                    st.sysproxy_active.set(Some(svc));
                                }
                            }
                        }
                    }
                }
            });
        }
    };

    let toggle_tun = move |enable: bool| {
        let mut st = state;
        st.config.write().tun.enabled = enable;
        st.save_config();
        let services = st.services.read().clone();
        let app_cfg = st.config.read().clone();
        let prof = st.active_profile();
        let eng_state = st.engine_status.read().state;

        spawn(async move {
            if !enable {
                let _ = services.tun.stop().await;
                st.tun_status.set(services.tun.status());
                st.notify_info("macOS TUN disabled; routes & DNS restored.");
            } else if eng_state == EngineState::Connected {
                let Some(helper) = resolve_tun_helper(Some(&app_cfg.tun_helper_path)) else {
                    st.notify_error("`aether-tun-helper` binary not found.");
                    return;
                };
                let socks_url = format!("socks5://{}", prof.bind);
                let mut bypass = Vec::new();
                if let Some(ref ap) = services.engine.status().active_peer {
                    if let Some((ip, _)) = ap.rsplit_once(':') {
                        bypass.push(ip.to_string());
                    }
                }
                match services.tun.start(&helper, &socks_url, &app_cfg.tun, &bypass, |_| {}).await {
                    Ok(()) => st.notify_info("Starting macOS utun interface…"),
                    Err(e) => st.notify_error(format!("Failed starting TUN: {e}")),
                }
            } else {
                st.notify_info("TUN enabled — it will activate automatically when connected.");
            }
        });
    };

    let verify_exit = move |_| {
        let mut st = state;
        let prof = st.active_profile();
        let proxy_url = format!("socks5h://{}", prof.bind);
        st.speedtest_running.set(true);
        spawn(async move {
            let res = run_speedtest(Some(&proxy_url), 0, 0, 3, CancellationToken::new()).await;
            if let Some(ref err) = res.error {
                st.notify_error(format!("Exit check failed on {proxy_url}: {err}"));
            } else {
                st.notify_info("Exit verified via Cloudflare trace.");
            }
            st.last_trace.set(Some(res));
            st.speedtest_running.set(false);
        });
    };

    let restore_net = move |_| {
        let mut st = state;
        let helper_opt = resolve_tun_helper(Some(&st.config.read().tun_helper_path));
        spawn(async move {
            let prev_svc = st.sysproxy_active.read().clone();
            if let Some(svc) = prev_svc {
                let _ = sysproxy::disable_socks_proxy(Some(&svc));
                st.sysproxy_active.set(None);
            }
            match helper_opt {
                Some(helper) => match TunClient::restore_network_emergency(&helper).await {
                    Ok(msg) => st.notify_info(format!("Network restored: {msg}")),
                    Err(e) => st.notify_error(format!("Restore failed: {e}")),
                },
                None => st.notify_error("`aether-tun-helper` not found."),
            }
        });
    };

    let spark_svg = build_sparkline_paths(&history);

    rsx! {
        div { class: "flex flex-col gap-5",
            Card { class: "border-border/80 overflow-hidden",
                CardContent { class: "flex flex-col lg:flex-row items-center justify-between gap-6 py-2",
                    div { class: "flex items-center gap-6",
                        Status { variant: status_variant,
                            button {
                                class: format!(
                                    "relative flex flex-col items-center justify-center size-28 rounded-full border-2 font-semibold text-sm transition-all cursor-pointer active:scale-95 shadow-lg {}",
                                    if is_connected {
                                        "bg-success/15 border-success text-success-dark hover:bg-success/25"
                                    } else if is_busy {
                                        "bg-info-light border-info text-info-dark hover:opacity-90"
                                    } else {
                                        "bg-secondary border-border text-foreground hover:bg-accent"
                                    }
                                ),
                                onclick: connect_action,
                                span { class: "text-2xl mb-1",
                                    if is_connected { "⏻" } else if is_busy { "◌" } else { "⏻" }
                                }
                                span { class: "text-[11px] uppercase tracking-wider",
                                    if is_connected { "Disconnect" } else if is_busy { "Cancel" } else { "Connect" }
                                }
                            }
                        }

                        div { class: "flex flex-col gap-2",
                            div { class: "flex items-center gap-2.5 flex-wrap",
                                h1 { class: "text-2xl font-bold tracking-tight", "{profile.remarks}" }
                                Badge { variant: badge_variant, "{status_label}" }
                                if tun_active {
                                    Badge { variant: BadgeVariant::Success,
                                        "TUN {tun.tun_name.as_deref().unwrap_or(\"utun\")}"
                                    }
                                }
                            }
                            div { class: "flex items-center gap-2 flex-wrap text-xs text-muted-foreground",
                                Badge { variant: BadgeVariant::Outline, "{profile.protocol.label()}" }
                                Badge { variant: BadgeVariant::Outline, "{profile.transport:?}" }
                                Badge { variant: BadgeVariant::Secondary, "SNI: {profile.tls.masque_sni}" }
                                Badge { variant: BadgeVariant::Muted, "SOCKS5 {profile.bind}" }
                                if let Some(ref peer) = eng.active_peer {
                                    Badge { variant: BadgeVariant::Info, "Peer {peer}" }
                                }
                            }
                            p { class: "text-xs text-muted-foreground font-mono",
                                "Uptime {format_uptime(eng.uptime_secs)} · ALPN {eng.alpn.as_deref().unwrap_or(\"—\")} · Opener {eng.active_opener.as_deref().unwrap_or(&profile.opener)}"
                            }
                        }
                    }

                    div { class: "flex flex-col items-end gap-3 w-full lg:w-auto",
                        div { class: "flex items-center justify-between lg:justify-end gap-3 w-full bg-muted/50 px-4 py-2.5 rounded-lg border",
                            div { class: "text-right",
                                div { class: "text-sm font-medium", "macOS System TUN" }
                                div { class: "text-xs text-muted-foreground",
                                    if tun_active {
                                        "Routing all traffic via {tun.tun_name.as_deref().unwrap_or(\"utun\")}"
                                    } else if tun_busy {
                                        "Configuring utun & routes…"
                                    } else {
                                        "MTU {cfg.tun.mtu} · MSS {cfg.tun.mtu.saturating_sub(40)} · DNS {cfg.tun.dns_strategy.as_str()}"
                                    }
                                }
                            }
                            Switch {
                                checked: cfg.tun.enabled,
                                disabled: tun_busy,
                                aria_label: "Toggle macOS TUN",
                                onchange: toggle_tun,
                            }
                        }
                        div { class: "flex items-center gap-2 flex-wrap",
                            Button {
                                variant: ButtonVariant::Secondary,
                                size: ButtonSize::Sm,
                                disabled: (state.speedtest_running)(),
                                onclick: verify_exit,
                                "Verify Exit"
                            }
                            Button {
                                variant: ButtonVariant::Outline,
                                size: ButtonSize::Sm,
                                onclick: move |_| {
                                    let mut s = state;
                                    s.active_tab.set(NavTab::SpeedScan);
                                },
                                "Scan & Speed Test"
                            }
                            Button {
                                variant: ButtonVariant::Ghost,
                                size: ButtonSize::Sm,
                                onclick: restore_net,
                                "Restore Network"
                            }
                        }
                    }
                }
            }

            div { class: "grid grid-cols-1 md:grid-cols-2 xl:grid-cols-4 gap-4",
                Card { size: crate::ui::card::CardSize::Sm,
                    CardHeader {
                        CardDescription { "Download Rate" }
                        CardTitle { class: "text-2xl font-mono", "{format_rate(tun.rx_bps)}" }
                    }
                    CardContent {
                        p { class: "text-xs text-muted-foreground", "Total RX: {format_bytes(tun.rx_bytes)}" }
                    }
                }
                Card { size: crate::ui::card::CardSize::Sm,
                    CardHeader {
                        CardDescription { "Upload Rate" }
                        CardTitle { class: "text-2xl font-mono", "{format_rate(tun.tx_bps)}" }
                    }
                    CardContent {
                        p { class: "text-xs text-muted-foreground", "Total TX: {format_bytes(tun.tx_bytes)}" }
                    }
                }
                Card { size: crate::ui::card::CardSize::Sm,
                    CardHeader {
                        CardDescription { "Exit Node" }
                        CardTitle { class: "text-2xl",
                            if let Some(ref tr) = trace_res.as_ref().and_then(|r| r.trace.as_ref()) {
                                "{tr.colo.as_deref().unwrap_or(\"—\")} · {tr.loc.as_deref().unwrap_or(\"—\")}"
                            } else {
                                "Not Checked"
                            }
                        }
                    }
                    CardContent {
                        p { class: "text-xs text-muted-foreground font-mono",
                            if let Some(ref tr) = trace_res.as_ref().and_then(|r| r.trace.as_ref()) {
                                "{tr.ip.as_deref().unwrap_or(\"—\")} (warp={tr.warp.as_deref().unwrap_or(\"?\")})"
                            } else {
                                "Click Verify Exit to probe {profile.bind}"
                            }
                        }
                    }
                }
                Card { size: crate::ui::card::CardSize::Sm,
                    CardHeader {
                        CardDescription { "Last Latency / Score" }
                        CardTitle { class: "text-2xl font-mono",
                            if let Some(ref r) = trace_res {
                                "{fmt_opt_f64(r.latency_median_ms, \" ms\")}"
                            } else {
                                "—"
                            }
                        }
                    }
                    CardContent {
                        p { class: "text-xs text-muted-foreground",
                            if let Some(ref r) = trace_res {
                                "DL {fmt_opt_f64(r.download_mbps, \" Mbps\")} · UL {fmt_opt_f64(r.upload_mbps, \" Mbps\")}"
                            } else {
                                "Run Speed Test for full throughput"
                            }
                        }
                    }
                }
            }

            div { class: "grid grid-cols-1 xl:grid-cols-3 gap-4",
                Card { class: "xl:col-span-2",
                    CardHeader {
                        CardTitle { "Live TUN Throughput" }
                        CardDescription { "Real-time download (blue) and upload (green) rates from aether-tun-helper" }
                    }
                    CardContent {
                        svg {
                            class: "w-full h-40 rounded-md bg-muted/30 border",
                            view_box: "0 0 600 120",
                            preserve_aspect_ratio: "none",
                            line { x1: "0", y1: "30", x2: "600", y2: "30", stroke: "rgba(255,255,255,0.06)", stroke_width: "1" }
                            line { x1: "0", y1: "60", x2: "600", y2: "60", stroke: "rgba(255,255,255,0.06)", stroke_width: "1" }
                            line { x1: "0", y1: "90", x2: "600", y2: "90", stroke: "rgba(255,255,255,0.06)", stroke_width: "1" }
                            path { d: "{spark_svg.0}", fill: "none", stroke: "#60a5fa", stroke_width: "2.2" }
                            path { d: "{spark_svg.1}", fill: "none", stroke: "#4ade80", stroke_width: "2" }
                        }
                        div { class: "flex items-center justify-between mt-3 text-xs text-muted-foreground",
                            div { class: "flex items-center gap-4",
                                span { class: "inline-flex items-center gap-1.5",
                                    span { class: "size-2 rounded-full bg-blue-400" }
                                    "Download"
                                }
                                span { class: "inline-flex items-center gap-1.5",
                                    span { class: "size-2 rounded-full bg-green-400" }
                                    "Upload"
                                }
                            }
                            span { class: "font-mono", "Peak window: {format_rate(spark_svg.2)}" }
                        }
                    }
                }

                Card {
                    CardHeader {
                        CardTitle { "Quick Profiles" }
                        CardDescription { "Switch active profile or customize in Profiles" }
                    }
                    CardContent { class: "flex flex-col gap-2",
                        for p in cfg.profiles.iter() {
                            {
                                let pid = p.id.clone();
                                let is_active = pid == cfg.active_profile_id;
                                rsx! {
                                    button {
                                        class: format!(
                                            "flex items-center justify-between w-full px-3 py-2.5 rounded-lg border text-left transition-colors cursor-pointer {}",
                                            if is_active {
                                                "bg-accent/70 border-primary/40 text-foreground"
                                            } else {
                                                "bg-background/50 border-border hover:bg-muted/60"
                                            }
                                        ),
                                        onclick: move |_| {
                                            let mut s = state;
                                            s.config.write().active_profile_id = pid.clone();
                                            s.save_config();
                                            s.refresh_identities();
                                        },
                                        div {
                                            div { class: "text-sm font-medium", "{p.remarks}" }
                                            div { class: "text-xs text-muted-foreground",
                                                "{p.protocol.as_str().to_uppercase()} · {p.transport:?} · {p.tls.masque_sni}"
                                            }
                                        }
                                        if is_active {
                                            Badge { variant: BadgeVariant::Default, "Active" }
                                        }
                                    }
                                }
                            }
                        }
                        Separator { class: "my-1" }
                        Button {
                            variant: ButtonVariant::Outline,
                            size: ButtonSize::Sm,
                            class: "w-full",
                            onclick: move |_| {
                                let mut s = state;
                                s.active_tab.set(NavTab::Profiles);
                            },
                            "Manage All Profiles"
                        }
                    }
                }
            }
        }
    }
}

fn build_sparkline_paths(history: &[(u64, u64)]) -> (String, String, u64) {
    let max_val = history
        .iter()
        .flat_map(|(tx, rx)| [*tx, *rx])
        .max()
        .unwrap_or(1)
        .max(10_240);

    let n = history.len().max(2);
    let mut rx_d = String::new();
    let mut tx_d = String::new();
    for (i, (tx, rx)) in history.iter().enumerate() {
        let x = (i as f64 / (n - 1) as f64) * 600.0;
        let rx_y = 114.0 - ((*rx as f64 / max_val as f64).clamp(0.0, 1.0) * 102.0);
        let tx_y = 114.0 - ((*tx as f64 / max_val as f64).clamp(0.0, 1.0) * 102.0);
        if i == 0 {
            rx_d.push_str(&format!("M{x:.1},{rx_y:.1}"));
            tx_d.push_str(&format!("M{x:.1},{tx_y:.1}"));
        } else {
            rx_d.push_str(&format!(" L{x:.1},{rx_y:.1}"));
            tx_d.push_str(&format!(" L{x:.1},{tx_y:.1}"));
        }
    }
    (rx_d, tx_d, max_val)
}
