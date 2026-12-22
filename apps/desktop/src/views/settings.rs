use aether_core::config::{
    IpVersion, MasqueTransport, NoizeProfile, ProtocolMode, PsiphonMode, ScanMode, TorMode,
    TunDnsStrategy,
};
use aether_core::routes;
use dioxus::prelude::*;

use crate::state::UiState;
use crate::ui::badge::{Badge, BadgeVariant};
use crate::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::ui::card::{Card, CardContent, CardDescription, CardHeader, CardTitle};
use crate::ui::input::{Input, InputType};
use crate::ui::label::Label;
use crate::ui::select::Select;
use crate::ui::separator::Separator;
use crate::ui::switch::Switch;
use crate::ui::tabs::{Tabs, TabsContent, TabsList, TabsTrigger};
use crate::ui::textarea::Textarea;

#[component]
pub fn SettingsView(state: UiState) -> Element {
    let cfg = state.config.read().clone();
    let prof = state.active_profile();

    let block_text = prof.routing.block.join("\n");
    let direct_text = prof.routing.direct.join("\n");
    let bypass_text = cfg.tun.bypass_cidrs.join("\n");
    let tor_bridges_text = prof.tor.bridges.join("\n");

    rsx! {
        div { class: "flex flex-col gap-5",
            div { class: "flex items-center justify-between flex-wrap gap-3",
                div {
                    h1 { class: "text-xl font-bold tracking-tight", "Settings — {prof.remarks}" }
                    p { class: "text-sm text-muted-foreground", "Every Aether v2.5.0 protocol, TLS, obfuscation, TUN, routing, Tor, Psiphon, and Zero Trust control." }
                }
                Badge { variant: BadgeVariant::Success, "Auto-saved" }
            }

            Tabs { default_value: "connection", class: "w-full",
                TabsList { class: "flex-wrap h-auto gap-1",
                    TabsTrigger { value: "connection", "Connection" }
                    TabsTrigger { value: "transport", "Transport & Scan" }
                    TabsTrigger { value: "tls", "TLS & ECH" }
                    if cfg!(target_os = "macos") { TabsTrigger { value: "tun", "macOS TUN" } }
                    TabsTrigger { value: "routing", "Routing" }
                    TabsTrigger { value: "chain", "Tor & Psiphon" }
                    TabsTrigger { value: "advanced", "Zero Trust & Adv" }
                }

                // CONNECTION TAB
                TabsContent { value: "connection",
                    Card {
                        CardHeader {
                            CardTitle { "Connection & Endpoints" }
                            CardDescription { "Local proxy listeners, upstream chaining, IP family, and forced peer hops." }
                        }
                        CardContent { class: "grid grid-cols-1 md:grid-cols-2 gap-4",
                            FieldRow { label: "Profile Remarks",
                                Input {
                                    value: prof.remarks.clone(),
                                    oninput: move |e: FormEvent| {
                                        let v = e.value();
                                        state.mutate_active_profile(|p| p.remarks = v);
                                    }
                                }
                            }
                            FieldRow { label: "Protocol",
                                Select {
                                    value: prof.protocol.as_str(),
                                    onchange: move |e: FormEvent| {
                                        let mode = match e.value().as_str() {
                                            "masque" => ProtocolMode::Masque,
                                            "wg" => ProtocolMode::Wg,
                                            "gool" => ProtocolMode::Gool,
                                            "gool-classic" => ProtocolMode::GoolClassic,
                                            "mim" => ProtocolMode::Mim,
                                            _ => ProtocolMode::Gool,
                                        };
                                        state.mutate_active_profile(|p| p.protocol = mode);
                                    },
                                    option { value: "gool", "Gool (WireGuard over MASQUE)" }
                                    option { value: "masque", "MASQUE (HTTP/3 or HTTP/2)" }
                                    option { value: "wg", "Classic WireGuard" }
                                    option { value: "mim", "MASQUE-in-MASQUE (MiM)" }
                                    option { value: "gool-classic", "Gool Classic (WG in WG)" }
                                }
                            }
                            FieldRow { label: "SOCKS5 Bind Address",
                                Input {
                                    value: prof.bind.clone(),
                                    placeholder: "127.0.0.1:1819",
                                    oninput: move |e: FormEvent| {
                                        let v = e.value();
                                        state.mutate_active_profile(|p| p.bind = v);
                                    }
                                }
                            }
                            FieldRow { label: "HTTP CONNECT Proxy (optional)",
                                Input {
                                    value: prof.http_proxy.clone(),
                                    placeholder: "127.0.0.1:1828",
                                    oninput: move |e: FormEvent| {
                                        let v = e.value();
                                        state.mutate_active_profile(|p| p.http_proxy = v);
                                    }
                                }
                            }
                            FieldRow { label: "Upstream Proxy URL",
                                Input {
                                    value: prof.upstream.clone(),
                                    placeholder: "socks5://127.0.0.1:1080",
                                    oninput: move |e: FormEvent| {
                                        let v = e.value();
                                        state.mutate_active_profile(|p| p.upstream = v);
                                    }
                                }
                            }
                            FieldRow { label: "IP Version",
                                Select {
                                    value: prof.ip_version.as_aether_env(),
                                    onchange: move |e: FormEvent| {
                                        let ip = match e.value().as_str() {
                                            "v6" => IpVersion::V6,
                                            "both" => IpVersion::Both,
                                            _ => IpVersion::V4,
                                        };
                                        state.mutate_active_profile(|p| p.ip_version = ip);
                                    },
                                    option { value: "v4", "IPv4 only (-4)" }
                                    option { value: "v6", "IPv6 only (-6)" }
                                    option { value: "both", "Dual Stack (--dual)" }
                                }
                            }
                            FieldRow { label: "Exit Country Filter (--exit-loc)",
                                Input {
                                    value: prof.exit_loc.clone(),
                                    placeholder: "!IR,AZ,RU or DE,GB,SE",
                                    oninput: move |e: FormEvent| {
                                        let v = e.value();
                                        state.mutate_active_profile(|p| p.exit_loc = v);
                                    }
                                }
                            }
                            FieldRow { label: "NAT64 Country / Prefix (--nat64)",
                                Input {
                                    value: prof.nat64.clone(),
                                    placeholder: "auto | NL,GB | off | /96",
                                    oninput: move |e: FormEvent| {
                                        let v = e.value();
                                        state.mutate_active_profile(|p| p.nat64 = v);
                                    }
                                }
                            }
                            FieldRow { label: "Forced Peer (--peer ip:port)",
                                Input {
                                    value: prof.peer.clone(),
                                    placeholder: "162.159.198.2:443",
                                    oninput: move |e: FormEvent| {
                                        let v = e.value();
                                        state.mutate_active_profile(|p| p.peer = v);
                                    }
                                }
                            }
                            FieldRow { label: "Gool Inner WG Peer (--gool-peer)",
                                Input {
                                    value: prof.gool_peer.clone(),
                                    placeholder: "162.159.192.1:2408",
                                    oninput: move |e: FormEvent| {
                                        let v = e.value();
                                        state.mutate_active_profile(|p| p.gool_peer = v);
                                    }
                                }
                            }
                            FieldRow { label: "WiW Outer / Inner (--wiw-outer / inner)",
                                div { class: "flex gap-2",
                                    Input {
                                        value: prof.wiw_outer.clone(),
                                        placeholder: "outer ip:port",
                                        oninput: move |e: FormEvent| {
                                            let v = e.value();
                                            state.mutate_active_profile(|p| p.wiw_outer = v);
                                        }
                                    }
                                    Input {
                                        value: prof.wiw_inner.clone(),
                                        placeholder: "inner ip:port",
                                        oninput: move |e: FormEvent| {
                                            let v = e.value();
                                            state.mutate_active_profile(|p| p.wiw_inner = v);
                                        }
                                    }
                                }
                            }
                            FieldRow { label: "MiM Outer / Inner (--mim-outer / inner)",
                                div { class: "flex gap-2",
                                    Input {
                                        value: prof.mim_outer.clone(),
                                        placeholder: "outer ip:port",
                                        oninput: move |e: FormEvent| {
                                            let v = e.value();
                                            state.mutate_active_profile(|p| p.mim_outer = v);
                                        }
                                    }
                                    Input {
                                        value: prof.mim_inner.clone(),
                                        placeholder: "inner ip:port",
                                        oninput: move |e: FormEvent| {
                                            let v = e.value();
                                            state.mutate_active_profile(|p| p.mim_inner = v);
                                        }
                                    }
                                }
                            }
                            SwitchRow {
                                label: "Quick Reconnect",
                                desc: "Reuse last working gateway before scanning fresh",
                                checked: prof.quick_reconnect,
                                onchange: move |v| state.mutate_active_profile(|p| p.quick_reconnect = v),
                            }
                        }
                    }
                }

                // TRANSPORT & SCAN TAB
                TabsContent { value: "transport",
                    Card {
                        CardHeader {
                            CardTitle { "Transport, Scanning & Obfuscation" }
                            CardDescription { "Optimize between maximum throughput (H3/Turbo) and strict censorship bypass (H2/GFW/Ironclad)." }
                        }
                        CardContent { class: "grid grid-cols-1 md:grid-cols-2 gap-4",
                            FieldRow { label: "MASQUE Transport",
                                Select {
                                    value: match prof.transport { MasqueTransport::H3 => "h3", MasqueTransport::H2 => "h2" },
                                    onchange: move |e: FormEvent| {
                                        let tr = if e.value() == "h2" { MasqueTransport::H2 } else { MasqueTransport::H3 };
                                        state.mutate_active_profile(|p| p.transport = tr);
                                    },
                                    option { value: "h3", "HTTP/3 over QUIC (--h3)" }
                                    option { value: "h2", "HTTP/2 over TCP (--h2)" }
                                }
                            }
                            FieldRow { label: "Scan Mode (--scan)",
                                Select {
                                    value: prof.scan_mode.as_str(),
                                    onchange: move |e: FormEvent| {
                                        let m = match e.value().as_str() {
                                            "turbo" => ScanMode::Turbo,
                                            "thorough" => ScanMode::Thorough,
                                            "verified" => ScanMode::Verified,
                                            "ironclad" => ScanMode::Ironclad,
                                            _ => ScanMode::Balanced,
                                        };
                                        state.mutate_active_profile(|p| p.scan_mode = m);
                                    },
                                    option { value: "turbo", "turbo (first working edge)" }
                                    option { value: "balanced", "balanced (collect & pick fastest)" }
                                    option { value: "thorough", "thorough (sweep whole ranges)" }
                                    option { value: "verified", "verified (measured connect-ip)" }
                                    option { value: "ironclad", "ironclad (real HTTP check per edge)" }
                                }
                            }
                            FieldRow { label: "Noize Obfuscation (--noize)",
                                Select {
                                    value: prof.noize.as_str(),
                                    onchange: move |e: FormEvent| {
                                        let n = match e.value().as_str() {
                                            "off" => NoizeProfile::Off,
                                            "light" => NoizeProfile::Light,
                                            "balanced" => NoizeProfile::Balanced,
                                            "gfw" => NoizeProfile::Gfw,
                                            "aggressive" => NoizeProfile::Aggressive,
                                            _ => NoizeProfile::Firewall,
                                        };
                                        state.mutate_active_profile(|p| p.noize = n);
                                    },
                                    option { value: "off", "off" }
                                    option { value: "light", "light" }
                                    option { value: "firewall", "firewall (MASQUE default)" }
                                    option { value: "balanced", "balanced (WG/gool default)" }
                                    option { value: "gfw", "gfw (strict DPI)" }
                                    option { value: "aggressive", "aggressive" }
                                }
                            }
                            FieldRow { label: "QUIC Opener (--opener)",
                                Select {
                                    value: prof.opener.clone(),
                                    onchange: move |e: FormEvent| {
                                        let v = e.value();
                                        state.mutate_active_profile(|p| p.opener = v);
                                    },
                                    option { value: "auto", "auto (STUN + QUIC v2)" }
                                    option { value: "stun", "stun" }
                                    option { value: "quic-v2", "quic-v2" }
                                    option { value: "off", "off" }
                                }
                            }
                            FieldRow { label: "Handshake Via Helper (--handshake-via)",
                                Input {
                                    value: prof.handshake_via.clone(),
                                    placeholder: "DE or socks5://127.0.0.1:1080",
                                    oninput: move |e: FormEvent| {
                                        let v = e.value();
                                        state.mutate_active_profile(|p| p.handshake_via = v);
                                    }
                                }
                            }
                            FieldRow { label: "In-Tunnel DNS (--dns)",
                                Input {
                                    value: prof.dns.clone(),
                                    placeholder: "1.1.1.1,1.0.0.1",
                                    oninput: move |e: FormEvent| {
                                        let v = e.value();
                                        state.mutate_active_profile(|p| p.dns = v);
                                    }
                                }
                            }
                            FieldRow { label: "HTTP/2 Peer Override (--h2-peer)",
                                Input {
                                    value: prof.h2_peer.clone(),
                                    placeholder: "162.159.198.2:443",
                                    oninput: move |e: FormEvent| {
                                        let v = e.value();
                                        state.mutate_active_profile(|p| p.h2_peer = v);
                                    }
                                }
                            }
                            FieldRow { label: "WG Persistent Keepalive (s)",
                                Input {
                                    r#type: InputType::Number,
                                    value: prof.wg_keepalive.to_string(),
                                    oninput: move |e: FormEvent| {
                                        if let Ok(n) = e.value().parse::<u64>() {
                                            state.mutate_active_profile(|p| p.wg_keepalive = n);
                                        }
                                    }
                                }
                            }
                            SwitchRow {
                                label: "Disable QUIC v2 in auto opener",
                                desc: "Passes --no-quic-v2",
                                checked: prof.no_quic_v2,
                                onchange: move |v| state.mutate_active_profile(|p| p.no_quic_v2 = v),
                            }
                            SwitchRow {
                                label: "Skip data-plane check",
                                desc: "Passes --no-data-check for faster startup",
                                checked: prof.no_data_check,
                                onchange: move |v| state.mutate_active_profile(|p| p.no_data_check = v),
                            }
                        }
                    }
                }

                // TLS & ECH TAB
                TabsContent { value: "tls",
                    Card {
                        CardHeader {
                            CardTitle { "TLS Fingerprint, SNI, Fragmentation & ECH" }
                            CardDescription { "Full control over BoringSSL Chrome fingerprint customization and ClientHello fragmentation." }
                        }
                        CardContent { class: "grid grid-cols-1 md:grid-cols-2 gap-4",
                            FieldRow { label: "MASQUE SNI (--masque-sni)",
                                Input {
                                    value: prof.tls.masque_sni.clone(),
                                    placeholder: "www.chess.com or auto",
                                    oninput: move |e: FormEvent| {
                                        let v = e.value();
                                        state.mutate_active_profile(|p| p.tls.masque_sni = v);
                                    }
                                }
                            }
                            FieldRow { label: "ECH (--ech)",
                                Input {
                                    value: prof.tls.ech.clone(),
                                    placeholder: "auto or base64",
                                    oninput: move |e: FormEvent| {
                                        let v = e.value();
                                        state.mutate_active_profile(|p| p.tls.ech = v);
                                    }
                                }
                            }
                            FieldRow { label: "ECH DNS (--ech-dns)",
                                Input {
                                    value: prof.tls.ech_dns.clone(),
                                    placeholder: "udp://1.1.1.1 or https://.../dns-query",
                                    oninput: move |e: FormEvent| {
                                        let v = e.value();
                                        state.mutate_active_profile(|p| p.tls.ech_dns = v);
                                    }
                                }
                            }
                            FieldRow { label: "ECH Domain (--ech-domain)",
                                Input {
                                    value: prof.tls.ech_domain.clone(),
                                    placeholder: "cloudflare-ech.com",
                                    oninput: move |e: FormEvent| {
                                        let v = e.value();
                                        state.mutate_active_profile(|p| p.tls.ech_domain = v);
                                    }
                                }
                            }
                            FieldRow { label: "Fragment Size / Delay",
                                div { class: "flex gap-2",
                                    Input {
                                        value: prof.tls.fragment_size.clone(),
                                        placeholder: "8-16",
                                        oninput: move |e: FormEvent| {
                                            let v = e.value();
                                            state.mutate_active_profile(|p| p.tls.fragment_size = v);
                                        }
                                    }
                                    Input {
                                        value: prof.tls.fragment_delay.clone(),
                                        placeholder: "2-10",
                                        oninput: move |e: FormEvent| {
                                            let v = e.value();
                                            state.mutate_active_profile(|p| p.tls.fragment_delay = v);
                                        }
                                    }
                                }
                            }
                            FieldRow { label: "TLS 1.3 Ciphers",
                                Input {
                                    value: prof.tls.tls13_ciphers.clone(),
                                    placeholder: "TLS_AES_128_GCM_SHA256:...",
                                    oninput: move |e: FormEvent| {
                                        let v = e.value();
                                        state.mutate_active_profile(|p| p.tls.tls13_ciphers = v);
                                    }
                                }
                            }
                            FieldRow { label: "TLS Groups",
                                Input {
                                    value: prof.tls.tls_groups.clone(),
                                    placeholder: "P-256:X25519:P-384",
                                    oninput: move |e: FormEvent| {
                                        let v = e.value();
                                        state.mutate_active_profile(|p| p.tls.tls_groups = v);
                                    }
                                }
                            }
                            FieldRow { label: "ALPS / Cert Compression",
                                div { class: "flex gap-2",
                                    Input {
                                        value: prof.tls.tls_alps.clone(),
                                        placeholder: "new | old",
                                        oninput: move |e: FormEvent| {
                                            let v = e.value();
                                            state.mutate_active_profile(|p| p.tls.tls_alps = v);
                                        }
                                    }
                                    Input {
                                        value: prof.tls.tls_cert_compression.clone(),
                                        placeholder: "brotli",
                                        oninput: move |e: FormEvent| {
                                            let v = e.value();
                                            state.mutate_active_profile(|p| p.tls.tls_cert_compression = v);
                                        }
                                    }
                                }
                            }
                            SwitchRow {
                                label: "Fragment TLS ClientHello (--fragment)",
                                desc: "Splits ClientHello on H2 and WARP API calls",
                                checked: prof.tls.fragment,
                                onchange: move |v| state.mutate_active_profile(|p| p.tls.fragment = v),
                            }
                            SwitchRow {
                                label: "Strict TLS Verify (--tls-verify)",
                                desc: "Verify gateway pins & WARP API roots",
                                checked: prof.tls.tls_verify,
                                onchange: move |v| state.mutate_active_profile(|p| p.tls.tls_verify = v),
                            }
                            SwitchRow {
                                label: "Disable GREASE",
                                desc: "Passes --disable-grease",
                                checked: prof.tls.disable_grease,
                                onchange: move |v| state.mutate_active_profile(|p| p.tls.disable_grease = v),
                            }
                            SwitchRow {
                                label: "Enable ECH GREASE",
                                desc: "Passes --enable-ech-grease",
                                checked: prof.tls.enable_ech_grease,
                                onchange: move |v| state.mutate_active_profile(|p| p.tls.enable_ech_grease = v),
                            }
                        }
                    }
                }

                // MACOS TUN TAB
                TabsContent { value: "tun",
                    Card {
                        CardHeader {
                            CardTitle { "macOS Kernel TUN (utun) Engine" }
                            CardDescription { "Routes system traffic via Rust tun2proxy with MSS=MTU-40 tuning and crash-safe route/DNS rollback." }
                        }
                        CardContent { class: "grid grid-cols-1 md:grid-cols-2 gap-4",
                            SwitchRow {
                                label: "Auto-enable TUN on Connect",
                                desc: "Prompts macOS admin password only for aether-tun-helper",
                                checked: cfg.tun.enabled,
                                onchange: move |v| {
                                    let mut s = state;
                                    s.config.write().tun.enabled = v;
                                    s.save_config();
                                },
                            }
                            SwitchRow {
                                label: "System SOCKS5 Proxy Fallback",
                                desc: "Use macOS networksetup proxy if TUN is disabled",
                                checked: cfg.tun.enable_system_proxy_fallback,
                                onchange: move |v| {
                                    let mut s = state;
                                    s.config.write().tun.enable_system_proxy_fallback = v;
                                    s.save_config();
                                },
                            }
                            FieldRow { label: "MTU (TCP MSS = MTU - 40 = {cfg.tun.mtu.saturating_sub(40)})",
                                Input {
                                    r#type: InputType::Number,
                                    value: cfg.tun.mtu.to_string(),
                                    oninput: move |e: FormEvent| {
                                        if let Ok(n) = e.value().parse::<u16>() {
                                            let mut s = state;
                                            s.config.write().tun.mtu = n;
                                            s.save_config();
                                        }
                                    }
                                }
                            }
                            FieldRow { label: "DNS Strategy",
                                Select {
                                    value: cfg.tun.dns_strategy.as_str(),
                                    onchange: move |e: FormEvent| {
                                        let d = match e.value().as_str() {
                                            "over-tcp" => TunDnsStrategy::OverTcp,
                                            "direct" => TunDnsStrategy::Direct,
                                            _ => TunDnsStrategy::Virtual,
                                        };
                                        let mut s = state;
                                        s.config.write().tun.dns_strategy = d;
                                        s.save_config();
                                    },
                                    option { value: "virtual", "virtual (fastest, fake-IP pool)" }
                                    option { value: "over-tcp", "over-tcp (leak-proof DNS over TCP)" }
                                    option { value: "direct", "direct" }
                                }
                            }
                            FieldRow { label: "TUN DNS Server",
                                Input {
                                    value: cfg.tun.dns_addr.clone(),
                                    oninput: move |e: FormEvent| {
                                        let mut s = state;
                                        s.config.write().tun.dns_addr = e.value();
                                        s.save_config();
                                    }
                                }
                            }
                            FieldRow { label: "Max Concurrent Sessions",
                                Input {
                                    r#type: InputType::Number,
                                    value: cfg.tun.max_sessions.to_string(),
                                    oninput: move |e: FormEvent| {
                                        if let Ok(n) = e.value().parse::<usize>() {
                                            let mut s = state;
                                            s.config.write().tun.max_sessions = n.max(32);
                                            s.save_config();
                                        }
                                    }
                                }
                            }
                            SwitchRow {
                                label: "Override System DNS",
                                desc: "Restored automatically from backup journal on disconnect",
                                checked: cfg.tun.set_system_dns,
                                onchange: move |v| {
                                    let mut s = state;
                                    s.config.write().tun.set_system_dns = v;
                                    s.save_config();
                                },
                            }
                            SwitchRow {
                                label: "Route IPv6 through TUN",
                                desc: "Adds ::/1 and 8000::/1 split routes",
                                checked: cfg.tun.ipv6_enabled,
                                onchange: move |v| {
                                    let mut s = state;
                                    s.config.write().tun.ipv6_enabled = v;
                                    s.save_config();
                                },
                            }
                            div { class: "md:col-span-2",
                                FieldRow { label: "Extra Bypass CIDRs (one per line; Cloudflare ranges are bypassed automatically)",
                                    Textarea {
                                        rows: 4,
                                        value: bypass_text,
                                        placeholder: "192.168.0.0/16\n10.0.0.0/8",
                                        oninput: move |e: FormEvent| {
                                            let list: Vec<String> = e
                                                .value()
                                                .lines()
                                                .map(|l| l.trim().to_string())
                                                .filter(|l| !l.is_empty())
                                                .collect();
                                            let mut s = state;
                                            s.config.write().tun.bypass_cidrs = list;
                                            s.save_config();
                                        }
                                    }
                                }
                            }
                        }
                    }
                }

                // ROUTING TAB
                TabsContent { value: "routing",
                    Card {
                        CardHeader {
                            CardTitle { "Split Routing & Blocking Rules" }
                            CardDescription { "Block is checked first, then direct (bypass tunnel), otherwise traffic goes through Aether." }
                        }
                        CardContent { class: "flex flex-col gap-4",
                            div { class: "flex gap-2 flex-wrap",
                                Button {
                                    variant: ButtonVariant::Secondary,
                                    size: ButtonSize::Sm,
                                    onclick: move |_| {
                                        let ads = routes::preset_block_ads();
                                        state.mutate_active_profile(|p| {
                                            for a in ads {
                                                if !p.routing.block.contains(&a) {
                                                    p.routing.block.push(a);
                                                }
                                            }
                                        });
                                        state.notify_info("Added ad/tracker block preset.");
                                    },
                                    "+ Add Ad-Block Preset"
                                }
                            }
                            div { class: "grid grid-cols-1 md:grid-cols-2 gap-4",
                                FieldRow { label: "Block List (--route-block)",
                                    Textarea {
                                        rows: 6,
                                        value: block_text,
                                        placeholder: "keyword:doubleclick\nexample.com",
                                        oninput: move |e: FormEvent| {
                                            let list: Vec<String> = e.value().lines().map(|l| l.trim().to_string()).filter(|l| !l.is_empty()).collect();
                                            state.mutate_active_profile(|p| p.routing.block = list);
                                        }
                                    }
                                }
                                FieldRow { label: "Direct / Bypass List (--route-direct)",
                                    Textarea {
                                        rows: 6,
                                        value: direct_text,
                                        placeholder: "private\n10.0.0.0/8",
                                        oninput: move |e: FormEvent| {
                                            let list: Vec<String> = e.value().lines().map(|l| l.trim().to_string()).filter(|l| !l.is_empty()).collect();
                                            state.mutate_active_profile(|p| p.routing.direct = list);
                                        }
                                    }
                                }
                            }
                            SwitchRow {
                                label: "SNI Route Sniffing (AETHER_ROUTE_SNIFF)",
                                desc: "Required for domain routing rules behind TUN",
                                checked: prof.routing.route_sniff,
                                onchange: move |v| state.mutate_active_profile(|p| p.routing.route_sniff = v),
                            }
                        }
                    }
                }

                // TOR & PSIPHON TAB
                TabsContent { value: "chain",
                    Card {
                        CardHeader {
                            CardTitle { "Tor & Psiphon Chaining" }
                            CardDescription { "Chain Tor or Psiphon inside Aether, reverse-dial Aether through them, or run standalone." }
                        }
                        CardContent { class: "grid grid-cols-1 md:grid-cols-2 gap-4",
                            FieldRow { label: "Tor Mode",
                                Select {
                                    value: match prof.tor.mode {
                                        TorMode::Off => "off",
                                        TorMode::Chain => "chain",
                                        TorMode::Reverse => "reverse",
                                        TorMode::Only => "only",
                                    },
                                    onchange: move |e: FormEvent| {
                                        let m = match e.value().as_str() {
                                            "chain" => TorMode::Chain,
                                            "reverse" => TorMode::Reverse,
                                            "only" => TorMode::Only,
                                            _ => TorMode::Off,
                                        };
                                        state.mutate_active_profile(|p| p.tor.mode = m);
                                    },
                                    option { value: "off", "Off" }
                                    option { value: "chain", "Chain (Aether -> WARP -> Tor)" }
                                    option { value: "reverse", "Reverse (Tor -> WARP H2)" }
                                    option { value: "only", "Tor Only" }
                                }
                            }
                            FieldRow { label: "Tor SOCKS Bind",
                                Input {
                                    value: prof.tor.bind.clone(),
                                    oninput: move |e: FormEvent| {
                                        let v = e.value();
                                        state.mutate_active_profile(|p| p.tor.bind = v);
                                    }
                                }
                            }
                            div { class: "md:col-span-2",
                                FieldRow { label: "Custom Tor Bridges (one per line)",
                                    Textarea {
                                        rows: 3,
                                        value: tor_bridges_text,
                                        placeholder: "obfs4 1.2.3.4:443 FINGERPRINT cert=... iat-mode=0",
                                        oninput: move |e: FormEvent| {
                                            let list: Vec<String> = e.value().lines().map(|l| l.trim().to_string()).filter(|l| !l.is_empty()).collect();
                                            state.mutate_active_profile(|p| p.tor.bridges = list);
                                        }
                                    }
                                }
                            }
                            Separator { class: "md:col-span-2 my-1" }
                            FieldRow { label: "Psiphon Mode",
                                Select {
                                    value: match prof.psiphon.mode {
                                        PsiphonMode::Off => "off",
                                        PsiphonMode::Chain => "chain",
                                        PsiphonMode::Reverse => "reverse",
                                        PsiphonMode::Only => "only",
                                    },
                                    onchange: move |e: FormEvent| {
                                        let m = match e.value().as_str() {
                                            "chain" => PsiphonMode::Chain,
                                            "reverse" => PsiphonMode::Reverse,
                                            "only" => PsiphonMode::Only,
                                            _ => PsiphonMode::Off,
                                        };
                                        state.mutate_active_profile(|p| p.psiphon.mode = m);
                                    },
                                    option { value: "off", "Off" }
                                    option { value: "chain", "Chain (Aether -> WARP -> Psiphon)" }
                                    option { value: "reverse", "Reverse (Psiphon -> WARP H2)" }
                                    option { value: "only", "Psiphon Only" }
                                }
                            }
                            FieldRow { label: "Psiphon Region (--psiphon-region)",
                                Input {
                                    value: prof.psiphon.region.clone(),
                                    placeholder: "DE, NL, GB, US",
                                    oninput: move |e: FormEvent| {
                                        let v = e.value();
                                        state.mutate_active_profile(|p| p.psiphon.region = v);
                                    }
                                }
                            }
                            FieldRow { label: "Psiphon Shape (--psiphon-mode)",
                                Select {
                                    value: prof.psiphon.shape.clone(),
                                    onchange: move |e: FormEvent| {
                                        let v = e.value();
                                        state.mutate_active_profile(|p| p.psiphon.shape = v);
                                    },
                                    option { value: "auto", "auto" }
                                    option { value: "cdn", "cdn (fronted meek)" }
                                    option { value: "direct", "direct" }
                                }
                            }
                            FieldRow { label: "Psiphon SOCKS Bind",
                                Input {
                                    value: prof.psiphon.bind.clone(),
                                    oninput: move |e: FormEvent| {
                                        let v = e.value();
                                        state.mutate_active_profile(|p| p.psiphon.bind = v);
                                    }
                                }
                            }
                        }
                    }
                }

                // ZERO TRUST & ADVANCED TAB
                TabsContent { value: "advanced",
                    Card {
                        CardHeader {
                            CardTitle { "Zero Trust, Identity Paths & Engine Binaries" }
                            CardDescription { "Organization enrolment, API overrides, performance profile, and binary locations." }
                        }
                        CardContent { class: "grid grid-cols-1 md:grid-cols-2 gap-4",
                            FieldRow { label: "Zero Trust Team (--team)",
                                Input {
                                    value: prof.zero_trust.team.clone(),
                                    placeholder: "your-org",
                                    oninput: move |e: FormEvent| {
                                        let v = e.value();
                                        state.mutate_active_profile(|p| p.zero_trust.team = v);
                                    }
                                }
                            }
                            FieldRow { label: "Access Email / Service Token ID",
                                Input {
                                    value: prof.zero_trust.access_email.clone(),
                                    placeholder: "you@company.com",
                                    oninput: move |e: FormEvent| {
                                        let v = e.value();
                                        state.mutate_active_profile(|p| p.zero_trust.access_email = v);
                                    }
                                }
                            }
                            FieldRow { label: "MASQUE Config Path (--masque-config)",
                                Input {
                                    value: prof.advanced.masque_config_path.clone(),
                                    placeholder: "/Users/you/aether-masque.toml",
                                    oninput: move |e: FormEvent| {
                                        let v = e.value();
                                        state.mutate_active_profile(|p| p.advanced.masque_config_path = v);
                                    }
                                }
                            }
                            FieldRow { label: "Performance Profile (--perf)",
                                Select {
                                    value: prof.advanced.perf_profile.clone(),
                                    onchange: move |e: FormEvent| {
                                        let v = e.value();
                                        state.mutate_active_profile(|p| p.advanced.perf_profile = v);
                                    },
                                    option { value: "high", "high (Apple Silicon / servers)" }
                                    option { value: "medium", "medium (desktop)" }
                                    option { value: "low", "low (embedded)" }
                                }
                            }
                            FieldRow { label: "Aether Log Level",
                                Select {
                                    value: prof.advanced.log_level.clone(),
                                    onchange: move |e: FormEvent| {
                                        let v = e.value();
                                        state.mutate_active_profile(|p| p.advanced.log_level = v);
                                    },
                                    option { value: "info", "info" }
                                    option { value: "debug", "debug" }
                                    option { value: "warn", "warn" }
                                    option { value: "error", "error" }
                                    option { value: "trace", "trace" }
                                }
                            }
                            FieldRow { label: "API Address Override (--api-address)",
                                Input {
                                    value: prof.advanced.api_address.clone(),
                                    placeholder: "162.159.137.105",
                                    oninput: move |e: FormEvent| {
                                        let v = e.value();
                                        state.mutate_active_profile(|p| p.advanced.api_address = v);
                                    }
                                }
                            }
                            FieldRow { label: "Aether Binary Path",
                                Input {
                                    value: cfg.aether_binary_path.clone(),
                                    oninput: move |e: FormEvent| {
                                        let mut s = state;
                                        s.config.write().aether_binary_path = e.value();
                                        s.save_config();
                                    }
                                }
                            }
                            FieldRow { label: "TUN Helper Binary Path",
                                Input {
                                    value: cfg.tun_helper_path.clone(),
                                    placeholder: "auto-detected next to app",
                                    oninput: move |e: FormEvent| {
                                        let mut s = state;
                                        s.config.write().tun_helper_path = e.value();
                                        s.save_config();
                                    }
                                }
                            }
                            SwitchRow {
                                label: "Zero Trust Gateway Proxy (--gateway)",
                                desc: "Route HTTP/HTTPS through org gateway proxy",
                                checked: prof.zero_trust.gateway,
                                onchange: move |v| state.mutate_active_profile(|p| p.zero_trust.gateway = v),
                            }
                            SwitchRow {
                                label: "Auto Reprovision Refused Identity",
                                desc: "AETHER_REPROVISION",
                                checked: prof.advanced.reprovision,
                                onchange: move |v| state.mutate_active_profile(|p| p.advanced.reprovision = v),
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn FieldRow(#[props(into)] label: String, children: Element) -> Element {
    rsx! {
        div { class: "flex flex-col gap-1.5",
            Label { "{label}" }
            {children}
        }
    }
}

#[component]
fn SwitchRow(
    #[props(into)] label: String,
    #[props(into)] desc: String,
    checked: bool,
    onchange: EventHandler<bool>,
) -> Element {
    rsx! {
        div { class: "flex items-center justify-between gap-3 rounded-lg border bg-muted/30 px-3.5 py-2.5",
            div {
                div { class: "text-sm font-medium", "{label}" }
                div { class: "text-xs text-muted-foreground", "{desc}" }
            }
            Switch { checked, onchange }
        }
    }
}
