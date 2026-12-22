use std::path::PathBuf;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CountryMethod {
    Auto,
    Nat64Fast,
    H3Handoff,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CountryOption {
    pub code: &'static str,
    pub name: &'static str,
    pub subtitle: &'static str,
    pub region: &'static str,
    pub method: CountryMethod,
    pub accent_from: &'static str,
    pub accent_to: &'static str,
}

pub const COUNTRIES: &[CountryOption] = &[
    CountryOption {
        code: "AUTO",
        name: "Smart Fastest",
        subtitle: "Automatic optimal route",
        region: "Global",
        method: CountryMethod::Auto,
        accent_from: "#38bdf8",
        accent_to: "#34d399",
    },
    CountryOption {
        code: "US",
        name: "United States",
        subtitle: "New York & West Coast",
        region: "Americas",
        method: CountryMethod::Nat64Fast,
        accent_from: "#60a5fa",
        accent_to: "#f43f5e",
    },
    CountryOption {
        code: "GB",
        name: "United Kingdom",
        subtitle: "London Edge",
        region: "Europe",
        method: CountryMethod::Nat64Fast,
        accent_from: "#3b82f6",
        accent_to: "#ec4899",
    },
    CountryOption {
        code: "FR",
        name: "France",
        subtitle: "Paris H3 Handoff",
        region: "Europe",
        method: CountryMethod::H3Handoff,
        accent_from: "#6366f1",
        accent_to: "#f43f5e",
    },
    CountryOption {
        code: "DE",
        name: "Germany",
        subtitle: "Frankfurt Hub",
        region: "Europe",
        method: CountryMethod::H3Handoff,
        accent_from: "#f59e0b",
        accent_to: "#ef4444",
    },
    CountryOption {
        code: "GR",
        name: "Greece",
        subtitle: "Athens Aegean",
        region: "Europe",
        method: CountryMethod::H3Handoff,
        accent_from: "#0ea5e9",
        accent_to: "#38bdf8",
    },
    CountryOption {
        code: "NL",
        name: "Netherlands",
        subtitle: "Amsterdam Fast NAT64",
        region: "Europe",
        method: CountryMethod::Nat64Fast,
        accent_from: "#fb923c",
        accent_to: "#3b82f6",
    },
    CountryOption {
        code: "FI",
        name: "Finland",
        subtitle: "Helsinki Nordic",
        region: "Europe",
        method: CountryMethod::Nat64Fast,
        accent_from: "#38bdf8",
        accent_to: "#818cf8",
    },
    CountryOption {
        code: "SE",
        name: "Sweden",
        subtitle: "Stockholm Edge",
        region: "Europe",
        method: CountryMethod::H3Handoff,
        accent_from: "#3b82f6",
        accent_to: "#facc15",
    },
    CountryOption {
        code: "CH",
        name: "Switzerland",
        subtitle: "Zurich Privacy",
        region: "Europe",
        method: CountryMethod::H3Handoff,
        accent_from: "#ef4444",
        accent_to: "#f472b6",
    },
    CountryOption {
        code: "ES",
        name: "Spain",
        subtitle: "Madrid Iberian",
        region: "Europe",
        method: CountryMethod::H3Handoff,
        accent_from: "#f59e0b",
        accent_to: "#e11d48",
    },
    CountryOption {
        code: "IT",
        name: "Italy",
        subtitle: "Milan Mediterranean",
        region: "Europe",
        method: CountryMethod::H3Handoff,
        accent_from: "#22c55e",
        accent_to: "#ef4444",
    },
    CountryOption {
        code: "JP",
        name: "Japan",
        subtitle: "Tokyo Pacific",
        region: "Asia",
        method: CountryMethod::H3Handoff,
        accent_from: "#fb7185",
        accent_to: "#f43f5e",
    },
    CountryOption {
        code: "SG",
        name: "Singapore",
        subtitle: "Marina Bay Hub",
        region: "Asia",
        method: CountryMethod::H3Handoff,
        accent_from: "#f43f5e",
        accent_to: "#fb923c",
    },
    CountryOption {
        code: "CA",
        name: "Canada",
        subtitle: "Toronto North",
        region: "Americas",
        method: CountryMethod::H3Handoff,
        accent_from: "#ef4444",
        accent_to: "#f97316",
    },
];

pub fn find_country(code: &str) -> &'static CountryOption {
    let norm = code.trim().to_ascii_uppercase();
    COUNTRIES
        .iter()
        .find(|c| c.code == norm)
        .unwrap_or(&COUNTRIES[0])
}

/// Locates the bundled `psiphon-tunnel-core` binary shipped alongside `aether`.
pub fn resolve_psiphon_binary() -> Option<PathBuf> {
    if let Ok(exe) = std::env::current_exe() {
        let pt = exe.with_file_name("pt").join(format!("psiphon-tunnel-core{}", std::env::consts::EXE_SUFFIX));
        if pt.is_file() { return Some(pt); }
    }
    if let Some(home) = dirs::home_dir() {
        let candidates = [
            home.join(".local/share/aether/pt/psiphon-tunnel-core"),
            home.join(".local/bin/psiphon-tunnel-core"),
            PathBuf::from("/opt/homebrew/bin/psiphon-tunnel-core"),
            PathBuf::from("/usr/local/bin/psiphon-tunnel-core"),
        ];
        for c in candidates {
            if c.is_file() {
                return Some(c);
            }
        }
    }
    None
}
