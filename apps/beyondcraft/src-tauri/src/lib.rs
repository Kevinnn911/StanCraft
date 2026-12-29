// File: apps/beyondcraft/src-tauri/src/lib.rs

pub mod adblock;
pub mod commands;
pub mod extensions;
pub mod hibernation;
pub mod importer;
pub mod layout;
pub mod network;
pub mod omnibox;
pub mod profiles;
pub mod storage;
pub mod state;
pub mod webview_com;

use crate::extensions::list_installed_extensions;
use crate::omnibox::{classify_input, OmniboxAction};
#[cfg(windows)]
use crate::profiles::{bind_primary_instance_pipe, serve_primary_instance_pipe};
use crate::profiles::{
    parse_launch_args, pipe_name_for_profile, send_single_instance_message, wait_for_process_exit,
    SingleInstanceMessage,
};
use crate::state::BrowserState;
use crate::webview_com::add_profile_extension_to_webview;
use stancraft_core::paths::{default_appdata_root, discover_suite_root, resolve_suite_paths};
use std::collections::HashSet;
use std::sync::Arc;
use tauri::Manager;

fn sanitize_external_launch_urls(raw_urls: Vec<String>, default_engine: &str) -> Vec<String> {
    raw_urls
        .into_iter()
        .filter_map(|raw| match classify_input(&raw, default_engine).ok()? {
            OmniboxAction::Navigate { url }
            | OmniboxAction::Search { url, .. }
            | OmniboxAction::InternalPage { url, .. } => Some(url),
        })
        .collect()
}

