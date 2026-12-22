use std::collections::BTreeSet;
use std::net::IpAddr;
use std::path::{Path, PathBuf};

use anyhow::{bail, Context, Result};
use ipnet::IpNet;

use crate::config::RoutingSettings;
use crate::ensure_app_data_dir;

/// Popular Iranian domains (in addition to the `.ir` TLD which catches all `*.ir` sites).
pub const IRAN_DOMAINS: &[&str] = &[
    "ir",
    "digikala.com",
    "aparat.com",
    "filimo.com",
    "torob.com",
    "varzesh3.com",
    "sheypoor.com",
    "telewebion.com",
    "neshan.org",
    "blubank.com",
    "blu.bank",
    "bale.ai",
    "eitaa.com",
    "virgool.io",
    "mrbilit.com",
    "flytoday.ir",
    "arvancloud.com",
    "soft98.ir",
    "downloadha.com",
    "yasdl.com",
    "zoomit.ir",
    "digiato.com",
    "timcheh.com",
    "basalam.com",
    "okala.com",
    "snappmarket.com",
    "parsonline.com",
    "hiweb.ir",
    "mobinnet.ir",
    "shatel.ir",
    "asiatech.ir",
    "irancell.ir",
    "mci.ir",
    "rightel.ir",
    "snapp.ir",
    "snappfood.ir",
    "divar.ir",
    "shaparak.ir",
    "tapsi.ir",
    "balad.ir",
    "cafebazaar.ir",
    "myket.ir",
    "namava.ir",
    "rubika.ir",
    "nobitex.ir",
    "wallex.ir",
    "sotoon.ir",
    "arvancloud.ir",
    "alibaba.ir",
    "jobinja.ir",
    "jobvision.ir",
];

/// Curated fallback Iranian ISP & datacenter IPv4 CIDRs (used immediately offline until user taps
/// "Update Iran IPs" to pull the full live aggregated `ir.zone` list).
pub const IRAN_BUILTIN_CIDRS: &[&str] = &[
    "2.144.0.0/14",
    "2.176.0.0/12",
    "5.22.0.0/17",
    "5.23.112.0/20",
    "5.52.0.0/16",
    "5.56.128.0/19",
    "5.62.128.0/17",
    "5.74.0.0/15",
    "5.78.0.0/16",
    "5.106.0.0/16",
    "5.112.0.0/12",
    "5.134.128.0/18",
    "5.144.128.0/19",
    "5.160.0.0/16",
    "5.190.0.0/16",
    "5.200.0.0/14",
    "5.208.0.0/14",
    "5.212.0.0/14",
    "5.216.0.0/14",
    "5.232.0.0/13",
    "31.2.128.0/17",
    "31.24.200.0/21",
    "31.40.0.0/16",
    "31.56.0.0/14",
    "37.10.64.0/18",
    "37.32.0.0/16",
    "37.98.0.0/16",
    "37.129.0.0/16",
    "37.137.0.0/16",
    "37.148.0.0/17",
    "37.152.160.0/19",
    "37.156.0.0/16",
    "37.202.0.0/16",
    "37.254.0.0/15",
    "46.32.0.0/18",
    "46.34.160.0/19",
    "46.51.0.0/18",
    "46.62.128.0/17",
    "46.100.0.0/16",
    "46.143.0.0/16",
    "46.164.64.0/18",
    "46.209.0.0/16",
    "46.224.0.0/15",
    "46.245.0.0/16",
    "78.38.0.0/15",
    "78.109.192.0/20",
    "78.157.32.0/19",
    "79.127.0.0/17",
    "79.132.192.0/18",
    "79.175.128.0/17",
    "80.191.0.0/16",
    "81.12.0.0/17",
    "81.16.112.0/20",
    "81.31.160.0/19",
    "81.91.128.0/19",
    "82.99.192.0/18",
    "83.120.0.0/14",
    "84.241.0.0/18",
    "85.9.64.0/18",
    "85.15.0.0/18",
    "85.133.128.0/17",
    "85.185.0.0/16",
    "86.55.0.0/16",
    "86.104.0.0/15",
    "87.107.0.0/16",
    "89.32.0.0/16",
    "89.144.128.0/18",
    "89.165.0.0/17",
    "89.196.0.0/14",
    "91.92.128.0/17",
    "91.98.0.0/15",
    "91.108.128.0/18",
    "91.133.128.0/17",
    "91.184.64.0/18",
    "91.245.224.0/19",
    "92.114.0.0/16",
    "92.242.192.0/18",
    "93.110.0.0/16",
    "93.113.0.0/16",
    "93.114.0.0/15",
    "93.117.0.0/16",
    "93.118.0.0/15",
    "94.74.128.0/18",
    "94.101.176.0/20",
    "94.139.160.0/19",
    "94.182.0.0/15",
    "94.184.0.0/16",
    "94.232.172.0/22",
    "95.38.0.0/16",
    "95.64.0.0/17",
    "95.80.128.0/17",
    "95.82.0.0/17",
    "109.122.192.0/18",
    "109.125.128.0/18",
    "109.162.128.0/17",
    "109.206.64.0/18",
    "109.230.64.0/18",
    "151.232.0.0/13",
    "151.240.0.0/13",
    "164.138.128.0/17",
    "176.65.192.0/18",
    "176.102.224.0/19",
    "178.131.0.0/16",
    "178.252.128.0/18",
    "185.4.28.0/22",
    "185.8.172.0/22",
    "185.10.72.0/22",
    "185.12.100.0/22",
    "185.20.160.0/22",
    "185.37.52.0/22",
    "185.51.200.0/22",
    "185.53.140.0/22",
    "185.55.224.0/22",
    "185.73.0.0/22",
    "185.81.96.0/22",
    "185.88.152.0/22",
    "185.94.96.0/22",
    "185.105.236.0/22",
    "185.110.188.0/22",
    "185.120.220.0/22",
    "185.126.0.0/22",
    "185.128.80.0/22",
    "185.141.104.0/22",
    "185.143.232.0/22",
    "185.147.160.0/22",
    "185.162.40.0/22",
    "185.164.72.0/22",
    "185.173.104.0/22",
    "185.190.20.0/22",
    "185.191.76.0/22",
    "185.204.196.0/22",
    "185.208.172.0/22",
    "185.211.56.0/22",
    "185.213.164.0/22",
    "185.226.116.0/22",
    "185.235.40.0/22",
    "185.239.104.0/22",
    "185.252.28.0/22",
    "188.158.0.0/15",
    "188.208.0.0/14",
    "188.212.0.0/14",
    "188.229.0.0/17",
    "188.245.0.0/16",
    "188.253.0.0/16",
    "194.225.0.0/16",
    "195.146.32.0/19",
    "213.176.0.0/17",
    "213.207.192.0/18",
    "213.217.32.0/19",
    "213.233.160.0/19",
    "217.218.0.0/15",
];

