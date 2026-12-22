use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::countries::{find_country, resolve_psiphon_binary, CountryMethod};
use crate::ensure_app_data_dir;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProtocolMode {
    Masque,
    Wg,
    Gool,
    GoolClassic,
    Mim,
}

impl Default for ProtocolMode {
    fn default() -> Self {
        Self::Gool
    }
}

impl ProtocolMode {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Masque => "masque",
            Self::Wg => "wg",
            Self::Gool => "gool",
            Self::GoolClassic => "gool-classic",
            Self::Mim => "mim",
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            Self::Masque => "MASQUE",
            Self::Wg => "WireGuard",
            Self::Gool => "Gool (WG over MASQUE)",
            Self::GoolClassic => "Gool Classic (WG in WG)",
            Self::Mim => "MiM (MASQUE in MASQUE)",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MasqueTransport {
    H3,
    H2,
}

impl Default for MasqueTransport {
    fn default() -> Self {
        Self::H3
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum IpVersion {
    V4,
    V6,
    Both,
}

impl Default for IpVersion {
    fn default() -> Self {
        Self::V4
    }
}

impl IpVersion {
    pub fn as_aether_env(&self) -> &'static str {
        match self {
            Self::V4 => "v4",
            Self::V6 => "v6",
            Self::Both => "both",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ScanMode {
    Turbo,
    Balanced,
    Thorough,
    Verified,
    Ironclad,
}

impl Default for ScanMode {
    fn default() -> Self {
        Self::Balanced
    }
}

impl ScanMode {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Turbo => "turbo",
            Self::Balanced => "balanced",
            Self::Thorough => "thorough",
            Self::Verified => "verified",
            Self::Ironclad => "ironclad",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NoizeProfile {
    Off,
    Light,
    Firewall,
    Balanced,
    Gfw,
    Aggressive,
}

impl Default for NoizeProfile {
    fn default() -> Self {
        Self::Firewall
    }
}

impl NoizeProfile {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Off => "off",
            Self::Light => "light",
            Self::Firewall => "firewall",
            Self::Balanced => "balanced",
            Self::Gfw => "gfw",
            Self::Aggressive => "aggressive",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TorMode {
    Off,
    Chain,
    Reverse,
    Only,
}

impl Default for TorMode {
    fn default() -> Self {
        Self::Off
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PsiphonMode {
    Off,
    Chain,
    Reverse,
    Only,
}

impl Default for PsiphonMode {
    fn default() -> Self {
        Self::Off
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TunDnsStrategy {
    Virtual,
    OverTcp,
    Direct,
}

impl Default for TunDnsStrategy {
    fn default() -> Self {
        Self::Virtual
    }
}

impl TunDnsStrategy {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Virtual => "virtual",
            Self::OverTcp => "over-tcp",
            Self::Direct => "direct",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct TunSettings {
    pub enabled: bool,
    pub mtu: u16,
    pub dns_strategy: TunDnsStrategy,
    pub dns_addr: String,
    pub set_system_dns: bool,
    pub ipv6_enabled: bool,
    pub tcp_timeout_secs: u64,
    pub udp_timeout_secs: u64,
    pub max_sessions: usize,
    pub bypass_cidrs: Vec<String>,
    pub virtual_dns_pool: String,
    pub enable_system_proxy_fallback: bool,
}

impl Default for TunSettings {
    fn default() -> Self {
        Self {
            enabled: true,
            mtu: 1350,
            dns_strategy: TunDnsStrategy::Virtual,
            dns_addr: "1.1.1.1".to_string(),
            set_system_dns: true,
            ipv6_enabled: false,
            tcp_timeout_secs: 600,
            udp_timeout_secs: 30,
            max_sessions: 512,
            bypass_cidrs: vec![],
            virtual_dns_pool: "198.18.0.0/15".to_string(),
            enable_system_proxy_fallback: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct TlsSettings {
    pub masque_sni: String,
    pub tls_verify: bool,
    pub insecure: bool,
    pub ech: String,
    pub ech_dns: String,
    pub ech_domain: String,
    pub tls_ciphers: String,
    pub tls13_ciphers: String,
    pub tls_groups: String,
    pub tls_key_shares: String,
    pub disable_grease: bool,
    pub enable_grease_sigalgs: bool,
    pub tls_sigalgs: String,
    pub tls_cert_compression: String,
    pub tls_alps: String,
    pub tls_trust_anchors: String,
    pub tls_server_padding: Option<u16>,
    pub enable_ech_grease: bool,
    pub disable_ocsp_stapling: bool,
    pub disable_sct: bool,
    pub disable_session_ticket: bool,
    pub disable_extension_permutation: bool,
    pub fragment: bool,
    pub fragment_size: String,
    pub fragment_delay: String,
}

impl Default for TlsSettings {
    fn default() -> Self {
        Self {
            masque_sni: "auto".to_string(),
            tls_verify: false,
            insecure: false,
            ech: String::new(),
            ech_dns: String::new(),
            ech_domain: String::new(),
            tls_ciphers: String::new(),
            tls13_ciphers: String::new(),
            tls_groups: String::new(),
            tls_key_shares: String::new(),
            disable_grease: false,
            enable_grease_sigalgs: false,
            tls_sigalgs: String::new(),
            tls_cert_compression: String::new(),
            tls_alps: String::new(),
            tls_trust_anchors: String::new(),
            tls_server_padding: None,
            enable_ech_grease: false,
            disable_ocsp_stapling: false,
            disable_sct: false,
            disable_session_ticket: false,
            disable_extension_permutation: false,
            fragment: false,
            fragment_size: "8-16".to_string(),
            fragment_delay: "2-10".to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct RoutingSettings {
    /// Bypass Iran (`.ir` + Iranian domains + Iranian IPv4 ranges go DIRECT).
    pub bypass_iran: bool,
    /// Bypass local LAN / loopback / CGNAT (`private`).
    pub bypass_private: bool,
    /// Block common ad/tracker domains.
    pub block_ads: bool,
    /// Custom DIRECT rules (IPs, CIDRs, domains).
    pub direct: Vec<String>,
    /// Custom PROXY rules (force through VPN — overrides matching DIRECT rules).
    pub proxy: Vec<String>,
    /// Custom BLOCK rules (IPs, CIDRs, domains).
    pub block: Vec<String>,
    pub routes_file: String,
    pub route_sniff: bool,
    pub route_sniff_ms: Option<u64>,
}

impl Default for RoutingSettings {
    fn default() -> Self {
        Self {
            bypass_iran: true,
            bypass_private: true,
            block_ads: false,
            direct: vec![],
            proxy: vec![],
            block: vec![],
            routes_file: String::new(),
            route_sniff: true,
            route_sniff_ms: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct TorSettings {
    pub mode: TorMode,
    pub bind: String,
    pub http_bind: String,
    pub use_bridges: Option<bool>,
    pub bridges: Vec<String>,
    pub bridge_file: String,
    pub relays: String,
    pub relay_ports: String,
    pub pt: String,
    pub pt_dir: String,
    pub dir: String,
    pub country: String,
    pub check_addr: String,
    pub direct_secs: Option<u64>,
    pub stall_secs: Option<u64>,
    pub bridge_secs: Option<u64>,
    pub log_level: String,
}

impl Default for TorSettings {
    fn default() -> Self {
        Self {
            mode: TorMode::Off,
            bind: "127.0.0.1:1820".to_string(),
            http_bind: String::new(),
            use_bridges: None,
            bridges: vec![],
            bridge_file: String::new(),
            relays: String::new(),
            relay_ports: String::new(),
            pt: String::new(),
            pt_dir: String::new(),
            dir: String::new(),
            country: String::new(),
            check_addr: String::new(),
            direct_secs: None,
            stall_secs: None,
            bridge_secs: None,
            log_level: String::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct PsiphonSettings {
    pub mode: PsiphonMode,
    pub shape: String,
    pub bind: String,
    pub http_bind: String,
    pub region: String,
    pub config_path: String,
    pub cdn_ips: String,
    pub cdn_sni: String,
    pub cdn_sets: String,
    pub dir: String,
    pub bin_path: String,
    pub server_entries: String,
    pub ready_secs: Option<u64>,
}

impl Default for PsiphonSettings {
    fn default() -> Self {
        Self {
            mode: PsiphonMode::Off,
            shape: "auto".to_string(),
            bind: "127.0.0.1:1821".to_string(),
            http_bind: String::new(),
            region: String::new(),
            config_path: String::new(),
            cdn_ips: String::new(),
            cdn_sni: String::new(),
            cdn_sets: String::new(),
            dir: String::new(),
            bin_path: String::new(),
            server_entries: String::new(),
            ready_secs: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct ZeroTrustSettings {
    pub team: String,
    pub access_id: String,
    pub access_secret: String,
    pub access_email: String,
    pub access_token: String,
    pub gateway: bool,
}

impl Default for ZeroTrustSettings {
    fn default() -> Self {
        Self {
            team: String::new(),
            access_id: String::new(),
            access_secret: String::new(),
            access_email: String::new(),
            access_token: String::new(),
            gateway: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AdvancedSettings {
    pub perf_profile: String,
    pub log_level: String,
    pub stats_enabled: bool,
    pub stats_secs: u64,
    pub wg_endpoint_cooldown_secs: Option<u64>,
    pub wg_stale_secs: Option<u64>,
    pub h2_keepalive_secs: Option<u64>,
    pub h2_keepalive_timeout_secs: Option<u64>,
    pub ironclad_port: Option<u16>,
    pub max_clients: Option<usize>,
    pub half_close_secs: Option<u64>,
    pub tcp_keepalive_secs: Option<u64>,
    pub tcp_connect_secs: Option<u64>,
    pub reprovision: bool,
    pub config_path: String,
    pub wg_config_path: String,
    pub masque_config_path: String,
    pub api_address: String,
    pub api_sni: String,
    pub api_host: String,
    pub extra_env: BTreeMap<String, String>,
    pub extra_args: Vec<String>,
}

impl Default for AdvancedSettings {
    fn default() -> Self {
        Self {
            perf_profile: "high".to_string(),
            log_level: "info".to_string(),
            stats_enabled: true,
            stats_secs: 5,
            wg_endpoint_cooldown_secs: None,
            wg_stale_secs: None,
            h2_keepalive_secs: None,
            h2_keepalive_timeout_secs: None,
            ironclad_port: None,
            max_clients: None,
            half_close_secs: None,
            tcp_keepalive_secs: None,
            tcp_connect_secs: None,
            reprovision: true,
            config_path: String::new(),
            wg_config_path: String::new(),
            masque_config_path: String::new(),
            api_address: String::new(),
            api_sni: String::new(),
            api_host: String::new(),
            extra_env: BTreeMap::new(),
            extra_args: vec![],
        }
    }
}

/// Complete profile representing every single Aether v2.5.0 feature/flag + friendly country selector.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AetherProfile {
    pub id: String,
    pub remarks: String,
    pub selected_country: String,
    pub protocol: ProtocolMode,
    pub transport: MasqueTransport,
    pub ip_version: IpVersion,
    pub scan_mode: ScanMode,
    pub noize: NoizeProfile,

    pub bind: String,
    pub http_proxy: String,
    pub upstream: String,
    pub exit_loc: String,
    pub exit_loc_secs: u64,
    pub quick_reconnect: bool,
    pub peer: String,
    pub wg_peer: String,
    pub gool_peer: String,
    pub nat64: String,
    pub wiw_outer: String,
    pub wiw_inner: String,
    pub wiw_scan: bool,
    pub mim_outer: String,
    pub mim_inner: String,
    pub mim_scan: bool,

    pub handshake_via: String,
    pub opener: String,
    pub no_quic_v2: bool,
    pub h2_peer: String,
    pub no_data_check: bool,
    pub validate_secs: Option<u64>,
    pub startup_secs: Option<u64>,
    pub reconnect_secs: Option<u64>,
    pub dns: String,

    pub wg_keepalive: u64,
    pub wg_no_profile_retry: bool,

    pub tls: TlsSettings,
    pub routing: RoutingSettings,
    pub tor: TorSettings,
    pub psiphon: PsiphonSettings,
    pub zero_trust: ZeroTrustSettings,
    pub advanced: AdvancedSettings,
}

impl Default for AetherProfile {
    fn default() -> Self {
        let masque_cfg = dirs::home_dir()
            .map(|h| h.join("aether-masque.toml"))
            .filter(|p| p.exists())
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_default();

        let mut advanced = AdvancedSettings::default();
        advanced.masque_config_path = masque_cfg;

        Self {
            id: Uuid::new_v4().to_string(),
            remarks: "Default MASQUE".to_string(),
            selected_country: "AUTO".to_string(),
            protocol: ProtocolMode::Masque,
            transport: MasqueTransport::H3,
            ip_version: IpVersion::V4,
            scan_mode: ScanMode::Balanced,
            noize: NoizeProfile::Firewall,
            bind: "127.0.0.1:1819".to_string(),
            http_proxy: "127.0.0.1:1828".to_string(),
            upstream: String::new(),
            exit_loc: String::new(),
            exit_loc_secs: 60,
            quick_reconnect: true,
            peer: String::new(),
            wg_peer: String::new(),
            gool_peer: String::new(),
            nat64: "auto".to_string(),
            wiw_outer: String::new(),
            wiw_inner: String::new(),
            wiw_scan: false,
            mim_outer: String::new(),
            mim_inner: String::new(),
            mim_scan: false,
            handshake_via: String::new(),
            opener: "auto".to_string(),
            no_quic_v2: false,
            h2_peer: String::new(),
            no_data_check: false,
            validate_secs: None,
            startup_secs: None,
            reconnect_secs: None,
            dns: "1.1.1.1,1.0.0.1".to_string(),
            wg_keepalive: 5,
            wg_no_profile_retry: false,
            tls: TlsSettings::default(),
            routing: RoutingSettings::default(),
            tor: TorSettings::default(),
            psiphon: PsiphonSettings::default(),
            zero_trust: ZeroTrustSettings::default(),
            advanced,
        }
    }
}

impl AetherProfile {
    pub fn preset_w1() -> Self {
        let mut p = Self::default();
        p.id = "preset-w1".to_string();
        p.remarks = "w1".to_string();
        p.protocol = ProtocolMode::Gool;
        p.transport = MasqueTransport::H3;
        p.ip_version = IpVersion::V4;
        p.scan_mode = ScanMode::Balanced;
        p.noize = NoizeProfile::Firewall;
        p.tls.masque_sni = "www.chess.com".to_string();
        p
    }

    pub fn preset_turbo_masque_h3() -> Self {
        let mut p = Self::default();
        p.id = "preset-masque-h3".to_string();
        p.remarks = "Turbo MASQUE H3".to_string();
        p.protocol = ProtocolMode::Masque;
        p.transport = MasqueTransport::H3;
        p.scan_mode = ScanMode::Turbo;
        p.noize = NoizeProfile::Light;
        p.tls.masque_sni = "auto".to_string();
        p
    }

    pub fn preset_masque_h2_stealth() -> Self {
        let mut p = Self::default();
        p.id = "preset-masque-h2".to_string();
        p.remarks = "MASQUE H2 Stealth".to_string();
        p.protocol = ProtocolMode::Masque;
        p.transport = MasqueTransport::H2;
        p.scan_mode = ScanMode::Balanced;
        p.noize = NoizeProfile::Gfw;
        p.tls.fragment = true;
        p.tls.masque_sni = "www.cloudflare.com".to_string();
        p
    }

    pub fn preset_mim() -> Self {
        let mut p = Self::default();
        p.id = "preset-mim".to_string();
        p.remarks = "MiM Double-Hop".to_string();
        p.protocol = ProtocolMode::Mim;
        p.transport = MasqueTransport::H3;
        p.scan_mode = ScanMode::Balanced;
        p.noize = NoizeProfile::Firewall;
        p
    }

    pub fn preset_wireguard() -> Self {
        let mut p = Self::default();
        p.id = "preset-wg".to_string();
        p.remarks = "WireGuard Classic".to_string();
        p.protocol = ProtocolMode::Wg;
        p.scan_mode = ScanMode::Balanced;
        p.noize = NoizeProfile::Balanced;
        p
    }

    pub fn build_args(&self, bind_override: Option<&str>) -> Vec<String> {
        self.build_args_with_routes(bind_override, None)
    }

    /// Builds CLI args for invoking `aether`, optionally passing a compiled `--routes <file>` path.
    pub fn build_args_with_routes(
        &self,
        bind_override: Option<&str>,
        compiled_routes_file: Option<&Path>,
    ) -> Vec<String> {
        let mut args = Vec::new();

        let country_code = self.selected_country.trim().to_ascii_uppercase();
        let use_country = !country_code.is_empty() && country_code != "AUTO";
        let country_opt = if use_country {
            Some(find_country(&country_code))
        } else {
            None
        };

        let needs_handoff = match country_opt {
            Some(c) if c.method == CountryMethod::H3Handoff => true,
            Some(c)
                if c.method == CountryMethod::Nat64Fast && self.protocol != ProtocolMode::Gool =>
            {
                true
            }
            _ => false,
        };

        let effective_protocol = if needs_handoff
            && matches!(self.protocol, ProtocolMode::Wg | ProtocolMode::GoolClassic)
        {
            ProtocolMode::Masque
        } else {
            self.protocol
        };
        let effective_transport = if needs_handoff {
            MasqueTransport::H3
        } else {
            self.transport
        };
        let effective_ip = if needs_handoff {
            IpVersion::V4
        } else {
            self.ip_version
        };

        let bind = bind_override.unwrap_or(&self.bind).trim();
        if !bind.is_empty() {
            args.push("--bind".to_string());
            args.push(bind.to_string());
        }
        if bind_override.is_none() && !self.http_proxy.trim().is_empty() {
            args.push("--http-proxy".to_string());
            args.push(self.http_proxy.trim().to_string());
        }
        if !self.upstream.trim().is_empty() {
            args.push("--upstream".to_string());
            args.push(self.upstream.trim().to_string());
        }

        let effective_exit_loc = if !self.exit_loc.trim().is_empty() {
            self.exit_loc.trim().to_string()
        } else if let Some(c) = country_opt {
            c.code.to_string()
        } else {
            String::new()
        };
        if !effective_exit_loc.is_empty() {
            args.push("--exit-loc".to_string());
            args.push(effective_exit_loc);
            args.push("--exit-loc-secs".to_string());
            args.push(self.exit_loc_secs.to_string());
        }

        if self.advanced.stats_enabled {
            args.push("--stats".to_string());
            args.push("--stats-secs".to_string());
            args.push(self.advanced.stats_secs.max(1).to_string());
        }
        if self.quick_reconnect && !use_country {
            args.push("--quick-reconnect".to_string());
        } else {
            args.push("--no-quick-reconnect".to_string());
        }

        match effective_ip {
            IpVersion::V4 => args.push("-4".to_string()),
            IpVersion::V6 => args.push("-6".to_string()),
            IpVersion::Both => args.push("--dual".to_string()),
        }

        match effective_protocol {
            ProtocolMode::Masque => args.push("--masque".to_string()),
            ProtocolMode::Wg => args.push("--wg".to_string()),
            ProtocolMode::Gool => args.push("--gool".to_string()),
            ProtocolMode::GoolClassic => {
                args.push("--gool-classic".to_string());
                if self.wiw_scan {
                    args.push("--wiw-scan".to_string());
                } else {
                    push_opt(&mut args, "--wiw-outer", &self.wiw_outer);
                    push_opt(&mut args, "--wiw-inner", &self.wiw_inner);
                }
            }
            ProtocolMode::Mim => {
                args.push("--mim".to_string());
                if self.mim_scan {
                    args.push("--mim-scan".to_string());
                } else {
                    push_opt(&mut args, "--mim-outer", &self.mim_outer);
                    push_opt(&mut args, "--mim-inner", &self.mim_inner);
                }
            }
        }

        push_opt(&mut args, "--peer", &self.peer);
        push_opt(&mut args, "--wg-peer", &self.wg_peer);

        if effective_protocol == ProtocolMode::Gool {
            push_opt(&mut args, "--gool-peer", &self.gool_peer);
            if let Some(c) = country_opt {
                if c.method == CountryMethod::Nat64Fast && !needs_handoff {
                    args.push("--nat64".to_string());
                    args.push(c.code.to_string());
                }
            } else if !self.nat64.trim().is_empty() && self.nat64.trim() != "auto" {
                args.push("--nat64".to_string());
                args.push(self.nat64.trim().to_string());
            }
        }

        args.push("--scan".to_string());
        args.push(self.scan_mode.as_str().to_string());
        args.push("--noize".to_string());
        args.push(self.noize.as_str().to_string());

        if matches!(
            effective_protocol,
            ProtocolMode::Masque | ProtocolMode::Gool | ProtocolMode::Mim
        ) {
            match effective_transport {
                MasqueTransport::H3 => args.push("--h3".to_string()),
                MasqueTransport::H2 => args.push("--h2".to_string()),
            }

            let effective_handoff = if !self.handshake_via.trim().is_empty() {
                self.handshake_via.trim().to_string()
            } else if needs_handoff {
                country_opt.map(|c| c.code.to_string()).unwrap_or_default()
            } else {
                String::new()
            };

            if !effective_handoff.is_empty() {
                args.push("--handshake-via".to_string());
                args.push(effective_handoff);
                if self.psiphon.bin_path.trim().is_empty() {
                    if let Some(pbin) = resolve_psiphon_binary() {
                        args.push("--psiphon-bin".to_string());
                        args.push(pbin.to_string_lossy().to_string());
                    }
                }
            }

            if !self.opener.trim().is_empty() && self.opener.trim() != "auto" {
                args.push("--opener".to_string());
                args.push(self.opener.trim().to_string());
            }
            if self.no_quic_v2 {
                args.push("--no-quic-v2".to_string());
            }
            push_opt(&mut args, "--h2-peer", &self.h2_peer);
            if !self.tls.masque_sni.trim().is_empty() && self.tls.masque_sni.trim() != "auto" {
                args.push("--masque-sni".to_string());
                args.push(self.tls.masque_sni.trim().to_string());
            }
        }

        if self.no_data_check {
            args.push("--no-data-check".to_string());
        }
        if let Some(v) = self.validate_secs {
            args.push("--validate-secs".to_string());
            args.push(v.to_string());
        }
        if let Some(v) = self.startup_secs {
            args.push("--startup-secs".to_string());
            args.push(v.to_string());
        }
        if let Some(v) = self.reconnect_secs {
            args.push("--reconnect-secs".to_string());
            args.push(v.to_string());
        }
        push_opt(&mut args, "--dns", &self.dns);

        let t = &self.tls;
        if t.fragment {
            args.push("--fragment".to_string());
            push_opt(&mut args, "--fragment-size", &t.fragment_size);
            push_opt(&mut args, "--fragment-delay", &t.fragment_delay);
        }
        if t.tls_verify {
            args.push("--tls-verify".to_string());
        }
        if t.insecure {
            args.push("--insecure".to_string());
        }
        push_opt(&mut args, "--ech", &t.ech);
        push_opt(&mut args, "--ech-dns", &t.ech_dns);
        push_opt(&mut args, "--ech-domain", &t.ech_domain);
        push_opt(&mut args, "--tls-ciphers", &t.tls_ciphers);
        push_opt(&mut args, "--tls13-ciphers", &t.tls13_ciphers);
        push_opt(&mut args, "--tls-groups", &t.tls_groups);
        push_opt(&mut args, "--tls-key-shares", &t.tls_key_shares);
        if t.disable_grease {
            args.push("--disable-grease".to_string());
        }
        if t.enable_grease_sigalgs {
            args.push("--enable-grease-sigalgs".to_string());
        }
        push_opt(&mut args, "--tls-sigalgs", &t.tls_sigalgs);
        push_opt(&mut args, "--tls-cert-compression", &t.tls_cert_compression);
        push_opt(&mut args, "--tls-alps", &t.tls_alps);
        push_opt(&mut args, "--tls-trust-anchors", &t.tls_trust_anchors);
        if let Some(pad) = t.tls_server_padding {
            args.push("--tls-server-padding".to_string());
            args.push(pad.to_string());
        }
        if t.enable_ech_grease {
            args.push("--enable-ech-grease".to_string());
        }
        if t.disable_ocsp_stapling {
            args.push("--disable-ocsp-stapling".to_string());
        }
        if t.disable_sct {
            args.push("--disable-sct".to_string());
        }
        if t.disable_session_ticket {
            args.push("--disable-session-ticket".to_string());
        }
        if t.disable_extension_permutation {
            args.push("--disable-extension-permutation".to_string());
        }

        if matches!(
            effective_protocol,
            ProtocolMode::Wg | ProtocolMode::Gool | ProtocolMode::GoolClassic
        ) {
            args.push("--keepalive".to_string());
            args.push(self.wg_keepalive.to_string());
            if self.wg_no_profile_retry {
                args.push("--no-profile-retry".to_string());
            }
        }

        // Routing: prefer compiled routes file (handles Iran CIDRs + domains + DIRECT/PROXY/BLOCK cleanly).
        if let Some(path) = compiled_routes_file {
            args.push("--routes".to_string());
            args.push(path.to_string_lossy().to_string());
        } else {
            let r = &self.routing;
            if !r.routes_file.trim().is_empty() {
                args.push("--routes".to_string());
                args.push(r.routes_file.trim().to_string());
            } else {
                let block: Vec<&str> = r
                    .block
                    .iter()
                    .map(|s| s.trim())
                    .filter(|s| !s.is_empty())
                    .collect();
                if !block.is_empty() {
                    args.push("--route-block".to_string());
                    args.push(block.join(","));
                }
                let mut direct: Vec<&str> = r
                    .direct
                    .iter()
                    .map(|s| s.trim())
                    .filter(|s| !s.is_empty())
                    .collect();
                if r.bypass_private && !direct.contains(&"private") {
                    direct.push("private");
                }
                if r.bypass_iran && !direct.contains(&"ir") {
                    direct.push("ir");
                }
                if !direct.is_empty() {
                    args.push("--route-direct".to_string());
                    args.push(direct.join(","));
                }
            }
        }

        let tor = &self.tor;
        match tor.mode {
            TorMode::Off => {}
            TorMode::Chain => args.push("--tor".to_string()),
            TorMode::Reverse => args.push("--tor-reverse".to_string()),
            TorMode::Only => args.push("--tor-only".to_string()),
        }
        if tor.mode != TorMode::Off {
            push_opt(&mut args, "--tor-bind", &tor.bind);
            push_opt(&mut args, "--tor-http", &tor.http_bind);
            if let Some(use_b) = tor.use_bridges {
                args.push(if use_b {
                    "--tor-bridges".to_string()
                } else {
                    "--no-tor-bridges".to_string()
                });
            }
            for b in &tor.bridges {
                if !b.trim().is_empty() {
                    args.push("--tor-bridge".to_string());
                    args.push(b.trim().to_string());
                }
            }
            push_opt(&mut args, "--tor-bridge-file", &tor.bridge_file);
            push_opt(&mut args, "--tor-relays", &tor.relays);
            push_opt(&mut args, "--tor-relay-ports", &tor.relay_ports);
            push_opt(&mut args, "--tor-pt", &tor.pt);
            push_opt(&mut args, "--tor-pt-dir", &tor.pt_dir);
            push_opt(&mut args, "--tor-dir", &tor.dir);
        }

        let ps = &self.psiphon;
        match ps.mode {
            PsiphonMode::Off => {}
            PsiphonMode::Chain => args.push("--psiphon".to_string()),
            PsiphonMode::Reverse => args.push("--psiphon-reverse".to_string()),
            PsiphonMode::Only => args.push("--psiphon-only".to_string()),
        }
        if ps.mode != PsiphonMode::Off {
            if !ps.shape.trim().is_empty() && ps.shape.trim() != "auto" {
                args.push("--psiphon-mode".to_string());
                args.push(ps.shape.trim().to_string());
            }
            push_opt(&mut args, "--psiphon-bind", &ps.bind);
            push_opt(&mut args, "--psiphon-http", &ps.http_bind);
            push_opt(&mut args, "--psiphon-region", &ps.region);
            push_opt(&mut args, "--psiphon-config", &ps.config_path);
            push_opt(&mut args, "--psiphon-cdn-ips", &ps.cdn_ips);
            push_opt(&mut args, "--psiphon-cdn-sni", &ps.cdn_sni);
            push_opt(&mut args, "--psiphon-cdn-sets", &ps.cdn_sets);
            push_opt(&mut args, "--psiphon-dir", &ps.dir);
            push_opt(&mut args, "--psiphon-bin", &ps.bin_path);
            push_opt(&mut args, "--psiphon-server-entries", &ps.server_entries);
        }

        let zt = &self.zero_trust;
        if !zt.team.trim().is_empty() {
            args.push("--team".to_string());
            args.push(zt.team.trim().to_string());
            push_opt(&mut args, "--access-id", &zt.access_id);
            push_opt(&mut args, "--access-secret", &zt.access_secret);
            push_opt(&mut args, "--access-email", &zt.access_email);
            push_opt(&mut args, "--access-token", &zt.access_token);
            if zt.gateway {
                args.push("--gateway".to_string());
            }
        }

        let a = &self.advanced;
        push_opt(&mut args, "--config", &a.config_path);
        push_opt(&mut args, "--wg-config", &a.wg_config_path);
        push_opt(&mut args, "--masque-config", &a.masque_config_path);
        push_opt(&mut args, "--api-address", &a.api_address);
        push_opt(&mut args, "--api-sni", &a.api_sni);
        push_opt(&mut args, "--api-host", &a.api_host);
        push_opt(&mut args, "--perf", &a.perf_profile);
        push_opt(&mut args, "--log-level", &a.log_level);

        for extra in &a.extra_args {
            if !extra.trim().is_empty() {
                args.push(extra.clone());
            }
        }

        args
    }

    pub fn build_env(&self) -> BTreeMap<String, String> {
        let mut env = BTreeMap::new();
        let a = &self.advanced;

        if !self.routing.route_sniff {
            env.insert("AETHER_ROUTE_SNIFF".to_string(), "0".to_string());
        }
        if let Some(ms) = self.routing.route_sniff_ms {
            env.insert("AETHER_ROUTE_SNIFF_MS".to_string(), ms.to_string());
        }
        if let Some(v) = a.wg_endpoint_cooldown_secs {
            env.insert(
                "AETHER_WG_ENDPOINT_COOLDOWN_SECS".to_string(),
                v.to_string(),
            );
        }
        if let Some(v) = a.wg_stale_secs {
            env.insert("AETHER_WG_STALE_SECS".to_string(), v.to_string());
        }
        if let Some(v) = a.h2_keepalive_secs {
            env.insert("AETHER_MASQUE_H2_KEEPALIVE_SECS".to_string(), v.to_string());
        }
        if let Some(v) = a.h2_keepalive_timeout_secs {
            env.insert(
                "AETHER_MASQUE_H2_KEEPALIVE_TIMEOUT_SECS".to_string(),
                v.to_string(),
            );
        }
        if let Some(v) = a.ironclad_port {
            env.insert("AETHER_IRONCLAD_PORT".to_string(), v.to_string());
        }
        if let Some(v) = a.max_clients {
            env.insert("AETHER_MAX_CLIENTS".to_string(), v.to_string());
        }
        if let Some(v) = a.half_close_secs {
            env.insert("AETHER_HALF_CLOSE_SECS".to_string(), v.to_string());
        }
        if let Some(v) = a.tcp_keepalive_secs {
            env.insert("AETHER_TCP_KEEPALIVE_SECS".to_string(), v.to_string());
        }
        if let Some(v) = a.tcp_connect_secs {
            env.insert("AETHER_TCP_CONNECT_SECS".to_string(), v.to_string());
        }
        if !a.reprovision {
            env.insert("AETHER_REPROVISION".to_string(), "0".to_string());
        }
        if self.tor.mode != TorMode::Off {
            if !self.tor.country.trim().is_empty() {
                env.insert(
                    "AETHER_TOR_COUNTRY".to_string(),
                    self.tor.country.trim().to_string(),
                );
            }
            if !self.tor.check_addr.trim().is_empty() {
                env.insert(
                    "AETHER_TOR_CHECK".to_string(),
                    self.tor.check_addr.trim().to_string(),
                );
            }
            if let Some(v) = self.tor.direct_secs {
                env.insert("AETHER_TOR_DIRECT_SECS".to_string(), v.to_string());
            }
            if let Some(v) = self.tor.stall_secs {
                env.insert("AETHER_TOR_STALL_SECS".to_string(), v.to_string());
            }
            if let Some(v) = self.tor.bridge_secs {
                env.insert("AETHER_TOR_BRIDGE_SECS".to_string(), v.to_string());
            }
            if !self.tor.log_level.trim().is_empty() {
                env.insert(
                    "AETHER_TOR_LOG".to_string(),
                    self.tor.log_level.trim().to_string(),
                );
            }
        }
        if self.psiphon.mode != PsiphonMode::Off {
            if let Some(v) = self.psiphon.ready_secs {
                env.insert("AETHER_PSIPHON_READY_SECS".to_string(), v.to_string());
            }
        }
        for (k, v) in &a.extra_env {
            if !k.trim().is_empty() {
                env.insert(k.trim().to_string(), v.clone());
            }
        }
        env
    }

    pub fn socks_addr(&self) -> Result<std::net::SocketAddr> {
        self.bind
            .trim()
            .parse()
            .with_context(|| format!("invalid SOCKS5 bind address: {}", self.bind))
    }

    pub fn to_command_preview(&self, binary: &str) -> String {
        let env_part: Vec<String> = self
            .build_env()
            .into_iter()
            .map(|(k, v)| format!("{k}={v}"))
            .collect();
        let args_part: Vec<String> = self
            .build_args(None)
            .into_iter()
            .map(|a| {
                if a.contains(' ') || a.contains(',') {
                    format!("'{a}'")
                } else {
                    a
                }
            })
            .collect();
        if env_part.is_empty() {
            format!("{binary} {}", args_part.join(" "))
        } else {
            format!("{} {binary} {}", env_part.join(" "), args_part.join(" "))
        }
    }
}

fn push_opt(args: &mut Vec<String>, flag: &str, val: &str) {
    let trimmed = val.trim();
    if !trimmed.is_empty() {
        args.push(flag.to_string());
        args.push(trimmed.to_string());
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AppConfig {
    pub aether_binary_path: String,
    pub tun_helper_path: String,
    pub active_profile_id: String,
    pub profiles: Vec<AetherProfile>,
    pub tun: TunSettings,
    pub auto_connect: bool,
    pub auto_optimize_on_start: bool,
    pub speedtest_download_mb: usize,
    pub speedtest_upload_mb: usize,
}

impl Default for AppConfig {
    fn default() -> Self {
        let w1 = AetherProfile::preset_w1();
        let active_id = w1.id.clone();
        Self {
            aether_binary_path: crate::resolve_aether_binary(None)
                .map(|p| p.to_string_lossy().to_string())
                .unwrap_or_default(),
            tun_helper_path: String::new(),
            active_profile_id: active_id,
            profiles: vec![
                w1,
                AetherProfile::preset_mim(),
                AetherProfile::preset_turbo_masque_h3(),
                AetherProfile::preset_masque_h2_stealth(),
                AetherProfile::preset_wireguard(),
            ],
            tun: TunSettings::default(),
            auto_connect: false,
            auto_optimize_on_start: false,
            speedtest_download_mb: 10,
            speedtest_upload_mb: 2,
        }
    }
}

impl AppConfig {
    pub fn config_file_path() -> PathBuf {
        crate::app_data_dir().join("config.json")
    }

    pub fn load() -> Result<Self> {
        let path = Self::config_file_path();
        if path.exists() {
            let text = std::fs::read_to_string(&path)
                .with_context(|| format!("failed reading {}", path.display()))?;
            let cfg: AppConfig = serde_json::from_str(&text)
                .with_context(|| format!("failed parsing {}", path.display()))?;
            return Ok(cfg);
        }
        let cfg = Self::default();
        let _ = cfg.save();
        Ok(cfg)
    }

    pub fn save(&self) -> Result<()> {
        let dir = ensure_app_data_dir()?;
        let path = dir.join("config.json");
        self.save_to(&path)
    }

    pub fn save_to(&self, path: &Path) -> Result<()> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let tmp = path.with_extension("json.tmp");
        let text = serde_json::to_string_pretty(self)?;
        std::fs::write(&tmp, text)?;
        std::fs::rename(&tmp, path)?;
        Ok(())
    }

    pub fn active_profile(&self) -> Option<&AetherProfile> {
        self.profiles
            .iter()
            .find(|p| p.id == self.active_profile_id)
            .or_else(|| self.profiles.first())
    }

    pub fn upsert_profile(&mut self, profile: AetherProfile) {
        if let Some(slot) = self.profiles.iter_mut().find(|p| p.id == profile.id) {
            *slot = profile;
        } else {
            self.profiles.push(profile);
        }
    }

    pub fn delete_profile(&mut self, id: &str) -> bool {
        if self.profiles.len() <= 1 {
            return false;
        }
        let before = self.profiles.len();
        self.profiles.retain(|p| p.id != id);
        if self.active_profile_id == id {
            if let Some(first) = self.profiles.first() {
                self.active_profile_id = first.id.clone();
            }
        }
        self.profiles.len() < before
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preset_w1_generates_expected_args() {
        let p = AetherProfile::preset_w1();
        let args = p.build_args(None);
        assert!(args.contains(&"--gool".to_string()));
        assert!(args.contains(&"--h3".to_string()));
        assert!(args.contains(&"--masque-sni".to_string()));
        assert!(args.contains(&"www.chess.com".to_string()));
    }

    #[test]
    fn country_selection_routes_nat64_and_handoff() {
        let mut p = AetherProfile::preset_w1();
        p.selected_country = "US".to_string();
        let args_us = p.build_args(None);
        assert!(args_us.contains(&"--nat64".to_string()));
        assert!(args_us.contains(&"US".to_string()));
        assert!(args_us.contains(&"--exit-loc".to_string()));

        p.selected_country = "FR".to_string();
        let args_fr = p.build_args(None);
        assert!(args_fr.contains(&"--handshake-via".to_string()));
        assert!(args_fr.contains(&"FR".to_string()));
        assert!(args_fr.contains(&"--exit-loc".to_string()));

        p.selected_country = "GR".to_string();
        let args_gr = p.build_args(None);
        assert!(args_gr.contains(&"--handshake-via".to_string()));
        assert!(args_gr.contains(&"GR".to_string()));
    }

    #[test]
    fn bind_override_replaces_bind_and_omits_http_proxy() {
        let p = AetherProfile::preset_turbo_masque_h3();
        let args = p.build_args(Some("127.0.0.1:1999"));
        let idx = args.iter().position(|a| a == "--bind").unwrap();
        assert_eq!(args[idx + 1], "127.0.0.1:1999");
        assert!(!args.contains(&"--http-proxy".to_string()));
    }

    #[test]
    fn env_builder_emits_disabled_sniff_and_timeouts() {
        let mut p = AetherProfile::default();
        p.routing.route_sniff = false;
        p.advanced.reprovision = false;
        p.advanced.tcp_connect_secs = Some(15);
        let env = p.build_env();
        assert_eq!(env.get("AETHER_ROUTE_SNIFF").map(String::as_str), Some("0"));
        assert_eq!(env.get("AETHER_REPROVISION").map(String::as_str), Some("0"));
        assert_eq!(
            env.get("AETHER_TCP_CONNECT_SECS").map(String::as_str),
            Some("15")
        );
    }

    #[test]
    fn config_roundtrip_temp_file() {
        let cfg = AppConfig::default();
        let tmp = std::env::temp_dir().join(format!("weepeen-test-{}.json", Uuid::new_v4()));
        cfg.save_to(&tmp).unwrap();
        let raw = std::fs::read_to_string(&tmp).unwrap();
        let loaded: AppConfig = serde_json::from_str(&raw).unwrap();
        assert_eq!(loaded.profiles.len(), cfg.profiles.len());
        assert_eq!(loaded.active_profile_id, "preset-w1");
        let _ = std::fs::remove_file(tmp);
    }

    #[test]
    fn full_feature_args_include_tls_tor_psiphon_zt() {
        let mut p = AetherProfile::default();
        p.tls.fragment = true;
        p.tls.ech = "auto".to_string();
        p.tls.disable_grease = true;
        p.tor.mode = TorMode::Chain;
        p.psiphon.mode = PsiphonMode::Chain;
        p.psiphon.region = "DE".to_string();
        p.zero_trust.team = "acme".to_string();
        p.zero_trust.gateway = true;
        let args = p.build_args(None);
        for expected in [
            "--fragment",
            "--ech",
            "--disable-grease",
            "--tor",
            "--psiphon",
            "--psiphon-region",
            "DE",
            "--team",
            "acme",
            "--gateway",
        ] {
            assert!(
                args.contains(&expected.to_string()),
                "missing {expected} in {args:?}"
            );
        }
    }
}