pub fn run() {
    let launch_args = match parse_launch_args(std::env::args()) {
        Ok(args) => args,
        Err(err) => {
            eprintln!("[BeyondCraft] Invalid launch arguments: {err}");
            return;
        }
    };

    // If relaunched via Settings "Save & Restart", wait for the previous instance to exit cleanly
    if let Some(old_pid) = launch_args.wait_pid {
        wait_for_process_exit(old_pid, 6000);
    }

    // Acquire per-profile single-instance Named Pipe lock BEFORE opening SQLite or WebView2
    let pipe_name = pipe_name_for_profile(&launch_args.profile_slug);
    #[cfg(windows)]
    let mut primary_pipe = if !launch_args.incognito {
        match tauri::async_runtime::block_on(async { bind_primary_instance_pipe(&pipe_name) }) {
            Some(server) => Some(server),
            None => {
                let _ = tauri::async_runtime::block_on(send_single_instance_message(
                    &pipe_name,
                    &SingleInstanceMessage {
                        urls: launch_args.initial_urls.clone(),
                        focus: true,
                    },
                ));
                return;
            }
        }
    } else {
        None
    };

    let suite_root = discover_suite_root();
    let appdata_root = default_appdata_root();
    let paths = resolve_suite_paths(&suite_root, &appdata_root)
        .expect("Failed to resolve StanCraft portable/AppData paths");

    let state = BrowserState::new(paths, launch_args.profile_slug.clone(), launch_args.incognito)
        .expect("Failed to initialize BeyondCraft BrowserState");

    let default_engine = state
        .default_search_engine
        .read()
        .expect("engine")
        .clone();
    let initial_urls = sanitize_external_launch_urls(launch_args.initial_urls, &default_engine);
    let is_incognito = launch_args.incognito;
    let state_for_setup = Arc::clone(&state);

    tauri::Builder::default()
        .manage(state)
        .setup(move |app| {
            let handle = app.handle().clone();

            // Determine initial tabs (validated CLI args > saved session with full metadata > beyondcraft://newtab)
            let first_wid = if !initial_urls.is_empty() {
                state_for_setup
                    .create_browser_window(&handle, initial_urls)
                    .map_err(std::io::Error::other)?
            } else if !is_incognito {
                let saved: Vec<_> = state_for_setup
                    .db
                    .load_session_tabs()
                    .unwrap_or_default()
                    .into_iter()
                    .take(12)
                    .collect();
                if saved.is_empty() {
                    state_for_setup
                        .create_browser_window(&handle, vec!["beyondcraft://newtab".to_string()])
                        .map_err(std::io::Error::other)?
                } else {
                    state_for_setup
                        .create_browser_window_from_saved(&handle, saved)
                        .map_err(std::io::Error::other)?
                }
            } else {
                state_for_setup
                    .create_browser_window(&handle, vec!["beyondcraft://newtab".to_string()])
                    .map_err(std::io::Error::other)?
            };

            // Load enabled persisted MV3 extensions into WebView2 profile (skip Incognito & disabled IDs)
            if !is_incognito {
                let disabled: HashSet<String> = state_for_setup
                    .db
                    .get_setting("disabled_extensions")
                    .ok()
                    .flatten()
                    .and_then(|raw| serde_json::from_str::<Vec<String>>(&raw).ok())
                    .unwrap_or_default()
                    .into_iter()
                    .collect();

                if let Some(top_wv) = handle.get_webview(&format!("{first_wid}-top")) {
                    for ext in list_installed_extensions(&state_for_setup.extensions_dir) {
                        if !disabled.contains(&ext.id) {
                            add_profile_extension_to_webview(&top_wv, &ext.install_path);
                        }
                    }
                }
            }

            // Serve already-bound per-profile Named Pipe listener, dispatching UI actions on main thread
            #[cfg(windows)]
            if let Some(bound_server) = primary_pipe.take() {
                let st_pipe = Arc::clone(&state_for_setup);
                let app_pipe = handle.clone();
                serve_primary_instance_pipe(bound_server, pipe_name, move |msg| {
                    let engine = st_pipe
                        .default_search_engine
                        .read()
                        .map(|g| g.clone())
                        .unwrap_or_else(|_| "google".to_string());
                    let safe_urls = sanitize_external_launch_urls(msg.urls, &engine);
                    let focus = msg.focus;
                    let target_wid = st_pipe
                        .windows
                        .lock()
                        .ok()
                        .and_then(|w| w.keys().next().cloned());
                    if let Some(wid) = target_wid {
                        if focus {
                            let app_focus = app_pipe.clone();
                            let wid_focus = wid.clone();
                            let _ = app_pipe.run_on_main_thread(move || {
                                if let Some(win) = app_focus.get_window(&wid_focus) {
                                    let _ = win.unminimize();
                                    let _ = win.set_focus();
                                }
                            });
                        }
                        for url in safe_urls {
                            let _ = st_pipe.open_tab(&app_pipe, &wid, &url, None, true);
                        }
                    }
                });
            }

            // Start Zero-Lag Memory Hygiene & Non-Blocking Telemetry loop
            let st_hib = Arc::clone(&state_for_setup);
            let app_hib = handle.clone();
            let init_wid = first_wid.clone();
            tauri::async_runtime::spawn(async move {
                // One-shot non-rendering infrastructure trim 2s after boot (NEVER evicts active
                // Renderer/GPU working set so first-click & first-scroll are 0ms fault-free!)
                tokio::time::sleep(std::time::Duration::from_secs(2)).await;
                let init_budget = st_hib
                    .max_ram_budget_mb
                    .load(std::sync::atomic::Ordering::Relaxed);
                let _ = tokio::task::spawn_blocking(move || {
                    if init_budget > 0 {
                        let _ = crate::hibernation::enforce_process_tree_ram_cap(init_budget);
                    } else {
                        let _ = crate::hibernation::trim_infrastructure_processes();
                    }
                    let _ = crate::hibernation::refresh_process_tree_memory_cache();
                })
                .await;
                st_hib.emit_window_state(&app_hib, &init_wid);

                let mut interval = tokio::time::interval(std::time::Duration::from_secs(2));
                interval.tick().await;
                let mut tick_count = 0u64;
                loop {
                    interval.tick().await;
                    tick_count += 1;

                    if st_hib
                        .is_minimized
                        .load(std::sync::atomic::Ordering::Relaxed)
                    {
                        continue;
                    }

                    // Refresh cached process-tree RAM telemetry off the UI/IPC thread every 4s
                    if tick_count.is_multiple_of(2) {
                        let _ = tokio::task::spawn_blocking(
                            crate::hibernation::refresh_process_tree_memory_cache,
                        )
                        .await;
                    }

                    let budget_mb = st_hib
                        .max_ram_budget_mb
                        .load(std::sync::atomic::Ordering::Relaxed);
                    if budget_mb > 0 {
                        let rep = tokio::task::spawn_blocking(move || {
                            crate::hibernation::enforce_process_tree_ram_cap(budget_mb)
                        })
                        .await
                        .unwrap_or_default();
                        let high_water = budget_mb.saturating_sub(8) * 1024 * 1024;
                        if rep.total_private_bytes >= high_water {
                            let discarded = st_hib.run_auto_hibernation(&app_hib, true);
                            if discarded > 0 {
                                let _ = tokio::task::spawn_blocking(move || {
                                    crate::hibernation::enforce_process_tree_ram_cap(budget_mb)
                                })
                                .await;
                            }
                        }
                    } else {
                        // In Turbo Lite (uncapped default):
                        // 1. Every 10s (with 25s cooldown), if heavy streaming/SPA portals push RAM
                        //    above 150 MB, pulse Chromium's native GC + image/MSE cache eviction +
                        //    infrastructure-only trim (zero active Renderer/GPU page faults!).
                        let relief_triggered = if tick_count.is_multiple_of(5) {
                            st_hib.run_high_water_memory_relief(
                                &app_hib,
                                crate::hibernation::HIGH_WATER_RELIEF_MB,
                            )
                        } else {
                            false
                        };
                        // 2. Every 20s on normal tabs, gently reclaim only idle infrastructure
                        //    processes off the UI thread without touching active Renderer or GPU.
                        if !relief_triggered && tick_count.is_multiple_of(10) {
                            let _ = tokio::task::spawn_blocking(
                                crate::hibernation::trim_infrastructure_processes,
                            )
                            .await;
                        }
                    }

                    // Time-based hibernation check every 10s (5 * 2s)
                    if tick_count.is_multiple_of(5) {
                        let _ = st_hib.run_auto_hibernation(&app_hib, false);
                    }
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
            commands::purge_browser_ram,
            commands::set_layout_mode,
            commands::toggle_bookmarks_bar,
            commands::set_sidebar_drawer,
            commands::set_overlay,
            commands::sync_omnibox_popup,
            commands::get_omnibox_popup_state,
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
            commands::dismiss_window_notice,
            commands::browser_window_minimize,
            commands::browser_window_toggle_maximize,
            commands::browser_window_close,
            commands::browser_window_start_dragging,
            commands::relaunch_browser,
        ])
        .run(tauri::generate_context!())
        .expect("error while running BeyondCraft Browser");
}
