use base64::Engine;
use dioxus::prelude::*;
use std::sync::OnceLock;

const LOGO_PNG: &[u8] = include_bytes!("../../assets/mark.png");

fn logo_data_uri() -> &'static str {
    static URI: OnceLock<String> = OnceLock::new();
    URI.get_or_init(|| {
        let encoded = base64::engine::general_purpose::STANDARD.encode(LOGO_PNG);
        format!("data:image/png;base64,{encoded}")
    })
}

/// Official WeePeeN app icon/logo rendered crisp inside the UI.
#[component]
pub fn WeePeeNLogo(#[props(default = 28)] size: u32) -> Element {
    let px = format!("{size}px");
    rsx! {
        img {
            src: "{logo_data_uri()}",
            alt: "WeePeeN",
            class: "rounded-lg shadow-sm object-cover shrink-0",
            style: "width: {px}; height: {px};",
        }
    }
}

/// Crisp circular vector country flags matching the sleek reference VPN UI.
#[component]
pub fn CircularFlag(
    #[props(into)] code: String,
    #[props(default = 36)] size: u32,
) -> Element {
    let norm = code.trim().to_ascii_uppercase();
    let px = format!("{size}px");

    rsx! {
        div {
            class: "shrink-0 rounded-full overflow-hidden border border-white/25 shadow-sm flex items-center justify-center",
            style: "width: {px}; height: {px};",
            svg {
                width: "{px}",
                height: "{px}",
                view_box: "0 0 36 36",
                match norm.as_str() {
                    "IR" => rsx! {
                        rect { x: "0", y: "0", width: "36", height: "12", fill: "#239f40" }
                        rect { x: "0", y: "12", width: "36", height: "12", fill: "#ffffff" }
                        rect { x: "0", y: "24", width: "36", height: "12", fill: "#da0000" }
                        circle { cx: "18", cy: "18", r: "3.2", fill: "none", stroke: "#da0000", stroke_width: "1.6" }
                        line { x1: "18", y1: "14.2", x2: "18", y2: "21.8", stroke: "#da0000", stroke_width: "1.5" }
                    },
                    "NL" => rsx! {
                        rect { x: "0", y: "0", width: "36", height: "12", fill: "#ae1c28" }
                        rect { x: "0", y: "12", width: "36", height: "12", fill: "#ffffff" }
                        rect { x: "0", y: "24", width: "36", height: "12", fill: "#21468b" }
                    },
                    "FR" => rsx! {
                        rect { x: "0", y: "0", width: "12", height: "36", fill: "#0055a4" }
                        rect { x: "12", y: "0", width: "12", height: "36", fill: "#ffffff" }
                        rect { x: "24", y: "0", width: "12", height: "36", fill: "#ef4135" }
                    },
                    "DE" => rsx! {
                        rect { x: "0", y: "0", width: "36", height: "12", fill: "#111827" }
                        rect { x: "0", y: "12", width: "36", height: "12", fill: "#dd0000" }
                        rect { x: "0", y: "24", width: "36", height: "12", fill: "#ffce00" }
                    },
                    "IT" => rsx! {
                        rect { x: "0", y: "0", width: "12", height: "36", fill: "#009246" }
                        rect { x: "12", y: "0", width: "12", height: "36", fill: "#ffffff" }
                        rect { x: "24", y: "0", width: "12", height: "36", fill: "#ce2b37" }
                    },
                    "ES" => rsx! {
                        rect { x: "0", y: "0", width: "36", height: "9", fill: "#c60b1e" }
                        rect { x: "0", y: "9", width: "36", height: "18", fill: "#ffc400" }
                        rect { x: "0", y: "27", width: "36", height: "9", fill: "#c60b1e" }
                    },
                    "US" => rsx! {
                        rect { x: "0", y: "0", width: "36", height: "36", fill: "#ffffff" }
                        for y in [0, 5, 10, 15, 20, 25, 30, 34] {
                            rect { x: "0", y: "{y}", width: "36", height: "2.6", fill: "#b22234" }
                        }
                        rect { x: "0", y: "0", width: "18", height: "19", fill: "#3c3b6e" }
                        for (cx, cy) in [(4.0_f32,4.0_f32),(9.0,4.0),(14.0,4.0),(6.5,8.0),(11.5,8.0),(4.0,12.0),(9.0,12.0),(14.0,12.0),(6.5,16.0),(11.5,16.0)] {
                            circle { cx: "{cx}", cy: "{cy}", r: "1", fill: "#ffffff" }
                        }
                    },
                    "GB" => rsx! {
                        rect { x: "0", y: "0", width: "36", height: "36", fill: "#012169" }
                        path { d: "M0 0 L36 36 M36 0 L0 36", stroke: "#ffffff", stroke_width: "6.5" }
                        path { d: "M0 0 L36 36 M36 0 L0 36", stroke: "#c8102e", stroke_width: "3" }
                        path { d: "M18 0 V36 M0 18 H36", stroke: "#ffffff", stroke_width: "9" }
                        path { d: "M18 0 V36 M0 18 H36", stroke: "#c8102e", stroke_width: "5" }
                    },
                    "GR" => rsx! {
                        rect { x: "0", y: "0", width: "36", height: "36", fill: "#ffffff" }
                        for y in [0, 8, 16, 24, 32] {
                            rect { x: "0", y: "{y}", width: "36", height: "4", fill: "#0d5eaf" }
                        }
                        rect { x: "0", y: "0", width: "16", height: "16", fill: "#0d5eaf" }
                        rect { x: "6.5", y: "0", width: "3", height: "16", fill: "#ffffff" }
                        rect { x: "0", y: "6.5", width: "16", height: "3", fill: "#ffffff" }
                    },
                    "FI" => rsx! {
                        rect { x: "0", y: "0", width: "36", height: "36", fill: "#ffffff" }
                        rect { x: "11", y: "0", width: "7", height: "36", fill: "#003580" }
                        rect { x: "0", y: "14.5", width: "36", height: "7", fill: "#003580" }
                    },
                    "SE" => rsx! {
                        rect { x: "0", y: "0", width: "36", height: "36", fill: "#006aa7" }
                        rect { x: "11", y: "0", width: "6.5", height: "36", fill: "#fecc02" }
                        rect { x: "0", y: "14.5", width: "36", height: "6.5", fill: "#fecc02" }
                    },
                    "CH" => rsx! {
                        rect { x: "0", y: "0", width: "36", height: "36", fill: "#d52b1e" }
                        rect { x: "14.5", y: "8", width: "7", height: "20", rx: "1", fill: "#ffffff" }
                        rect { x: "8", y: "14.5", width: "20", height: "7", rx: "1", fill: "#ffffff" }
                    },
                    "JP" => rsx! {
                        rect { x: "0", y: "0", width: "36", height: "36", fill: "#ffffff" }
                        circle { cx: "18", cy: "18", r: "8.5", fill: "#bc002d" }
                    },
                    "SG" => rsx! {
                        rect { x: "0", y: "0", width: "36", height: "18", fill: "#ef3340" }
                        rect { x: "0", y: "18", width: "36", height: "18", fill: "#ffffff" }
                        circle { cx: "12.5", cy: "9.5", r: "4.6", fill: "#ffffff" }
                        circle { cx: "14.3", cy: "9.5", r: "4.1", fill: "#ef3340" }
                        circle { cx: "16.5", cy: "7.5", r: "0.9", fill: "#ffffff" }
                        circle { cx: "18.8", cy: "9.2", r: "0.9", fill: "#ffffff" }
                        circle { cx: "16.5", cy: "11.5", r: "0.9", fill: "#ffffff" }
                    },
                    "CA" => rsx! {
                        rect { x: "0", y: "0", width: "9.5", height: "36", fill: "#ff0000" }
                        rect { x: "9.5", y: "0", width: "17", height: "36", fill: "#ffffff" }
                        rect { x: "26.5", y: "0", width: "9.5", height: "36", fill: "#ff0000" }
                        path { d: "M18 10 L19.8 14.5 L23 13.5 L21.2 17.5 L23.5 19 L19.2 19.6 L19.2 24 L16.8 24 L16.8 19.6 L12.5 19 L14.8 17.5 L13 13.5 L16.2 14.5 Z", fill: "#ff0000" }
                    },
                    _ => rsx! {
                        rect { x: "0", y: "0", width: "36", height: "36", fill: "#4e8cf5" }
                        circle { cx: "18", cy: "18", r: "9.5", stroke: "#ffffff", stroke_width: "1.6", fill: "none" }
                        ellipse { cx: "18", cy: "18", rx: "4.5", ry: "9.5", stroke: "#ffffff", stroke_width: "1.3", fill: "none" }
                        line { x1: "8.5", y1: "18", x2: "27.5", y2: "18", stroke: "#ffffff", stroke_width: "1.3" }
                    },
                }
            }
        }
    }
}

