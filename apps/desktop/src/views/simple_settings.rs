use aether_core::tun_client::{
    install_daemon_once, resolve_tun_helper, uninstall_daemon, TunClient,
};
use dioxus::prelude::*;

use crate::state::{NavTab, UiState};
use crate::ui::badge::{Badge, BadgeVariant};
use crate::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::ui::switch::Switch;
use crate::ui::tabs::{Tabs, TabsContent, TabsList, TabsTrigger};
use crate::views::flags::{CircularFlag, WeePeeNLogo};
use crate::views::identities::IdentitiesView;
use crate::views::logs::LogsView;
use crate::views::profiles::ProfilesView;
use crate::views::settings::SettingsView;

/// Clean, sleek dark-navy consumer Settings view — simple friendly rows at top,
/// full Aether engine settings & logs neatly separated in an expandable Advanced section.
#[component]
pub fn SimpleSettingsView(state: UiState) -> Element {
    let cfg = state.config.read().clone();
    let prof = state.active_profile();
    let tun = (state.tun_status)();
    let show_adv = (state.show_advanced)();
    let mut busy_helper = use_signal(|| false);

    let custom_count = prof.routing.direct.len() + prof.routing.proxy.len() + prof.routing.block.len();

    let on_install = move |_| {
        let mut s = state;
        let Some(helper) = resolve_tun_helper(Some(&s.config.read().tun_helper_path)) else {
            s.notify_error("Could not locate weepeen-helper binary.");
            return;
        };
        busy_helper.set(true);
        spawn(async move {
            match install_daemon_once(&helper).await {
                Ok(()) => {
                    let services = s.services.read().clone();
                    s.tun_status.set(services.tun.poll_status().await);
                    s.notify_info("sing-box TUN helper ready — zero password prompts from now on!");
                }
                Err(e) => s.notify_error(format!("{e}")),
            }
            busy_helper.set(false);
        });
    };

    let on_uninstall = move |_| {
        let mut s = state;
        busy_helper.set(true);
        spawn(async move {
            match uninstall_daemon().await {
                Ok(()) => {
                    let services = s.services.read().clone();
                    s.tun_status.set(services.tun.poll_status().await);
                    s.notify_info("Background VPN Helper removed.");
                }
                Err(e) => s.notify_error(format!("{e}")),
            }
            busy_helper.set(false);
        });
    };

    let on_restore = move |_| {
        let s = state;
        let Some(helper) = resolve_tun_helper(Some(&s.config.read().tun_helper_path)) else {
            s.notify_error("Could not locate weepeen-helper binary.");
            return;
        };
        spawn(async move {
            match TunClient::restore_network_emergency(&helper).await {
                Ok(msg) => s.notify_info(msg),
                Err(e) => s.notify_error(format!("Restore failed: {e}")),
            }
        });
    };

    let modes = [
        ("preset-w1", "Balanced (w1)", "Everyday speed & privacy"),
        ("preset-mim", "High Speed", "Fastest double-hop"),
        ("preset-masque-h2", "Stealth", "Strict firewall bypass"),
        ("preset-masque-h3", "Direct", "Lowest latency"),
    ];

    rsx! {
        div { class: "flex flex-col h-full w-full overflow-hidden",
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
                div { class: "flex items-center gap-2",
                    WeePeeNLogo { size: 22 }
                    h1 { class: "text-[16px] font-semibold tracking-tight text-white", "Settings" }
                }
                button {
                    class: "px-3 py-1 rounded-full bg-white/[0.07] hover:bg-white/[0.12] text-[11px] font-semibold text-sky-300 cursor-pointer",
                    onclick: move |_| {
                        let mut s = state;
                        s.active_tab.set(NavTab::Speed);
                    },
                    "Speed"
                }
            }

            div { class: "flex-1 overflow-y-auto px-5 pb-8 flex flex-col gap-4",
                // Iran & Custom Routing Quick Card
                button {
                    class: "wp-glass rounded-[24px] p-4 flex items-center justify-between gap-3 text-left hover:bg-white/[0.08] transition-all cursor-pointer",
                    onclick: move |_| {
                        let mut s = state;
                        s.active_tab.set(NavTab::Routing);
                    },
                    div { class: "flex items-center gap-3",
                        CircularFlag { code: "IR", size: 34 }
                        div {
                            div { class: "text-sm font-semibold text-white", "Routing & Iran Bypass" }
                            div { class: "text-xs text-white/55 mt-0.5",
                                if prof.routing.bypass_iran {
                                    "Iran Direct ON · {custom_count} custom rules"
                                } else {
                                    "Global VPN · {custom_count} custom rules"
                                }
                            }
                        }
                    }
                    span { class: "text-white/55 text-lg", "›" }
                }

                // Mode Selection
                div { class: "wp-glass rounded-[24px] p-4 flex flex-col gap-3",
                    div { class: "text-xs font-semibold uppercase tracking-wider text-white/55 px-1", "Connection Mode" }
                    div { class: "grid grid-cols-2 gap-2",
                        for (pid, title, sub) in modes {
                            {
                                let active = cfg.active_profile_id == pid;
                                let id_owned = pid.to_string();
                                rsx! {
                                    button {
                                        class: format!(
                                            "rounded-2xl p-3 text-left border transition-all cursor-pointer {}",
                                            if active {
                                                "bg-indigo-500/20 border-indigo-400/60"
                                            } else {
                                                "bg-white/[0.04] border-white/[0.07] hover:bg-white/[0.08]"
                                            }
                                        ),
                                        onclick: move |_| {
                                            let mut s = state;
                                            s.config.write().active_profile_id = id_owned.clone();
                                            s.save_config();
                                            s.refresh_identities();
                                        },
                                        div { class: "text-xs font-semibold text-white", "{title}" }
                                        div { class: "text-[11px] text-white/50 mt-0.5", "{sub}" }
                                    }
                                }
                            }
                        }
                    }
                }

                if cfg!(target_os = "macos") {
                div { class: "wp-glass rounded-[24px] p-4 flex items-center justify-between gap-3",
                    div {
                        div { class: "text-sm font-medium text-white", "Protect All Mac Apps" }
                        div { class: "text-xs text-white/50 mt-0.5", "High-speed sing-box TUN + DoH DNS" }
                    }
                    Switch {
                        checked: cfg.tun.enabled,
                        onchange: move |v| {
                            let mut s = state;
                            s.config.write().tun.enabled = v;
                            s.save_config();
                        },
                    }
                }

                // One-Time Background VPN Helper
                div { class: "wp-glass rounded-[24px] p-4 flex flex-col gap-3",
                    div { class: "flex items-center justify-between gap-2",
                        div { class: "text-sm font-medium text-white", "sing-box TUN Engine" }
                        if tun.daemon_ready {
                            Badge { variant: BadgeVariant::Success, "Ready" }
                        } else {
                            Badge { variant: BadgeVariant::Warning, "Update Once" }
                        }
                    }
                    p { class: "text-xs text-white/50 leading-relaxed",
                        "The helper routes Mac traffic through sing-box. Use Restore Network if DNS or routing stays changed after disconnecting."
                    }
                    div { class: "flex items-center gap-2 flex-wrap",
                        Button {
                            size: ButtonSize::Sm,
                            class: "rounded-full",
                            disabled: busy_helper(),
                            onclick: on_install,
                            if busy_helper() {
                                "Installing…"
                            } else if tun.daemon_ready {
                                "Reinstall"
                            } else {
                                "Enable Once"
                            }
                        }
                        Button {
                            variant: ButtonVariant::Secondary,
                            size: ButtonSize::Sm,
                            class: "rounded-full",
                            onclick: on_restore,
                            "Restore Network"
                        }
                        if tun.daemon_ready {
                            Button {
                                variant: ButtonVariant::Ghost,
                                size: ButtonSize::Sm,
                                class: "rounded-full",
                                disabled: busy_helper(),
                                onclick: on_uninstall,
                                "Remove"
                            }
                        }
                    }
                }

                } else {
                    div { class: "wp-glass rounded-2xl p-4 flex items-center justify-between gap-4",
                        div {
                            div { class: "text-sm font-medium", "Windows system VPN" }
                            p { class: "text-xs text-white/70 mt-1", "Approve administrator access when connecting. Turn off for SOCKS5 only. Reconnect to apply changes." }
                        }
                        Switch {
                            checked: cfg.tun.enabled,
                            onchange: move |v| {
                                let mut s = state;
                                s.config.write().tun.enabled = v;
                                s.save_config();
                            },
                        }
                    }
                }
                div { class: "wp-glass rounded-[24px] p-4 flex flex-col gap-3",
                    button {
                        class: "flex items-center justify-between w-full text-left cursor-pointer",
                        onclick: move |_| {
                            let mut s = state;
                            let cur = (s.show_advanced)();
                            s.show_advanced.set(!cur);
                        },
                        div {
                            div { class: "text-sm font-medium text-white", "Advanced Engine & Logs" }
                            div { class: "text-xs text-white/50", "Protocols, SNI, TLS, Identities, Logs" }
                        }
                        span { class: "text-xs text-indigo-300 font-semibold",
                            if show_adv { "Hide ▴" } else { "Open ▾" }
                        }
                    }

                    if show_adv {
                        div { class: "pt-2 border-t border-white/10",
                            Tabs { default_value: "logs", class: "w-full",
                                TabsList { class: "flex-wrap h-auto gap-1",
                                    TabsTrigger { value: "logs", "Logs" }
                                    TabsTrigger { value: "engine", "Engine" }
                                    TabsTrigger { value: "profiles", "Profiles" }
                                    TabsTrigger { value: "identities", "Keys" }
                                }
                                TabsContent { value: "logs", LogsView { state } }
                                TabsContent { value: "engine", SettingsView { state } }
                                TabsContent { value: "profiles", ProfilesView { state } }
                                TabsContent { value: "identities", IdentitiesView { state } }
                            }
                        }
                    }
                }
            }
        }
    }
}
