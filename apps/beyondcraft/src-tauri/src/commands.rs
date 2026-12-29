// File: apps/beyondcraft/src-tauri/src/commands.rs

use crate::adblock::{ShieldEngine, ShieldStats};
use crate::extensions::{
    download_crx3_from_cws, extract_extension_id, install_crx3_bytes, install_unpacked_folder,
    list_installed_extensions, parse_userscript_header, safe_remove_extension_dir,
    ExtensionManifestSummary,
};
use crate::hibernation::{
    enforce_process_tree_ram_cap, purge_process_tree_working_set,
    refresh_process_tree_memory_cache, BrowserMemorySnapshot,
};
use crate::importer::{
    detect_local_browsers, import_bookmarks_from_file, DetectedBrowserProfile, ImportSummary,
};
use crate::layout::{LayoutMode, LayoutRect, SidebarDrawer};
use crate::network::{
    sync_webview2_local_state_doh, validate_network_settings, NetworkSettings,
};
use crate::omnibox::{
    build_search_url, classify_input, fetch_search_suggestions, internal_page_title,
    search_engine_display_name, validate_internal_page, OmniboxAction, OmniboxSuggestion,
};
use crate::profiles::{create_profile, list_profiles, validate_profile_slug, ProfileInfo};
use crate::state::{
    should_focus_active_tab_after_overlay, BrowserState, BrowserWindowSnapshot, OverlayKind,
};
use crate::storage::{Bookmark, DownloadRecord, HistoryEntry, UserscriptRecord, WorkspaceRecord};
use crate::webview_com::{
    add_profile_extension_to_webview, find_in_tab_webview, navigate_back_webview,
    navigate_forward_webview, open_devtools_for_webview, reload_webview,
    remove_profile_extension_from_webview, set_muted_for_webview,
    set_profile_extension_enabled_on_webview, set_zoom_for_webview, MemoryProfile,
};
use chrono::Utc;
use stancraft_core::config::{save_config, SuiteConfig};
use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::Ordering;
use std::sync::Arc;
use tauri::{AppHandle, Emitter, Manager, State};
use uuid::Uuid;

fn resolve_window_id(state: &BrowserState, window_id: Option<String>) -> Result<String, String> {
    if let Some(wid) = window_id.filter(|s| !s.is_empty()) {
        return Ok(wid);
    }
    state
        .windows
        .lock()
        .expect("windows")
        .keys()
        .next()
        .cloned()
        .ok_or_else(|| "No active BeyondCraft window".to_string())
}

#[tauri::command]
pub async fn get_window_snapshot(
    state: State<'_, Arc<BrowserState>>,
    window_id: Option<String>,
) -> Result<BrowserWindowSnapshot, String> {
    let wid = resolve_window_id(&state, window_id)?;
    let _ = tokio::task::spawn_blocking(refresh_process_tree_memory_cache).await;
    state
        .build_window_snapshot(&wid)
        .ok_or_else(|| format!("Window snapshot unavailable for {wid}"))
}

#[tauri::command]
pub async fn open_tab(
    app: AppHandle,
    state: State<'_, Arc<BrowserState>>,
    window_id: Option<String>,
    url: Option<String>,
    workspace_id: Option<String>,
    activate: Option<bool>,
) -> Result<String, String> {
    let wid = resolve_window_id(&state, window_id)?;
    let target = url.unwrap_or_else(|| "beyondcraft://newtab".to_string());
    state.open_tab(&app, &wid, &target, workspace_id, activate.unwrap_or(true))
}

#[tauri::command]
pub async fn activate_tab(
    app: AppHandle,
    state: State<'_, Arc<BrowserState>>,
    window_id: Option<String>,
    tab_id: String,
) -> Result<(), String> {
    let wid = resolve_window_id(&state, window_id)?;
    state.activate_tab(&app, &wid, &tab_id);
    Ok(())
}

#[tauri::command]
pub async fn close_tab(
    app: AppHandle,
    state: State<'_, Arc<BrowserState>>,
    window_id: Option<String>,
    tab_id: String,
) -> Result<(), String> {
    let wid = resolve_window_id(&state, window_id)?;
    state.close_tab(&app, &wid, &tab_id);
    Ok(())
}

#[tauri::command]
pub async fn reopen_closed_tab(
    app: AppHandle,
    state: State<'_, Arc<BrowserState>>,
    window_id: Option<String>,
) -> Result<Option<String>, String> {
    let wid = resolve_window_id(&state, window_id)?;
    let popped = state.closed_tabs.lock().expect("closed").pop();
    if let Some(entry) = popped {
        let tid = state.open_tab(&app, &wid, &entry.url, Some(entry.workspace_id), true)?;
        Ok(Some(tid))
    } else {
        Ok(None)
    }
}