pub fn iran_cidrs_cache_path() -> PathBuf {
    crate::app_data_dir().join("iran-cidrs.txt")
}

pub fn compiled_routes_path() -> PathBuf {
    crate::app_data_dir().join("routes.conf")
}

/// Loads cached live Iran CIDRs if downloaded, otherwise returns the curated built-in Iran CIDRs.
pub fn load_iran_cidrs() -> Vec<String> {
    let cache = iran_cidrs_cache_path();
    if let Ok(text) = std::fs::read_to_string(&cache) {
        let parsed: Vec<String> = text
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty() && !l.starts_with('#'))
            .filter(|l| l.parse::<IpNet>().is_ok())
            .map(String::from)
            .collect();
        if parsed.len() >= 100 {
            return parsed;
        }
    }
    IRAN_BUILTIN_CIDRS.iter().map(|s| (*s).to_string()).collect()
}

/// Downloads the latest aggregated Iran IPv4 CIDR list and caches it locally.
pub async fn refresh_iran_cidrs() -> Result<usize> {
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(18))
        .build()?;

    let urls = [
        "https://www.ipdeny.com/ipblocks/data/aggregated/ir-aggregated.zone",
        "https://raw.githubusercontent.com/herrbischoff/country-ip-blocks/master/ipv4/ir.cidr",
    ];

    let mut last_err = String::new();
    for url in urls {
        match client.get(url).send().await {
            Ok(resp) if resp.status().is_success() => {
                if let Ok(body) = resp.text().await {
                    let cidrs: Vec<String> = body
                        .lines()
                        .map(str::trim)
                        .filter(|l| !l.is_empty() && !l.starts_with('#'))
                        .filter(|l| l.parse::<IpNet>().is_ok())
                        .map(String::from)
                        .collect();
                    if cidrs.len() >= 100 {
                        let dir = ensure_app_data_dir()?;
                        let path = dir.join("iran-cidrs.txt");
                        std::fs::write(&path, cidrs.join("\n"))
                            .with_context(|| format!("failed writing {}", path.display()))?;
                        return Ok(cidrs.len());
                    }
                }
            }
            Ok(resp) => last_err = format!("{url}: HTTP {}", resp.status()),
            Err(e) => last_err = format!("{url}: {e}"),
        }
    }
    bail!("Could not refresh Iran IP list ({last_err})")
}

