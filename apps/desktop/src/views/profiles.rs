use aether_core::config::AetherProfile;
use aether_core::resolve_aether_binary;
use dioxus::prelude::*;
use uuid::Uuid;

use crate::state::{NavTab, UiState};
use crate::ui::badge::{Badge, BadgeVariant};
use crate::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::ui::card::{Card, CardContent, CardDescription, CardFooter, CardHeader, CardTitle};

#[component]
pub fn ProfilesView(state: UiState) -> Element {
    let cfg = state.config.read().clone();
    let bin_path = resolve_aether_binary(Some(&cfg.aether_binary_path))
        .map(|p| p.to_string_lossy().to_string())
        .unwrap_or_else(|| "aether".to_string());

    let active = state.active_profile();
    let preview_cmd = active.to_command_preview(&bin_path);

    let add_blank = move |_| {
        let mut s = state;
        let mut p = AetherProfile::default();
        p.id = Uuid::new_v4().to_string();
        p.remarks = format!("Profile {}", s.config.read().profiles.len() + 1);
        let new_id = p.id.clone();
        s.config.write().upsert_profile(p);
        s.config.write().active_profile_id = new_id;
        s.save_config();
        s.active_tab.set(NavTab::Settings);
    };

    let restore_presets = move |_| {
        let mut s = state;
        for preset in [
            AetherProfile::preset_w1(),
            AetherProfile::preset_turbo_masque_h3(),
            AetherProfile::preset_masque_h2_stealth(),
            AetherProfile::preset_mim(),
            AetherProfile::preset_wireguard(),
        ] {
            let exists = s.config.read().profiles.iter().any(|p| p.id == preset.id);
            if !exists {
                s.config.write().upsert_profile(preset);
            }
        }
        s.save_config();
        s.notify_info("Preset profiles ensured.");
    };

    rsx! {
        div { class: "flex flex-col gap-5",
            div { class: "flex items-center justify-between flex-wrap gap-3",
                div {
                    h1 { class: "text-xl font-bold tracking-tight", "Profiles" }
                    p { class: "text-sm text-muted-foreground", "Manage Aether connection profiles including your w1 setup and speed presets." }
                }
                div { class: "flex items-center gap-2",
                    Button { variant: ButtonVariant::Outline, size: ButtonSize::Sm, onclick: restore_presets, "Restore Presets" }
                    Button { size: ButtonSize::Sm, onclick: add_blank, "+ New Profile" }
                }
            }

            div { class: "grid grid-cols-1 md:grid-cols-2 xl:grid-cols-3 gap-4",
                for p in cfg.profiles.iter().cloned() {
                    {
                        let is_active = p.id == cfg.active_profile_id;
                        let pid = p.id.clone();
                        let pid_edit = p.id.clone();
                        let pid_dup = p.clone();
                        let pid_del = p.id.clone();
                        let can_delete = cfg.profiles.len() > 1;
                        rsx! {
                            Card { class: if is_active { "border-primary/50" } else { "" },
                                CardHeader {
                                    div { class: "flex items-center justify-between w-full gap-2",
                                        CardTitle { "{p.remarks}" }
                                        if is_active {
                                            Badge { variant: BadgeVariant::Success, "Active" }
                                        }
                                    }
                                    CardDescription { "{p.protocol.label()}" }
                                }
                                CardContent { class: "flex flex-wrap gap-1.5",
                                    Badge { variant: BadgeVariant::Outline, "{p.transport:?}" }
                                    Badge { variant: BadgeVariant::Secondary, "scan: {p.scan_mode.as_str()}" }
                                    Badge { variant: BadgeVariant::Secondary, "noize: {p.noize.as_str()}" }
                                    Badge { variant: BadgeVariant::Muted, "sni: {p.tls.masque_sni}" }
                                    Badge { variant: BadgeVariant::Muted, "{p.bind}" }
                                    if !p.peer.is_empty() {
                                        Badge { variant: BadgeVariant::Info, "peer: {p.peer}" }
                                    }
                                }
                                CardFooter { class: "flex-wrap",
                                    Button {
                                        variant: if is_active { ButtonVariant::Secondary } else { ButtonVariant::Default },
                                        size: ButtonSize::Sm,
                                        onclick: move |_| {
                                            let mut s = state;
                                            s.config.write().active_profile_id = pid.clone();
                                            s.save_config();
                                            s.refresh_identities();
                                        },
                                        if is_active { "Selected" } else { "Activate" }
                                    }
                                    Button {
                                        variant: ButtonVariant::Outline,
                                        size: ButtonSize::Sm,
                                        onclick: move |_| {
                                            let mut s = state;
                                            s.config.write().active_profile_id = pid_edit.clone();
                                            s.active_tab.set(NavTab::Settings);
                                        },
                                        "Configure"
                                    }
                                    Button {
                                        variant: ButtonVariant::Ghost,
                                        size: ButtonSize::Sm,
                                        onclick: move |_| {
                                            let mut s = state;
                                            let mut copy = pid_dup.clone();
                                            copy.id = Uuid::new_v4().to_string();
                                            copy.remarks = format!("{} (Copy)", copy.remarks);
                                            s.config.write().upsert_profile(copy);
                                            s.save_config();
                                        },
                                        "Duplicate"
                                    }
                                    if can_delete {
                                        Button {
                                            variant: ButtonVariant::Destructive,
                                            size: ButtonSize::Sm,
                                            onclick: move |_| {
                                                let mut s = state;
                                                s.config.write().delete_profile(&pid_del);
                                                s.save_config();
                                            },
                                            "Delete"
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }

            Card {
                CardHeader {
                    CardTitle { "Generated Aether Command Preview" }
                    CardDescription { "Exact flags & env vars passed to aether v2.5.0 for '{active.remarks}'" }
                }
                CardContent {
                    pre { class: "p-3 rounded-md bg-muted/60 border text-xs font-mono whitespace-pre-wrap break-all text-foreground",
                        "{preview_cmd}"
                    }
                }
            }
        }
    }
}
