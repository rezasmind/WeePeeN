use std::collections::BTreeSet;
use std::net::{IpAddr, SocketAddr};
use std::path::{Path, PathBuf};
use std::process::Stdio;

use anyhow::{bail, Context, Result};
use ipnet::IpNet;
use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::net::TcpStream;
use tokio::process::Command;
use tokio_util::sync::CancellationToken;

use crate::engine::TunHelperEvent;
use crate::macos_net::{
    flush_dns_cache, normalize_cidr, restore_from_backup, setup_singbox_dns,
    DEFAULT_LOOP_PREVENTION_CIDRS,
};

pub const INSTALLED_SINGBOX_PATH: &str = "/Library/PrivilegedHelperTools/com.weepeen.sing-box";
pub const SINGBOX_CONFIG_PATH: &str = "/tmp/weepeen-singbox.json";
pub const SINGBOX_TUN_CIDR: &str = "198.18.0.1/30";
pub const SINGBOX_TUN_DNS: &str = "198.18.0.2";
pub const SINGBOX_CLASH_PORT: u16 = 19092;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct TunRoutingPayload {
    pub bypass_iran: bool,
    pub bypass_private: bool,
    pub block_ads: bool,
    pub iran_domains: Vec<String>,
    pub iran_cidrs: Vec<String>,
    pub ad_rules: Vec<String>,
    pub direct: Vec<String>,
    pub proxy: Vec<String>,
    pub block: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct SingBoxRunConfig {
    pub singbox_bin: PathBuf,
    pub socks_addr: SocketAddr,
    pub mtu: u16,
    pub set_system_dns: bool,
    pub ipv6_enabled: bool,
    pub bypass_cidrs: Vec<String>,
    pub routing: TunRoutingPayload,
    pub backup_path: PathBuf,
}

/// Resolves the `sing-box` binary on disk (installed helper path first, then bundled next to exe).
pub fn resolve_singbox_binary() -> Option<PathBuf> {
    let installed = PathBuf::from(INSTALLED_SINGBOX_PATH);
    if installed.is_file() {
        return Some(installed);
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            for c in [
                dir.join("sing-box"),
                dir.join("com.weepeen.sing-box"),
                dir.join("../Resources/sing-box"),
            ] {
                if c.is_file() {
                    return Some(c);
                }
            }
        }
    }
    for c in [
        PathBuf::from("apps/desktop/assets/sing-box"),
        PathBuf::from("/opt/homebrew/bin/sing-box"),
        PathBuf::from("/usr/local/bin/sing-box"),
    ] {
        if c.is_file() {
            return Some(c);
        }
    }
    None
}

#[derive(Default)]
struct ParsedRules {
    domain: Vec<String>,
    domain_suffix: Vec<String>,
    domain_keyword: Vec<String>,
    domain_regex: Vec<String>,
    ip_cidr: Vec<String>,
    port: Vec<u16>,
    port_range: Vec<String>,
}

impl ParsedRules {
    fn push_raw(&mut self, raw: &str) {
        let t = raw.trim();
        if t.is_empty() || t.eq_ignore_ascii_case("private") {
            return;
        }
        if let Some(rest) = t.strip_prefix("full:") {
            let d = rest.trim().to_ascii_lowercase();
            if !d.is_empty() {
                self.domain.push(d);
            }
            return;
        }
        if let Some(rest) = t.strip_prefix("keyword:") {
            let k = rest.trim().to_ascii_lowercase();
            if !k.is_empty() {
                self.domain_keyword.push(k);
            }
            return;
        }
        if let Some(rest) = t.strip_prefix("regexp:") {
            let r = rest.trim();
            if !r.is_empty() {
                self.domain_regex.push(r.to_string());
            }
            return;
        }
        if let Some(rest) = t.strip_prefix("port:") {
            if let Some((a, b)) = rest.split_once('-') {
                if let (Ok(p1), Ok(p2)) = (a.parse::<u16>(), b.parse::<u16>()) {
                    if p1 > 0 && p2 >= p1 {
                        self.port_range.push(format!("{p1}:{p2}"));
                    }
                }
            } else if let Ok(p) = rest.parse::<u16>() {
                if p > 0 {
                    self.port.push(p);
                }
            }
            return;
        }
        if let Ok(net) = t.parse::<IpNet>() {
            self.ip_cidr.push(net.to_string());
            return;
        }
        if let Ok(ip) = t.parse::<IpAddr>() {
            match ip {
                IpAddr::V4(_) => self.ip_cidr.push(format!("{ip}/32")),
                IpAddr::V6(_) => self.ip_cidr.push(format!("{ip}/128")),
            }
            return;
        }
        let clean = t.trim_start_matches('.').to_ascii_lowercase();
        if !clean.is_empty() && !clean.contains(' ') {
            self.domain_suffix.push(clean);
        }
    }