#[component]
pub fn WorldGlobeBackdrop(#[props(into)] country_code: String, connected: bool) -> Element {
    let color = if connected { "#59ffd0" } else { "#7adfff" };
    let land = use_memo(use_reactive((&country_code,), |(code,)| {
        let (lat, lon) = coordinates(&code);
        hemisphere(lat, lon)
    }));
    rsx! {
        div { class: "earth", aria_hidden: "true",
            svg { view_box: "0 0 430 280", preserve_aspect_ratio: "xMidYMin slice",
                circle { class:"rim", cx:"215", cy:"245", r:"222", fill:"#0b2450", stroke:"#69d9ff", stroke_width:"1.6" }
                circle { cx:"215", cy:"245", r:"217", fill:"#091b39", stroke:"#265184" }
                path { d:"M0 220Q215 35 430 220 M0 162Q215 0 430 162 M215 23Q50 65 64 280 M215 23Q380 65 366 280 M215 23V280", fill:"none", stroke:"#4078ab", opacity:"0.3" }
                for (band, dots) in land.read().iter().enumerate() {
                    path { d: dots.clone(), stroke:"#7dcfff", stroke_width:"2.5", stroke_linecap:"round", opacity: "{0.94 - band as f64 * 0.075}" }
                }
                if country_code != "AUTO" {
                    circle { class:"beacon", cx:"215", cy:"108", r:"16", stroke:color, fill:"none" }
                    circle { cx:"215", cy:"108", r:"8", fill:color, stroke:"#082445", stroke_width:"3" }
                    circle { cx:"215", cy:"108", r:"2.5", fill:"white" }
                }
            }
        }
    }
}

