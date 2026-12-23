// File: apps/stancraft/src-tauri/src/lib.rs

pub mod commands;
pub mod tray;

use stancraft_core::config::load_config;
use stancraft_core::paths::{default_appdata_root, discover_suite_root, resolve_suite_paths};
use tauri::WindowEvent;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .on_window_event(|window, event| {
            if window.label() == "main" {
                if let WindowEvent::CloseRequested { api, .. } = event {
                    let suite_root = discover_suite_root();
                    let appdata_root = default_appdata_root();
                    let minimize_to_tray = resolve_suite_paths(&suite_root, &appdata_root)
                        .and_then(|p| load_config(&p.config_path))
                        .map(|c| c.minimize_to_tray)
                        .unwrap_or(true);
                    if minimize_to_tray {
                        api.prevent_close();
                        let _ = window.hide();
                    }
                }
            }
        })
        .setup(|app| {
            tray::setup_tray(app.handle())?;
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_suite_snapshot,
            commands::launch_app,
            commands::stop_app,
            commands::open_app_folder,
            commands::open_data_folder,
            commands::add_local_app,
            commands::delete_app,
            commands::check_app_update,
            commands::preview_github_repo,
            commands::install_github_app,
            commands::launch_external_installer,
            commands::revert_app_to_original,
            commands::update_suite_config,
            commands::switch_suite_storage,
            commands::window_minimize,
            commands::window_toggle_maximize,
            commands::window_close_or_tray,
        ])
        .run(tauri::generate_context!())
        .expect("error while running StanCraft Launcher");
}
