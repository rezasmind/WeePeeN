use dioxus::prelude::*;

use crate::state::UiState;
use crate::ui::badge::{Badge, BadgeVariant};
use crate::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::ui::card::{Card, CardContent};
use crate::ui::input::Input;
use crate::ui::select::Select;

#[component]
pub fn LogsView(state: UiState) -> Element {
    let mut filter_level = use_signal(|| "all".to_string());
    let mut query = use_signal(String::new);

    let logs = (state.logs)();
    let q = query().to_ascii_lowercase();
    let lvl = filter_level();

    let filtered: Vec<_> = logs
        .iter()
        .filter(|e| lvl == "all" || e.level.eq_ignore_ascii_case(&lvl))
        .filter(|e| q.is_empty() || e.message.to_ascii_lowercase().contains(&q))
        .cloned()
        .collect();

    rsx! {
        div { class: "flex flex-col gap-4 h-full",
            div { class: "flex items-center justify-between flex-wrap gap-3",
                div {
                    h1 { class: "text-xl font-bold tracking-tight", "Live Logs" }
                    p { class: "text-sm text-muted-foreground", "Real-time stream from Aether engine and macOS TUN helper ({filtered.len()} lines)." }
                }
                div { class: "flex items-center gap-2",
                    Select {
                        class: "w-28",
                        value: filter_level(),
                        onchange: move |e: FormEvent| filter_level.set(e.value()),
                        option { value: "all", "All" }
                        option { value: "info", "Info" }
                        option { value: "warn", "Warn" }
                        option { value: "error", "Error" }
                        option { value: "debug", "Debug" }
                    }
                    Input {
                        class: "w-48",
                        placeholder: "Filter text…",
                        value: query(),
                        oninput: move |e: FormEvent| query.set(e.value()),
                    }
                    Button {
                        variant: ButtonVariant::Outline,
                        size: ButtonSize::Sm,
                        onclick: move |_| {
                            let mut s = state;
                            s.services.read().engine.clear_logs();
                            s.logs.set(Vec::new());
                        },
                        "Clear"
                    }
                }
            }

            Card { class: "flex-1 min-h-[420px] py-3",
                CardContent { class: "h-[460px] overflow-auto font-mono text-xs flex flex-col gap-1 px-4",
                    if filtered.is_empty() {
                        div { class: "text-muted-foreground py-12 text-center",
                            "No log entries yet. Click Connect on Dashboard to start Aether."
                        }
                    } else {
                        for entry in filtered.iter().rev() {
                            {
                                let bv = match entry.level.as_str() {
                                    "error" => BadgeVariant::Destructive,
                                    "warn" => BadgeVariant::Warning,
                                    "debug" => BadgeVariant::Muted,
                                    _ => BadgeVariant::Secondary,
                                };
                                rsx! {
                                    div { class: "flex items-start gap-2 py-0.5 border-b border-border/30",
                                        span { class: "text-muted-foreground shrink-0", "{entry.timestamp}" }
                                        Badge { variant: bv, class: "text-[10px] px-1.5 py-0 uppercase shrink-0", "{entry.level}" }
                                        span { class: "break-all whitespace-pre-wrap text-foreground/90", "{entry.message}" }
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
