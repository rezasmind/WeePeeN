use dioxus::prelude::*;

/// Bespoke animated landmark & skyline SVG illustrations for every supported country.
/// Uses pure CSS gradients + standard lowercase SVG primitives so 100% of graphics render
/// crisply and vibrantly inside macOS WKWebView (zero camelCase `<linearGradient>` issues!).
#[component]
pub fn CountryArtwork(
    #[props(into)] code: String,
    #[props(into, optional)] class: Option<String>,
) -> Element {
    let cls = class.unwrap_or_else(|| "w-full h-full".to_string());
    let norm = code.trim().to_ascii_uppercase();
    let bg_grad = country_gradient(&norm);

    rsx! {
        div {
            class: "relative overflow-hidden {cls}",
            style: "{bg_grad}",
            svg {
                class: "w-full h-full",
                view_box: "0 0 240 130",
                preserve_aspect_ratio: "xMidYMid slice",
                fill: "none",
                match norm.as_str() {
                    "US" => rsx! {
                        // United States: Golden Gate Bridge + warm dusk glow + bay waves
                        circle { class: "anim-twinkle", cx: "34", cy: "22", r: "2", fill: "#fef08a" }
                        circle { class: "anim-twinkle-delay", cx: "72", cy: "16", r: "1.6", fill: "#ffffff" }
                        circle { class: "anim-twinkle", cx: "198", cy: "20", r: "2.2", fill: "#bae6fd" }
                        circle { class: "anim-twinkle-delay", cx: "160", cy: "26", r: "1.5", fill: "#ffffff" }
                        circle { class: "anim-breathe", cx: "120", cy: "56", r: "28", fill: "#fb7185", fill_opacity: "0.24" }
                        circle { cx: "120", cy: "56", r: "14", fill: "#fda4af", fill_opacity: "0.52" }
                        rect { x: "54", y: "32", width: "9", height: "74", rx: "2", fill: "#f43f5e", fill_opacity: "0.9" }
                        rect { x: "177", y: "32", width: "9", height: "74", rx: "2", fill: "#f43f5e", fill_opacity: "0.9" }
                        line { x1: "54", y1: "50", x2: "63", y2: "50", stroke: "#fecdd3", stroke_width: "2" }
                        line { x1: "177", y1: "50", x2: "186", y2: "50", stroke: "#fecdd3", stroke_width: "2" }
                        path { d: "M6 88 Q32 86 58 36 Q120 98 182 36 Q208 86 234 88", stroke: "#fecdd3", stroke_width: "2.4", fill: "none" }
                        line { x1: "6", y1: "88", x2: "234", y2: "88", stroke: "#fda4af", stroke_width: "3.2" }
                        path { class: "anim-wave", d: "M0 108 Q30 101 60 108 T120 108 T180 108 T240 108 T300 108", stroke: "#93c5fd", stroke_width: "2", stroke_opacity: "0.62", fill: "none" }
                        path { class: "anim-wave", d: "M-12 119 Q24 113 60 119 T132 119 T204 119 T276 119", stroke: "#ffffff", stroke_width: "1.4", stroke_opacity: "0.35", fill: "none" }
                    },
                    "GB" => rsx! {
                        // United Kingdom: Big Ben + rotating London Eye + Thames ripples
                        circle { class: "anim-twinkle", cx: "36", cy: "22", r: "1.8", fill: "#e0e7ff" }
                        circle { class: "anim-twinkle-delay", cx: "208", cy: "24", r: "2", fill: "#fbcfe8" }
                        g { class: "anim-spin-slow",
                            circle { cx: "164", cy: "62", r: "34", stroke: "#f9a8d4", stroke_width: "2.6", stroke_opacity: "0.88" }
                            circle { cx: "164", cy: "62", r: "23", stroke: "#93c5fd", stroke_width: "1.3", stroke_dasharray: "4 4", stroke_opacity: "0.75" }
                            line { x1: "164", y1: "28", x2: "164", y2: "96", stroke: "#ffffff", stroke_opacity: "0.42", stroke_width: "1.2" }
                            line { x1: "130", y1: "62", x2: "198", y2: "62", stroke: "#ffffff", stroke_opacity: "0.42", stroke_width: "1.2" }
                            line { x1: "140", y1: "38", x2: "188", y2: "86", stroke: "#ffffff", stroke_opacity: "0.35", stroke_width: "1.2" }
                            line { x1: "188", y1: "38", x2: "140", y2: "86", stroke: "#ffffff", stroke_opacity: "0.35", stroke_width: "1.2" }
                        }
                        path { d: "M164 62 L144 108 M164 62 L184 108", stroke: "#e2e8f0", stroke_width: "2.6", stroke_opacity: "0.75" }
                        path { d: "M60 110 L60 44 L74 18 L88 44 L88 110 Z", fill: "#e0e7ff", fill_opacity: "0.88" }
                        circle { class: "anim-twinkle", cx: "74", cy: "54", r: "7", fill: "#fde047" }
                        line { x1: "74", y1: "54", x2: "74", y2: "49.5", stroke: "#1e293b", stroke_width: "1.6" }
                        line { x1: "74", y1: "54", x2: "78.5", y2: "54", stroke: "#1e293b", stroke_width: "1.6" }
                        path { class: "anim-wave", d: "M0 113 Q40 106 80 113 T160 113 T240 113 T320 113", stroke: "#93c5fd", stroke_width: "2", stroke_opacity: "0.55", fill: "none" }
                    },
                    "FR" => rsx! {
                        // France: Eiffel Tower with champagne twinkling beacons
                        path { class: "anim-twinkle", d: "M120 16 L225 2 L225 36 Z", fill: "#fef08a", fill_opacity: "0.22" }
                        path { class: "anim-twinkle-delay", d: "M120 16 L15 2 L15 36 Z", fill: "#fef08a", fill_opacity: "0.18" }
                        circle { class: "anim-breathe", cx: "120", cy: "62", r: "34", fill: "#fbbf24", fill_opacity: "0.16" }
                        path { d: "M120 14 L125 44 L134 76 L156 116 L136 116 Q120 90 104 116 L84 116 L106 76 L115 44 Z", fill: "#fde68a", fill_opacity: "0.92" }
                        line { x1: "104", y1: "74", x2: "136", y2: "74", stroke: "#f59e0b", stroke_width: "3.2" }
                        line { x1: "111", y1: "47", x2: "129", y2: "47", stroke: "#f59e0b", stroke_width: "2.5" }
                        circle { class: "anim-twinkle", cx: "120", cy: "14", r: "3.8", fill: "#ffffff" }
                        circle { class: "anim-twinkle-delay", cx: "46", cy: "38", r: "2", fill: "#e0e7ff" }
                        circle { class: "anim-twinkle", cx: "194", cy: "44", r: "2.2", fill: "#fbcfe8" }
                    },
                    "GR" => rsx! {
                        // Greece: Parthenon Temple + Aegean golden sun + sea waves
                        circle { class: "anim-breathe", cx: "192", cy: "34", r: "22", fill: "#fde047", fill_opacity: "0.26" }
                        circle { cx: "192", cy: "34", r: "11", fill: "#fef08a", fill_opacity: "0.85" }
                        polygon { points: "46,48 120,24 194,48", fill: "#f8fafc", fill_opacity: "0.94" }
                        rect { x: "52", y: "48", width: "136", height: "6", fill: "#e0f2fe" }
                        for x in [62, 82, 102, 122, 142, 162] {
                            rect { x: "{x}", y: "54", width: "8", height: "42", rx: "1", fill: "#f8fafc", fill_opacity: "0.88" }
                        }
                        rect { x: "48", y: "96", width: "144", height: "7", rx: "1.5", fill: "#bae6fd" }
                        path { class: "anim-wave", d: "M0 113 Q28 106 56 113 T112 113 T168 113 T224 113 T280 113", stroke: "#7dd3fc", stroke_width: "2.4", stroke_opacity: "0.75", fill: "none" }
                    },
                    "NL" => rsx! {
                        // Netherlands: Spinning Dutch Windmill + tulip horizon
                        circle { class: "anim-breathe", cx: "56", cy: "36", r: "18", fill: "#fb923c", fill_opacity: "0.3" }
                        circle { cx: "56", cy: "36", r: "9", fill: "#fed7aa", fill_opacity: "0.85" }
                        path { d: "M108 112 L116 48 L142 48 L150 112 Z", fill: "#e2e8f0", fill_opacity: "0.9" }
                        path { d: "M114 48 Q129 34 144 48 Z", fill: "#f97316", fill_opacity: "0.9" }
                        g { class: "anim-spin-slow",
                            line { x1: "129", y1: "14", x2: "129", y2: "86", stroke: "#ffffff", stroke_width: "3.2", stroke_linecap: "round" }
                            line { x1: "93", y1: "50", x2: "165", y2: "50", stroke: "#ffffff", stroke_width: "3.2", stroke_linecap: "round" }
                            rect { x: "129", y: "16", width: "8", height: "24", fill: "#93c5fd", fill_opacity: "0.6" }
                            rect { x: "121", y: "60", width: "8", height: "24", fill: "#93c5fd", fill_opacity: "0.6" }
                            rect { x: "140", y: "50", width: "24", height: "8", fill: "#93c5fd", fill_opacity: "0.6" }
                            rect { x: "94", y: "42", width: "24", height: "8", fill: "#93c5fd", fill_opacity: "0.6" }
                        }
                        circle { cx: "129", cy: "50", r: "4", fill: "#fb923c" }
                        path { class: "anim-wave", d: "M0 116 Q32 110 64 116 T128 116 T192 116 T256 116", stroke: "#60a5fa", stroke_width: "2.2", stroke_opacity: "0.65", fill: "none" }
                    },
                    "DE" => rsx! {
                        // Germany: Brandenburg Gate + golden night glow
                        circle { class: "anim-breathe", cx: "120", cy: "36", r: "28", fill: "#fbbf24", fill_opacity: "0.22" }
                        rect { x: "42", y: "42", width: "156", height: "12", rx: "2", fill: "#fde68a", fill_opacity: "0.9" }
                        rect { x: "94", y: "28", width: "52", height: "14", rx: "2", fill: "#fbbf24", fill_opacity: "0.92" }
                        for x in [52, 76, 100, 128, 152, 176] {
                            rect { x: "{x}", y: "54", width: "10", height: "54", rx: "1", fill: "#f8fafc", fill_opacity: "0.86" }
                        }
                        rect { x: "32", y: "108", width: "176", height: "6", rx: "2", fill: "#fbbf24", fill_opacity: "0.7" }
                        circle { class: "anim-twinkle", cx: "32", cy: "24", r: "2", fill: "#fef08a" }
                        circle { class: "anim-twinkle-delay", cx: "208", cy: "28", r: "2", fill: "#fde047" }
                    },
                    "FI" => rsx! {
                        // Finland: Glowing Aurora Borealis + snowy pine forest
                        path { class: "anim-wave", d: "M-10 42 Q40 16 90 36 T190 26 T280 42", stroke: "#34d399", stroke_width: "12", stroke_opacity: "0.38", stroke_linecap: "round", fill: "none" }
                        path { class: "anim-wave", d: "M-10 56 Q55 30 115 50 T220 38 T300 54", stroke: "#38bdf8", stroke_width: "8", stroke_opacity: "0.35", stroke_linecap: "round", fill: "none" }
                        circle { class: "anim-twinkle", cx: "42", cy: "18", r: "2", fill: "#ffffff" }
                        circle { class: "anim-twinkle-delay", cx: "178", cy: "16", r: "2.2", fill: "#a7f3d0" }
                        for (px, h) in [(32, 34), (66, 44), (104, 38), (146, 48), (186, 36), (216, 42)] {
                            polygon { points: "{px},{118 - h} {px - 14},118 {px + 14},118", fill: "#e0f2fe", fill_opacity: "0.78" }
                        }
                        rect { x: "0", y: "114", width: "240", height: "16", fill: "#bae6fd", fill_opacity: "0.32" }
                    },
                    "SE" => rsx! {
                        // Sweden: Stockholm spires + Nordic star sky + water reflection
                        circle { class: "anim-twinkle", cx: "48", cy: "22", r: "2", fill: "#fef08a" }
                        circle { class: "anim-twinkle-delay", cx: "194", cy: "26", r: "2", fill: "#bae6fd" }
                        path { d: "M82 104 L82 46 L94 22 L106 46 L106 104 Z", fill: "#fde047", fill_opacity: "0.88" }
                        rect { x: "42", y: "66", width: "36", height: "38", rx: "2", fill: "#93c5fd", fill_opacity: "0.7" }
                        rect { x: "112", y: "58", width: "44", height: "46", rx: "2", fill: "#e0f2fe", fill_opacity: "0.82" }
                        path { d: "M162 104 L162 52 L176 34 L190 52 L190 104 Z", fill: "#bae6fd", fill_opacity: "0.78" }
                        path { class: "anim-wave", d: "M0 112 Q35 106 70 112 T140 112 T210 112 T280 112", stroke: "#fde047", stroke_width: "2", stroke_opacity: "0.55", fill: "none" }
                    },
                    "CH" => rsx! {
                        // Switzerland: Matterhorn Alpine peaks + crisp starlight
                        circle { class: "anim-twinkle", cx: "40", cy: "22", r: "2", fill: "#ffffff" }
                        circle { class: "anim-twinkle-delay", cx: "196", cy: "20", r: "2", fill: "#fecaca" }
                        polygon { points: "12,118 82,38 148,118", fill: "#94a3b8", fill_opacity: "0.55" }
                        polygon { points: "78,118 142,20 228,118", fill: "#f8fafc", fill_opacity: "0.92" }
                        polygon { points: "142,20 162,48 148,54 134,44", fill: "#e2e8f0" }
                        circle { class: "anim-breathe", cx: "142", cy: "20", r: "14", fill: "#f87171", fill_opacity: "0.32" }
                        rect { x: "0", y: "112", width: "240", height: "18", fill: "#f8fafc", fill_opacity: "0.24" }
                    },
                    "ES" => rsx! {
                        // Spain: Sagrada Familia twin spires + Mediterranean sun
                        circle { class: "anim-breathe", cx: "186", cy: "36", r: "24", fill: "#fbbf24", fill_opacity: "0.32" }
                        circle { cx: "186", cy: "36", r: "12", fill: "#fde047", fill_opacity: "0.88" }
                        for x in [72, 96, 126, 150] {
                            path { d: "M{x} 112 L{x + 7} 26 L{x + 14} 112 Z", fill: "#fde68a", fill_opacity: "0.9" }
                        }
                        rect { x: "66", y: "74", width: "102", height: "38", rx: "3", fill: "#fb923c", fill_opacity: "0.75" }
                        circle { cx: "117", cy: "90", r: "8", fill: "#fef08a", fill_opacity: "0.9" }
                    },
                    "IT" => rsx! {
                        // Italy: Roman Colosseum arches + warm dusk glow
                        circle { class: "anim-breathe", cx: "120", cy: "38", r: "26", fill: "#fb7185", fill_opacity: "0.28" }
                        rect { x: "42", y: "44", width: "156", height: "68", rx: "8", fill: "#fed7aa", fill_opacity: "0.86" }
                        for x in [56, 82, 108, 134, 160] {
                            rect { x: "{x}", y: "54", width: "14", height: "20", rx: "7", fill: "#0f172a", fill_opacity: "0.68" }
                            rect { x: "{x}", y: "82", width: "14", height: "24", rx: "7", fill: "#0f172a", fill_opacity: "0.68" }
                        }
                        path { class: "anim-wave", d: "M0 116 Q35 110 70 116 T140 116 T210 116 T280 116", stroke: "#4ade80", stroke_width: "2", stroke_opacity: "0.45", fill: "none" }
                    },
                    "JP" => rsx! {
                        // Japan: Floating Torii Gate + Crimson Sun + Sakura petals
                        circle { class: "anim-breathe", cx: "120", cy: "54", r: "32", fill: "#fb7185", fill_opacity: "0.35" }
                        circle { cx: "120", cy: "54", r: "20", fill: "#f43f5e", fill_opacity: "0.82" }
                        path { d: "M58 46 Q120 56 182 46 L178 55 Q120 62 62 55 Z", fill: "#ef4444" }
                        rect { x: "72", y: "62", width: "96", height: "6", rx: "2", fill: "#dc2626" }
                        rect { x: "84", y: "52", width: "10", height: "60", fill: "#ef4444" }
                        rect { x: "146", y: "52", width: "10", height: "60", fill: "#ef4444" }
                        circle { class: "anim-twinkle", cx: "42", cy: "30", r: "3", fill: "#fbcfe8" }
                        circle { class: "anim-twinkle-delay", cx: "198", cy: "36", r: "2.6", fill: "#f9a8d4" }
                        circle { class: "anim-twinkle", cx: "206", cy: "76", r: "2.4", fill: "#fbcfe8" }
                        path { class: "anim-wave", d: "M0 114 Q30 108 60 114 T120 114 T180 114 T240 114 T300 114", stroke: "#93c5fd", stroke_width: "2", stroke_opacity: "0.55", fill: "none" }
                    },
                    "SG" => rsx! {
                        // Singapore: Marina Bay Sands SkyPark + harbor glow
                        circle { class: "anim-twinkle", cx: "36", cy: "22", r: "2", fill: "#bae6fd" }
                        circle { class: "anim-twinkle-delay", cx: "204", cy: "20", r: "2", fill: "#fda4af" }
                        path { d: "M44 44 Q120 34 198 40 L190 50 Q120 46 50 52 Z", fill: "#f8fafc", fill_opacity: "0.94" }
                        rect { x: "66", y: "50", width: "18", height: "58", rx: "2", fill: "#bae6fd", fill_opacity: "0.82" }
                        rect { x: "110", y: "48", width: "18", height: "60", rx: "2", fill: "#bae6fd", fill_opacity: "0.88" }
                        rect { x: "154", y: "46", width: "18", height: "62", rx: "2", fill: "#bae6fd", fill_opacity: "0.82" }
                        path { class: "anim-wave", d: "M0 112 Q32 106 64 112 T128 112 T192 112 T256 112", stroke: "#38bdf8", stroke_width: "2.2", stroke_opacity: "0.65", fill: "none" }
                    },
                    "CA" => rsx! {
                        // Canada: CN Tower + glowing sky pod + aurora accents
                        circle { class: "anim-breathe", cx: "120", cy: "44", r: "22", fill: "#f43f5e", fill_opacity: "0.28" }
                        path { d: "M118 12 L122 12 L126 114 L114 114 Z", fill: "#f8fafc", fill_opacity: "0.92" }
                        ellipse { cx: "120", cy: "44", rx: "16", ry: "5", fill: "#fda4af" }
                        rect { x: "56", y: "76", width: "26", height: "38", rx: "2", fill: "#93c5fd", fill_opacity: "0.55" }
                        rect { x: "158", y: "68", width: "30", height: "46", rx: "2", fill: "#93c5fd", fill_opacity: "0.55" }
                        circle { class: "anim-twinkle", cx: "120", cy: "12", r: "3", fill: "#f87171" }
                        path { class: "anim-wave", d: "M0 116 Q32 110 64 116 T128 116 T192 116 T256 116", stroke: "#93c5fd", stroke_width: "2", stroke_opacity: "0.5", fill: "none" }
                    },
                    _ => rsx! {
                        // Fastest Auto: Quantum Orbital Mesh Globe
                        circle { class: "anim-breathe", cx: "120", cy: "65", r: "42", fill: "#6366f1", fill_opacity: "0.26" }
                        g { class: "anim-spin-slow",
                            ellipse { cx: "120", cy: "65", rx: "56", ry: "22", stroke: "#818cf8", stroke_width: "1.6", stroke_dasharray: "6 5", stroke_opacity: "0.85" }
                            ellipse { cx: "120", cy: "65", rx: "24", ry: "46", stroke: "#38bdf8", stroke_width: "1.6", stroke_dasharray: "6 5", stroke_opacity: "0.8" }
                        }
                        circle { cx: "120", cy: "65", r: "22", stroke: "#e0e7ff", stroke_width: "1.8", fill: "#4f46e5", fill_opacity: "0.35" }
                        circle { class: "anim-twinkle", cx: "66", cy: "32", r: "2.4", fill: "#38bdf8" }
                        circle { class: "anim-twinkle-delay", cx: "180", cy: "94", r: "2.4", fill: "#34d399" }
                        circle { class: "anim-twinkle", cx: "178", cy: "30", r: "2", fill: "#c4b5fd" }
                    },
                }
            }
        }
    }
}