#[tauri::command]
pub async fn navigate_omnibox(
    app: AppHandle,
    state: State<'_, Arc<BrowserState>>,
    window_id: Option<String>,
    tab_id: Option<String>,
    input: String,
) -> Result<String, String> {
    let wid = resolve_window_id(&state, window_id)?;
    let engine = state.default_search_engine.read().expect("engine").clone();
    let action = classify_input(&input, &engine).map_err(|e| e.to_string())?;
    let target_url = match action {
        OmniboxAction::Navigate { url } => url,
        OmniboxAction::Search { url, .. } => url,
        OmniboxAction::InternalPage { url, .. } => url,
    };

    let active_tid = tab_id.or_else(|| {
        state
            .windows
            .lock()
            .expect("wins")
            .get(&wid)
            .and_then(|w| w.active_tab_id.clone())
    });

    if let Some(tid) = active_tid {
        let _ = state.ensure_tab_webview(&app, &wid, &tid);
        if let Some(wv) = app.get_webview(&tid) {
            if BrowserState::is_internal_url(&target_url) {
                let raw_page = target_url
                    .strip_prefix("beyondcraft://")
                    .unwrap_or("newtab");
                let page = validate_internal_page(raw_page).map_err(|e| e.to_string())?;
                let origin = if cfg!(dev) {
                    "http://localhost:1421"
                } else {
                    "http://tauri.localhost"
                };
                let app_url = url::Url::parse(&format!("{origin}/index.html#/{page}?win={wid}"))
                    .map_err(|e| e.to_string())?;
                let _ = wv.navigate(app_url);
            } else if let Ok(parsed) = url::Url::parse(&target_url) {
                let _ = wv.navigate(parsed);
            }
        }
        if let Ok(mut tabs) = state.tabs.lock() {
            if let Some(t) = tabs.get_mut(&tid) {
                t.snapshot.url = target_url.clone();
                t.snapshot.is_hibernated = false;
                t.snapshot.is_loading = !BrowserState::is_internal_url(&target_url);
                if BrowserState::is_internal_url(&target_url) {
                    let p = target_url.strip_prefix("beyondcraft://").unwrap_or("newtab");
                    t.snapshot.title = internal_page_title(p);
                }
            }
        }
        if let Ok(mut wins) = state.windows.lock() {
            if let Some(w) = wins.get_mut(&wid) {
                w.overlay = OverlayKind::None;
                w.omnibox_query.clear();
                w.omnibox_rect = None;
                w.omnibox_active_index = -1;
                w.omnibox_suggestions.clear();
            }
        }
        state.sync_window_layout(&app, &wid);
        state.focus_active_tab(&app, &wid);
        state.emit_window_state(&app, &wid);
        let st_bg = Arc::clone(&state);
        tauri::async_runtime::spawn(async move {
            st_bg.persist_session();
        });
    } else {
        let _ = state.open_tab(&app, &wid, &target_url, None, true)?;
    }

    Ok(target_url)
}

#[tauri::command]
pub async fn get_omnibox_suggestions(
    state: State<'_, Arc<BrowserState>>,
    window_id: Option<String>,
    query: String,
) -> Result<Vec<OmniboxSuggestion>, String> {
    if let Ok(wid) = resolve_window_id(&state, window_id) {
        if let Ok(mut wins) = state.windows.lock() {
            if let Some(w) = wins.get_mut(&wid) {
                w.omnibox_query = query.clone();
            }
        }
    }

    let mut out = Vec::new();
    let trimmed = query.trim();
    if trimmed.is_empty() {
        return Ok(out);
    }

    // 1. Open tabs fuzzy match
    {
        let lower = trimmed.to_ascii_lowercase();
        let tabs = state.tabs.lock().expect("tabs");
        for t in tabs.values() {
            if t.snapshot.title.to_ascii_lowercase().contains(&lower)
                || t.snapshot.url.to_ascii_lowercase().contains(&lower)
            {
                out.push(OmniboxSuggestion {
                    kind: "tab".to_string(),
                    label: t.snapshot.title.clone(),
                    url: t.snapshot.url.clone(),
                    detail: "Switch to open tab".to_string(),
                });
            }
        }
    }

    // 2. Bookmarks & History from SQLite
    if let Ok(local) = state.db.search_bookmarks_and_history(trimmed, 6) {
        for item in local {
            if !out.iter().any(|s| s.url == item.url) {
                out.push(OmniboxSuggestion {
                    kind: item.kind.clone(),
                    label: item.title,
                    url: item.url.clone(),
                    detail: item.url,
                });
            }
        }
    }

    // 3. Live autocomplete suggestions using the user's selected search engine (DuckDuckGo/Google/Bing/Brave)
    let suggest_on = *state.google_suggest_enabled.read().expect("suggest");
    if suggest_on {
        let engine = state.default_search_engine.read().expect("engine").clone();
        let engine_label = search_engine_display_name(&engine);
        let suggestions = fetch_search_suggestions(&engine, trimmed).await;
        for s in suggestions {
            let (_, search_url) = build_search_url(&engine, &s);
            out.push(OmniboxSuggestion {
                kind: "search".to_string(),
                label: s,
                url: search_url,
                detail: format!("{engine_label} Search"),
            });
        }
    }

    out.truncate(10);
    Ok(out)
}

#[tauri::command]
pub fn tab_go_back(app: AppHandle, tab_id: String) -> Result<(), String> {
    if let Some(wv) = app.get_webview(&tab_id) {
        navigate_back_webview(&wv);
    }
    Ok(())
}

#[tauri::command]
pub fn tab_go_forward(app: AppHandle, tab_id: String) -> Result<(), String> {
    if let Some(wv) = app.get_webview(&tab_id) {
        navigate_forward_webview(&wv);
    }
    Ok(())
}

#[tauri::command]
pub fn tab_reload(app: AppHandle, tab_id: String) -> Result<(), String> {
    if let Some(wv) = app.get_webview(&tab_id) {
        reload_webview(&wv);
    }
    Ok(())
}

#[tauri::command]
pub fn tab_toggle_pin(
    app: AppHandle,
    state: State<'_, Arc<BrowserState>>,
    window_id: Option<String>,
    tab_id: String,
) -> Result<(), String> {
    let wid = resolve_window_id(&state, window_id)?;
    if let Ok(mut tabs) = state.tabs.lock() {
        if let Some(t) = tabs.get_mut(&tab_id) {
            t.snapshot.is_pinned = !t.snapshot.is_pinned;
        }
    }
    state.emit_window_state(&app, &wid);
    state.persist_session();
    Ok(())
}

#[tauri::command]
pub fn tab_toggle_mute(
    app: AppHandle,
    state: State<'_, Arc<BrowserState>>,
    window_id: Option<String>,
    tab_id: String,
) -> Result<(), String> {
    let wid = resolve_window_id(&state, window_id)?;
    let next = {
        let mut tabs = state.tabs.lock().expect("tabs");
        if let Some(t) = tabs.get_mut(&tab_id) {
            t.snapshot.is_muted = !t.snapshot.is_muted;
            Some(t.snapshot.is_muted)
        } else {
            None
        }
    };
    if let (Some(muted), Some(wv)) = (next, app.get_webview(&tab_id)) {
        set_muted_for_webview(&wv, muted);
    }
    state.emit_window_state(&app, &wid);
    Ok(())
}