// Inverse orthographic projection. Keep the target 38 degrees above the
// camera axis so the destination stays visible above the location picker.
fn hemisphere(lat: f64, lon: f64) -> Vec<String> {
    use std::fmt::Write;
    const LAND: &[u8; 32400] = include_bytes!("../../assets/earth.bits");
    let (s,c) = (lat - 38.0).to_radians().sin_cos();
    // Bound each SVG attribute even when the visible hemisphere is mostly land.
    let mut dots = vec![String::new(); 9];
    for y in (28..280).step_by(4) {
        for x in (1..430).step_by(4) {
            let u = (x as f64 - 215.0) / 222.0;
            let v = (245.0 - y as f64) / 222.0;
            let z = 1.0 - u*u - v*v;
            if z <= 0.04 { continue; }
            let z = z.sqrt();
            let phi = (v*c + z*s).clamp(-1.0,1.0).asin().to_degrees();
            let lambda = lon + u.atan2(z*c - v*s).to_degrees();
            let col = ((lambda + 180.0).rem_euclid(360.0)*2.0) as usize;
            let row = (((90.0-phi)*2.0) as usize).min(359);
            if LAND[row*90 + col/8] & (128 >> (col%8)) != 0 {
                write!(dots[y / 32], "M{x} {y}h0.1").unwrap();
            }
        }
    }
    dots
}

/// Real-time animated RX/TX waveform sparkline driven by live `sing-box` throughput samples.
#[component]
pub fn LiveTrafficWave(
    samples: Vec<(u64, u64)>,
    active: bool,
    #[props(default = 28)] height: u32,
) -> Element {
    let max_val = samples
        .iter()
        .map(|(rx, tx)| (*rx).max(*tx))
        .max()
        .unwrap_or(1)
        .max(1024);

    let count = samples.len().max(1);
    let step = 180.0 / (count as f64);

    rsx! {
        svg {
            class: "w-full overflow-visible",
            height: "{height}",
            view_box: "0 0 180 30",
            preserve_aspect_ratio: "none",
            for (idx, &(rx, tx)) in samples.iter().enumerate() {
                {
                    let total = rx.saturating_add(tx);
                    let ratio = if active && total > 0 {
                        ((total as f64 / max_val as f64).sqrt()).clamp(0.14, 1.0)
                    } else if active {
                        0.12
                    } else {
                        0.08
                    };
                    let bar_h = ratio * 26.0;
                    let y = 28.0 - bar_h;
                    let x = idx as f64 * step + 1.0;
                    let w = (step - 2.2).max(2.0);
                    let fill = if !active {
                        "rgba(148,163,184,0.22)"
                    } else if rx >= tx {
                        "#34d399"
                    } else {
                        "#818cf8"
                    };
                    let op = if active { 0.45 + ratio * 0.55 } else { 0.35 };
                    rsx! {
                        rect {
                            x: "{x:.1}",
                            y: "{y:.1}",
                            width: "{w:.1}",
                            height: "{bar_h:.1}",
                            rx: "1.5",
                            fill: "{fill}",
                            fill_opacity: "{op:.2}",
                        }
                    }
                }
            }
        }
    }
}

