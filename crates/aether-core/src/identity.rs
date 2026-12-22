use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use tokio::process::Command;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IdentityInfo {
    pub path: String,
    pub filename: String,
    pub kind: String,
    pub device_id: Option<String>,
    pub ipv4: Option<String>,
    pub ipv6: Option<String>,
    pub endpoint: Option<String>,
    pub size_bytes: u64,
    pub modified_epoch_secs: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LastConnInfo {
    pub path: String,
    pub peer: Option<String>,
    pub profile: Option<String>,
    pub carrier: Option<String>,
    pub sni: Option<String>,
    pub opener: Option<String>,
    pub recent: Vec<String>,
}

/// Scans common directories for `aether*.toml` identity files.
pub fn discover_identities(extra_dirs: &[PathBuf]) -> Vec<IdentityInfo> {
    let mut dirs_to_scan = Vec::new();
    if let Some(home) = dirs::home_dir() {
        dirs_to_scan.push(home);
    }
    dirs_to_scan.push(crate::app_data_dir());
    dirs_to_scan.extend_from_slice(extra_dirs);

    let mut seen = std::collections::HashSet::new();
    let mut results = Vec::new();

    for dir in dirs_to_scan {
        let Ok(entries) = std::fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if !path.is_file() {
                continue;
            }
            let Some(name) = path.file_name().and_then(|s| s.to_str()) else {
                continue;
            };
            if !(name.starts_with("aether") && name.ends_with(".toml")) {
                continue;
            }
            if name.ends_with("-lastconn.toml") {
                continue;
            }
            let canon = path.to_string_lossy().to_string();
            if !seen.insert(canon.clone()) {
                continue;
            }
            if let Ok(info) = inspect_identity(&path) {
                results.push(info);
            }
        }
    }
    results.sort_by(|a, b| a.path.cmp(&b.path));
    results
}

pub fn inspect_identity(path: &Path) -> Result<IdentityInfo> {
    let meta = std::fs::metadata(path)?;
    let modified_epoch_secs = meta
        .modified()
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|d| d.as_secs())
        .unwrap_or(0);

    let text = std::fs::read_to_string(path).unwrap_or_default();
    let parsed: Option<toml::Value> = toml::from_str(&text).ok();

    let filename = path
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or_default()
        .to_string();

    let kind = if filename.contains("-gool") {
        "gool-wg".to_string()
    } else if filename.contains("-masque") {
        "masque".to_string()
    } else if filename.contains("-secondary") {
        "wg-secondary".to_string()
    } else {
        "wireguard".to_string()
    };

    let get_str = |keys: &[&str]| -> Option<String> {
        let v = parsed.as_ref()?;
        for k in keys {
            if let Some(s) = v.get(*k).and_then(|x| x.as_str()) {
                if !s.is_empty() {
                    return Some(s.to_string());
                }
            }
        }
        None
    };

    Ok(IdentityInfo {
        path: path.to_string_lossy().to_string(),
        filename,
        kind,
        device_id: get_str(&["device_id", "id"]),
        ipv4: get_str(&["ipv4", "interface_v4", "v4"]),
        ipv6: get_str(&["ipv6", "interface_v6", "v6"]),
        endpoint: get_str(&["assigned_endpoint", "endpoint"]),
        size_bytes: meta.len(),
        modified_epoch_secs,
    })
}

pub fn read_lastconn(masque_config_path: &str) -> Option<LastConnInfo> {
    let candidates = if !masque_config_path.trim().is_empty() {
        let p = PathBuf::from(masque_config_path.trim());
        let stem = p.file_stem()?.to_string_lossy().to_string();
        let parent = p.parent().unwrap_or_else(|| Path::new("."));
        vec![parent.join(format!("{stem}-lastconn.toml"))]
    } else if let Some(home) = dirs::home_dir() {
        vec![
            home.join("aether-masque-lastconn.toml"),
            home.join("aether-lastconn.toml"),
        ]
    } else {
        vec![]
    };

    for path in candidates {
        if !path.is_file() {
            continue;
        }
        let Ok(text) = std::fs::read_to_string(&path) else {
            continue;
        };
        let Ok(val) = toml::from_str::<toml::Value>(&text) else {
            continue;
        };
        let recent = val
            .get("recent")
            .and_then(|r| r.as_array())
            .map(|arr| {
                arr.iter()
                    .filter_map(|v| v.as_str().map(String::from))
                    .collect()
            })
            .unwrap_or_default();
        return Some(LastConnInfo {
            path: path.to_string_lossy().to_string(),
            peer: val.get("peer").and_then(|v| v.as_str()).map(String::from),
            profile: val
                .get("profile")
                .and_then(|v| v.as_str())
                .map(String::from),
            carrier: val
                .get("carrier")
                .and_then(|v| v.as_str())
                .map(String::from),
            sni: val.get("sni").and_then(|v| v.as_str()).map(String::from),
            opener: val.get("opener").and_then(|v| v.as_str()).map(String::from),
            recent,
        });
    }
    None
}

/// Runs `aether --register <which>` directly (avoids in-tunnel timeout bugs).
pub async fn register_identities(
    aether_binary: &Path,
    which: &str,
    masque_config: Option<&str>,
    wg_config: Option<&str>,
) -> Result<String> {
    let mut cmd = Command::new(aether_binary);
    cmd.arg("--register").arg(which);
    if let Some(m) = masque_config.map(str::trim).filter(|s| !s.is_empty()) {
        cmd.arg("--masque-config").arg(m);
    }
    if let Some(w) = wg_config.map(str::trim).filter(|s| !s.is_empty()) {
        cmd.arg("--wg-config").arg(w);
    }
    if let Some(home) = dirs::home_dir() {
        cmd.current_dir(home);
    }
    let output = cmd
        .output()
        .await
        .with_context(|| format!("failed running {}", aether_binary.display()))?;
    let stdout = String::from_utf8_lossy(&output.stdout).to_string();
    let stderr = String::from_utf8_lossy(&output.stderr).to_string();
    let combined = format!("{stdout}{stderr}");
    if !output.status.success() {
        anyhow::bail!("register '{which}' failed: {combined}");
    }
    Ok(combined)
}

pub fn delete_file(path: &str) -> Result<()> {
    let p = Path::new(path);
    if p.exists() {
        std::fs::remove_file(p)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inspect_identity_parses_toml_fields() {
        let tmp = std::env::temp_dir().join("aether-masque-unit-test.toml");
        std::fs::write(
            &tmp,
            "device_id = \"dev-123\"\nipv4 = \"172.16.0.2\"\nassigned_endpoint = \"162.159.198.2:443\"\n",
        )
        .unwrap();
        let info = inspect_identity(&tmp).unwrap();
        assert_eq!(info.kind, "masque");
        assert_eq!(info.device_id.as_deref(), Some("dev-123"));
        assert_eq!(info.ipv4.as_deref(), Some("172.16.0.2"));
        assert_eq!(info.endpoint.as_deref(), Some("162.159.198.2:443"));
        let _ = std::fs::remove_file(tmp);
    }
}
