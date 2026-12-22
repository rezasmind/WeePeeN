use aether_core::engine::EngineState;
use aether_core::routes::{
    self, load_iran_cidrs, refresh_iran_cidrs, validate_rule_entry, IRAN_DOMAINS,
};
use dioxus::prelude::*;

use crate::state::{NavTab, UiState};
use crate::ui::badge::{Badge, BadgeVariant};
use crate::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::ui::switch::Switch;
use crate::views::flags::CircularFlag;

#[derive(Clone, Copy, PartialEq, Eq)]
enum RuleKind {
    Direct,
    Proxy,
    Block,
}

/// Sleek Routing view: One-tap Iran bypass (with live GeoIP refresh), Local LAN bypass,
/// Ad-block, and customizable DIRECT / PROXY / BLOCK rules for both IPs/CIDRs and domains.
#[component]
pub fn RoutingView(state: UiState) -> Element {
    let mut active_kind = use_signal(|| RuleKind::Direct);
    let mut new_rule = use_signal(String::new);
    let mut rule_err = use_signal(|| Option::<String>::None);
    let mut refreshing_ir = use_signal(|| false);
    let mut iran_cidr_count = use_signal(|| load_iran_cidrs().len());

    let prof = state.active_profile();
    let r = prof.routing.clone();
    let is_connected = state.engine_status.read().state == EngineState::Connected;

    let mut add_rule_action = move || {
        let raw = new_rule();
        let entries: Vec<String> = raw
            .split(|c| c == ',' || c == '\n' || c == ';' || c == ' ')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();
        if entries.is_empty() {
            return;
        }
        for e in &entries {
            if let Err(err) = validate_rule_entry(e) {
                rule_err.set(Some(format!("{err}")));
                return;
            }
        }
        rule_err.set(None);
        let kind = active_kind();
        state.mutate_active_profile(|p| {
            let list = match kind {
                RuleKind::Direct => &mut p.routing.direct,
                RuleKind::Proxy => &mut p.routing.proxy,
                RuleKind::Block => &mut p.routing.block,
            };
            for e in entries {
                if !list.iter().any(|x| x.eq_ignore_ascii_case(&e)) {
                    list.push(e);
                }
            }
        });
        new_rule.set(String::new());
    };

    let on_refresh_iran = move |_| {
        let s = state;
        refreshing_ir.set(true);
        spawn(async move {
            match refresh_iran_cidrs().await {
                Ok(n) => {
                    iran_cidr_count.set(n);
                    s.notify_info(format!("Updated Iran IP database ({n} ranges cached)."));
                }
                Err(e) => s.notify_error(format!("{e}")),
            }
            refreshing_ir.set(false);
        });
    };

    let current_list: Vec<String> = match active_kind() {
        RuleKind::Direct => r.direct.clone(),
        RuleKind::Proxy => r.proxy.clone(),
        RuleKind::Block => r.block.clone(),
    };

    let (kind_desc, chip_cls) = match active_kind() {
        RuleKind::Direct => (
            "Bypass VPN — send directly through your Mac's internet (IP, CIDR, or domain).",
            "bg-emerald-500/15 border-emerald-400/35 text-emerald-200",
        ),
        RuleKind::Proxy => (
            "Force through VPN — overrides Iran/Direct rules for matching IP or domain.",
            "bg-indigo-500/20 border-indigo-400/45 text-indigo-200",
        ),
        RuleKind::Block => (
            "Block completely — drop traffic to these IPs, domains, keywords, or ports.",
            "bg-red-500/15 border-red-400/35 text-red-200",
        ),
    };

    rsx! {
        div { class: "flex flex-col h-full w-full overflow-hidden",
            // Top Bar: `<`  Routing  `Apply`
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
                h1 { class: "text-[16px] font-semibold tracking-tight text-white", "Routing" }
                if is_connected {
                    button {
                        class: "wp-brand-pill px-3 py-1 rounded-full text-[11px] font-semibold text-white cursor-pointer active:scale-95",
                        onclick: move |_| {
                            state.notify_info("Applying updated routing rules…");
                            state.connect_now();
                        },
                        "Apply"
                    }
                } else {
                    div { class: "size-9" }
                }
            }

            div { class: "flex-1 overflow-y-auto px-5 pb-8 flex flex-col gap-4",
                // Iran Routing Card
                div { class: "wp-glass rounded-[24px] p-4 flex flex-col gap-3",
                    div { class: "flex items-center justify-between gap-3",
                        div { class: "flex items-center gap-3",
                            CircularFlag { code: "IR", size: 36 }
                            div {
                                div { class: "text-sm font-semibold text-white", "Bypass Iran (Direct)" }
                                div { class: "text-[11px] text-white/55",
                                    "*.ir, {IRAN_DOMAINS.len()} sites & {iran_cidr_count()} Iran IP ranges"
                                }
                            }
                        }
                        Switch {
                            checked: r.bypass_iran,
                            onchange: move |v| state.mutate_active_profile(|p| p.routing.bypass_iran = v),
                        }
                    }
                    div { class: "flex items-center justify-between gap-2 pt-1 border-t border-white/[0.07]",
                        span { class: "text-[11px] text-white/50",
                            "Iranian banks, Snapp, Digikala & .ir go direct"
                        }
                        button {
                            class: "px-3 py-1 rounded-full bg-white/[0.07] hover:bg-white/[0.13] text-[11px] font-medium text-sky-300 cursor-pointer disabled:opacity-50",
                            disabled: refreshing_ir(),
                            onclick: on_refresh_iran,
                            if refreshing_ir() { "Updating…" } else { "Update IPs" }
                        }
                    }
                }

                // Quick Smart Toggles
                div { class: "wp-glass rounded-[24px] p-4 flex flex-col gap-3.5",
                    div { class: "flex items-center justify-between gap-3",
                        div {
                            div { class: "text-sm font-medium text-white", "Bypass Local Network" }
                            div { class: "text-[11px] text-white/50", "Keep LAN, router & local devices direct" }
                        }
                        Switch {
                            checked: r.bypass_private,
                            onchange: move |v| state.mutate_active_profile(|p| p.routing.bypass_private = v),
                        }
                    }
                    div { class: "h-px bg-white/[0.07]" }
                    div { class: "flex items-center justify-between gap-3",
                        div {
                            div { class: "text-sm font-medium text-white", "Block Ads & Trackers" }
                            div { class: "text-[11px] text-white/50", "Drop common ad networks & telemetry" }
                        }
                        Switch {
                            checked: r.block_ads,
                            onchange: move |v| state.mutate_active_profile(|p| p.routing.block_ads = v),
                        }
                    }
                }

                // Custom Rules Card (DIRECT · PROXY · BLOCK)
                div { class: "wp-glass rounded-[24px] p-4 flex flex-col gap-3.5",
                    div { class: "flex items-center justify-between",
                        div { class: "text-sm font-semibold text-white", "Custom Rules" }
                        Badge { variant: BadgeVariant::Secondary, "BLOCK → PROXY → DIRECT" }
                    }

                    // 3-Pill Segmented Bar
                    div { class: "grid grid-cols-3 gap-1.5 p-1 rounded-full bg-white/[0.05] border border-white/[0.08]",
                        RuleTabBtn {
                            label: "DIRECT",
                            count: r.direct.len(),
                            active: active_kind() == RuleKind::Direct,
                            accent: "bg-emerald-500/25 text-emerald-200 border-emerald-400/40",
                            onclick: move |_| {
                                active_kind.set(RuleKind::Direct);
                                rule_err.set(None);
                            }
                        }
                        RuleTabBtn {
                            label: "PROXY",
                            count: r.proxy.len(),
                            active: active_kind() == RuleKind::Proxy,
                            accent: "bg-indigo-500/30 text-indigo-200 border-indigo-400/45",
                            onclick: move |_| {
                                active_kind.set(RuleKind::Proxy);
                                rule_err.set(None);
                            }
                        }
                        RuleTabBtn {
                            label: "BLOCK",
                            count: r.block.len(),
                            active: active_kind() == RuleKind::Block,
                            accent: "bg-red-500/25 text-red-200 border-red-400/40",
                            onclick: move |_| {
                                active_kind.set(RuleKind::Block);
                                rule_err.set(None);
                            }
                        }
                    }

                    p { class: "text-[11px] text-white/55 leading-relaxed", "{kind_desc}" }

                    // Add Rule Input Bar
                    div { class: "flex items-center gap-2",
                        input {
                            class: "flex-1 h-10 rounded-full bg-white/[0.06] border border-white/12 px-4 text-xs text-white placeholder:text-white/40 outline-none focus:border-indigo-400/70 font-mono",
                            placeholder: "domain.com, 1.2.3.4, 10.0.0.0/8, keyword:ads",
                            value: "{new_rule()}",
                            oninput: move |e: FormEvent| {
                                new_rule.set(e.value());
                                rule_err.set(None);
                            },
                            onkeydown: move |e: KeyboardEvent| {
                                if e.key() == Key::Enter {
                                    add_rule_action();
                                }
                            },
                        }
                        Button {
                            size: ButtonSize::Sm,
                            class: "rounded-full px-4 h-10",
                            onclick: move |_| add_rule_action(),
                            "+ Add"
                        }
                    }

                    if let Some(ref err) = rule_err() {
                        div { class: "text-[11px] text-red-300 px-2", "{err}" }
                    }

                    // Active Rule Chips
                    if current_list.is_empty() {
                        div { class: "text-center py-5 text-xs text-white/40 border border-dashed border-white/10 rounded-2xl",
                            "No custom rules in this list yet. Add an IP, CIDR, or domain above."
                        }
                    } else {
                        div { class: "flex flex-wrap gap-2 pt-1",
                            for item in current_list.iter().cloned() {
                                {
                                    let del_item = item.clone();
                                    let kind = active_kind();
                                    rsx! {
                                        span { class: "inline-flex items-center gap-1.5 px-3 py-1 rounded-full border text-xs font-mono {chip_cls}",
                                            span { "{item}" }
                                            button {
                                                class: "opacity-70 hover:opacity-100 cursor-pointer text-sm leading-none",
                                                onclick: move |_| {
                                                    state.mutate_active_profile(|p| {
                                                        let list = match kind {
                                                            RuleKind::Direct => &mut p.routing.direct,
                                                            RuleKind::Proxy => &mut p.routing.proxy,
                                                            RuleKind::Block => &mut p.routing.block,
                                                        };
                                                        list.retain(|x| x != &del_item);
                                                    });
                                                },
                                                "×"
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }

                    // Helpful syntax hint + Clear button
                    div { class: "flex items-center justify-between pt-1 text-[10px] text-white/40",
                        span { "Supports: domain · full:host · keyword:x · IP/CIDR · port:25" }
                        if !current_list.is_empty() {
                            button {
                                class: "text-red-300/80 hover:text-red-300 cursor-pointer",
                                onclick: move |_| {
                                    let kind = active_kind();
                                    state.mutate_active_profile(|p| match kind {
                                        RuleKind::Direct => p.routing.direct.clear(),
                                        RuleKind::Proxy => p.routing.proxy.clear(),
                                        RuleKind::Block => p.routing.block.clear(),
                                    });
                                },
                                "Clear list"
                            }
                        }
                    }
                }

                // Live Preview of compiled rule count
                div { class: "text-center text-[11px] text-white/45",
                    if let Ok(preview) = routes::compile_routes_content(&r) {
                        "Active compiled rules file: {preview.lines().count()} lines (SNI sniffing ON)"
                    }
                }

                if is_connected {
                    Button {
                        variant: ButtonVariant::Default,
                        class: "w-full rounded-full h-11 wp-brand-pill text-white",
                        onclick: move |_| {
                            state.notify_info("Reconnecting with updated routing rules…");
                            state.connect_now();
                        },
                        "Apply Rules & Reconnect"
                    }
                }
            }
        }
    }
}

#[component]
fn RuleTabBtn(
    #[props(into)] label: String,
    count: usize,
    active: bool,
    #[props(into)] accent: String,
    onclick: EventHandler<MouseEvent>,
) -> Element {
    let cls = if active {
        format!("py-1.5 rounded-full text-xs font-semibold border transition-all cursor-pointer flex items-center justify-center gap-1.5 {accent}")
    } else {
        "py-1.5 rounded-full text-xs font-medium text-white/55 hover:text-white/90 border border-transparent transition-all cursor-pointer flex items-center justify-center gap-1.5".to_string()
    };
    rsx! {
        button { class: "{cls}", onclick: move |e| onclick.call(e),
            span { "{label}" }
            if count > 0 {
                span { class: "text-[10px] opacity-80 font-mono", "{count}" }
            }
        }
    }
}
