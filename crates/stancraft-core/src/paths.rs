// File: crates/stancraft-core/src/paths.rs

use crate::error::{CoreError, CoreResult};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

pub const ROOT_POINTER_FILENAME: &str = ".stancraft-root.json";
pub const PORTABLE_DIR_NAME: &str = ".stancraft";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum StorageMode {
    #[default]
    Portable,
    AppData,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct RootPointer {
    storage_mode: StorageMode,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SuitePaths {
    pub suite_root: PathBuf,
    pub data_root: PathBuf,
    pub config_path: PathBuf,
    pub registry_path: PathBuf,
    pub apps_dir: PathBuf,
    pub profiles_dir: PathBuf,
    pub adblock_dir: PathBuf,
    pub downloads_dir: PathBuf,
    pub storage_mode: StorageMode,
}

/// Discovers the suite root directory (`c:\CraftbyAlbert` or parent of portable binary).
pub fn discover_suite_root() -> PathBuf {
    if let Ok(env_root) = std::env::var("STANCRAFT_HOME") {
        let trimmed = env_root.trim();
        if !trimmed.is_empty() {
            return PathBuf::from(trimmed);
        }
    }

    if let Ok(exe) = std::env::current_exe() {
        let mut cursor = exe.parent().map(Path::to_path_buf);
        while let Some(dir) = cursor {
            if dir.join(ROOT_POINTER_FILENAME).exists()
                || dir.join(PORTABLE_DIR_NAME).exists()
                || dir.join("Craft Anything").exists()
                || (dir.join("Cargo.toml").exists() && dir.join("crates").exists())
            {
                return dir;
            }
            cursor = dir.parent().map(Path::to_path_buf);
        }
        if let Some(parent) = exe.parent() {
            return parent.to_path_buf();
        }
    }

    std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
}

/// Returns the default Windows `%LOCALAPPDATA%\StanCraft` directory.
pub fn default_appdata_root() -> PathBuf {
    if let Ok(local) = std::env::var("LOCALAPPDATA") {
        if !local.trim().is_empty() {
            return PathBuf::from(local).join("StanCraft");
        }
    }
    discover_suite_root().join(PORTABLE_DIR_NAME)
}

fn read_storage_mode_pointer(suite_root: &Path) -> StorageMode {
    let pointer_path = suite_root.join(ROOT_POINTER_FILENAME);
    if let Ok(raw) = fs::read_to_string(&pointer_path) {
        if let Ok(parsed) = serde_json::from_str::<RootPointer>(&raw) {
            return parsed.storage_mode;
        }
    }
    StorageMode::Portable
}

fn write_storage_mode_pointer(suite_root: &Path, mode: StorageMode) -> CoreResult<()> {
    fs::create_dir_all(suite_root)?;
    let pointer_path = suite_root.join(ROOT_POINTER_FILENAME);
    let tmp_path = suite_root.join(format!("{ROOT_POINTER_FILENAME}.tmp"));
    let body = serde_json::to_string_pretty(&RootPointer { storage_mode: mode })?;
    fs::write(&tmp_path, body)?;
    fs::rename(&tmp_path, &pointer_path)?;
    Ok(())
}

fn build_paths(suite_root: &Path, data_root: PathBuf, storage_mode: StorageMode) -> CoreResult<SuitePaths> {
    let apps_dir = data_root.join("apps");
    let profiles_dir = data_root.join("profiles");
    let adblock_dir = data_root.join("adblock");
    let downloads_dir = data_root.join("downloads");

    fs::create_dir_all(&data_root)?;
    fs::create_dir_all(&apps_dir)?;
    fs::create_dir_all(&profiles_dir)?;
    fs::create_dir_all(&adblock_dir)?;
    fs::create_dir_all(&downloads_dir)?;

    Ok(SuitePaths {
        suite_root: suite_root.to_path_buf(),
        config_path: data_root.join("config.json"),
        registry_path: data_root.join("registry.json"),
        data_root,
        apps_dir,
        profiles_dir,
        adblock_dir,
        downloads_dir,
        storage_mode,
    })
}

pub fn resolve_suite_paths(suite_root: &Path, appdata_root: &Path) -> CoreResult<SuitePaths> {
    let mode = read_storage_mode_pointer(suite_root);
    let data_root = match mode {
        StorageMode::Portable => suite_root.join(PORTABLE_DIR_NAME),
        StorageMode::AppData => appdata_root.to_path_buf(),
    };
    build_paths(suite_root, data_root, mode)
}

fn copy_dir_recursive_non_destructive(src: &Path, dst: &Path) -> CoreResult<()> {
    if !src.exists() {
        return Ok(());
    }
    fs::create_dir_all(dst)?;
    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let file_name = entry.file_name();
        let name_str = file_name.to_string_lossy();
        if name_str.ends_with(".lock") || name_str.eq_ignore_ascii_case("LOCK") {
            continue;
        }
        let src_path = entry.path();
        let dst_path = dst.join(&file_name);
        if src_path.is_dir() {
            copy_dir_recursive_non_destructive(&src_path, &dst_path)?;
        } else if src_path.is_file() {
            fs::copy(&src_path, &dst_path)?;
        }
    }
    Ok(())
}

pub fn switch_storage_mode(
    suite_root: &Path,
    appdata_root: &Path,
    target: StorageMode,
    copy_data: bool,
    blocked_if_running: bool,
) -> CoreResult<SuitePaths> {
    if blocked_if_running {
        return Err(CoreError::Conflict(
            "Cannot switch storage mode while BeyondCraft is running. Stop BeyondCraft first."
                .to_string(),
        ));
    }

    let current = resolve_suite_paths(suite_root, appdata_root)?;
    let target_data_root = match target {
        StorageMode::Portable => suite_root.join(PORTABLE_DIR_NAME),
        StorageMode::AppData => appdata_root.to_path_buf(),
    };

    if copy_data && current.data_root != target_data_root {
        copy_dir_recursive_non_destructive(&current.data_root, &target_data_root)?;
    }

    write_storage_mode_pointer(suite_root, target)?;
    build_paths(suite_root, target_data_root, target)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::error::CoreError;
    use std::fs;
    use tempfile::TempDir;

    #[test]
    fn resolves_portable_by_default_and_respects_root_pointer_file() {
        let suite = TempDir::new().expect("suite");
        let appdata = TempDir::new().expect("appdata");

        let paths = resolve_suite_paths(suite.path(), appdata.path()).expect("resolve");
        assert_eq!(paths.storage_mode, StorageMode::Portable);
        assert_eq!(paths.data_root, suite.path().join(PORTABLE_DIR_NAME));
        assert!(paths.profiles_dir.exists());
        assert!(paths.apps_dir.exists());

        let switched =
            switch_storage_mode(suite.path(), appdata.path(), StorageMode::AppData, false, false)
                .expect("switch to appdata");
        assert_eq!(switched.storage_mode, StorageMode::AppData);
        assert_eq!(switched.data_root, appdata.path());

        let reloaded = resolve_suite_paths(suite.path(), appdata.path()).expect("reload");
        assert_eq!(reloaded.storage_mode, StorageMode::AppData);
        assert_eq!(reloaded.data_root, appdata.path());
    }

    #[test]
    fn switch_storage_mode_refuses_when_beyondcraft_running() {
        let suite = TempDir::new().expect("suite");
        let appdata = TempDir::new().expect("appdata");
        let _ = resolve_suite_paths(suite.path(), appdata.path()).expect("init");

        let err =
            switch_storage_mode(suite.path(), appdata.path(), StorageMode::AppData, true, true)
                .expect_err("must reject when running");
        assert!(matches!(err, CoreError::Conflict(_)));
    }

    #[test]
    fn switch_storage_mode_preserves_old_data_and_copies_when_requested() {
        let suite = TempDir::new().expect("suite");
        let appdata = TempDir::new().expect("appdata");
        let initial = resolve_suite_paths(suite.path(), appdata.path()).expect("init");

        let marker = initial.profiles_dir.join("default").join("marker.txt");
        fs::create_dir_all(marker.parent().expect("parent")).expect("mkdir");
        fs::write(&marker, b"keep-me").expect("write");

        let switched =
            switch_storage_mode(suite.path(), appdata.path(), StorageMode::AppData, true, false)
                .expect("switch with copy");

        assert!(marker.exists(), "original portable data must remain untouched");
        let copied = switched.profiles_dir.join("default").join("marker.txt");
        assert_eq!(fs::read(&copied).expect("read copied"), b"keep-me");
    }
}