/// Validates a single Aether routing rule entry (IP, CIDR, domain, full:, keyword:, regexp:, port:, private).
pub fn validate_rule_entry(entry: &str) -> Result<()> {
    let e = entry.trim();
    if e.is_empty() {
        return Ok(());
    }
    if e == "private" || e == "ir" {
        return Ok(());
    }
    if let Some(rest) = e.strip_prefix("port:") {
        if let Some((a, b)) = rest.split_once('-') {
            let p1: u16 = a.parse().map_err(|_| anyhow::anyhow!("invalid port '{a}'"))?;
            let p2: u16 = b.parse().map_err(|_| anyhow::anyhow!("invalid port '{b}'"))?;
            if p1 == 0 || p2 < p1 {
                bail!("invalid port range '{e}'");
            }
            return Ok(());
        }
        let p: u16 = rest
            .parse()
            .map_err(|_| anyhow::anyhow!("invalid port '{rest}'"))?;
        if p == 0 {
            bail!("port cannot be 0");
        }
        return Ok(());
    }
    if let Some(re) = e.strip_prefix("regexp:") {
        regex::Regex::new(re).map_err(|err| anyhow::anyhow!("invalid regex '{re}': {err}"))?;
        return Ok(());
    }
    if let Some(rest) = e.strip_prefix("full:") {
        if rest.trim().is_empty() {
            bail!("empty full: rule");
        }
        return Ok(());
    }
    if let Some(rest) = e.strip_prefix("keyword:") {
        if rest.trim().is_empty() {
            bail!("empty keyword: rule");
        }
        return Ok(());
    }
    if e.parse::<IpNet>().is_ok() || e.parse::<IpAddr>().is_ok() {
        return Ok(());
    }
    // Domain / TLD check (e.g. `example.com` or `ir`)
    if !e.contains(' ') && (e.contains('.') || (e.len() >= 2 && e.chars().all(|c| c.is_ascii_alphabetic()))) {
        return Ok(());
    }
    bail!("unrecognized rule syntax: '{e}'")
}

/// Compiles `RoutingSettings` (Iran preset + ad-block + private + custom DIRECT/PROXY/BLOCK)
/// into Aether's `[block]` and `[direct]` format.
///
/// Precedence:
/// 1. `BLOCK` (always dropped)
/// 2. `PROXY` (force through VPN — strips any matching entry out of `[direct]` so it uses the tunnel!)
/// 3. `DIRECT` (bypass tunnel: private LAN, Iran domains & CIDRs when enabled, + user custom DIRECT rules)
/// 4. Everything else -> encrypted VPN tunnel by default.
pub fn compile_routes_content(settings: &RoutingSettings) -> Result<String> {
    let proxy_overrides: BTreeSet<String> = settings
        .proxy
        .iter()
        .map(|s| s.trim().to_ascii_lowercase())
        .filter(|s| !s.is_empty())
        .collect();

    let mut block_set: BTreeSet<String> = BTreeSet::new();
    if settings.block_ads {
        for item in preset_block_ads() {
            block_set.insert(item);
        }
    }
    for item in &settings.block {
        let t = item.trim();
        if !t.is_empty() {
            validate_rule_entry(t)?;
            block_set.insert(t.to_string());
        }
    }

    let mut direct_set: BTreeSet<String> = BTreeSet::new();
    if settings.bypass_private {
        direct_set.insert("private".to_string());
    }
    if settings.bypass_iran {
        for d in IRAN_DOMAINS {
            let key = d.to_ascii_lowercase();
            if !proxy_overrides.contains(&key) {
                direct_set.insert((*d).to_string());
            }
        }
        for cidr in load_iran_cidrs() {
            if !proxy_overrides.contains(&cidr.to_ascii_lowercase()) {
                direct_set.insert(cidr);
            }
        }
    }
    for item in &settings.direct {
        let t = item.trim();
        if !t.is_empty() {
            validate_rule_entry(t)?;
            if !proxy_overrides.contains(&t.to_ascii_lowercase()) {
                direct_set.insert(t.to_string());
            }
        }
    }

    // If user put a `.ir` domain in PROXY while `ir` is in `[direct]`, remove the broad `"ir"` TLD
    // only if they explicitly want specific `.ir` domains proxied? Better: keep broad `ir` unless
    // user explicitly put `ir` in proxy, AND notify clearly; exact domain overrides remove matching entries!
    let mut out = String::new();
    out.push_str("# Auto-generated by WeePeeN (BLOCK -> PROXY -> DIRECT -> VPN)\n");
    out.push_str("[block]\n");
    for item in &block_set {
        out.push_str(item);
        out.push('\n');
    }
    out.push_str("\n[direct]\n");
    for item in &direct_set {
        out.push_str(item);
        out.push('\n');
    }
    Ok(out)
}