fn country_gradient(code: &str) -> &'static str {
    match code {
        "US" => "background: linear-gradient(135deg, rgba(37, 99, 235, 0.34) 0%, rgba(244, 63, 94, 0.28) 100%);",
        "GB" => "background: linear-gradient(135deg, rgba(29, 78, 216, 0.36) 0%, rgba(236, 72, 153, 0.26) 100%);",
        "FR" => "background: linear-gradient(135deg, rgba(79, 70, 229, 0.36) 0%, rgba(244, 63, 94, 0.28) 100%);",
        "GR" => "background: linear-gradient(135deg, rgba(14, 165, 233, 0.36) 0%, rgba(37, 99, 235, 0.28) 100%);",
        "NL" => "background: linear-gradient(135deg, rgba(249, 115, 22, 0.28) 0%, rgba(37, 99, 235, 0.34) 100%);",
        "DE" => "background: linear-gradient(135deg, rgba(234, 179, 8, 0.26) 0%, rgba(220, 38, 38, 0.26) 100%);",
        "FI" => "background: linear-gradient(135deg, rgba(16, 185, 129, 0.32) 0%, rgba(14, 165, 233, 0.32) 100%);",
        "SE" => "background: linear-gradient(135deg, rgba(2, 132, 199, 0.34) 0%, rgba(234, 179, 8, 0.24) 100%);",
        "CH" => "background: linear-gradient(135deg, rgba(220, 38, 38, 0.3) 0%, rgba(99, 102, 241, 0.28) 100%);",
        "ES" => "background: linear-gradient(135deg, rgba(234, 88, 12, 0.32) 0%, rgba(220, 38, 38, 0.28) 100%);",
        "IT" => "background: linear-gradient(135deg, rgba(16, 185, 129, 0.28) 0%, rgba(244, 63, 94, 0.28) 100%);",
        "JP" => "background: linear-gradient(135deg, rgba(244, 63, 94, 0.32) 0%, rgba(99, 102, 241, 0.3) 100%);",
        "SG" => "background: linear-gradient(135deg, rgba(239, 68, 68, 0.3) 0%, rgba(14, 165, 233, 0.32) 100%);",
        "CA" => "background: linear-gradient(135deg, rgba(225, 29, 72, 0.32) 0%, rgba(59, 130, 246, 0.3) 100%);",
        _ => "background: linear-gradient(135deg, rgba(79, 70, 229, 0.38) 0%, rgba(14, 165, 233, 0.32) 100%);",
    }
}
