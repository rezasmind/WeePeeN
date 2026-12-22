use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

pub const DEFAULT_BACKUP_PATH: &str = "/tmp/aether-vpn-network-backup.json";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetworkBackup {
    pub created_at_epoch: u64,
    pub tun_name: String,
    pub default_gateway: String,
    pub default_interface: String,
    pub network_service: Option<String>,
    pub original_dns: Option<Vec<String>>,
    pub bypass_routes: Vec<String>,
    pub added_default_splits: Vec<String>,
    pub ipv6_splits: Vec<String>,
}

impl NetworkBackup {
    pub fn default_path() -> PathBuf {
        PathBuf::from(DEFAULT_BACKUP_PATH)
    }

    pub fn save(&self, path: &Path) -> Result<()> {
        let tmp = path.with_extension("json.tmp");
        let text = serde_json::to_string_pretty(self)?;
        std::fs::write(&tmp, text)
            .with_context(|| format!("failed writing backup {}", tmp.display()))?;
        std::fs::rename(&tmp, path)
            .with_context(|| format!("failed committing backup {}", path.display()))?;
        Ok(())
    }

    pub fn load(path: &Path) -> Result<Option<Self>> {
        if !path.exists() {
            return Ok(None);
        }
        let text = std::fs::read_to_string(path)
            .with_context(|| format!("failed reading backup {}", path.display()))?;
        let b: Self = serde_json::from_str(&text)
            .with_context(|| format!("failed parsing backup {}", path.display()))?;
        Ok(Some(b))
    }

    pub fn remove(path: &Path) {
        let _ = std::fs::remove_file(path);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn backup_roundtrip() {
        let tmp = std::env::temp_dir().join("aether-tun-backup-test.json");
        let b = NetworkBackup {
            created_at_epoch: 12345,
            tun_name: "utun9".to_string(),
            default_gateway: "192.168.1.1".to_string(),
            default_interface: "en0".to_string(),
            network_service: Some("Wi-Fi".to_string()),
            original_dns: Some(vec!["Empty".to_string()]),
            bypass_routes: vec!["162.159.198.2/32".to_string()],
            added_default_splits: vec!["0.0.0.0/1".to_string(), "128.0.0.0/1".to_string()],
            ipv6_splits: vec![],
        };
        b.save(&tmp).unwrap();
        let loaded = NetworkBackup::load(&tmp).unwrap().unwrap();
        assert_eq!(loaded.tun_name, "utun9");
        assert_eq!(loaded.default_gateway, "192.168.1.1");
        assert_eq!(loaded.bypass_routes.len(), 1);
        NetworkBackup::remove(&tmp);
        assert!(NetworkBackup::load(&tmp).unwrap().is_none());
    }
}
