// File: crates/stancraft-core/src/config.rs

use crate::error::CoreResult;
use crate::paths::StorageMode;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum ThemeMode {
    #[default]
    Dark,
    Light,
    System,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SuiteConfig {
    pub theme: ThemeMode,
    pub storage_mode: StorageMode,
    pub accent_style: String,
    pub launch_on_startup: bool,
    pub minimize_to_tray: bool,
}

impl Default for SuiteConfig {
    fn default() -> Self {
        Self {
            theme: ThemeMode::Dark,
            storage_mode: StorageMode::Portable,
            accent_style: "monochrome".to_string(),
            launch_on_startup: false,
            minimize_to_tray: true,
        }
    }
}

pub fn load_config(path: &Path) -> CoreResult<SuiteConfig> {
    if !path.exists() {
        return Ok(SuiteConfig::default());
    }
    let raw = fs::read_to_string(path)?;
    let parsed: SuiteConfig = serde_json::from_str(&raw)?;
    Ok(parsed)
}

pub fn save_config(path: &Path, config: &SuiteConfig) -> CoreResult<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let tmp_path = path.with_extension("json.tmp");
    let body = serde_json::to_string_pretty(config)?;
    fs::write(&tmp_path, body)?;
    fs::rename(&tmp_path, path)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn config_atomic_save_and_reload_roundtrip() {
        let tmp = TempDir::new().expect("tmp");
        let path = tmp.path().join("config.json");

        let default_cfg = load_config(&path).expect("default load");
        assert_eq!(default_cfg, SuiteConfig::default());

        let updated = SuiteConfig {
            theme: ThemeMode::Light,
            storage_mode: StorageMode::AppData,
            accent_style: "monochrome".to_string(),
            launch_on_startup: true,
            minimize_to_tray: false,
        };
        save_config(&path, &updated).expect("save");
        assert!(!tmp.path().join("config.json.tmp").exists());

        let reloaded = load_config(&path).expect("reload");
        assert_eq!(reloaded, updated);
    }
}
