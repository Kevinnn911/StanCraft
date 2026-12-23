// File: apps/stancraft/src-tauri/src/commands.rs

use chrono::Utc;
use serde::{Deserialize, Serialize};
use stancraft_core::config::{load_config, save_config, SuiteConfig};
use stancraft_core::error::{CoreError, CoreResult};
use stancraft_core::monitor::{
    inspect_app_process, inspect_process_tree_by_names, launch_executable, stop_pids, ProcessStats,
};
use stancraft_core::paths::{
    default_appdata_root, discover_suite_root, resolve_suite_paths, switch_storage_mode,
    StorageMode, SuitePaths,
};
use stancraft_core::registry::{
    compute_path_disk_bytes, detect_pe_file_version, load_or_seed_registry, remove_app,
    revert_to_original_executable, save_registry, upsert_app, AppEntry, AppSource,
};
use stancraft_core::updater::{
    check_github_release, download_and_install_release, AssetKind, InstallOutcome,
    ReleaseCheckResult,
};
use std::path::{Path, PathBuf};
use std::process::Command;
use tauri::{AppHandle, Emitter, Manager};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppRuntimeCard {
    pub entry: AppEntry,
    pub exists_on_disk: bool,
    pub disk_bytes: u64,
    pub process: ProcessStats,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SuiteSnapshot {
    pub paths: SuitePaths,
    pub config: SuiteConfig,
    pub apps: Vec<AppRuntimeCard>,
    pub beyondcraft_running: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AddLocalAppInput {
    pub name: String,
    pub tagline: String,
    pub description: String,
    pub category: String,
    pub executable_path: String,
    pub github_repo: Option<String>,
    pub launch_args: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct DownloadProgressPayload {
    pub app_id: String,
    pub downloaded_bytes: u64,
    pub total_bytes: Option<u64>,
}

pub fn slugify_app_id(name: &str) -> String {
    let mut slug = String::new();
    let mut prev_dash = false;
    for ch in name.trim().chars() {
        if ch.is_ascii_alphanumeric() {
            slug.push(ch.to_ascii_lowercase());
            prev_dash = false;
        } else if !prev_dash && !slug.is_empty() {
            slug.push('-');
            prev_dash = true;
        }
    }
    slug.trim_matches('-').to_string()
}

pub fn build_suite_snapshot(suite_root: &Path, appdata_root: &Path) -> CoreResult<SuiteSnapshot> {
    let paths = resolve_suite_paths(suite_root, appdata_root)?;
    let config = load_config(&paths.config_path)?;
    let registry = load_or_seed_registry(&paths)?;

    let mut apps = Vec::with_capacity(registry.apps.len());
    let mut beyondcraft_running = false;

    for entry in registry.apps {
        let exists_on_disk = entry.executable_path.exists();
        let disk_bytes = if exists_on_disk {
            compute_path_disk_bytes(&entry.executable_path)
        } else {
            0
        };
        let process = if entry.id == "beyondcraft" {
            let stats = inspect_process_tree_by_names(&["beyondcraft.exe"]);
            beyondcraft_running = stats.is_running;
            stats
        } else {
            inspect_app_process(&entry.executable_path)
        };
        apps.push(AppRuntimeCard {
            entry,
            exists_on_disk,
            disk_bytes,
            process,
        });
    }

    Ok(SuiteSnapshot {
        paths,
        config,
        apps,
        beyondcraft_running,
    })
}

pub fn register_local_app(
    suite_root: &Path,
    appdata_root: &Path,
    input: AddLocalAppInput,
) -> CoreResult<AppEntry> {
    let name = input.name.trim();
    if name.is_empty() {
        return Err(CoreError::InvalidInput("App name is required".to_string()));
    }
    let exe_path = PathBuf::from(input.executable_path.trim());
    if !exe_path.exists() || !exe_path.is_file() {
        return Err(CoreError::NotFound(format!(
            "Executable file does not exist: {}",
            exe_path.display()
        )));
    }
    let id = slugify_app_id(name);
    if id.is_empty() {
        return Err(CoreError::InvalidInput(
            "App name must include alphanumeric characters".to_string(),
        ));
    }

    let paths = resolve_suite_paths(suite_root, appdata_root)?;
    let mut registry = load_or_seed_registry(&paths)?;
    let detected_version =
        detect_pe_file_version(&exe_path).unwrap_or_else(|| "0.1.0".to_string());

    let entry = AppEntry {
        id,
        name: name.to_string(),
        tagline: if input.tagline.trim().is_empty() {
            "Local open-source application".to_string()
        } else {
            input.tagline.trim().to_string()
        },
        description: input.description.trim().to_string(),
        category: if input.category.trim().is_empty() {
            "Utility".to_string()
        } else {
            input.category.trim().to_string()
        },
        source: AppSource::LocalPath,
        executable_path: exe_path.clone(),
        original_executable_path: Some(exe_path),
        cli_path: None,
        github_repo: input
            .github_repo
            .map(|r| r.trim().to_string())
            .filter(|r| !r.is_empty()),
        installed_version: detected_version,
        latest_version: None,
        icon_key: "terminal".to_string(),
        launch_args: input.launch_args,
        pinned: false,
        updated_at: Some(Utc::now().to_rfc3339()),
    };

    upsert_app(&mut registry, entry.clone())?;
    save_registry(&paths.registry_path, &registry)?;
    Ok(entry)
}

fn current_roots() -> (PathBuf, PathBuf) {
    (discover_suite_root(), default_appdata_root())
}

#[tauri::command]
pub fn get_suite_snapshot() -> Result<SuiteSnapshot, String> {
    let (suite_root, appdata_root) = current_roots();
    build_suite_snapshot(&suite_root, &appdata_root).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn launch_app(app_id: String) -> Result<u32, String> {
    let (suite_root, appdata_root) = current_roots();
    let paths = resolve_suite_paths(&suite_root, &appdata_root).map_err(|e| e.to_string())?;
    let registry = load_or_seed_registry(&paths).map_err(|e| e.to_string())?;
    let app = registry
        .apps
        .iter()
        .find(|a| a.id == app_id)
        .ok_or_else(|| format!("App not found: {app_id}"))?;
    launch_executable(&app.executable_path, &app.launch_args).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn stop_app(app_id: String) -> Result<usize, String> {
    let (suite_root, appdata_root) = current_roots();
    let paths = resolve_suite_paths(&suite_root, &appdata_root).map_err(|e| e.to_string())?;
    let registry = load_or_seed_registry(&paths).map_err(|e| e.to_string())?;
    let app = registry
        .apps
        .iter()
        .find(|a| a.id == app_id)
        .ok_or_else(|| format!("App not found: {app_id}"))?;
    let stats = inspect_app_process(&app.executable_path);
    stop_pids(&stats.pids).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn open_app_folder(app_id: String) -> Result<(), String> {
    let (suite_root, appdata_root) = current_roots();
    let paths = resolve_suite_paths(&suite_root, &appdata_root).map_err(|e| e.to_string())?;
    let registry = load_or_seed_registry(&paths).map_err(|e| e.to_string())?;
    let app = registry
        .apps
        .iter()
        .find(|a| a.id == app_id)
        .ok_or_else(|| format!("App not found: {app_id}"))?;
    let folder = app
        .executable_path
        .parent()
        .unwrap_or(&paths.suite_root);
    Command::new("explorer.exe")
        .arg(folder)
        .spawn()
        .map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub fn open_data_folder() -> Result<(), String> {
    let (suite_root, appdata_root) = current_roots();
    let paths = resolve_suite_paths(&suite_root, &appdata_root).map_err(|e| e.to_string())?;
    Command::new("explorer.exe")
        .arg(&paths.data_root)
        .spawn()
        .map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub fn add_local_app(input: AddLocalAppInput) -> Result<AppEntry, String> {
    let (suite_root, appdata_root) = current_roots();
    register_local_app(&suite_root, &appdata_root, input).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn delete_app(app_id: String) -> Result<(), String> {
    if app_id == "beyondcraft" {
        return Err("BeyondCraft is a core suite app and cannot be removed.".to_string());
    }
    let (suite_root, appdata_root) = current_roots();
    let paths = resolve_suite_paths(&suite_root, &appdata_root).map_err(|e| e.to_string())?;
    let mut registry = load_or_seed_registry(&paths).map_err(|e| e.to_string())?;
    remove_app(&mut registry, &app_id).map_err(|e| e.to_string())?;
    save_registry(&paths.registry_path, &registry).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn check_app_update(app_id: String) -> Result<ReleaseCheckResult, String> {
    let (suite_root, appdata_root) = current_roots();
    let paths = resolve_suite_paths(&suite_root, &appdata_root).map_err(|e| e.to_string())?;
    let mut registry = load_or_seed_registry(&paths).map_err(|e| e.to_string())?;
    let app = registry
        .apps
        .iter()
        .find(|a| a.id == app_id)
        .ok_or_else(|| format!("App not found: {app_id}"))?;
    let repo = app
        .github_repo
        .clone()
        .ok_or_else(|| format!("App {app_id} does not have a GitHub repository configured"))?;
    let installed = app.installed_version.clone();

    let result = check_github_release(&repo, &installed)
        .await
        .map_err(|e| e.to_string())?;

    if let Some(entry) = registry.apps.iter_mut().find(|a| a.id == app_id) {
        entry.latest_version = Some(result.latest_version.clone());
        let _ = save_registry(&paths.registry_path, &registry);
    }

    Ok(result)
}

#[tauri::command]
pub async fn preview_github_repo(repo: String) -> Result<ReleaseCheckResult, String> {
    check_github_release(&repo, "0.0.0")
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn install_github_app(
    app_handle: AppHandle,
    repo: String,
    app_id: Option<String>,
    name: Option<String>,
    tagline: Option<String>,
) -> Result<InstallOutcome, String> {
    let (suite_root, appdata_root) = current_roots();
    let paths = resolve_suite_paths(&suite_root, &appdata_root).map_err(|e| e.to_string())?;
    let mut registry = load_or_seed_registry(&paths).map_err(|e| e.to_string())?;

    let derived_name = name
        .filter(|n| !n.trim().is_empty())
        .unwrap_or_else(|| repo.split('/').next_back().unwrap_or(&repo).to_string());
    let target_id = slugify_app_id(
        app_id
            .as_deref()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or(&derived_name),
    );
    if target_id.is_empty() {
        return Err("Invalid app_id derived from input".to_string());
    }
    let installed_ver = registry
        .apps
        .iter()
        .find(|a| a.id == target_id)
        .map(|a| a.installed_version.clone())
        .unwrap_or_else(|| "0.0.0".to_string());

    let release = check_github_release(&repo, &installed_ver)
        .await
        .map_err(|e| e.to_string())?;

    let emit_handle = app_handle.clone();
    let emit_id = target_id.clone();
    let outcome = download_and_install_release(&paths, &target_id, &release, move |dl, total| {
        let _ = emit_handle.emit(
            "stancraft://download-progress",
            DownloadProgressPayload {
                app_id: emit_id.clone(),
                downloaded_bytes: dl,
                total_bytes: total,
            },
        );
    })
    .await
    .map_err(|e| e.to_string())?;

    if outcome.asset_kind != AssetKind::ExternalInstaller {
        if let Some(existing) = registry.apps.iter_mut().find(|a| a.id == target_id) {
            if existing.original_executable_path.is_none() {
                existing.original_executable_path = Some(existing.executable_path.clone());
            }
            existing.executable_path = outcome.executable_path.clone();
            existing.source = AppSource::GitHubRelease;
            existing.installed_version = outcome.installed_version.clone();
            existing.latest_version = Some(outcome.installed_version.clone());
            existing.github_repo = Some(release.repo.clone());
            existing.updated_at = Some(Utc::now().to_rfc3339());
        } else {
            let entry = AppEntry {
                id: target_id,
                name: derived_name,
                tagline: tagline.unwrap_or_else(|| format!("Installed from GitHub ({})", release.repo)),
                description: format!("Open-source release installed via StanCraft from {}.", release.repo),
                category: "Open Source".to_string(),
                source: AppSource::GitHubRelease,
                executable_path: outcome.executable_path.clone(),
                original_executable_path: None,
                cli_path: None,
                github_repo: Some(release.repo),
                installed_version: outcome.installed_version.clone(),
                latest_version: Some(outcome.installed_version.clone()),
                icon_key: "box".to_string(),
                launch_args: Vec::new(),
                pinned: false,
                updated_at: Some(Utc::now().to_rfc3339()),
            };
            upsert_app(&mut registry, entry).map_err(|e| e.to_string())?;
        }
        save_registry(&paths.registry_path, &registry).map_err(|e| e.to_string())?;
    }

    Ok(outcome)
}

pub fn validate_installer_path(downloads_dir: &Path, raw_path: &str) -> CoreResult<PathBuf> {
    let candidate = PathBuf::from(raw_path.trim());
    if !candidate.exists() || !candidate.is_file() {
        return Err(CoreError::NotFound(format!(
            "Installer file not found: {}",
            candidate.display()
        )));
    }
    let canon_root = downloads_dir.canonicalize()?;
    let canon_file = candidate.canonicalize()?;
    if !canon_file.starts_with(&canon_root) {
        return Err(CoreError::SecurityViolation(
            "Refusing to execute installer outside StanCraft downloads directory".to_string(),
        ));
    }
    let ext_ok = canon_file
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.eq_ignore_ascii_case("msi") || e.eq_ignore_ascii_case("exe"))
        .unwrap_or(false);
    if !ext_ok {
        return Err(CoreError::SecurityViolation(
            "External installer must be a .msi or .exe file".to_string(),
        ));
    }
    Ok(canon_file)
}

#[tauri::command]
pub fn launch_external_installer(installer_path: String) -> Result<u32, String> {
    let (suite_root, appdata_root) = current_roots();
    let paths = resolve_suite_paths(&suite_root, &appdata_root).map_err(|e| e.to_string())?;
    let verified = validate_installer_path(&paths.downloads_dir, &installer_path)
        .map_err(|e| e.to_string())?;
    launch_executable(&verified, &[]).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn revert_app_to_original(app_id: String) -> Result<AppEntry, String> {
    let (suite_root, appdata_root) = current_roots();
    let paths = resolve_suite_paths(&suite_root, &appdata_root).map_err(|e| e.to_string())?;
    let mut registry = load_or_seed_registry(&paths).map_err(|e| e.to_string())?;
    let reverted = revert_to_original_executable(&mut registry, &app_id).map_err(|e| e.to_string())?;
    save_registry(&paths.registry_path, &registry).map_err(|e| e.to_string())?;
    Ok(reverted)
}

#[tauri::command]
pub fn update_suite_config(app_handle: AppHandle, config: SuiteConfig) -> Result<SuiteConfig, String> {
    let (suite_root, appdata_root) = current_roots();
    let paths = resolve_suite_paths(&suite_root, &appdata_root).map_err(|e| e.to_string())?;
    save_config(&paths.config_path, &config).map_err(|e| e.to_string())?;
    let _ = app_handle.emit("stancraft://config-changed", &config);
    Ok(config)
}

#[tauri::command]
pub fn switch_suite_storage(
    target: StorageMode,
    copy_data: bool,
    stop_running: bool,
) -> Result<SuitePaths, String> {
    let (suite_root, appdata_root) = current_roots();
    let mut bc_stats = inspect_process_tree_by_names(&["beyondcraft.exe"]);
    if bc_stats.is_running && stop_running {
        let _ = stop_pids(&bc_stats.pids);
        for _ in 0..25 {
            std::thread::sleep(std::time::Duration::from_millis(160));
            bc_stats = inspect_process_tree_by_names(&["beyondcraft.exe"]);
            if !bc_stats.is_running {
                break;
            }
        }
    }

    let next_paths = switch_storage_mode(
        &suite_root,
        &appdata_root,
        target,
        copy_data,
        bc_stats.is_running,
    )
    .map_err(|e| e.to_string())?;

    let mut cfg = load_config(&next_paths.config_path).unwrap_or_default();
    cfg.storage_mode = target;
    let _ = save_config(&next_paths.config_path, &cfg);
    Ok(next_paths)
}

#[tauri::command]
pub fn window_minimize(app_handle: AppHandle) -> Result<(), String> {
    if let Some(win) = app_handle.get_webview_window("main") {
        win.minimize().map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[tauri::command]
pub fn window_toggle_maximize(app_handle: AppHandle) -> Result<(), String> {
    if let Some(win) = app_handle.get_webview_window("main") {
        if win.is_maximized().unwrap_or(false) {
            win.unmaximize().map_err(|e| e.to_string())?;
        } else {
            win.maximize().map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}

#[tauri::command]
pub fn window_close_or_tray(app_handle: AppHandle) -> Result<(), String> {
    let (suite_root, appdata_root) = current_roots();
    let minimize_to_tray = resolve_suite_paths(&suite_root, &appdata_root)
        .and_then(|p| load_config(&p.config_path))
        .map(|c| c.minimize_to_tray)
        .unwrap_or(true);

    if let Some(win) = app_handle.get_webview_window("main") {
        if minimize_to_tray {
            win.hide().map_err(|e| e.to_string())?;
        } else {
            app_handle.exit(0);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    #[test]
    fn build_suite_snapshot_aggregates_seeded_apps_and_disk_sizes() {
        let suite = TempDir::new().expect("suite");
        let appdata = TempDir::new().expect("appdata");
        let ca_dir = suite.path().join("Craft Anything");
        fs::create_dir_all(&ca_dir).expect("mkdir");
        fs::write(ca_dir.join("craft-anything.exe"), vec![0u8; 2048]).expect("write");

        let snap = build_suite_snapshot(suite.path(), appdata.path()).expect("snapshot");
        assert!(snap.apps.iter().any(|a| a.entry.id == "beyondcraft"));
        let ca = snap
            .apps
            .iter()
            .find(|a| a.entry.id == "craft-anything")
            .expect("ca card");
        assert!(ca.exists_on_disk);
        assert_eq!(ca.disk_bytes, 2048);
    }

    #[test]
    fn register_local_app_validates_name_and_existing_executable() {
        let suite = TempDir::new().expect("suite");
        let appdata = TempDir::new().expect("appdata");

        let missing = register_local_app(
            suite.path(),
            appdata.path(),
            AddLocalAppInput {
                name: "My Tool".to_string(),
                tagline: "Test".to_string(),
                description: "Desc".to_string(),
                category: "Dev".to_string(),
                executable_path: "C:\\definitely-missing\\tool.exe".to_string(),
                github_repo: None,
                launch_args: vec![],
            },
        );
        assert!(matches!(missing, Err(CoreError::NotFound(_))));

        let exe = suite.path().join("custom.exe");
        fs::write(&exe, b"stub").expect("write");
        let added = register_local_app(
            suite.path(),
            appdata.path(),
            AddLocalAppInput {
                name: "My Custom Tool!".to_string(),
                tagline: "Fast utility".to_string(),
                description: "Local tool".to_string(),
                category: "Utility".to_string(),
                executable_path: exe.to_string_lossy().to_string(),
                github_repo: Some("owner/repo".to_string()),
                launch_args: vec![],
            },
        )
        .expect("register ok");
        assert_eq!(added.id, "my-custom-tool");
        assert_eq!(added.source, AppSource::LocalPath);
    }

    #[test]
    fn validate_installer_path_rejects_paths_outside_downloads_dir() {
        let tmp = TempDir::new().expect("tmp");
        let dl_dir = tmp.path().join("downloads");
        fs::create_dir_all(&dl_dir).expect("mkdir");
        let valid_msi = dl_dir.join("app-setup.msi");
        fs::write(&valid_msi, b"msi").expect("write msi");
        let outside = tmp.path().join("outside.exe");
        fs::write(&outside, b"exe").expect("write outside");

        assert!(validate_installer_path(&dl_dir, &valid_msi.to_string_lossy()).is_ok());
        assert!(validate_installer_path(&dl_dir, &outside.to_string_lossy()).is_err());
    }
}
