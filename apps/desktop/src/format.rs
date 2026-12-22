pub fn format_bytes(bytes: u64) -> String {
    const KB: f64 = 1024.0;
    const MB: f64 = KB * 1024.0;
    const GB: f64 = MB * 1024.0;
    let b = bytes as f64;
    if b >= GB {
        format!("{:.1} gb", b / GB)
    } else if b >= MB {
        format!("{:.1} mb", b / MB)
    } else if b >= KB {
        format!("{:.1} kb", b / KB)
    } else {
        format!("{bytes} b")
    }
}

pub fn format_rate(bytes_per_sec: u64) -> String {
    let mbps = (bytes_per_sec as f64 * 8.0) / 1_000_000.0;
    if mbps >= 1.0 {
        format!("{mbps:.1}mbps")
    } else {
        let kbps = (bytes_per_sec as f64 * 8.0) / 1_000.0;
        format!("{kbps:.0}kbps")
    }
}

pub fn format_uptime_hms(secs: u64) -> String {
    let h = secs / 3600;
    let m = (secs % 3600) / 60;
    let s = secs % 60;
    format!("{h:02}:{m:02}:{s:02}")
}

pub fn fmt_opt_f64(v: Option<f64>, suffix: &str) -> String {
    v.map(|x| format!("{x:.0}{suffix}"))
        .unwrap_or_else(|| "—".to_string())
}
