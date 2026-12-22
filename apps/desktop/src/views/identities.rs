use aether_core::identity;
use aether_core::resolve_aether_binary;
use dioxus::prelude::*;

use crate::format::format_bytes;
use crate::state::UiState;
use crate::ui::badge::{Badge, BadgeVariant};
use crate::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::ui::card::{Card, CardContent, CardDescription, CardHeader, CardTitle};
use crate::ui::table::{
    Table, TableBody, TableCell, TableHead, TableHeader, TableRow, TableWrapper,
};

#[component]
pub fn IdentitiesView(state: UiState) -> Element {
    let mut registering = use_signal(|| false);
    let ids = (state.identities)();
    let lastconn = (state.lastconn)();

    let mut do_register = move |which: &'static str| {
        let s = state;
        let cfg = s.config.read().clone();
        let prof = s.active_profile();
        let Some(bin) = resolve_aether_binary(Some(&cfg.aether_binary_path)) else {
            s.notify_error("`aether` binary not found.");
            return;
        };
        registering.set(true);
        spawn(async move {
            match identity::register_identities(
                &bin,
                which,
                Some(&prof.advanced.masque_config_path),
                Some(&prof.advanced.wg_config_path),
            )
            .await
            {
                Ok(_) => {
                    s.refresh_identities();
                    s.notify_info(format!("Pre-registered identity '{which}' successfully."));
                }
                Err(e) => s.notify_error(format!("Registration failed: {e}")),
            }
            registering.set(false);
        });
    };

    rsx! {
        div { class: "flex flex-col gap-5",
            div { class: "flex items-center justify-between flex-wrap gap-3",
                div {
                    h1 { class: "text-xl font-bold tracking-tight", "Identities & Last Connection" }
                    p { class: "text-sm text-muted-foreground", "Pre-register directly to avoid in-tunnel registration timeouts." }
                }
                Button {
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Sm,
                    onclick: move |_| state.refresh_identities(),
                    "Refresh"
                }
            }

            Card {
                CardHeader {
                    CardTitle { "Pre-Register Identities" }
                    CardDescription { "Runs `aether --register <which>` directly on your network." }
                }
                CardContent { class: "flex flex-wrap gap-2",
                    for target in ["gool", "masque", "wg", "gool-classic", "mim", "all"] {
                        Button {
                            variant: if target == "gool" { ButtonVariant::Default } else { ButtonVariant::Secondary },
                            size: ButtonSize::Sm,
                            disabled: registering(),
                            onclick: move |_| do_register(target),
                            "Register {target}"
                        }
                    }
                }
            }

            if let Some(ref lc) = lastconn {
                Card {
                    CardHeader {
                        CardTitle { "Last Successful Gateway" }
                        CardDescription { "{lc.path}" }
                    }
                    CardContent { class: "flex flex-wrap gap-2",
                        if let Some(ref peer) = lc.peer { Badge { variant: BadgeVariant::Success, "peer: {peer}" } }
                        if let Some(ref carrier) = lc.carrier { Badge { variant: BadgeVariant::Info, "carrier: {carrier}" } }
                        if let Some(ref sni) = lc.sni { Badge { variant: BadgeVariant::Secondary, "sni: {sni}" } }
                        if let Some(ref opener) = lc.opener { Badge { variant: BadgeVariant::Outline, "opener: {opener}" } }
                        if let Some(ref profile) = lc.profile { Badge { variant: BadgeVariant::Muted, "noize: {profile}" } }
                    }
                }
            }

            Card {
                CardHeader {
                    CardTitle { "Discovered Identity Files ({ids.len()})" }
                    CardDescription { "Existing WARP, MASQUE, Gool, and MiM device credentials on this Mac." }
                }
                CardContent {
                    TableWrapper {
                        Table {
                            TableHeader {
                                TableRow {
                                    TableHead { "File" }
                                    TableHead { "Type" }
                                    TableHead { "Device ID" }
                                    TableHead { "IPv4" }
                                    TableHead { "Size" }
                                    TableHead { "" }
                                }
                            }
                            TableBody {
                                for id in ids.iter() {
                                    {
                                        let del_path = id.path.clone();
                                        let fname = id.filename.clone();
                                        rsx! {
                                            TableRow {
                                                TableCell { class: "font-mono text-xs",
                                                    div { class: "font-semibold text-foreground", "{id.filename}" }
                                                    div { class: "text-muted-foreground", "{id.path}" }
                                                }
                                                TableCell { Badge { variant: BadgeVariant::Secondary, "{id.kind}" } }
                                                TableCell { class: "font-mono text-xs", "{id.device_id.as_deref().unwrap_or(\"—\")}" }
                                                TableCell { class: "font-mono text-xs", "{id.ipv4.as_deref().unwrap_or(\"—\")}" }
                                                TableCell { class: "font-mono text-xs", "{format_bytes(id.size_bytes)}" }
                                                TableCell {
                                                    Button {
                                                        variant: ButtonVariant::Destructive,
                                                        size: ButtonSize::Sm,
                                                        onclick: move |_| {
                                                            let s = state;
                                                            match identity::delete_file(&del_path) {
                                                                Ok(()) => {
                                                                    s.refresh_identities();
                                                                    s.notify_info(format!("Removed {fname}."));
                                                                }
                                                                Err(e) => s.notify_error(format!("Delete failed: {e}")),
                                                            }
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
                    }
                }
            }
        }
    }
}
