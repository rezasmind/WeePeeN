use std::net::{IpAddr, SocketAddr};
use std::sync::Arc;
use std::time::{Duration, Instant};

use ipnet::IpNet;
use rand::seq::SliceRandom;
use serde::{Deserialize, Serialize};
use tokio::net::{TcpStream, UdpSocket};
use tokio::sync::Semaphore;
use tokio_util::sync::CancellationToken;

/// Default Cloudflare WARP / MASQUE IPv4 prefixes.
pub const DEFAULT_CF_CIDRS: &[&str] = &[
    "162.159.192.0/24",
    "162.159.193.0/24",
    "162.159.195.0/24",
    "162.159.198.0/24",
    "162.159.199.0/24",
    "188.114.96.0/24",
    "188.114.97.0/24",
    "188.114.98.0/24",
    "188.114.99.0/24",
];

/// Common Cloudflare WARP/MASQUE ports.
pub const DEFAULT_PORTS: &[u16] = &[443, 500, 1701, 2408, 4500];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProbeKind {
    QuicUdp,
    Tcp,
    Both,
}

impl Default for ProbeKind {
    fn default() -> Self {
        Self::Both
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct ScanOptions {
    pub cidrs: Vec<String>,
    pub ports: Vec<u16>,
    pub max_candidates: usize,
    pub concurrency: usize,
    pub samples_per_endpoint: usize,
    pub timeout_ms: u64,
    pub probe_kind: ProbeKind,
    pub sni: String,
}

impl Default for ScanOptions {
    fn default() -> Self {
        Self {
            cidrs: DEFAULT_CF_CIDRS.iter().map(|s| s.to_string()).collect(),
            ports: DEFAULT_PORTS.to_vec(),
            max_candidates: 80,
            concurrency: 32,
            samples_per_endpoint: 2,
            timeout_ms: 900,
            probe_kind: ProbeKind::Both,
            sni: "www.cloudflare.com".to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EndpointResult {
    pub addr: String,
    pub ip: String,
    pub port: u16,
    pub tcp_rtt_ms: Option<f64>,
    pub quic_rtt_ms: Option<f64>,
    pub best_rtt_ms: f64,
    pub jitter_ms: f64,
    pub loss_pct: f64,
    pub quic_responsive: bool,
    pub score: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScanProgress {
    pub completed: usize,
    pub total: usize,
    pub responsive: usize,
    pub best_addr: Option<String>,
    pub best_rtt_ms: Option<f64>,
}

/// Generates candidate `(IpAddr, u16)` targets sampled evenly across the requested CIDRs.
pub fn expand_candidates(cidrs: &[String], ports: &[u16], max_candidates: usize) -> Vec<SocketAddr> {
    let mut ips: Vec<IpAddr> = Vec::new();
    for c in cidrs {
        let trimmed = c.trim();
        if trimmed.is_empty() {
            continue;
        }
        if let Ok(ip) = trimmed.parse::<IpAddr>() {
            ips.push(ip);
            continue;
        }
        if let Ok(net) = trimmed.parse::<IpNet>() {
            let mut host_list: Vec<IpAddr> = net.hosts().take(256).collect();
            let mut rng = rand::rng();
            host_list.shuffle(&mut rng);
            ips.extend(host_list.into_iter().take(24));
        }
    }
    let mut rng = rand::rng();
    ips.shuffle(&mut rng);

    let effective_ports: Vec<u16> = if ports.is_empty() {
        vec![443]
    } else {
        ports.to_vec()
    };

    let mut targets = Vec::new();
    for ip in ips {
        for &port in &effective_ports {
            targets.push(SocketAddr::new(ip, port));
        }
    }
    targets.shuffle(&mut rng);
    if max_candidates > 0 && targets.len() > max_candidates {
        targets.truncate(max_candidates);
    }
    targets
}

/// Builds a minimal RFC 9000/9369 QUIC Version Negotiation triggering packet (invalid version 0x0a0a0a0a)
/// padded to 1200 bytes. Any QUIC/HTTP-3 edge (including Cloudflare WARP/MASQUE) immediately answers
/// with a tiny Version Negotiation UDP packet, giving an accurate real-UDP RTT without needing TLS keys!
pub fn build_quic_probe_packet() -> Vec<u8> {
    let mut pkt = vec![0u8; 1200];
    pkt[0] = 0xc0; // Long header form bit + fixed bit
    // Reserved/GREASE unknown QUIC version -> triggers Version Negotiation immediately
    pkt[1] = 0x0a;
    pkt[2] = 0x0a;
    pkt[3] = 0x0a;
    pkt[4] = 0x0a;
    pkt[5] = 0x08; // DCID length = 8
    for i in 0..8 {
        pkt[6 + i] = rand::random::<u8>();
    }
    pkt[14] = 0x04; // SCID length = 4
    for i in 0..4 {
        pkt[15 + i] = rand::random::<u8>();
    }
    pkt
}

/// Measures UDP/QUIC responsiveness and RTT using a QUIC version-negotiation probe.
async fn probe_quic_udp(addr: SocketAddr, timeout: Duration) -> Option<f64> {
    let bind_addr = if addr.is_ipv4() {
        "0.0.0.0:0"
    } else {
        "[::]:0"
    };
    let sock = UdpSocket::bind(bind_addr).await.ok()?;
    sock.connect(addr).await.ok()?;
    let probe = build_quic_probe_packet();
    let mut buf = [0u8; 1500];
    let start = Instant::now();
    sock.send(&probe).await.ok()?;
    let res = tokio::time::timeout(timeout, sock.recv(&mut buf)).await.ok()?.ok()?;
    if res >= 5 && (buf[0] & 0x80) != 0 {
        Some(start.elapsed().as_secs_f64() * 1000.0)
    } else {
        None
    }
}

/// Measures TCP handshake RTT.
async fn probe_tcp(addr: SocketAddr, timeout: Duration) -> Option<f64> {
    let start = Instant::now();
    let stream = tokio::time::timeout(timeout, TcpStream::connect(addr))
        .await
        .ok()?
        .ok()?;
    drop(stream);
    Some(start.elapsed().as_secs_f64() * 1000.0)
}

fn stats_of(samples: &[f64]) -> (Option<f64>, f64) {
    if samples.is_empty() {
        return (None, 0.0);
    }
    let avg = samples.iter().sum::<f64>() / samples.len() as f64;
    let min = samples
        .iter()
        .copied()
        .fold(f64::INFINITY, f64::min);
    let jitter = if samples.len() > 1 {
        let mut diffs = 0.0;
        for w in samples.windows(2) {
            diffs += (w[1] - w[0]).abs();
        }
        diffs / (samples.len() - 1) as f64
    } else {
        0.0
    };
    let _ = avg;
    (Some(min), jitter)
}

pub async fn scan_endpoints<F>(
    opts: ScanOptions,
    cancel: CancellationToken,
    on_progress: F,
) -> Vec<EndpointResult>
where
    F: Fn(ScanProgress) + Send + Sync + 'static,
{
    let targets = expand_candidates(&opts.cidrs, &opts.ports, opts.max_candidates);
    let total = targets.len();
    let timeout = Duration::from_millis(opts.timeout_ms.max(150));
    let sem = Arc::new(Semaphore::new(opts.concurrency.clamp(1, 128)));
    let on_progress = Arc::new(on_progress);
    let samples_n = opts.samples_per_endpoint.clamp(1, 5);

    let completed = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let responsive = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let best: Arc<parking_lot::Mutex<Option<(String, f64)>>> = Arc::new(parking_lot::Mutex::new(None));

    let mut handles = Vec::with_capacity(total);
    for addr in targets {
        let sem = sem.clone();
        let cancel = cancel.clone();
        let completed = completed.clone();
        let responsive = responsive.clone();
        let best = best.clone();
        let on_progress = on_progress.clone();
        let kind = opts.probe_kind;

        handles.push(tokio::spawn(async move {
            let Ok(_permit) = sem.acquire_owned().await else {
                return None;
            };
            if cancel.is_cancelled() {
                return None;
            }

            let mut tcp_samples = Vec::new();
            let mut quic_samples = Vec::new();
            let mut attempted = 0usize;
            let mut succeeded = 0usize;

            for _ in 0..samples_n {
                if cancel.is_cancelled() {
                    break;
                }
                if matches!(kind, ProbeKind::Tcp | ProbeKind::Both) {
                    attempted += 1;
                    if let Some(rtt) = probe_tcp(addr, timeout).await {
                        tcp_samples.push(rtt);
                        succeeded += 1;
                    }
                }
                if matches!(kind, ProbeKind::QuicUdp | ProbeKind::Both) {
                    attempted += 1;
                    if let Some(rtt) = probe_quic_udp(addr, timeout).await {
                        quic_samples.push(rtt);
                        succeeded += 1;
                    }
                }
            }

            let (tcp_rtt_ms, tcp_jitter) = stats_of(&tcp_samples);
            let (quic_rtt_ms, quic_jitter) = stats_of(&quic_samples);
            let quic_responsive = quic_rtt_ms.is_some();

            let result = if succeeded > 0 {
                let best_rtt_ms = match (quic_rtt_ms, tcp_rtt_ms) {
                    (Some(q), _) => q,
                    (None, Some(t)) => t,
                    (None, None) => unreachable!(),
                };
                let jitter_ms = if quic_responsive {
                    quic_jitter
                } else {
                    tcp_jitter
                };
                let loss_pct = if attempted > 0 {
                    ((attempted - succeeded) as f64 / attempted as f64) * 100.0
                } else {
                    100.0
                };
                // Lower score is better; reward QUIC responsiveness heavily for H3/MASQUE/WG.
                let quic_bonus = if quic_responsive { 0.0 } else { 80.0 };
                let score = best_rtt_ms + jitter_ms * 1.5 + loss_pct * 2.0 + quic_bonus;

                responsive.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                {
                    let mut b = best.lock();
                    if b.as_ref().map(|(_, r)| best_rtt_ms < *r).unwrap_or(true) {
                        *b = Some((addr.to_string(), best_rtt_ms));
                    }
                }

                Some(EndpointResult {
                    addr: addr.to_string(),
                    ip: addr.ip().to_string(),
                    port: addr.port(),
                    tcp_rtt_ms,
                    quic_rtt_ms,
                    best_rtt_ms,
                    jitter_ms,
                    loss_pct,
                    quic_responsive,
                    score,
                })
            } else {
                None
            };

            let done = completed.fetch_add(1, std::sync::atomic::Ordering::Relaxed) + 1;
            let (best_addr, best_rtt_ms) = match best.lock().clone() {
                Some((a, r)) => (Some(a), Some(r)),
                None => (None, None),
            };
            on_progress(ScanProgress {
                completed: done,
                total,
                responsive: responsive.load(std::sync::atomic::Ordering::Relaxed),
                best_addr,
                best_rtt_ms,
            });
            result
        }));
    }

    let mut results = Vec::new();
    for h in handles {
        if let Ok(Some(item)) = h.await {
            results.push(item);
        }
    }
    results.sort_by(|a, b| {
        a.score
            .partial_cmp(&b.score)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    results
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn expands_and_caps_candidates() {
        let cidrs = vec!["162.159.198.0/24".to_string(), "188.114.96.1".to_string()];
        let ports = vec![443, 2408];
        let c = expand_candidates(&cidrs, &ports, 10);
        assert_eq!(c.len(), 10);
        assert!(c.iter().all(|s| s.port() == 443 || s.port() == 2408));
    }

    #[test]
    fn quic_probe_packet_is_valid_size_and_header() {
        let pkt = build_quic_probe_packet();
        assert_eq!(pkt.len(), 1200);
        assert_eq!(pkt[0] & 0x80, 0x80);
        assert_eq!(&pkt[1..5], &[0x0a, 0x0a, 0x0a, 0x0a]);
    }
}
