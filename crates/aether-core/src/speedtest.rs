use std::path::Path;
use std::time::{Duration, Instant};

use anyhow::{Context, Result};
use futures::StreamExt;
use serde::{Deserialize, Serialize};
use tokio_util::sync::CancellationToken;

use crate::config::AetherProfile;
use crate::engine::{AetherEngine, EngineState};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TraceInfo {
    pub ip: Option<String>,
    pub colo: Option<String>,
    pub loc: Option<String>,
    pub warp: Option<String>,
    pub http: Option<String>,
    pub tls: Option<String>,
    pub raw: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpeedTestResult {
    pub proxy_url: Option<String>,
    pub trace: Option<TraceInfo>,
    pub latency_min_ms: Option<f64>,
    pub latency_median_ms: Option<f64>,
    pub latency_p95_ms: Option<f64>,
    pub jitter_ms: Option<f64>,
    pub download_mbps: Option<f64>,
    pub download_bytes: u64,
    pub upload_mbps: Option<f64>,
    pub upload_bytes: u64,
    pub score: f64,
    pub error: Option<String>,
    pub tested_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProfileRaceEntry {
    pub profile_id: String,
    pub remarks: String,
    pub protocol: String,
    pub transport: String,
    pub sni: String,
    pub connect_ms: Option<u64>,
    pub speedtest: SpeedTestResult,
    pub ok: bool,
}

pub fn parse_cloudflare_trace(raw: &str) -> TraceInfo {
    let mut info = TraceInfo {
        ip: None,
        colo: None,
        loc: None,
        warp: None,
        http: None,
        tls: None,
        raw: raw.to_string(),
    };
    for line in raw.lines() {
        if let Some((k, v)) = line.split_once('=') {
            let val = Some(v.trim().to_string());
            match k.trim() {
                "ip" => info.ip = val,
                "colo" => info.colo = val,
                "loc" => info.loc = val,
                "warp" => info.warp = val,
                "http" => info.http = val,
                "tls" => info.tls = val,
                _ => {}
            }
        }
    }
    info
}

fn build_client(proxy_url: Option<&str>, timeout_secs: u64) -> Result<reqwest::Client> {
    let mut builder = reqwest::Client::builder()
        .timeout(Duration::from_secs(timeout_secs))
        .connect_timeout(Duration::from_secs(10));
    if let Some(url) = proxy_url.map(str::trim).filter(|s| !s.is_empty()) {
        // Use socks5h:// when given socks5:// so DNS resolves inside the tunnel.
        let effective = if let Some(rest) = url.strip_prefix("socks5://") {
            format!("socks5h://{rest}")
        } else {
            url.to_string()
        };
        let proxy = reqwest::Proxy::all(&effective)
            .with_context(|| format!("invalid proxy URL: {effective}"))?;
        builder = builder.proxy(proxy);
    }
    builder.build().context("failed building HTTP client")
}

pub fn compute_score(
    download_mbps: Option<f64>,
    upload_mbps: Option<f64>,
    latency_ms: Option<f64>,
    jitter_ms: Option<f64>,
) -> f64 {
    let dl = download_mbps.unwrap_or(0.0);
    let ul = upload_mbps.unwrap_or(0.0);
    let lat = latency_ms.unwrap_or(2000.0);
    let jit = jitter_ms.unwrap_or(200.0);
    // Higher is better: throughput dominates, penalized by latency & jitter.
    (dl * 1.5 + ul * 0.6) - (lat * 0.08 + jit * 0.05)
}

/// Runs a complete speed test (Cloudflare trace + RTT/jitter + Download + Upload)
/// either directly (`proxy_url = None`) or through a SOCKS5/HTTP proxy.
pub async fn run_speedtest(
    proxy_url: Option<&str>,
    download_mb: usize,
    upload_mb: usize,
    latency_samples: usize,
    cancel: CancellationToken,
) -> SpeedTestResult {
    let tested_at = chrono::Utc::now().to_rfc3339();
    let client = match build_client(proxy_url, 35) {
        Ok(c) => c,
        Err(e) => {
            return SpeedTestResult {
                proxy_url: proxy_url.map(String::from),
                trace: None,
                latency_min_ms: None,
                latency_median_ms: None,
                latency_p95_ms: None,
                jitter_ms: None,
                download_mbps: None,
                download_bytes: 0,
                upload_mbps: None,
                upload_bytes: 0,
                score: -9999.0,
                error: Some(e.to_string()),
                tested_at,
            };
        }
    };

    // 1. Cloudflare trace
    let trace = match client
        .get("https://www.cloudflare.com/cdn-cgi/trace")
        .send()
        .await
    {
        Ok(resp) => match resp.text().await {
            Ok(body) => Some(parse_cloudflare_trace(&body)),
            Err(e) => {
                return SpeedTestResult {
                    proxy_url: proxy_url.map(String::from),
                    trace: None,
                    latency_min_ms: None,
                    latency_median_ms: None,
                    latency_p95_ms: None,
                    jitter_ms: None,
                    download_mbps: None,
                    download_bytes: 0,
                    upload_mbps: None,
                    upload_bytes: 0,
                    score: -9999.0,
                    error: Some(format!("trace body error: {e}")),
                    tested_at,
                };
            }
        },
        Err(e) => {
            return SpeedTestResult {
                proxy_url: proxy_url.map(String::from),
                trace: None,
                latency_min_ms: None,
                latency_median_ms: None,
                latency_p95_ms: None,
                jitter_ms: None,
                download_mbps: None,
                download_bytes: 0,
                upload_mbps: None,
                upload_bytes: 0,
                score: -9999.0,
                error: Some(format!("trace failed: {e}")),
                tested_at,
            };
        }
    };

    // 2. Latency / jitter probes
    let mut rtts = Vec::new();
    for _ in 0..latency_samples.clamp(1, 10) {
        if cancel.is_cancelled() {
            break;
        }
        let t0 = Instant::now();
        if let Ok(resp) = client
            .get("https://cp.cloudflare.com/generate_204")
            .send()
            .await
        {
            if resp.status().is_success() || resp.status().as_u16() == 204 {
                rtts.push(t0.elapsed().as_secs_f64() * 1000.0);
            }
        }
    }
    let (latency_min_ms, latency_median_ms, latency_p95_ms, jitter_ms) = if !rtts.is_empty() {
        let mut sorted = rtts.clone();
        sorted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        let min = sorted[0];
        let med = sorted[sorted.len() / 2];
        let p95_idx = ((sorted.len() as f64) * 0.95).ceil() as usize;
        let p95 = sorted[p95_idx.saturating_sub(1).min(sorted.len() - 1)];
        let jitter = if rtts.len() > 1 {
            let mut sum = 0.0;
            for w in rtts.windows(2) {
                sum += (w[1] - w[0]).abs();
            }
            sum / (rtts.len() - 1) as f64
        } else {
            0.0
        };
        (Some(min), Some(med), Some(p95), Some(jitter))
    } else {
        (None, None, None, None)
    };

    // 3. Download throughput
    let mut download_bytes = 0u64;
    let mut download_mbps = None;
    if download_mb > 0 && !cancel.is_cancelled() {
        let bytes_req = (download_mb as u64) * 1_000_000;
        let url = format!("https://speed.cloudflare.com/__down?bytes={bytes_req}");
        let start = Instant::now();
        if let Ok(resp) = client.get(&url).send().await {
            if resp.status().is_success() {
                let mut stream = resp.bytes_stream();
                while let Some(chunk) = stream.next().await {
                    if cancel.is_cancelled() {
                        break;
                    }
                    match chunk {
                        Ok(b) => download_bytes += b.len() as u64,
                        Err(_) => break,
                    }
                }
                let elapsed = start.elapsed().as_secs_f64();
                if elapsed > 0.05 && download_bytes > 0 {
                    download_mbps = Some((download_bytes as f64 * 8.0) / (elapsed * 1_000_000.0));
                }
            }
        }
    }

    // 4. Upload throughput
    let mut upload_bytes = 0u64;
    let mut upload_mbps = None;
    if upload_mb > 0 && !cancel.is_cancelled() {
        let bytes_req = upload_mb.clamp(1, 20) * 1_000_000;
        let payload = vec![0x5au8; bytes_req];
        let start = Instant::now();
        if let Ok(resp) = client
            .post("https://speed.cloudflare.com/__up")
            .body(payload)
            .send()
            .await
        {
            if resp.status().is_success() {
                let elapsed = start.elapsed().as_secs_f64();
                upload_bytes = bytes_req as u64;
                if elapsed > 0.05 {
                    upload_mbps = Some((upload_bytes as f64 * 8.0) / (elapsed * 1_000_000.0));
                }
            }
        }
    }

    let score = compute_score(download_mbps, upload_mbps, latency_median_ms, jitter_ms);

    SpeedTestResult {
        proxy_url: proxy_url.map(String::from),
        trace,
        latency_min_ms,
        latency_median_ms,
        latency_p95_ms,
        jitter_ms,
        download_mbps,
        download_bytes,
        upload_mbps,
        upload_bytes,
        score,
        error: None,
        tested_at,
    }
}

/// Benchmarks multiple profiles by launching each temporarily on an isolated local port
/// (leaving the user's primary tunnel untouched), running a speed test, and ranking winners.
pub async fn race_profiles<F>(
    aether_binary: &Path,
    profiles: Vec<AetherProfile>,
    download_mb: usize,
    upload_mb: usize,
    connect_timeout_secs: u64,
    cancel: CancellationToken,
    on_result: F,
) -> Vec<ProfileRaceEntry>
where
    F: Fn(&ProfileRaceEntry) + Send + Sync,
{
    let mut results = Vec::new();
    let base_port = 1890u16;

    for (idx, profile) in profiles.into_iter().enumerate() {
        if cancel.is_cancelled() {
            break;
        }
        let port = base_port + (idx as u16 % 40);
        let bind = format!("127.0.0.1:{port}");
        let proxy_url = format!("socks5h://{bind}");
        let engine = AetherEngine::new();
        let t0 = Instant::now();

        let started = engine
            .start(aether_binary, &profile, Some(&bind), |_| {})
            .await;

        let entry = match started {
            Ok(()) => {
                // Wait until validated/connected or timeout
                let deadline = Instant::now() + Duration::from_secs(connect_timeout_secs.max(15));
                let mut ready = false;
                while Instant::now() < deadline && !cancel.is_cancelled() {
                    let st = engine.status().state;
                    if st == EngineState::Connected {
                        ready = true;
                        break;
                    }
                    if st == EngineState::Error || st == EngineState::Stopped {
                        break;
                    }
                    tokio::time::sleep(Duration::from_millis(300)).await;
                }

                let connect_ms = if ready {
                    Some(t0.elapsed().as_millis() as u64)
                } else {
                    None
                };

                let st = if ready {
                    run_speedtest(Some(&proxy_url), download_mb, upload_mb, 4, cancel.clone()).await
                } else {
                    SpeedTestResult {
                        proxy_url: Some(proxy_url),
                        trace: None,
                        latency_min_ms: None,
                        latency_median_ms: None,
                        latency_p95_ms: None,
                        jitter_ms: None,
                        download_mbps: None,
                        download_bytes: 0,
                        upload_mbps: None,
                        upload_bytes: 0,
                        score: -9999.0,
                        error: Some("tunnel did not connect before timeout".to_string()),
                        tested_at: chrono::Utc::now().to_rfc3339(),
                    }
                };
                let ok = st.error.is_none();
                ProfileRaceEntry {
                    profile_id: profile.id.clone(),
                    remarks: profile.remarks.clone(),
                    protocol: profile.protocol.as_str().to_string(),
                    transport: match profile.transport {
                        crate::config::MasqueTransport::H3 => "h3".to_string(),
                        crate::config::MasqueTransport::H2 => "h2".to_string(),
                    },
                    sni: profile.tls.masque_sni.clone(),
                    connect_ms,
                    speedtest: st,
                    ok,
                }
            }
            Err(e) => ProfileRaceEntry {
                profile_id: profile.id.clone(),
                remarks: profile.remarks.clone(),
                protocol: profile.protocol.as_str().to_string(),
                transport: match profile.transport {
                    crate::config::MasqueTransport::H3 => "h3".to_string(),
                    crate::config::MasqueTransport::H2 => "h2".to_string(),
                },
                sni: profile.tls.masque_sni.clone(),
                connect_ms: None,
                speedtest: SpeedTestResult {
                    proxy_url: Some(proxy_url),
                    trace: None,
                    latency_min_ms: None,
                    latency_median_ms: None,
                    latency_p95_ms: None,
                    jitter_ms: None,
                    download_mbps: None,
                    download_bytes: 0,
                    upload_mbps: None,
                    upload_bytes: 0,
                    score: -9999.0,
                    error: Some(e.to_string()),
                    tested_at: chrono::Utc::now().to_rfc3339(),
                },
                ok: false,
            },
        };

        let _ = engine.stop().await;
        on_result(&entry);
        results.push(entry);
    }

    results.sort_by(|a, b| {
        b.speedtest
            .score
            .partial_cmp(&a.speedtest.score)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    results
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_cloudflare_trace_output() {
        let sample = "fl=1053f98\nip=104.28.192.60\ncolo=LHR\nhttp=http/2\nloc=GB\ntls=TLSv1.3\nwarp=on\n";
        let info = parse_cloudflare_trace(sample);
        assert_eq!(info.ip.as_deref(), Some("104.28.192.60"));
        assert_eq!(info.colo.as_deref(), Some("LHR"));
        assert_eq!(info.loc.as_deref(), Some("GB"));
        assert_eq!(info.warp.as_deref(), Some("on"));
        assert_eq!(info.http.as_deref(), Some("http/2"));
    }

    #[test]
    fn score_rewards_throughput_and_penalizes_latency() {
        let fast = compute_score(Some(100.0), Some(30.0), Some(40.0), Some(5.0));
        let slow = compute_score(Some(10.0), Some(2.0), Some(250.0), Some(40.0));
        assert!(fast > slow);
    }
}