    fn has_domain_matchers(&self) -> bool {
        !self.domain.is_empty()
            || !self.domain_suffix.is_empty()
            || !self.domain_keyword.is_empty()
            || !self.domain_regex.is_empty()
    }

    fn dedup_all(&mut self) {
        dedup_strings(&mut self.domain);
        dedup_strings(&mut self.domain_suffix);
        dedup_strings(&mut self.domain_keyword);
        dedup_strings(&mut self.domain_regex);
        dedup_strings(&mut self.ip_cidr);
        self.port.sort_unstable();
        self.port.dedup();
        dedup_strings(&mut self.port_range);
    }

    fn to_dns_rule(&self, server_or_reject: Option<&str>) -> Option<Value> {
        if !self.has_domain_matchers() {
            return None;
        }
        let mut m = Map::new();
        if !self.domain.is_empty() {
            m.insert("domain".into(), json!(self.domain));
        }
        if !self.domain_suffix.is_empty() {
            m.insert("domain_suffix".into(), json!(self.domain_suffix));
        }
        if !self.domain_keyword.is_empty() {
            m.insert("domain_keyword".into(), json!(self.domain_keyword));
        }
        if !self.domain_regex.is_empty() {
            m.insert("domain_regex".into(), json!(self.domain_regex));
        }
        match server_or_reject {
            Some(srv) => {
                m.insert("server".into(), json!(srv));
            }
            None => {
                m.insert("action".into(), json!("reject"));
            }
        }
        Some(Value::Object(m))
    }

    fn push_route_rules(&self, out: &mut Vec<Value>, outbound_or_reject: Option<&str>) {
        let apply_target = |m: &mut Map<String, Value>| match outbound_or_reject {
            Some(ob) => {
                m.insert("outbound".into(), json!(ob));
            }
            None => {
                m.insert("action".into(), json!("reject"));
            }
        };

        if !self.domain.is_empty() {
            let mut m = Map::new();
            m.insert("domain".into(), json!(self.domain));
            apply_target(&mut m);
            out.push(Value::Object(m));
        }
        if !self.domain_suffix.is_empty() {
            let mut m = Map::new();
            m.insert("domain_suffix".into(), json!(self.domain_suffix));
            apply_target(&mut m);
            out.push(Value::Object(m));
        }
        if !self.domain_keyword.is_empty() {
            let mut m = Map::new();
            m.insert("domain_keyword".into(), json!(self.domain_keyword));
            apply_target(&mut m);
            out.push(Value::Object(m));
        }
        if !self.domain_regex.is_empty() {
            let mut m = Map::new();
            m.insert("domain_regex".into(), json!(self.domain_regex));
            apply_target(&mut m);
            out.push(Value::Object(m));
        }
        if !self.ip_cidr.is_empty() {
            let mut m = Map::new();
            m.insert("ip_cidr".into(), json!(self.ip_cidr));
            apply_target(&mut m);
            out.push(Value::Object(m));
        }
        if !self.port.is_empty() {
            let mut m = Map::new();
            m.insert("port".into(), json!(self.port));
            apply_target(&mut m);
            out.push(Value::Object(m));
        }
        if !self.port_range.is_empty() {
            let mut m = Map::new();
            m.insert("port_range".into(), json!(self.port_range));
            apply_target(&mut m);
            out.push(Value::Object(m));
        }
    }
}

fn dedup_strings(v: &mut Vec<String>) {
    let set: BTreeSet<String> = v.drain(..).collect();
    v.extend(set);
}

