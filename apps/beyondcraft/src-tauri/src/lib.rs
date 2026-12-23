// File: apps/beyondcraft/src-tauri/src/lib.rs

pub mod adblock;
pub mod commands;
pub mod extensions;
pub mod hibernation;
pub mod importer;
pub mod layout;
pub mod omnibox;
pub mod profiles;
pub mod storage;
pub mod state;
pub mod webview_com;

use crate::extensions::list_installed_extensions;
use crate::profiles::{
    parse_launch_args, pipe_name_for_profile, send_single_instance_message,
    start_single_instance_server, SingleInstanceMessage,
};
use crate::state::BrowserState;
use crate::webview_com::add_profile_extension_to_webview;
use stancraft_core::paths::{default_appdata_root, discover_suite_root, resolve_suite_paths};
use std::sync::Arc;
use tauri::Manager;

pub fn run() {
    let launch_args = parse_launch_args(std::env::args()).unwrap_or(profiles::LaunchArgs {
        profile_slug: "default".to_string(),
        incognito: false,
        initial_urls: Vec::new(),
    });

    // Per-profile single-instance Named Pipe check (skipped for ephemeral --incognito windows)
    let pipe_name = pipe_name_for_profile(&launch_args.profile_slug);
    if !launch_args.incognito {
        let forwarded = tauri::async_runtime::block_on(send_single_instance_message(
            &pipe_name,
            &SingleInstanceMessage {
                urls: launch_args.initial_urls.clone(),
                focus: true,
            },
        ));
        if forwarded {
            return;
        }
    }

    let suite_root = discover_suite_root();
    let appdata_root = default_appdata_root();
    let paths = resolve_suite_paths(&suite_root, &appdata_root)
        .expect("Failed to resolve StanCraft portable/AppData paths");

    let state = BrowserState::new(paths, launch_args.profile_slug.clone(), launch_args.incognito)
        .expect("Failed to initialize BeyondCraft BrowserState");

    let initial_urls = launch_args.initial_urls;
    let is_incognito = launch_args.incognito;
    let state_for_setup = Arc::clone(&state);

    tauri::Builder::default()
        .manage(state)
        .setup(move |app| {
            let handle = app.handle().clone();

            // Determine initial tabs (CLI args > saved session > beyondcraft://newtab)
            let start_urls = if !initial_urls.is_empty() {
                initial_urls
            } else if !is_incognito {
                let saved = state_for_setup.db.load_session_tabs().unwrap_or_default();
                if saved.is_empty() {
                    vec!["beyondcraft://newtab".to_string()]
                } else {
                    saved.into_iter().map(|t| t.url).take(12).collect()
                }
            } else {
                vec!["beyondcraft://newtab".to_string()]
            };

            let first_wid = state_for_setup
                .create_browser_window(&handle, start_urls)
                .map_err(std::io::Error::other)?;

            // Load persisted MV3 extensions into WebView2 profile
            if let Some(top_wv) = handle.get_webview(&format!("{first_wid}-top")) {
                for ext in list_installed_extensions(&state_for_setup.extensions_dir) {
                    add_profile_extension_to_webview(&top_wv, &ext.install_path);
                }
            }

            // Start per-profile single-instance Named Pipe listener
            if !is_incognito {
                let st_pipe = Arc::clone(&state_for_setup);
                let app_pipe = handle.clone();
                start_single_instance_server(pipe_name, move |msg| {
                    let target_wid = st_pipe
                        .windows
                        .lock()
                        .ok()
                        .and_then(|w| w.keys().next().cloned());
                    if let Some(wid) = target_wid {
                        if msg.focus {
                            if let Some(win) = app_pipe.get_window(&wid) {
                                let _ = win.unminimize();
                                let _ = win.set_focus();
                            }
                        }
                        for url in msg.urls {
                            let _ = st_pipe.open_tab(&app_pipe, &wid, &url, None, true);
                        }
                    }
                });
            }

            // Start native tab auto-hibernation scheduler (checks every 30s)
            let st_hib = Arc::clone(&state_for_setup);
            let app_hib = handle.clone();
            tauri::async_runtime::spawn(async move {
                let mut interval = tokio::time::interval(std::time::Duration::from_secs(30));
                loop {
                    interval.tick().await;
                    let _ = st_hib.run_auto_hibernation(&app_hib, false);
                }
            });

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_window_snapshot,
            commands::open_tab,
            commands::activate_tab,
            commands::close_tab,
            commands::reopen_closed_tab,
            commands::navigate_omnibox,
            commands::get_omnibox_suggestions,
            commands::tab_go_back,
            commands::tab_go_forward,
            commands::tab_reload,
            commands::tab_toggle_pin,
            commands::tab_toggle_mute,
            commands::tab_set_zoom,
            commands::tab_open_devtools,
            commands::tab_find_in_page,
            commands::hibernate_tab,
            commands::hibernate_all_idle_tabs,
            commands::set_layout_mode,
            commands::toggle_bookmarks_bar,
            commands::set_sidebar_drawer,
            commands::set_overlay,
            commands::toggle_split_view,
            commands::switch_workspace,
            commands::create_workspace,
            commands::new_browser_window,
            commands::launch_profile_window,
            commands::list_browser_profiles,
            commands::create_browser_profile,
            commands::list_bookmarks,
            commands::add_bookmark,
            commands::delete_bookmark,
            commands::list_history,
            commands::clear_history,
            commands::list_downloads,
            commands::reveal_download_path,
            commands::toggle_shield,
            commands::toggle_shield_domain_allowlist,
            commands::get_shield_config,
            commands::save_shield_custom_rules,
            commands::refresh_shield_filter_lists,
            commands::list_extensions,
            commands::install_extension_from_cws,
            commands::install_extension_unpacked,
            commands::toggle_extension_enabled,
            commands::remove_extension,
            commands::list_userscripts,
            commands::save_userscript,
            commands::delete_userscript,
            commands::detect_importable_browsers,
            commands::import_bookmarks,
            commands::update_browser_settings,
            commands::browser_window_minimize,
            commands::browser_window_toggle_maximize,
            commands::browser_window_close,
            commands::browser_window_start_dragging,
        ])
        .run(tauri::generate_context!())
        .expect("error while running BeyondCraft Browser");
}
