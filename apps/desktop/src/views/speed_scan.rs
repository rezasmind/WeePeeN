use aether_core::resolve_aether_binary;
use aether_core::scanner::{scan_endpoints, ProbeKind, ScanOptions};
use aether_core::speedtest::{race_profiles, run_speedtest};
use dioxus::prelude::*;
use tokio_util::sync::CancellationToken;

use crate::format::fmt_opt_f64;
use crate::state::UiState;
use crate::ui::badge::{Badge, BadgeVariant};
use crate::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::ui::progress::Progress;
use crate::views::flags::SpeedometerGauge;

#[component]
pub fn SpeedScanView(state: UiState) -> Element {
    let mut test_target = use_signal(|| "proxy".to_string());
    let dl_mb = use_signal(|| state.config.read().speedtest_download_mb.clamp(2, 15));
    let ul_mb = use_signal(|| state.config.read().speedtest_upload_mb.clamp(1, 8));

    let scan_running = (state.scan_running)();
    let scan_prog = (state.scan_progress)();
    let scan_results = (state.scan_results)();
    let st_running = (state.speedtest_running)();
    let last_res = (state.last_trace)();
    let race_running = (state.race_running)();
    let race_results = (state.race_results)();

    let start_scan = move |_| {
        let mut s = state;
        let cancel = CancellationToken::new();
        s.scan_cancel.set(Some(cancel.clone()));
        s.scan_running.set(true);
        s.scan_results.set(Vec::new());
        let opts = ScanOptions {
            max_candidates: 60,
            concurrency: 36,
            samples_per_endpoint: 2,
            probe_kind: ProbeKind::Both,
            ..Default::default()
        };
        let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
        spawn(async move {
            let mut prog_state = s;
            while let Some(p) = rx.recv().await {
                prog_state.scan_progress.set(Some(p));
            }
        });
        spawn(async move {
            let res = scan_endpoints(opts, cancel, move |p| {
                let _ = tx.send(p);
            })
            .await;
            let count = res.len();
            s.scan_results.set(res);
            s.scan_running.set(false);
            s.scan_cancel.set(None);
            s.notify_info(format!("Found {count} fast Cloudflare edges."));
        });
    };

    let stop_scan = move |_| {
        if let Some(c) = state.scan_cancel.read().clone() {
            c.cancel();
        }
    };

    let run_test = move |_| {
        let mut s = state;
        s.speedtest_running.set(true);
        let prof = s.active_profile();
        let active_bind = s
            .engine_status
            .read()
            .socks_addr
            .clone()
            .unwrap_or(prof.bind);
        let proxy_url = if test_target() == "direct" {
            None
        } else {
            Some(format!("socks5h://{active_bind}"))
        };
        let d = dl_mb();
        let u = ul_mb();
        spawn(async move {
            let res = run_speedtest(proxy_url.as_deref(), d, u, 5, CancellationToken::new()).await;
            if let Some(ref e) = res.error {
                s.notify_error(format!("Speed test failed: {e}"));
            } else {
                s.notify_info(format!(
                    "DL {} · UL {} · Ping {}",
                    fmt_opt_f64(res.download_mbps, " Mbps"),
                    fmt_opt_f64(res.upload_mbps, " Mbps"),
                    fmt_opt_f64(res.latency_median_ms, " ms")
                ));
            }
            s.last_trace.set(Some(res));
            s.speedtest_running.set(false);
        });
    };

    let run_race = move |_| {
        let mut s = state;
        let cfg = s.config.read().clone();
        let Some(bin) = resolve_aether_binary(Some(&cfg.aether_binary_path)) else {
            s.notify_error("`aether` binary not found.");
            return;
        };
        s.race_running.set(true);
        s.race_results.set(Vec::new());
        let profiles = cfg.profiles.clone();
        spawn(async move {
            let ranked =
                race_profiles(&bin, profiles, 3, 1, 35, CancellationToken::new(), |_| {}).await;
            let best = ranked
                .first()
                .filter(|e| e.ok)
                .map(|e| (e.profile_id.clone(), e.remarks.clone()));
            s.race_results.set(ranked);
            s.race_running.set(false);
            if let Some((pid, name)) = best {
                s.config.write().active_profile_id = pid;
                s.save_config();
                s.notify_info(format!("Auto-selected fastest mode: {name}"));
            } else {
                s.notify_info("Mode speed race complete.");
            }
        });
    };

    let pct = scan_prog
        .as_ref()
        .map(|p| {
            if p.total > 0 {
                (p.completed as f64 / p.total as f64) * 100.0
            } else {
                0.0
            }
        })
        .unwrap_or(0.0);

    let gauge_mbps = last_res
        .as_ref()
        .and_then(|r| r.download_mbps)
        .unwrap_or(0.0);
    let gauge_label = if st_running {
        "Measuring throughput…".to_string()
    } else if let Some(ref r) = last_res {
        let loc = r
            .trace
            .as_ref()
            .and_then(|t| t.loc.as_deref())
            .unwrap_or("—");
        let colo = r
            .trace
            .as_ref()
            .and_then(|t| t.colo.as_deref())
            .unwrap_or("—");
        format!("Exit {loc} · {colo}")
    } else {
        "Tap Test Speed".to_string()
    };

    rsx! {
        div { class: "flex flex-col gap-4 w-full pb-8",
            // Hero Speedometer Glass Card
            div { class: "wp-glass rounded-[28px] p-5 flex flex-col gap-4",
                SpeedometerGauge {
                    mbps: gauge_mbps,
                    running: st_running,
                    label: gauge_label,
                }

                // 3-Column Metrics
                div { class: "grid grid-cols-3 gap-2",
                    MetricPill {
                        label: "Upload",
                        value: last_res.as_ref().map(|r| fmt_opt_f64(r.upload_mbps, " Mbps")).unwrap_or_else(|| "—".to_string()),
                    }
                    MetricPill {
                        label: "Ping",
                        value: last_res.as_ref().map(|r| fmt_opt_f64(r.latency_median_ms, " ms")).unwrap_or_else(|| "—".to_string()),
                    }
                    MetricPill {
                        label: "Jitter",
                        value: last_res.as_ref().map(|r| fmt_opt_f64(r.jitter_ms, " ms")).unwrap_or_else(|| "—".to_string()),
                    }
                }

                // Target Toggle + Primary Action Buttons
                div { class: "flex items-center justify-center gap-1.5 bg-white/[0.04] rounded-full p-1 border border-white/[0.07]",
                    for (val, lbl) in [("proxy", "VPN Tunnel"), ("direct", "Direct Line")] {
                        button {
                            class: format!(
                                "flex-1 py-1.5 rounded-full text-xs font-medium transition-all cursor-pointer {}",
                                if test_target() == val {
                                    "bg-white/12 text-white shadow"
                                } else {
                                    "text-white/55 hover:text-white/85"
                                }
                            ),
                            onclick: move |_| test_target.set(val.to_string()),
                            "{lbl}"
                        }
                    }
                }

                div { class: "grid grid-cols-2 gap-2.5",
                    button {
                        class: "wp-brand-pill h-11 rounded-full text-xs font-semibold text-white cursor-pointer hover:brightness-110 active:scale-[0.98] transition-all disabled:opacity-50",
                        disabled: st_running,
                        onclick: run_test,
                        if st_running { "Testing…" } else { "Test Speed" }
                    }
                    button {
                        class: "h-11 rounded-full bg-white/[0.08] hover:bg-white/[0.14] border border-white/12 text-xs font-semibold text-white cursor-pointer active:scale-[0.98] transition-all disabled:opacity-50",
                        disabled: race_running,
                        onclick: run_race,
                        if race_running { "Optimizing…" } else { "Auto-Pick Fastest" }
                    }
                }
            }

            // Fastest Mode Rankings
            if !race_results.is_empty() {
                div { class: "wp-glass rounded-[24px] p-4 flex flex-col gap-2.5",
                    div { class: "text-xs font-semibold uppercase tracking-wider text-white/60 px-1", "Fastest Modes on Your Network" }
                    for (idx, r) in race_results.iter().enumerate() {
                        {
                            let pid = r.profile_id.clone();
                            let name = r.remarks.clone();
                            rsx! {
                                div { class: "rounded-2xl bg-white/[0.04] border border-white/[0.07] px-3.5 py-2.5 flex items-center justify-between gap-2",
                                    div { class: "min-w-0",
                                        div { class: "flex items-center gap-2",
                                            if idx == 0 && r.ok {
                                                Badge { variant: BadgeVariant::Success, "#1" }
                                            } else {
                                                span { class: "text-[11px] font-mono text-white/45", "#{idx + 1}" }
                                            }
                                            span { class: "text-xs font-semibold text-white truncate", "{r.remarks}" }
                                        }
                                        div { class: "text-[11px] font-mono text-white/55 mt-0.5",
                                            "↓ {fmt_opt_f64(r.speedtest.download_mbps, \" Mbps\")} · ↑ {fmt_opt_f64(r.speedtest.upload_mbps, \" Mbps\")} · {fmt_opt_f64(r.speedtest.latency_median_ms, \" ms\")}"
                                        }
                                    }
                                    if r.ok {
                                        Button {
                                            variant: ButtonVariant::Outline,
                                            size: ButtonSize::Sm,
                                            class: "rounded-full shrink-0",
                                            onclick: move |_| {
                                                let mut s = state;
                                                s.config.write().active_profile_id = pid.clone();
                                                s.save_config();
                                                s.notify_info(format!("Switched to '{name}' — reconnect to apply."));
                                            },
                                            "Use"
                                        }
                                    } else {
                                        Badge { variant: BadgeVariant::Destructive, "Fail" }
                                    }
                                }
                            }
                        }
                    }
                }
            }

            // Edge Latency Scanner
            div { class: "wp-glass rounded-[24px] p-4 flex flex-col gap-3",
                div { class: "flex items-center justify-between gap-2",
                    div {
                        div { class: "text-sm font-semibold text-white", "Smart Edge Scanner" }
                        div { class: "text-[11px] text-white/55", "Finds the lowest-ping QUIC/TCP server on your line" }
                    }
                    if scan_running {
                        Button { variant: ButtonVariant::Destructive, size: ButtonSize::Sm, class: "rounded-full", onclick: stop_scan, "Stop" }
                    } else {
                        Button { size: ButtonSize::Sm, class: "rounded-full", onclick: start_scan, "Scan" }
                    }
                }

                if let Some(ref p) = scan_prog {
                    div { class: "flex flex-col gap-1.5",
                        div { class: "flex justify-between text-[11px] text-white/60 font-mono",
                            span { "{p.completed}/{p.total} · {p.responsive} live" }
                            span { "Best: {fmt_opt_f64(p.best_rtt_ms, \" ms\")}" }
                        }
                        Progress { value: pct, max: 100.0 }
                    }
                }

                if !scan_results.is_empty() {
                    div { class: "flex flex-col gap-1.5 max-h-64 overflow-y-auto",
                        for r in scan_results.iter().take(15) {
                            {
                                let addr = r.addr.clone();
                                rsx! {
                                    div { class: "rounded-2xl bg-white/[0.04] border border-white/[0.06] px-3 py-2 flex items-center justify-between gap-2",
                                        div { class: "min-w-0",
                                            div { class: "text-xs font-mono font-medium text-white truncate", "{r.addr}" }
                                            div { class: "text-[10px] font-mono text-white/55",
                                                "QUIC {fmt_opt_f64(r.quic_rtt_ms, \"ms\")} · TCP {fmt_opt_f64(r.tcp_rtt_ms, \"ms\")} · ±{r.jitter_ms:.0}ms"
                                            }
                                        }
                                        button {
                                            class: "px-3 py-1 rounded-full bg-white/[0.08] hover:bg-white/[0.15] text-[11px] font-medium text-sky-300 cursor-pointer shrink-0",
                                            onclick: move |_| {
                                                state.mutate_active_profile(|p| p.peer = addr.clone());
                                                state.notify_info(format!("Pinned fastest edge {addr}."));
                                            },
                                            "Pin"
                                        }
                                    }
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
fn MetricPill(#[props(into)] label: String, #[props(into)] value: String) -> Element {
    rsx! {
        div { class: "rounded-2xl bg-white/[0.045] border border-white/[0.07] px-3 py-2 text-center",
            div { class: "text-[10px] uppercase tracking-wider text-white/45", "{label}" }
            div { class: "text-xs font-bold font-mono text-white mt-0.5 truncate", "{value}" }
        }
    }
}