/// Builds a high-speed, zero-warning `sing-box` v1.14+ macOS JSON configuration:
/// - Explicitly binds `outbound/socks[proxy]` to `lo0` and `outbound/direct` to the real physical
///   interface (e.g. `en0`) with `auto_detect_interface: false`! (CRITICAL on macOS: setting
///   `auto_detect_interface: true` binds `127.0.0.1` dials to `en0`, causing every SOCKS5 dial to
///   time out!)
/// - Encrypted Cloudflare DoH (`https://1.1.1.1/dns-query`) over `proxy` -> immune to ISP DNS poisoning
/// - Instant QUIC (`udp:443` / `protocol: quic`) reject -> Chrome/Safari open X.com & YouTube immediately
/// - Native `BLOCK -> PROXY -> PRIVATE -> IRAN/DIRECT -> PROXY` routing inside the TUN.
pub fn build_singbox_config(
    socks_addr: SocketAddr,
    mtu: u16,
    ipv6_enabled: bool,
    physical_interface: &str,
    physical_gateway: &str,
    physical_dns: &str,
    extra_bypass: &[String],
    routing: &TunRoutingPayload,
) -> Value {
    let mut exclude = BTreeSet::new();
    for c in [
        "127.0.0.0/8",
        "10.0.0.0/8",
        "172.16.0.0/12",
        "192.168.0.0/16",
        "169.254.0.0/16",
        "224.0.0.0/4",
        "255.255.255.255/32",
    ] {
        exclude.insert(c.to_string());
    }
    for c in DEFAULT_LOOP_PREVENTION_CIDRS {
        exclude.insert((*c).to_string());
    }
    if let Some(gw) = normalize_cidr(physical_gateway) {
        exclude.insert(gw);
    }
    for raw in extra_bypass {
        if let Some(norm) = normalize_cidr(raw) {
            if !norm.contains(':') {
                exclude.insert(norm);
            }
        }
    }

    let mut block_rules = ParsedRules::default();
    if routing.block_ads {
        for r in &routing.ad_rules {
            block_rules.push_raw(r);
        }
    }
    for r in &routing.block {
        block_rules.push_raw(r);
    }
    block_rules.dedup_all();

    let mut proxy_rules = ParsedRules::default();
    for r in &routing.proxy {
        proxy_rules.push_raw(r);
    }
    proxy_rules.dedup_all();

    let mut direct_rules = ParsedRules::default();
    if routing.bypass_iran {
        for d in &routing.iran_domains {
            direct_rules.push_raw(d);
        }
        for c in &routing.iran_cidrs {
            direct_rules.push_raw(c);
        }
    }
    for r in &routing.direct {
        direct_rules.push_raw(r);
    }
    direct_rules.dedup_all();

    // DNS rules: keep macOS mDNS/Bonjour reverse lookups local, block ads, force PROXY remote, Iran/Direct local.
    let mut dns_rules: Vec<Value> = vec![json!({
        "domain_suffix": ["in-addr.arpa", "ip6.arpa", "local", "wpad", "lan", "home.arpa"],
        "server": "local"
    })];
    if let Some(r) = block_rules.to_dns_rule(None) {
        dns_rules.push(r);
    }
    if let Some(r) = proxy_rules.to_dns_rule(Some("remote")) {
        dns_rules.push(r);
    }
    if let Some(r) = direct_rules.to_dns_rule(Some("local")) {
        dns_rules.push(r);
    }

    let mut route_rules: Vec<Value> = vec![
        json!({ "action": "sniff" }),
        json!({ "protocol": "dns", "action": "hijack-dns" }),
        json!({ "protocol": "quic", "action": "reject" }),
        json!({ "network": "udp", "port": [443], "action": "reject" }),
    ];

    block_rules.push_route_rules(&mut route_rules, None);
    proxy_rules.push_route_rules(&mut route_rules, Some("proxy"));

    if routing.bypass_private {
        route_rules.push(json!({ "ip_is_private": true, "outbound": "direct" }));
    }
    direct_rules.push_route_rules(&mut route_rules, Some("direct"));

    let tun_addresses = if ipv6_enabled {
        vec![
            SINGBOX_TUN_CIDR.to_string(),
            "fdfe:dcba:9876::1/126".to_string(),
        ]
    } else {
        vec![SINGBOX_TUN_CIDR.to_string()]
    };

    let effective_mtu = if mtu < 1500 { 9000 } else { mtu };
    let dns_strategy = if ipv6_enabled {
        "prefer_ipv4"
    } else {
        "ipv4_only"
    };

    json!({
        "log": {
            "level": "info",
            "timestamp": true
        },
        "dns": {
            "servers": [
                {
                    "tag": "remote",
                    "type": "https",
                    "server": "1.1.1.1",
                    "detour": "proxy"
                },
                {
                    "tag": "local",
                    "type": "udp",
                    "server": physical_dns,
                    "detour": "direct"
                }
            ],
            "rules": dns_rules,
            "final": "remote",
            "strategy": dns_strategy
        },
        "inbounds": [
            {
                "type": "tun",
                "tag": "tun-in",
                "address": tun_addresses,
                "mtu": effective_mtu,
                "auto_route": true,
                "strict_route": true,
                "stack": "mixed",
                "endpoint_independent_nat": true,
                "route_exclude_address": exclude.into_iter().collect::<Vec<_>>()
            }
        ],
        "outbounds": [
            {
                "type": "socks",
                "tag": "proxy",
                "server": socks_addr.ip().to_string(),
                "server_port": socks_addr.port(),
                "version": "5",
                "udp_over_tcp": false,
                "bind_interface": "lo0"
            },
            {
                "type": "direct",
                "tag": "direct",
                "bind_interface": physical_interface
            }
        ],
        "route": {
            "auto_detect_interface": false,
            "default_domain_resolver": "local",
            "rules": route_rules,
            "final": "proxy"
        },
        "experimental": {
            "clash_api": {
                "external_controller": format!("127.0.0.1:{SINGBOX_CLASH_PORT}")
            }
        }
    })
}