#[tauri::command]
pub fn tab_set_zoom(
    app: AppHandle,
    state: State<'_, Arc<BrowserState>>,
    window_id: Option<String>,
    tab_id: String,
    zoom: f64,
) -> Result<(), String> {
    let wid = resolve_window_id(&state, window_id)?;
    let clamped = zoom.clamp(0.5, 3.0);
    if let Ok(mut tabs) = state.tabs.lock() {
        if let Some(t) = tabs.get_mut(&tab_id) {
            t.snapshot.zoom_factor = clamped;
        }
    }
    if let Some(wv) = app.get_webview(&tab_id) {
        set_zoom_for_webview(&wv, clamped);
    }
    state.emit_window_state(&app, &wid);
    Ok(())
}

#[tauri::command]
pub fn tab_open_devtools(app: AppHandle, tab_id: String) -> Result<(), String> {
    if let Some(wv) = app.get_webview(&tab_id) {
        open_devtools_for_webview(&wv);
    }
    Ok(())
}

#[tauri::command]
pub fn tab_find_in_page(
    app: AppHandle,
    state: State<'_, Arc<BrowserState>>,
    window_id: Option<String>,
    query: String,
    backwards: Option<bool>,
) -> Result<(), String> {
    let wid = resolve_window_id(&state, window_id)?;
    let tid = state
        .windows
        .lock()
        .expect("wins")
        .get(&wid)
        .and_then(|w| w.active_tab_id.clone());
    if let Some(id) = tid {
        if let Some(wv) = app.get_webview(&id) {
            find_in_tab_webview(&wv, &query, backwards.unwrap_or(false));
        }
    }
    Ok(())
}

#[tauri::command]
pub async fn hibernate_tab(
    app: AppHandle,
    state: State<'_, Arc<BrowserState>>,
    tab_id: String,
) -> Result<bool, String> {
    Ok(state.hibernate_tab(&app, &tab_id))
}

#[tauri::command]
pub async fn hibernate_all_idle_tabs(
    app: AppHandle,
    state: State<'_, Arc<BrowserState>>,
) -> Result<usize, String> {
    let count = state.run_auto_hibernation(&app, true);
    let _ = purge_process_tree_working_set();
    let wids: Vec<String> = state.windows.lock().expect("wins").keys().cloned().collect();
    for wid in wids {
        state.emit_window_state(&app, &wid);
    }
    Ok(count)
}

#[tauri::command]
pub async fn purge_browser_ram(
    app: AppHandle,
    state: State<'_, Arc<BrowserState>>,
    window_id: Option<String>,
) -> Result<BrowserMemorySnapshot, String> {
    let _ = purge_process_tree_working_set();
    let wid = resolve_window_id(&state, window_id)?;
    state.emit_window_state(&app, &wid);
    state
        .build_window_snapshot(&wid)
        .map(|s| s.memory)
        .ok_or_else(|| format!("Window snapshot unavailable for {wid}"))
}

#[tauri::command]
pub async fn set_layout_mode(
    app: AppHandle,
    state: State<'_, Arc<BrowserState>>,
    window_id: Option<String>,
    mode: LayoutMode,
) -> Result<(), String> {
    let wid = resolve_window_id(&state, window_id)?;
    if let Ok(mut wins) = state.windows.lock() {
        if let Some(w) = wins.get_mut(&wid) {
            w.layout_mode = mode;
        }
    }
    state.sync_window_layout(&app, &wid);
    state.emit_window_state(&app, &wid);
    Ok(())
}

#[tauri::command]
pub async fn toggle_bookmarks_bar(
    app: AppHandle,
    state: State<'_, Arc<BrowserState>>,
    window_id: Option<String>,
) -> Result<(), String> {
    let wid = resolve_window_id(&state, window_id)?;
    if let Ok(mut wins) = state.windows.lock() {
        if let Some(w) = wins.get_mut(&wid) {
            w.show_bookmarks_bar = !w.show_bookmarks_bar;
        }
    }
    state.sync_window_layout(&app, &wid);
    state.emit_window_state(&app, &wid);
    Ok(())
}

