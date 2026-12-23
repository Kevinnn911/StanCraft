// File: apps/stancraft/src-tauri/src/tray.rs

use stancraft_core::monitor::launch_executable;
use stancraft_core::paths::{default_appdata_root, discover_suite_root, resolve_suite_paths};
use stancraft_core::registry::load_or_seed_registry;
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager};

pub fn setup_tray(app: &AppHandle) -> tauri::Result<()> {
    let show_item = MenuItem::with_id(app, "tray_show", "Show StanCraft", true, None::<&str>)?;
    let sep1 = PredefinedMenuItem::separator(app)?;
    let launch_bc = MenuItem::with_id(
        app,
        "tray_launch_beyondcraft",
        "Launch BeyondCraft",
        true,
        None::<&str>,
    )?;
    let launch_ca = MenuItem::with_id(
        app,
        "tray_launch_craft_anything",
        "Launch Craft Anything",
        true,
        None::<&str>,
    )?;
    let sep2 = PredefinedMenuItem::separator(app)?;
    let quit_item = MenuItem::with_id(app, "tray_quit", "Quit StanCraft", true, None::<&str>)?;

    let menu = Menu::with_items(
        app,
        &[&show_item, &sep1, &launch_bc, &launch_ca, &sep2, &quit_item],
    )?;

    let mut builder = TrayIconBuilder::with_id("stancraft-tray")
        .menu(&menu)
        .tooltip("StanCraft Suite Launcher")
        .on_menu_event(|app_handle, event| match event.id.as_ref() {
            "tray_show" => {
                if let Some(win) = app_handle.get_webview_window("main") {
                    let _ = win.show();
                    let _ = win.unminimize();
                    let _ = win.set_focus();
                }
            }
            "tray_launch_beyondcraft" => {
                launch_seeded_app_by_id("beyondcraft");
            }
            "tray_launch_craft_anything" => {
                launch_seeded_app_by_id("craft-anything");
            }
            "tray_quit" => {
                app_handle.exit(0);
            }
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                if let Some(win) = tray.app_handle().get_webview_window("main") {
                    let _ = win.show();
                    let _ = win.unminimize();
                    let _ = win.set_focus();
                }
            }
        });

    if let Some(icon) = app.default_window_icon().cloned() {
        builder = builder.icon(icon);
    }

    builder.build(app)?;
    Ok(())
}

fn launch_seeded_app_by_id(app_id: &str) {
    let suite_root = discover_suite_root();
    let appdata_root = default_appdata_root();
    if let Ok(paths) = resolve_suite_paths(&suite_root, &appdata_root) {
        if let Ok(registry) = load_or_seed_registry(&paths) {
            if let Some(app) = registry.apps.iter().find(|a| a.id == app_id) {
                let _ = launch_executable(&app.executable_path, &app.launch_args);
            }
        }
    }
}
