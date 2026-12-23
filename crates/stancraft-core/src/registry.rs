// File: crates/stancraft-core/src/registry.rs

use crate::error::{CoreError, CoreResult};
use crate::paths::SuitePaths;
use chrono::Utc;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AppSource {
    WorkspaceBinary,
    LocalPath,
    GitHubRelease,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AppEntry {
    pub id: String,
    pub name: String,
    pub tagline: String,
    pub description: String,
    pub category: String,
    pub source: AppSource,
    pub executable_path: PathBuf,
    pub original_executable_path: Option<PathBuf>,
    pub cli_path: Option<PathBuf>,
    pub github_repo: Option<String>,
    pub installed_version: String,
    pub latest_version: Option<String>,
    pub icon_key: String,
    pub launch_args: Vec<String>,
    pub pinned: bool,
    pub updated_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppRegistry {
    pub schema_version: u32,
    pub apps: Vec<AppEntry>,
}

impl Default for AppRegistry {
    fn default() -> Self {
        Self {
            schema_version: 1,
            apps: Vec::new(),
        }
    }
}

fn resolve_beyondcraft_binary(suite_root: &Path) -> PathBuf {
    let candidates = [
        suite_root.join("dist").join("beyondcraft.exe"),
        suite_root.join("target").join("release").join("beyondcraft.exe"),
        suite_root.join("target").join("debug").join("beyondcraft.exe"),
        suite_root.join("beyondcraft.exe"),
    ];
    for candidate in &candidates {
        if candidate.exists() {
            return candidate.clone();
        }
    }
    candidates[0].clone()
}

fn build_seeded_apps(suite_root: &Path) -> Vec<AppEntry> {
    let now = Some(Utc::now().to_rfc3339());
    let mut apps = vec![AppEntry {
        id: "beyondcraft".to_string(),
        name: "BeyondCraft".to_string(),
        tagline: "Lightweight Rust browser with MV3 & tab hibernation".to_string(),
        description: "Fast daily-driver browser built in Rust over WebView2 with native tab hibernation, Beyonder Shield network & cosmetic adblock, CRX3/MV3 extension loader, and adaptive Top/Vertical/Zen layouts.".to_string(),
        category: "Browser".to_string(),
        source: AppSource::WorkspaceBinary,
        executable_path: resolve_beyondcraft_binary(suite_root),
        original_executable_path: None,
        cli_path: None,
        github_repo: None,
        installed_version: env!("CARGO_PKG_VERSION").to_string(),
        latest_version: None,
        icon_key: "globe".to_string(),
        launch_args: Vec::new(),
        pinned: true,
        updated_at: now.clone(),
    }];

    let ca_dir = suite_root.join("Craft Anything");
    let ca_exe = ca_dir.join("craft-anything.exe");
    if ca_exe.exists() {
        let ca_cli = ca_dir.join("craft-anything-cli.exe");
        let version = detect_pe_file_version(&ca_exe).unwrap_or_else(|| "0.7.0".to_string());
        apps.push(AppEntry {
            id: "craft-anything".to_string(),
            name: "Craft Anything".to_string(),
            tagline: "Inspect & rebuild any software with AI tools".to_string(),
            description: "Open-source Rust software exploration and creation engine detected in your local workspace folder (kept untouched in place).".to_string(),
            category: "Developer".to_string(),
            source: AppSource::LocalPath,
            executable_path: ca_exe.clone(),
            original_executable_path: Some(ca_exe),
            cli_path: ca_cli.exists().then_some(ca_cli),
            github_repo: Some("storytold/craft-anything".to_string()),
            installed_version: version,
            latest_version: None,
            icon_key: "wrench".to_string(),
            launch_args: Vec::new(),
            pinned: true,
            updated_at: now,
        });
    }

    apps
}

pub fn load_or_seed_registry(paths: &SuitePaths) -> CoreResult<AppRegistry> {
    if paths.registry_path.exists() {
        let raw = fs::read_to_string(&paths.registry_path)?;
        let mut reg: AppRegistry = serde_json::from_str(&raw)?;
        // Refresh BeyondCraft binary path if workspace binary moved between debug/release/dist
        if let Some(bc) = reg
            .apps
            .iter_mut()
            .find(|a| a.id == "beyondcraft" && a.source == AppSource::WorkspaceBinary)
        {
            if !bc.executable_path.exists() {
                bc.executable_path = resolve_beyondcraft_binary(&paths.suite_root);
            }
        }
        return Ok(reg);
    }

    let registry = AppRegistry {
        schema_version: 1,
        apps: build_seeded_apps(&paths.suite_root),
    };
    save_registry(&paths.registry_path, &registry)?;
    Ok(registry)
}

pub fn save_registry(path: &Path, registry: &AppRegistry) -> CoreResult<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let tmp = path.with_extension("json.tmp");
    let body = serde_json::to_string_pretty(registry)?;
    fs::write(&tmp, body)?;
    fs::rename(&tmp, path)?;
    Ok(())
}

pub fn upsert_app(registry: &mut AppRegistry, entry: AppEntry) -> CoreResult<()> {
    if entry.id.trim().is_empty() || entry.name.trim().is_empty() {
        return Err(CoreError::InvalidInput(
            "App id and name must not be empty".to_string(),
        ));
    }
    if let Some(existing) = registry.apps.iter_mut().find(|a| a.id == entry.id) {
        *existing = entry;
    } else {
        registry.apps.push(entry);
    }
    Ok(())
}

pub fn remove_app(registry: &mut AppRegistry, app_id: &str) -> CoreResult<()> {
    let before = registry.apps.len();
    registry.apps.retain(|a| a.id != app_id);
    if registry.apps.len() == before {
        return Err(CoreError::NotFound(format!("App not found: {app_id}")));
    }
    Ok(())
}

pub fn revert_to_original_executable(
    registry: &mut AppRegistry,
    app_id: &str,
) -> CoreResult<AppEntry> {
    let app = registry
        .apps
        .iter_mut()
        .find(|a| a.id == app_id)
        .ok_or_else(|| CoreError::NotFound(format!("App not found: {app_id}")))?;
    let orig = app.original_executable_path.clone().ok_or_else(|| {
        CoreError::InvalidInput(format!("App {app_id} has no original executable path"))
    })?;
    app.executable_path = orig.clone();
    app.source = AppSource::LocalPath;
    if let Some(ver) = detect_pe_file_version(&orig) {
        app.installed_version = ver;
    }
    app.updated_at = Some(Utc::now().to_rfc3339());
    Ok(app.clone())
}

/// Reads only the PE `.rsrc` section (capped at 4 MiB) and scans UTF-16LE `VS_VERSION_INFO` for `ProductVersion` or `FileVersion`.
pub fn detect_pe_file_version(exe_path: &Path) -> Option<String> {
    use std::io::{Read, Seek, SeekFrom};

    let mut file = fs::File::open(exe_path).ok()?;
    let mut header = [0u8; 4096];
    let n = file.read(&mut header).ok()?;
    if n < 64 || &header[0..2] != b"MZ" {
        return None;
    }

    let pe_offset = u32::from_le_bytes(header[60..64].try_into().ok()?) as usize;
    if pe_offset + 24 > n || &header[pe_offset..pe_offset + 4] != b"PE\0\0" {
        return None;
    }

    let num_sections = u16::from_le_bytes(header[pe_offset + 6..pe_offset + 8].try_into().ok()?) as usize;
    let opt_header_size =
        u16::from_le_bytes(header[pe_offset + 20..pe_offset + 22].try_into().ok()?) as usize;
    let sections_start = pe_offset + 24 + opt_header_size;

    let mut rsrc_slice: Option<(u64, usize)> = None;
    for i in 0..num_sections {
        let off = sections_start + i * 40;
        if off + 40 > n {
            break;
        }
        let sec_name = &header[off..off + 8];
        if sec_name.starts_with(b".rsrc") {
            let raw_size =
                u32::from_le_bytes(header[off + 16..off + 20].try_into().ok()?) as usize;
            let raw_ptr = u32::from_le_bytes(header[off + 20..off + 24].try_into().ok()?) as u64;
            rsrc_slice = Some((raw_ptr, raw_size.min(4 * 1024 * 1024)));
            break;
        }
    }

    let (offset, len) = rsrc_slice?;
    file.seek(SeekFrom::Start(offset)).ok()?;
    let mut buf = vec![0u8; len];
    let read_n = file.read(&mut buf).ok()?;
    buf.truncate(read_n);

    for key in ["ProductVersion", "FileVersion"] {
        if let Some(val) = scan_utf16le_version_key(&buf, key) {
            if !val.is_empty() {
                return Some(val);
            }
        }
    }
    None
}

fn scan_utf16le_version_key(bytes: &[u8], key: &str) -> Option<String> {
    let needle: Vec<u8> = key
        .encode_utf16()
        .chain(std::iter::once(0u16))
        .flat_map(u16::to_le_bytes)
        .collect();

    let pos = bytes.windows(needle.len()).position(|w| w == needle.as_slice())?;
    let mut cursor = pos + needle.len();
    // Align to 4-byte boundary / skip null padding between key and value in StringTable
    while cursor + 1 < bytes.len() && bytes[cursor] == 0 && bytes[cursor + 1] == 0 {
        cursor += 2;
        if cursor - (pos + needle.len()) > 16 {
            return None;
        }
    }
    let mut units = Vec::new();
    while cursor + 1 < bytes.len() && units.len() < 48 {
        let code = u16::from_le_bytes([bytes[cursor], bytes[cursor + 1]]);
        if code == 0 {
            break;
        }
        units.push(code);
        cursor += 2;
    }
    let value = String::from_utf16(&units).ok()?.trim().to_string();
    if value.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'))
        && value.chars().any(|c| c.is_ascii_digit())
    {
        Some(value)
    } else {
        None
    }
}

pub fn compute_path_disk_bytes(path: &Path) -> u64 {
    if !path.exists() {
        return 0;
    }
    if path.is_file() {
        return fs::metadata(path).map(|m| m.len()).unwrap_or(0);
    }
    let mut total = 0u64;
    let mut stack = vec![path.to_path_buf()];
    while let Some(dir) = stack.pop() {
        if let Ok(entries) = fs::read_dir(&dir) {
            for entry in entries.flatten() {
                let p = entry.path();
                if p.is_dir() {
                    stack.push(p);
                } else if let Ok(meta) = entry.metadata() {
                    total = total.saturating_add(meta.len());
                }
            }
        }
    }
    total
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::paths::resolve_suite_paths;
    use std::fs;
    use tempfile::TempDir;

    #[test]
    fn seed_registry_detects_craft_anything_without_modifying_original_folder() {
        let suite = TempDir::new().expect("suite");
        let appdata = TempDir::new().expect("appdata");
        let ca_dir = suite.path().join("Craft Anything");
        fs::create_dir_all(&ca_dir).expect("mkdir");
        let ca_exe = ca_dir.join("craft-anything.exe");
        let ca_cli = ca_dir.join("craft-anything-cli.exe");
        fs::write(&ca_exe, b"stub-exe").expect("write exe");
        fs::write(&ca_cli, b"stub-cli").expect("write cli");

        let paths = resolve_suite_paths(suite.path(), appdata.path()).expect("paths");
        let reg = load_or_seed_registry(&paths).expect("seed");

        assert!(reg.apps.iter().any(|a| a.id == "beyondcraft"));
        let ca = reg
            .apps
            .iter()
            .find(|a| a.id == "craft-anything")
            .expect("craft-anything seeded");
        assert_eq!(ca.executable_path, ca_exe);
        assert_eq!(ca.original_executable_path, Some(ca_exe.clone()));
        assert_eq!(ca.cli_path, Some(ca_cli));
        assert_eq!(ca.github_repo.as_deref(), Some("storytold/craft-anything"));
        assert_eq!(fs::read(&ca_exe).expect("read"), b"stub-exe");
    }

    #[test]
    fn registry_upsert_and_revert_original_executable_path() {
        let mut reg = AppRegistry {
            schema_version: 1,
            apps: vec![],
        };
        let orig = PathBuf::from("C:\\CraftbyAlbert\\Craft Anything\\craft-anything.exe");
        let managed =
            PathBuf::from("C:\\CraftbyAlbert\\.stancraft\\apps\\craft-anything\\craft-anything.exe");

        upsert_app(
            &mut reg,
            AppEntry {
                id: "craft-anything".to_string(),
                name: "Craft Anything".to_string(),
                tagline: "Inspect & rebuild software".to_string(),
                description: "Desc".to_string(),
                category: "Tools".to_string(),
                source: AppSource::GitHubRelease,
                executable_path: managed,
                original_executable_path: Some(orig.clone()),
                cli_path: None,
                github_repo: Some("storytold/craft-anything".to_string()),
                installed_version: "0.8.0".to_string(),
                latest_version: Some("0.8.0".to_string()),
                icon_key: "wrench".to_string(),
                launch_args: vec![],
                pinned: true,
                updated_at: None,
            },
        )
        .expect("upsert");

        let reverted = revert_to_original_executable(&mut reg, "craft-anything").expect("revert");
        assert_eq!(reverted.executable_path, orig);
        assert_eq!(reverted.source, AppSource::LocalPath);
    }
}