#[tauri::command]
pub async fn set_sidebar_drawer(
    app: AppHandle,
    state: State<'_, Arc<BrowserState>>,
    window_id: Option<String>,
    drawer: SidebarDrawer,
) -> Result<(), String> {
    let wid = resolve_window_id(&state, window_id)?;
    if let Ok(mut wins) = state.windows.lock() {
        if let Some(w) = wins.get_mut(&wid) {
            w.drawer = if w.drawer == drawer {
                SidebarDrawer::None
            } else {
                drawer
            };
        }
    }
    state.sync_window_layout(&app, &wid);
    state.emit_window_state(&app, &wid);
    Ok(())
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct OmniboxPopupPayload {
    pub window_id: String,
    pub query: String,
    pub active_index: i32,
    pub suggestions: Vec<OmniboxSuggestion>,
}

#[derive(Debug, Clone, serde::Deserialize)]
pub struct SyncOmniboxPopupInput {
    pub window_id: Option<String>,
    pub open: bool,
    #[serde(default)]
    pub query: String,
    pub x: Option<f64>,
    pub y: Option<f64>,
    pub width: Option<f64>,
    pub height: Option<f64>,
    #[serde(default = "default_neg_one")]
    pub active_index: i32,
    #[serde(default)]
    pub suggestions: Vec<OmniboxSuggestion>,
}

fn default_neg_one() -> i32 {
    -1
}

#[tauri::command]
pub async fn sync_omnibox_popup(
    app: AppHandle,
    state: State<'_, Arc<BrowserState>>,
    input: SyncOmniboxPopupInput,
) -> Result<(), String> {
    let wid = resolve_window_id(&state, input.window_id)?;
    let mut needs_layout = false;
    let mut overlay_changed = false;
    let payload = OmniboxPopupPayload {
        window_id: wid.clone(),
        query: input.query.clone(),
        active_index: input.active_index,
        suggestions: input.suggestions.clone(),
    };

    if let Ok(mut wins) = state.windows.lock() {
        if let Some(w) = wins.get_mut(&wid) {
            if input.open {
                let next_rect = match (input.x, input.y, input.width, input.height) {
                    (Some(x), Some(y), Some(width), Some(height)) => Some(LayoutRect {
                        x,
                        y,
                        width,
                        height,
                    }),
                    _ => w.omnibox_rect,
                };
                if w.overlay != OverlayKind::Omnibox {
                    overlay_changed = true;
                    needs_layout = true;
                }
                if w.omnibox_rect != next_rect {
                    needs_layout = true;
                }
                w.overlay = OverlayKind::Omnibox;
                w.omnibox_query = input.query;
                w.omnibox_rect = next_rect;
                w.omnibox_active_index = input.active_index;
                w.omnibox_suggestions = input.suggestions;
            } else if w.overlay == OverlayKind::Omnibox {
                w.overlay = OverlayKind::None;
                w.omnibox_query.clear();
                w.omnibox_rect = None;
                w.omnibox_active_index = -1;
                w.omnibox_suggestions.clear();
                overlay_changed = true;
                needs_layout = true;
            }
        }
    }

    if needs_layout {
        state.sync_omnibox_overlay_only(&app, &wid);
    }
    let _ = app.emit("beyondcraft://omnibox-updated", &payload);
    if overlay_changed {
        state.emit_window_state(&app, &wid);
    }
    Ok(())
}

#[tauri::command]
pub fn get_omnibox_popup_state(
    state: State<'_, Arc<BrowserState>>,
    window_id: Option<String>,
) -> Result<OmniboxPopupPayload, String> {
    let wid = resolve_window_id(&state, window_id)?;
    let wins = state.windows.lock().expect("windows");
    let win = wins
        .get(&wid)
        .ok_or_else(|| format!("Window unavailable for {wid}"))?;
    Ok(OmniboxPopupPayload {
        window_id: wid,
        query: win.omnibox_query.clone(),
        active_index: win.omnibox_active_index,
        suggestions: win.omnibox_suggestions.clone(),
    })
}

#[tauri::command]
pub async fn set_overlay(
    app: AppHandle,
    state: State<'_, Arc<BrowserState>>,
    window_id: Option<String>,
    overlay: OverlayKind,
    omnibox_query: Option<String>,
) -> Result<(), String> {
    let wid = resolve_window_id(&state, window_id)?;
    let mut overlay_changed = false;
    let mut should_refocus_tab = false;
    if let Ok(mut wins) = state.windows.lock() {
        if let Some(w) = wins.get_mut(&wid) {
            overlay_changed = w.overlay != overlay;
            should_refocus_tab = should_focus_active_tab_after_overlay(&w.overlay, &overlay);
            w.overlay = overlay;
            if w.overlay != OverlayKind::Omnibox {
                w.omnibox_rect = None;
                w.omnibox_active_index = -1;
            }
            if let Some(q) = omnibox_query {
                w.omnibox_query = q;
            }
        }
    }
    if overlay_changed {
        state.sync_window_layout(&app, &wid);
        if should_refocus_tab {
            state.focus_active_tab(&app, &wid);
        }
    }
    state.emit_window_state(&app, &wid);
    Ok(())
}

#[tauri::command]
pub async fn toggle_split_view(
    app: AppHandle,
    state: State<'_, Arc<BrowserState>>,
    window_id: Option<String>,
    secondary_tab_id: Option<String>,
) -> Result<(), String> {
    let wid = resolve_window_id(&state, window_id)?;
    let need_new_tab = {
        let mut wins = state.windows.lock().expect("wins");
        let Some(w) = wins.get_mut(&wid) else {
            return Err("Window not found".to_string());
        };
        if w.split_tab_id.is_some() && secondary_tab_id.is_none() {
            w.split_tab_id = None;
            false
        } else if let Some(target) = secondary_tab_id {
            w.split_tab_id = Some(target);
            false
        } else {
            let other = w
                .tab_order
                .iter()
                .find(|id| Some((*id).as_str()) != w.active_tab_id.as_deref())
                .cloned();
            if let Some(o) = other {
                w.split_tab_id = Some(o);
                false
            } else {
                true
            }
        }
    };

    if need_new_tab {
        let new_tid = state.open_tab(&app, &wid, "beyondcraft://newtab", None, false)?;
        if let Ok(mut wins) = state.windows.lock() {
            if let Some(w) = wins.get_mut(&wid) {
                w.split_tab_id = Some(new_tid);
            }
        }
    } else {
        let split_target = state
            .windows
            .lock()
            .expect("wins")
            .get(&wid)
            .and_then(|w| w.split_tab_id.clone());
        if let Some(stid) = split_target {
            let _ = state.ensure_tab_webview(&app, &wid, &stid);
        }
    }

    state.sync_window_layout(&app, &wid);
    state.focus_active_tab(&app, &wid);
    state.emit_window_state(&app, &wid);
    Ok(())
}

#[tauri::command]
pub async fn switch_workspace(
    app: AppHandle,
    state: State<'_, Arc<BrowserState>>,
    window_id: Option<String>,
    workspace_id: String,
) -> Result<(), String> {
    let wid = resolve_window_id(&state, window_id)?;
    let first_tab = {
        let tabs = state.tabs.lock().expect("tabs");
        let wins = state.windows.lock().expect("wins");
        wins.get(&wid).and_then(|w| {
            w.tab_order
                .iter()
                .find(|tid| {
                    tabs.get(*tid)
                        .map(|t| t.snapshot.workspace_id == workspace_id)
                        .unwrap_or(false)
                })
                .cloned()
        })
    };

    if let Ok(mut wins) = state.windows.lock() {
        if let Some(w) = wins.get_mut(&wid) {
            w.active_workspace_id = workspace_id.clone();
            if let Some(tid) = first_tab.clone() {
                w.active_tab_id = Some(tid);
            }
        }
    }

    if let Some(tid) = first_tab {
        let _ = state.ensure_tab_webview(&app, &wid, &tid);
        state.sync_window_layout(&app, &wid);
        state.focus_active_tab(&app, &wid);
        state.emit_window_state(&app, &wid);
    } else {
        let _ = state.open_tab(&app, &wid, "beyondcraft://newtab", Some(workspace_id), true)?;
    }
    Ok(())
}

#[tauri::command]
pub fn create_workspace(
    app: AppHandle,
    state: State<'_, Arc<BrowserState>>,
    window_id: Option<String>,
    name: String,
    icon: Option<String>,
) -> Result<WorkspaceRecord, String> {
    let wid = resolve_window_id(&state, window_id)?;
    let rec = state
        .db
        .create_workspace(&name, icon.as_deref().unwrap_or("layers"))
        .map_err(|e| e.to_string())?;
    state.refresh_workspaces_cache();
    state.emit_window_state(&app, &wid);
    Ok(rec)
}

#[tauri::command]
pub async fn new_browser_window(
    app: AppHandle,
    state: State<'_, Arc<BrowserState>>,
    url: Option<String>,
) -> Result<String, String> {
    let urls = url.map(|u| vec![u]).unwrap_or_default();
    state.create_browser_window(&app, urls)
}

#[tauri::command]
pub fn launch_profile_window(profile_slug: Option<String>, incognito: bool) -> Result<(), String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let mut cmd = Command::new(exe);
    if incognito {
        cmd.arg("--incognito");
    } else if let Some(slug) = profile_slug {
        let valid = validate_profile_slug(&slug).map_err(|e| e.to_string())?;
        cmd.arg("--profile").arg(valid);
    }
    cmd.spawn().map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub fn list_browser_profiles(state: State<'_, Arc<BrowserState>>) -> Vec<ProfileInfo> {
    list_profiles(&state.paths.profiles_dir)
}

#[tauri::command]
pub fn create_browser_profile(
    state: State<'_, Arc<BrowserState>>,
    slug: String,
) -> Result<ProfileInfo, String> {
    create_profile(&state.paths.profiles_dir, &slug).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn list_bookmarks(state: State<'_, Arc<BrowserState>>) -> Result<Vec<Bookmark>, String> {
    state.db.list_bookmarks().map_err(|e| e.to_string())
}

#[derive(Debug, Clone, serde::Deserialize)]
pub struct AddBookmarkInput {
    pub window_id: Option<String>,
    pub parent_id: Option<String>,
    pub title: String,
    pub url: Option<String>,
    pub favicon_url: Option<String>,
    pub is_folder: bool,
    pub on_toolbar: bool,
}

#[tauri::command]
pub fn add_bookmark(
    app: AppHandle,
    state: State<'_, Arc<BrowserState>>,
    input: AddBookmarkInput,
) -> Result<Bookmark, String> {
    let bm = state
        .db
        .add_bookmark(
            input.parent_id.as_deref(),
            &input.title,
            input.url.as_deref(),
            input.favicon_url.as_deref(),
            input.is_folder,
            input.on_toolbar,
        )
        .map_err(|e| e.to_string())?;
    let _ = app.emit("beyondcraft://bookmarks-updated", ());
    if let Ok(wid) = resolve_window_id(&state, input.window_id) {
        state.emit_window_state(&app, &wid);
    }
    Ok(bm)
}

#[tauri::command]
pub fn delete_bookmark(
    app: AppHandle,
    state: State<'_, Arc<BrowserState>>,
    window_id: Option<String>,
    id: String,
) -> Result<(), String> {
    state.db.delete_bookmark(&id).map_err(|e| e.to_string())?;
    let _ = app.emit("beyondcraft://bookmarks-updated", ());
    if let Ok(wid) = resolve_window_id(&state, window_id) {
        state.emit_window_state(&app, &wid);
    }
    Ok(())
}

#[tauri::command]
pub fn list_history(
    state: State<'_, Arc<BrowserState>>,
    query: Option<String>,
    limit: Option<usize>,
) -> Result<Vec<HistoryEntry>, String> {
    state
        .db
        .list_history(query.as_deref(), limit.unwrap_or(200))
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn clear_history(state: State<'_, Arc<BrowserState>>) -> Result<(), String> {
    state.db.clear_history().map_err(|e| e.to_string())
}

#[tauri::command]
pub fn list_downloads(state: State<'_, Arc<BrowserState>>) -> Result<Vec<DownloadRecord>, String> {
    state.db.list_downloads().map_err(|e| e.to_string())
}

pub fn validate_download_reveal_path(
    requested: &str,
    recorded_paths: &[String],
) -> Result<PathBuf, String> {
    if requested.trim().is_empty() || requested.chars().any(|c| c.is_control()) {
        return Err("Invalid download path".to_string());
    }
    let req_canon = PathBuf::from(requested)
        .canonicalize()
        .map_err(|_| "Download file does not exist on disk".to_string())?;
    if !req_canon.is_file() {
        return Err("Download target must be a regular file".to_string());
    }
    let matched = recorded_paths.iter().any(|rec| {
        PathBuf::from(rec)
            .canonicalize()
            .map(|c| c == req_canon)
            .unwrap_or(false)
    });
    if !matched {
        return Err("Refusing to reveal path not recorded in BeyondCraft downloads".to_string());
    }
    Ok(req_canon)
}

#[tauri::command]
pub fn reveal_download_path(
    state: State<'_, Arc<BrowserState>>,
    path: String,
) -> Result<(), String> {
    let recorded: Vec<String> = state
        .db
        .list_downloads()
        .map_err(|e| e.to_string())?
        .into_iter()
        .map(|d| d.save_path)
        .collect();
    let verified = validate_download_reveal_path(&path, &recorded)?;
    Command::new("explorer.exe")
        .arg(format!("/select,{}", verified.to_string_lossy()))
        .spawn()
        .map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub fn toggle_shield(
    app: AppHandle,
    state: State<'_, Arc<BrowserState>>,
    window_id: Option<String>,
    enabled: bool,
) -> Result<ShieldStats, String> {
    state.shield_enabled.store(enabled, Ordering::Relaxed);
    let _ = state
        .db
        .set_setting("shield_enabled", if enabled { "true" } else { "false" });
    if let Ok(wid) = resolve_window_id(&state, window_id) {
        state.emit_window_state(&app, &wid);
    }
    let stats = state
        .shield
        .read()
        .expect("shield")
        .stats(enabled, state.total_blocked.load(Ordering::Relaxed));
    Ok(stats)
}

#[tauri::command]
pub fn toggle_shield_domain_allowlist(
    app: AppHandle,
    state: State<'_, Arc<BrowserState>>,
    window_id: Option<String>,
    domain: String,
    allowed: bool,
) -> Result<Vec<String>, String> {
    state
        .db
        .set_shield_domain_allowed(&domain, allowed)
        .map_err(|e| e.to_string())?;
    let updated = state.db.list_shield_allowlist().map_err(|e| e.to_string())?;
    *state.shield_allowlist.write().expect("allowlist") = updated.iter().cloned().collect();
    if let Ok(wid) = resolve_window_id(&state, window_id) {
        state.emit_window_state(&app, &wid);
    }
    Ok(updated)
}

#[tauri::command]
pub fn get_shield_config(state: State<'_, Arc<BrowserState>>) -> Result<(Vec<String>, String), String> {
    let allowlist = state.db.list_shield_allowlist().map_err(|e| e.to_string())?;
    let custom_rules = state
        .db
        .get_setting("shield_custom_rules")
        .map_err(|e| e.to_string())?
        .unwrap_or_default();
    Ok((allowlist, custom_rules))
}

#[tauri::command]
pub fn save_shield_custom_rules(
    state: State<'_, Arc<BrowserState>>,
    rules_text: String,
) -> Result<ShieldStats, String> {
    state
        .db
        .set_setting("shield_custom_rules", &rules_text)
        .map_err(|e| e.to_string())?;
    let custom: Vec<String> = rules_text.lines().map(ToOwned::to_owned).collect();
    let rebuilt = ShieldEngine::new_with_baseline(&state.paths.adblock_dir, &custom);
    let enabled = state.shield_enabled.load(Ordering::Relaxed);
    let stats = rebuilt.stats(enabled, state.total_blocked.load(Ordering::Relaxed));
    *state.shield.write().expect("shield write") = rebuilt;
    Ok(stats)
}

#[tauri::command]
pub async fn refresh_shield_filter_lists(
    state: State<'_, Arc<BrowserState>>,
) -> Result<ShieldStats, String> {
    let _count = ShieldEngine::refresh_remote_lists(&state.paths.adblock_dir)
        .await
        .map_err(|e| e.to_string())?;
    let custom: Vec<String> = state
        .db
        .get_setting("shield_custom_rules")
        .ok()
        .flatten()
        .map(|raw| raw.lines().map(ToOwned::to_owned).collect())
        .unwrap_or_default();
    let rebuilt = ShieldEngine::new_with_baseline(&state.paths.adblock_dir, &custom);
    let enabled = state.shield_enabled.load(Ordering::Relaxed);
    let stats = rebuilt.stats(enabled, state.total_blocked.load(Ordering::Relaxed));
    *state.shield.write().expect("shield") = rebuilt;
    Ok(stats)
}

fn load_disabled_extension_ids(state: &BrowserState) -> std::collections::HashSet<String> {
    state
        .db
        .get_setting("disabled_extensions")
        .ok()
        .flatten()
        .and_then(|raw| serde_json::from_str::<Vec<String>>(&raw).ok())
        .unwrap_or_default()
        .into_iter()
        .collect()
}

fn save_disabled_extension_ids(
    state: &BrowserState,
    ids: &std::collections::HashSet<String>,
) -> Result<(), String> {
    let mut sorted: Vec<String> = ids.iter().cloned().collect();
    sorted.sort();
    let json = serde_json::to_string(&sorted).map_err(|e| e.to_string())?;
    state
        .db
        .set_setting("disabled_extensions", &json)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn list_extensions(state: State<'_, Arc<BrowserState>>) -> Vec<ExtensionManifestSummary> {
    let disabled = load_disabled_extension_ids(&state);
    list_installed_extensions(&state.extensions_dir)
        .into_iter()
        .map(|mut ext| {
            ext.enabled = !disabled.contains(&ext.id);
            ext
        })
        .collect()
}

#[tauri::command]
pub async fn install_extension_from_cws(
    app: AppHandle,
    state: State<'_, Arc<BrowserState>>,
    input: String,
) -> Result<ExtensionManifestSummary, String> {
    if state.is_incognito {
        return Err("Installing extensions is disabled in Incognito mode".to_string());
    }
    let ext_id = extract_extension_id(&input).map_err(|e| e.to_string())?;
    let bytes = download_crx3_from_cws(&ext_id, "134.0.0.0")
        .await
        .map_err(|e| e.to_string())?;
    let summary = install_crx3_bytes(&ext_id, &bytes, &state.extensions_dir)
        .map_err(|e| e.to_string())?;

    let mut disabled = load_disabled_extension_ids(&state);
    if disabled.remove(&summary.id) {
        let _ = save_disabled_extension_ids(&state, &disabled);
    }

    if let Some(any_wv) = app.webviews().values().next() {
        add_profile_extension_to_webview(any_wv, &summary.install_path);
    }
    Ok(summary)
}

#[tauri::command]
pub fn install_extension_unpacked(
    app: AppHandle,
    state: State<'_, Arc<BrowserState>>,
    folder_path: String,
) -> Result<ExtensionManifestSummary, String> {
    if state.is_incognito {
        return Err("Installing extensions is disabled in Incognito mode".to_string());
    }
    let summary = install_unpacked_folder(&PathBuf::from(folder_path), &state.extensions_dir)
        .map_err(|e| e.to_string())?;
    let mut disabled = load_disabled_extension_ids(&state);
    if disabled.remove(&summary.id) {
        let _ = save_disabled_extension_ids(&state, &disabled);
    }
    if let Some(any_wv) = app.webviews().values().next() {
        add_profile_extension_to_webview(any_wv, &summary.install_path);
    }
    Ok(summary)
}

#[tauri::command]
pub fn toggle_extension_enabled(
    app: AppHandle,
    state: State<'_, Arc<BrowserState>>,
    name_or_id: String,
    enabled: bool,
) -> Result<(), String> {
    if state.is_incognito {
        return Err("Modifying extensions is disabled in Incognito mode".to_string());
    }
    let installed = list_installed_extensions(&state.extensions_dir);
    let matched = installed
        .iter()
        .find(|e| e.id == name_or_id || e.name == name_or_id);

    let mut disabled = load_disabled_extension_ids(&state);
    let persist_key = matched
        .map(|e| e.id.clone())
        .unwrap_or_else(|| name_or_id.clone());
    if enabled {
        disabled.remove(&persist_key);
    } else {
        disabled.insert(persist_key);
    }
    save_disabled_extension_ids(&state, &disabled)?;

    if let Some(any_wv) = app.webviews().values().next() {
        if let Some(ext) = matched {
            if enabled {
                add_profile_extension_to_webview(any_wv, &ext.install_path);
            }
            set_profile_extension_enabled_on_webview(any_wv, &ext.name, enabled);
            set_profile_extension_enabled_on_webview(any_wv, &ext.id, enabled);
        } else {
            set_profile_extension_enabled_on_webview(any_wv, &name_or_id, enabled);
        }
    }
    Ok(())
}

#[tauri::command]
pub fn remove_extension(
    app: AppHandle,
    state: State<'_, Arc<BrowserState>>,
    ext_id: String,
    name: String,
) -> Result<(), String> {
    if state.is_incognito {
        return Err("Removing extensions is disabled in Incognito mode".to_string());
    }
    safe_remove_extension_dir(&state.extensions_dir, &ext_id).map_err(|e| e.to_string())?;

    let mut disabled = load_disabled_extension_ids(&state);
    if disabled.remove(&ext_id) {
        let _ = save_disabled_extension_ids(&state, &disabled);
    }

    if let Some(any_wv) = app.webviews().values().next() {
        remove_profile_extension_from_webview(any_wv, &name);
        remove_profile_extension_from_webview(any_wv, &ext_id);
    }
    Ok(())
}

#[tauri::command]
pub fn list_userscripts(state: State<'_, Arc<BrowserState>>) -> Result<Vec<UserscriptRecord>, String> {
    state.db.list_userscripts().map_err(|e| e.to_string())
}

#[tauri::command]
pub fn save_userscript(
    state: State<'_, Arc<BrowserState>>,
    id: Option<String>,
    source_code: String,
    enabled: bool,
) -> Result<UserscriptRecord, String> {
    let parsed = parse_userscript_header(&source_code);
    let rec = UserscriptRecord {
        id: id.filter(|s| !s.is_empty()).unwrap_or_else(|| Uuid::new_v4().to_string()),
        name: parsed.name,
        namespace: parsed.namespace,
        version: parsed.version,
        source_code,
        enabled,
        updated_at: Utc::now().to_rfc3339(),
    };
    state.db.upsert_userscript(&rec).map_err(|e| e.to_string())?;
    state.refresh_userscripts_cache();
    Ok(rec)
}

#[tauri::command]
pub fn delete_userscript(state: State<'_, Arc<BrowserState>>, id: String) -> Result<(), String> {
    state.db.delete_userscript(&id).map_err(|e| e.to_string())?;
    state.refresh_userscripts_cache();
    Ok(())
}

#[tauri::command]
pub fn detect_importable_browsers() -> Vec<DetectedBrowserProfile> {
    detect_local_browsers()
}

#[tauri::command]
pub fn import_bookmarks(
    app: AppHandle,
    state: State<'_, Arc<BrowserState>>,
    window_id: Option<String>,
    file_path: String,
) -> Result<ImportSummary, String> {
    let summary =
        import_bookmarks_from_file(&state.db, &PathBuf::from(file_path)).map_err(|e| e.to_string())?;
    let _ = app.emit("beyondcraft://bookmarks-updated", ());
    if let Ok(wid) = resolve_window_id(&state, window_id) {
        state.emit_window_state(&app, &wid);
    }
    Ok(summary)
}

#[derive(Debug, Clone, serde::Deserialize)]
pub struct UpdateBrowserSettingsInput {
    #[serde(default)]
    pub window_id: Option<String>,
    #[serde(default)]
    pub default_search_engine: Option<String>,
    #[serde(default)]
    pub hibernation_timeout_secs: Option<u64>,
    #[serde(default)]
    pub google_suggest_enabled: Option<bool>,
    #[serde(default)]
    pub memory_profile: Option<MemoryProfile>,
    #[serde(default)]
    pub eco_mode: Option<bool>,
    #[serde(default)]
    pub max_tabs_per_window: Option<usize>,
    #[serde(default)]
    pub max_ram_budget_mb: Option<u64>,
    #[serde(default)]
    pub network_settings: Option<NetworkSettings>,
    #[serde(default)]
    pub suite_config: Option<SuiteConfig>,
}

#[tauri::command]
pub fn update_browser_settings(
    app: AppHandle,
    state: State<'_, Arc<BrowserState>>,
    input: UpdateBrowserSettingsInput,
) -> Result<(), String> {
    if let Some(eng) = input.default_search_engine {
        *state.default_search_engine.write().expect("engine") = eng.clone();
        let _ = state.db.set_setting("default_search_engine", &eng);
    }
    if let Some(timeout) = input.hibernation_timeout_secs {
        state.hibernation_timeout_secs.store(timeout, Ordering::Relaxed);
        let _ = state
            .db
            .set_setting("hibernation_timeout_secs", &timeout.to_string());
    }
    if let Some(sug) = input.google_suggest_enabled {
        *state.google_suggest_enabled.write().expect("suggest") = sug;
        let _ = state
            .db
            .set_setting("google_suggest_enabled", if sug { "true" } else { "false" });
    }
    let resolved_profile = input.memory_profile.or_else(|| {
        input.eco_mode.map(|eco| {
            if eco {
                MemoryProfile::UltraLite
            } else {
                MemoryProfile::TurboLite
            }
        })
    });
    if let Some(profile) = resolved_profile {
        *state.memory_profile.write().expect("memory_profile") = profile;
        let _ = state.db.set_setting("memory_profile", profile.as_str());
        let _ = state.db.set_setting(
            "eco_mode",
            if matches!(profile, MemoryProfile::UltraLite | MemoryProfile::EcoCpu) {
                "true"
            } else {
                "false"
            },
        );
    }
    if let Some(max_tabs) = input.max_tabs_per_window {
        let clamped = max_tabs.min(50);
        state.max_tabs_per_window.store(clamped, Ordering::Relaxed);
        let _ = state
            .db
            .set_setting("max_tabs_per_window", &clamped.to_string());
    }
    if let Some(budget) = input.max_ram_budget_mb {
        let clamped = if budget == 0 { 0 } else { budget.clamp(50, 512) };
        state.max_ram_budget_mb.store(clamped, Ordering::Relaxed);
        let _ = state
            .db
            .set_setting("max_ram_budget_mb", &clamped.to_string());
        let _ = enforce_process_tree_ram_cap(clamped);
    }
    if let Some(raw_net) = input.network_settings {
        let validated = validate_network_settings(&raw_net).map_err(|e| e.to_string())?;
        let changed = {
            let mut cur = state.network_settings.write().expect("network");
            let diff = *cur != validated;
            *cur = validated.clone();
            diff
        };
        if !state.is_incognito {
            if let Ok(serialized) = serde_json::to_string(&validated) {
                let _ = state.db.set_setting("network_settings", &serialized);
            }
        }
        sync_webview2_local_state_doh(&state.env_spec.data_directory, &validated)
            .map_err(|e| e.to_string())?;
        if changed {
            state.network_restart_required.store(true, Ordering::Relaxed);
        }
    }
    if let Some(cfg) = input.suite_config {
        save_config(&state.paths.config_path, &cfg).map_err(|e| e.to_string())?;
        *state.suite_config.write().expect("suite_config") = cfg;
    }
    let all_wids: Vec<String> = state.windows.lock().expect("windows").keys().cloned().collect();
    if all_wids.is_empty() {
        if let Ok(wid) = resolve_window_id(&state, input.window_id) {
            state.emit_window_state(&app, &wid);
        }
    } else {
        for wid in all_wids {
            state.emit_window_state(&app, &wid);
        }
    }
    Ok(())
}

#[tauri::command]
pub fn dismiss_window_notice(
    app: AppHandle,
    state: State<'_, Arc<BrowserState>>,
    window_id: Option<String>,
) -> Result<(), String> {
    let wid = resolve_window_id(&state, window_id)?;
    if let Ok(mut wins) = state.windows.lock() {
        if let Some(w) = wins.get_mut(&wid) {
            w.notice = None;
        }
    }
    state.emit_window_state(&app, &wid);
    Ok(())
}

#[tauri::command]
pub async fn browser_window_minimize(app: AppHandle, window_id: String) -> Result<(), String> {
    if let Some(w) = app.get_window(&window_id) {
        w.minimize().map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[tauri::command]
pub async fn browser_window_toggle_maximize(
    app: AppHandle,
    window_id: String,
) -> Result<(), String> {
    if let Some(w) = app.get_window(&window_id) {
        if w.is_maximized().unwrap_or(false) {
            w.unmaximize().map_err(|e| e.to_string())?;
        } else {
            w.maximize().map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}

#[tauri::command]
pub async fn browser_window_close(
    app: AppHandle,
    state: State<'_, Arc<BrowserState>>,
    window_id: String,
) -> Result<(), String> {
    state.close_browser_window(&app, &window_id);
    Ok(())
}

#[tauri::command]
pub async fn relaunch_browser(
    app: AppHandle,
    state: State<'_, Arc<BrowserState>>,
) -> Result<(), String> {
    state.relaunch_profile(&app)
}

#[tauri::command]
pub fn browser_window_start_dragging(app: AppHandle, window_id: String) -> Result<(), String> {
    if let Some(w) = app.get_window(&window_id) {
        w.start_dragging().map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    #[test]
    fn validate_download_reveal_path_blocks_unrecorded_files_and_accepts_recorded_file() {
        let tmp = TempDir::new().expect("tmp");
        let good = tmp.path().join("report.pdf");
        let other = tmp.path().join("secret.txt");
        fs::write(&good, b"ok").expect("write good");
        fs::write(&other, b"nope").expect("write other");

        let recorded = vec![good.to_string_lossy().to_string()];
        assert!(validate_download_reveal_path(&good.to_string_lossy(), &recorded).is_ok());
        assert!(validate_download_reveal_path(&other.to_string_lossy(), &recorded).is_err());
        assert!(validate_download_reveal_path("C:\\nonexistent.exe", &recorded).is_err());
    }
}