/// Validates a config JSON file with `sing-box check -c <path>`.
pub async fn check_singbox_config(bin: &Path, cfg_path: &Path) -> Result<()> {
    let out = Command::new(bin)
        .args(["check", "-c", &cfg_path.to_string_lossy()])
        .output()
        .await
        .with_context(|| format!("failed running {} check", bin.display()))?;
    if !out.status.success() {
        let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
        let stdout = String::from_utf8_lossy(&out.stdout).trim().to_string();
        bail!("sing-box config invalid: {stderr} {stdout}");
    }
    Ok(())
}

/// Supervises the `sing-box` TUN process on macOS with rollback-safe DNS management and live
/// RX/TX byte telemetry via `clash_api` (`/connections`).
pub async fn run_singbox_tun<F>(
    cfg: SingBoxRunConfig,
    shutdown: CancellationToken,
    emit: F,
) -> Result<()>
where
    F: Fn(TunHelperEvent) + Send + Sync + Clone + 'static,
{
    let _ = std::process::Command::new("pkill")
        .args(["-TERM", "-f", "com.weepeen.sing-box"])
        .output();

    let (backup, def, physical_dns) =
        setup_singbox_dns(SINGBOX_TUN_DNS, cfg.set_system_dns, &cfg.backup_path)?;

    log::info!(
        "Starting sing-box TUN: socks={} phys_iface={} gw={} phys_dns={}",
        cfg.socks_addr,
        def.interface,
        def.gateway,
        physical_dns
    );

    let json_cfg = build_singbox_config(
        cfg.socks_addr,
        cfg.mtu,
        cfg.ipv6_enabled,
        &def.interface,
        &def.gateway,
        &physical_dns,
        &cfg.bypass_cidrs,
        &cfg.routing,
    );

    let cfg_path = PathBuf::from(SINGBOX_CONFIG_PATH);
    std::fs::write(&cfg_path, serde_json::to_string_pretty(&json_cfg)?)
        .with_context(|| format!("failed writing {}", cfg_path.display()))?;

    if let Err(e) = check_singbox_config(&cfg.singbox_bin, &cfg_path).await {
        let _ = restore_from_backup(&backup, &cfg.backup_path);
        return Err(e);
    }

    let mut child = Command::new(&cfg.singbox_bin)
        .args(["run", "-c", &cfg_path.to_string_lossy()])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true)
        .spawn()
        .with_context(|| format!("failed spawning {}", cfg.singbox_bin.display()))?;

    let stderr = child.stderr.take();
    let stdout = child.stdout.take();

    let (ready_tx, mut ready_rx) = tokio::sync::mpsc::unbounded_channel::<Result<String, String>>();

    let ready_tx_err = ready_tx.clone();
    let emit_err = emit.clone();
    if let Some(err_stream) = stderr {
        tokio::spawn(async move {
            let mut reader = BufReader::new(err_stream).lines();
            let mut utun_name = "utun (sing-box)".to_string();
            let mut signaled = false;
            while let Ok(Some(line)) = reader.next_line().await {
                log::info!("[sing-box] {line}");
                if let Some(idx) = line.find("utun") {
                    let rest = &line[idx..];
                    let token: String = rest
                        .chars()
                        .take_while(|c| c.is_ascii_alphanumeric())
                        .collect();
                    if token.starts_with("utun") && token.len() > 4 {
                        utun_name = token;
                    }
                }
                if !signaled && line.contains("sing-box started") {
                    signaled = true;
                    let _ = ready_tx_err.send(Ok(utun_name.clone()));
                } else if !signaled && (line.contains("FATAL") || line.contains("fatal")) {
                    signaled = true;
                    let _ = ready_tx_err.send(Err(line.clone()));
                }
                emit_err(TunHelperEvent::Log {
                    level: if line.contains("ERROR") || line.contains("FATAL") {
                        "error".to_string()
                    } else {
                        "info".to_string()
                    },
                    message: line,
                });
            }
        });
    }
    if let Some(out_stream) = stdout {
        tokio::spawn(async move {
            let mut reader = BufReader::new(out_stream).lines();
            while let Ok(Some(line)) = reader.next_line().await {
                log::info!("[sing-box] {line}");
                if line.contains("sing-box started") {
                    let _ = ready_tx.send(Ok("utun (sing-box)".to_string()));
                }
            }
        });
    }

    let start_deadline = tokio::time::Instant::now() + std::time::Duration::from_secs(8);
    let mut ready_name: Option<String> = None;
    let mut start_err: Option<String> = None;

    while tokio::time::Instant::now() < start_deadline {
        tokio::select! {
            _ = shutdown.cancelled() => {
                start_err = Some("Cancelled while starting sing-box TUN".to_string());
                break;
            }
            msg = ready_rx.recv() => {
                match msg {
                    Some(Ok(name)) => {
                        ready_name = Some(name);
                        break;
                    }
                    Some(Err(err)) => {
                        start_err = Some(err);
                        break;
                    }
                    None => break,
                }
            }
            _ = tokio::time::sleep(std::time::Duration::from_millis(250)) => {
                if let Ok(Some(status)) = child.try_wait() {
                    start_err = Some(format!("sing-box exited early ({status})"));
                    break;
                }
                if fetch_clash_totals(SINGBOX_CLASH_PORT).await.is_some() {
                    ready_name = Some("utun (sing-box)".to_string());
                    break;
                }
            }
        }
    }

    let tun_name = match (ready_name, start_err) {
        (Some(name), None) => name,
        (_, Some(err)) => {
            terminate_child(&mut child).await;
            let _ = restore_from_backup(&backup, &cfg.backup_path);
            bail!("{err}");
        }
        _ => {
            terminate_child(&mut child).await;
            let _ = restore_from_backup(&backup, &cfg.backup_path);
            bail!("Timed out waiting for sing-box TUN to start");
        }
    };

    flush_dns_cache();
    emit(TunHelperEvent::Ready {
        tun_name: tun_name.clone(),
    });

    let stats_cancel = shutdown.clone();
    let emit_stats = emit.clone();
    let stats_task = tokio::spawn(async move {
        let mut ticker = tokio::time::interval(std::time::Duration::from_millis(650));
        loop {
            tokio::select! {
                _ = stats_cancel.cancelled() => break,
                _ = ticker.tick() => {
                    if let Some((tx, rx)) = fetch_clash_totals(SINGBOX_CLASH_PORT).await {
                        emit_stats(TunHelperEvent::Stats { tx_bytes: tx, rx_bytes: rx });
                    }
                }
            }
        }
    });

    let mut run_error: Option<String> = None;
    tokio::select! {
        _ = shutdown.cancelled() => {
            log::info!("Shutdown requested for sing-box TUN ({tun_name})");
        }
        status = child.wait() => {
            match status {
                Ok(s) if s.success() => {}
                Ok(s) => run_error = Some(format!("sing-box exited unexpectedly ({s})")),
                Err(e) => run_error = Some(format!("sing-box wait error: {e}")),
            }
        }
    }

    stats_task.abort();
    terminate_child(&mut child).await;

    tokio::time::sleep(std::time::Duration::from_millis(200)).await;
    if let Err(e) = restore_from_backup(&backup, &cfg.backup_path) {
        log::error!("failed restoring macOS DNS/network after sing-box stop: {e}");
    }
    let _ = std::fs::remove_file(&cfg_path);

    emit(TunHelperEvent::Stopped);
    if let Some(err) = run_error {
        bail!("{err}");
    }
    Ok(())
}

