// File: apps/stancraft/src-tauri/src/lib.rs

pub mod commands;
pub mod tray;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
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