/// Writes the compiled `routes.conf` into WeePeeN's app data dir and returns its path.
pub fn write_effective_routes_file(settings: &RoutingSettings) -> Result<Option<PathBuf>> {
    if !settings.routes_file.trim().is_empty() {
        return Ok(Some(PathBuf::from(settings.routes_file.trim())));
    }
    let has_any = settings.bypass_iran
        || settings.bypass_private
        || settings.block_ads
        || !settings.direct.is_empty()
        || !settings.block.is_empty();
    if !has_any {
        return Ok(None);
    }
    let content = compile_routes_content(settings)?;
    let dir = ensure_app_data_dir()?;
    let path = dir.join("routes.conf");
    std::fs::write(&path, content)?;
    Ok(Some(path))
}

/// Extracts custom user `DIRECT` IPv4/CIDR entries (excluding any also listed in `PROXY`)
/// so macOS TUN can optionally route direct IPs natively without even crossing userspace.
pub fn custom_direct_ipv4_cidrs(settings: &RoutingSettings) -> Vec<String> {
    let proxy_set: BTreeSet<String> = settings
        .proxy
        .iter()
        .map(|s| s.trim().to_ascii_lowercase())
        .collect();
    let mut out = Vec::new();
    for item in &settings.direct {
        let t = item.trim();
        if t.is_empty() || proxy_set.contains(&t.to_ascii_lowercase()) {
            continue;
        }
        if let Ok(net) = t.parse::<IpNet>() {
            if matches!(net, IpNet::V4(_)) {
                out.push(net.to_string());
            }
        } else if let Ok(IpAddr::V4(ip)) = t.parse::<IpAddr>() {
            out.push(format!("{ip}/32"));
        }
    }
    out
}

pub fn render_routes_file(block: &[String], direct: &[String]) -> Result<String> {
    let mut out = String::new();
    out.push_str("[block]\n");
    for item in block {
        let t = item.trim();
        if !t.is_empty() {
            validate_rule_entry(t)?;
            out.push_str(t);
            out.push('\n');
        }
    }
    out.push_str("\n[direct]\n");
    for item in direct {
        let t = item.trim();
        if !t.is_empty() {
            validate_rule_entry(t)?;
            out.push_str(t);
            out.push('\n');
        }
    }
    Ok(out)
}

pub fn write_routes_file(path: &Path, block: &[String], direct: &[String]) -> Result<()> {
    let content = render_routes_file(block, direct)?;
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(path, content)?;
    Ok(())
}

pub fn preset_block_ads() -> Vec<String> {
    vec![
        "keyword:doubleclick".to_string(),
        "keyword:googlesyndication".to_string(),
        "keyword:googleadservices".to_string(),
        "adservice.google.com".to_string(),
        "analytics.google.com".to_string(),
        "scorecardresearch.com".to_string(),
        "taboola.com".to_string(),
        "outbrain.com".to_string(),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_common_rule_formats() {
        for r in [
            "private",
            "ir",
            "example.com",
            "full:api.example.com",
            "keyword:doubleclick",
            "regexp:^ad[0-9]+",
            "10.0.0.0/8",
            "192.168.1.1",
            "port:25",
            "port:3000-3010",
        ] {
            validate_rule_entry(r).unwrap_or_else(|e| panic!("failed {r}: {e}"));
        }
        assert!(validate_rule_entry("port:0").is_err());
        assert!(validate_rule_entry("port:500-100").is_err());
        assert!(validate_rule_entry("regexp:[invalid").is_err());
    }

    #[test]
    fn iran_routing_and_proxy_override_compile_cleanly() {
        let mut rs = RoutingSettings::default();
        rs.bypass_iran = true;
        rs.block_ads = true;
        rs.direct = vec!["1.2.3.4".to_string(), "mybank.com".to_string()];
        rs.proxy = vec!["digikala.com".to_string(), "1.2.3.4".to_string()];
        rs.block = vec!["tracker.bad".to_string()];

        let compiled = compile_routes_content(&rs).unwrap();
        assert!(compiled.contains("[block]"));
        assert!(compiled.contains("tracker.bad"));
        assert!(compiled.contains("keyword:doubleclick"));
        assert!(compiled.contains("[direct]"));
        assert!(compiled.contains("ir\n"));
        assert!(compiled.contains("mybank.com"));
        // Proxy override must remove matching direct entries so they stay on VPN!
        assert!(!compiled.contains("\ndigikala.com\n"));
        assert!(!compiled.contains("\n1.2.3.4\n"));
        assert!(compiled.contains("2.144.0.0/14"));
    }

    #[test]
    fn extracts_custom_direct_ipv4_cidrs() {
        let mut rs = RoutingSettings::default();
        rs.direct = vec![
            "5.5.5.5".to_string(),
            "192.168.50.0/24".to_string(),
            "example.com".to_string(),
        ];
        rs.proxy = vec!["5.5.5.5".to_string()];
        let cidrs = custom_direct_ipv4_cidrs(&rs);
        assert_eq!(cidrs, vec!["192.168.50.0/24".to_string()]);
    }
}