async fn terminate_child(child: &mut tokio::process::Child) {
    if let Some(pid) = child.id() {
        unsafe {
            libc::kill(pid as i32, libc::SIGTERM);
        }
    }
    let exited = tokio::time::timeout(std::time::Duration::from_secs(3), child.wait())
        .await
        .is_ok();
    if !exited {
        let _ = child.kill().await;
        let _ = child.wait().await;
    }
}

async fn fetch_clash_totals(port: u16) -> Option<(u64, u64)> {
    let mut stream = tokio::time::timeout(
        std::time::Duration::from_millis(400),
        TcpStream::connect(("127.0.0.1", port)),
    )
    .await
    .ok()?
    .ok()?;

    let req = format!(
        "GET /connections HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nConnection: close\r\n\r\n"
    );
    stream.write_all(req.as_bytes()).await.ok()?;

    let mut buf = Vec::with_capacity(2048);
    let _ = tokio::time::timeout(
        std::time::Duration::from_millis(500),
        stream.read_to_end(&mut buf),
    )
    .await
    .ok()?;

    let text = String::from_utf8_lossy(&buf);
    let (_, body) = text.split_once("\r\n\r\n")?;
    let trimmed = body.trim();
    let start = trimmed.find('{')?;
    let end = trimmed.rfind('}')?;
    let v: Value = serde_json::from_str(&trimmed[start..=end]).ok()?;
    let tx = v.get("uploadTotal").and_then(|x| x.as_u64()).unwrap_or(0);
    let rx = v.get("downloadTotal").and_then(|x| x.as_u64()).unwrap_or(0);
    Some((tx, rx))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generates_valid_singbox_config_with_iran_and_custom_rules() {
        let routing = TunRoutingPayload {
            bypass_iran: true,
            bypass_private: true,
            block_ads: true,
            iran_domains: vec!["ir".into(), "digikala.com".into()],
            iran_cidrs: vec!["2.144.0.0/14".into()],
            ad_rules: vec!["keyword:doubleclick".into(), "taboola.com".into()],
            direct: vec!["mybank.example".into(), "5.5.5.5".into()],
            proxy: vec![
                "x.com".into(),
                "youtube.com".into(),
                "full:api.digikala.com".into(),
            ],
            block: vec!["tracker.bad".into(), "port:25".into()],
        };

        let cfg = build_singbox_config(
            "127.0.0.1:1819".parse().unwrap(),
            1350,
            false,
            "en0",
            "192.168.1.1",
            "192.168.1.1",
            &["162.159.198.2".into()],
            &routing,
        );

        let text = serde_json::to_string_pretty(&cfg).unwrap();
        assert!(text.contains("198.18.0.1/30"));
        assert!(text.contains("\"mtu\": 9000"));
        assert!(text.contains("\"bind_interface\": \"lo0\""));
        assert!(text.contains("\"bind_interface\": \"en0\""));
        assert!(text.contains("\"auto_detect_interface\": false"));
        assert!(text.contains("\"protocol\": \"quic\""));
        assert!(text.contains("\"detour\": \"proxy\""));

        let asset_bin = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../apps/desktop/assets/sing-box");
        if asset_bin.is_file() {
            let tmp = std::env::temp_dir().join("weepeen-singbox-unit-test.json");
            std::fs::write(&tmp, &text).unwrap();
            let out = std::process::Command::new(&asset_bin)
                .args(["check", "-c", &tmp.to_string_lossy()])
                .output()
                .unwrap();
            let _ = std::fs::remove_file(&tmp);
            assert!(
                out.status.success(),
                "sing-box check failed: {}",
                String::from_utf8_lossy(&out.stderr)
            );
        }
    }
}