/// Radial SVG Speedometer Gauge for the Speed Test view (pure lowercase SVG).
#[component]
pub fn SpeedometerGauge(
    mbps: f64,
    running: bool,
    #[props(into)] label: String,
) -> Element {
    let clamped = mbps.clamp(0.0, 100.0);
    let arc_len = 251.2_f64; // half-ish 240-deg arc approximation on r=60
    let filled = (clamped / 100.0) * arc_len;
    let dash_offset = arc_len - filled;
    let accent = if running {
        "#38bdf8"
    } else if mbps >= 10.0 {
        "#4ade80"
    } else if mbps > 0.0 {
        "#818cf8"
    } else {
        "rgba(148,163,184,0.35)"
    };

    rsx! {
        div { class: "relative flex items-center justify-center w-48 h-40 mx-auto",
            svg {
                class: "w-48 h-40",
                view_box: "0 0 180 145",
                fill: "none",
                // Background track arc (240 degrees)
                path {
                    d: "M 32 122 A 64 64 0 1 1 148 122",
                    stroke: "rgba(255,255,255,0.1)",
                    stroke_width: "12",
                    stroke_linecap: "round",
                }
                // Active glowing arc
                path {
                    d: "M 32 122 A 64 64 0 1 1 148 122",
                    stroke: "{accent}",
                    stroke_width: "12",
                    stroke_linecap: "round",
                    stroke_dasharray: "{arc_len:.1}",
                    stroke_dashoffset: "{dash_offset:.1}",
                    style: "transition: stroke-dashoffset 0.55s ease;",
                }
                // Subtle tick marks
                for deg in [-120i32, -80, -40, 0, 40, 80, 120] {
                    {
                        let rad = (deg as f64 - 90.0).to_radians();
                        let x1 = 90.0 + rad.cos() * 48.0;
                        let y1 = 80.0 + rad.sin() * 48.0;
                        let x2 = 90.0 + rad.cos() * 53.0;
                        let y2 = 80.0 + rad.sin() * 53.0;
                        rsx! {
                            line {
                                x1: "{x1:.1}",
                                y1: "{y1:.1}",
                                x2: "{x2:.1}",
                                y2: "{y2:.1}",
                                stroke: "rgba(255,255,255,0.28)",
                                stroke_width: "1.6",
                                stroke_linecap: "round",
                            }
                        }
                    }
                }
            }
            div { class: "absolute inset-0 flex flex-col items-center justify-center pt-4",
                div { class: format!("text-[30px] font-bold tabular-nums leading-none {}", if running { "text-sky-300 animate-pulse" } else { "text-white" }),
                    if running && mbps <= 0.01 {
                        "…"
                    } else {
                        "{mbps:.1}"
                    }
                }
                div { class: "text-[11px] font-semibold uppercase tracking-widest text-white/55 mt-1", "Mbps" }
                div { class: "text-[10px] text-white/45 mt-1", "{label}" }
            }
        }
    }
}

/// Green 4-bar mobile-style signal strength icon.
#[component]
pub fn SignalBars(#[props(default = true)] active: bool) -> Element {
    let c = if active {
        "#4ade80"
    } else {
        "rgba(148,163,184,0.45)"
    };
    rsx! {
        svg { width: "16", height: "13", view_box: "0 0 16 13", fill: "none", class: "shrink-0",
            rect { x: "0", y: "9", width: "2.6", height: "4", rx: "1", fill: "{c}" }
            rect { x: "4.2", y: "6.5", width: "2.6", height: "6.5", rx: "1", fill: "{c}" }
            rect { x: "8.4", y: "3.5", width: "2.6", height: "9.5", rx: "1", fill: "{c}" }
            rect { x: "12.6", y: "0.5", width: "2.6", height: "12.5", rx: "1", fill: if active { "#22c55e" } else { "rgba(148,163,184,0.28)" } }
        }
    }
}

#[test]
fn globe_paths_fit_the_desktop_renderer() {
    for country in aether_core::countries::COUNTRIES {
        let (lat, lon) = coordinates(country.code);
        let bands = hemisphere(lat, lon);
        assert!(bands.iter().any(|b| !b.is_empty()));
        assert!(bands.iter().all(|b| b.len() < 16384));
    }
}

fn coordinates(code: &str) -> (f64, f64) {
    match code {
        "US" => (39.0,-98.0), "CA" => (56.0,-106.0),
        "GB" => (53.0,-2.0), "NL" => (52.0,5.0),
        "FR" => (46.5,2.0), "DE" => (51.0,10.0),
        "CH" => (47.0,8.0), "ES" => (40.0,-4.0),
        "IT" => (42.0,12.0), "GR" => (39.0,22.0),
        "SE" => (62.0,16.0), "FI" => (64.0,26.0),
        "SG" => (1.35,103.8), "JP" => (36.0,138.0),
        _ => (48.0,15.0),
    }
}
