// File: apps/beyondcraft/src-tauri/src/state.rs

use crate::adblock::{ShieldEngine, ShieldStats};
use crate::hibernation::{
    collect_browser_memory_snapshot, enforce_process_tree_ram_cap, purge_process_tree_working_set,
    sample_fresh_process_tree_private_bytes, select_hibernation_candidates,
    set_process_tree_efficiency_mode, should_trigger_high_water_relief,
    trim_infrastructure_processes, BrowserMemorySnapshot, HibernationCandidateInput,
    HIGH_WATER_RELIEF_COOLDOWN_SECS,
};
use crate::layout::{compute_window_layout, LayoutMode, LayoutRect, SidebarDrawer, WindowLayoutConfig};
use crate::network::{sync_webview2_local_state_doh, validate_network_settings, NetworkSettings};
use crate::omnibox::OmniboxSuggestion;
use crate::storage::{BrowserDb, SavedTabRecord, UserscriptRecord, WorkspaceRecord};
use crate::webview_com::{
    apply_lean_webview_settings, attach_chrome_accelerator_hook, attach_tab_com_hooks,
    build_canonical_env_spec_with_network, capture_tab_scroll_y, configure_webview_builder,
    focus_webview, raise_overlay_webview, resume_tab_webview, set_memory_usage_target_level,
    set_muted_for_webview, set_webview_clipsiblings, set_webview_visible, set_zoom_for_webview,
    MemoryProfile, WebViewEnvSpec,
};
use serde::{Deserialize, Serialize};
use stancraft_core::config::{load_config, SuiteConfig};
use stancraft_core::paths::SuitePaths;
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, RwLock};
use std::time::Instant;
use tauri::{AppHandle, Emitter, LogicalPosition, LogicalSize, Manager, WebviewUrl, WindowEvent};
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum OverlayKind {
    #[default]
    None,
    Omnibox,
    CommandPalette,
    Shield,
    Performance,
    Profiles,
    Find,
    Extensions,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TabSnapshot {
    pub id: String,
    pub window_id: String,
    pub workspace_id: String,
    pub title: String,
    pub url: String,
    pub favicon_url: Option<String>,
    pub is_loading: bool,
    pub can_go_back: bool,
    pub can_go_forward: bool,
    pub is_pinned: bool,
    pub is_muted: bool,
    pub is_audible: bool,
    pub is_hibernated: bool,
    pub zoom_factor: f64,
    pub blocked_count: u64,
}

pub struct TabRuntime {
    pub snapshot: TabSnapshot,
    pub last_active_at: Instant,
    pub saved_scroll_y: f64,
}

#[derive(Debug, Clone, Copy)]
pub struct TabEvictionMeta {
    pub is_pinned: bool,
    pub is_audible: bool,
    pub is_hibernated: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClosedTabEntry {
    pub workspace_id: String,
    pub url: String,
    pub title: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BrowserWindowSnapshot {
    pub window_id: String,
    pub active_tab_id: Option<String>,
    pub split_tab_id: Option<String>,
    pub active_workspace_id: String,
    pub layout_mode: LayoutMode,
    pub show_bookmarks_bar: bool,
    pub drawer: SidebarDrawer,
    pub overlay: OverlayKind,
    pub omnibox_query: String,
    pub tabs: Vec<TabSnapshot>,
    pub workspaces: Vec<WorkspaceRecord>,
    pub suite_config: SuiteConfig,
    pub profile_slug: String,
    pub is_incognito: bool,
    pub shield: ShieldStats,
    pub memory: BrowserMemorySnapshot,
    pub default_search_engine: String,
    pub hibernation_timeout_secs: u64,
    pub google_suggest_enabled: bool,
    pub memory_profile: MemoryProfile,
    pub eco_mode: bool,
    pub max_tabs_per_window: usize,
    pub max_ram_budget_mb: u64,
    pub network_settings: NetworkSettings,
    pub network_restart_required: bool,
    pub notice: Option<String>,
}

pub struct WindowRuntime {
    pub window_id: String,
    pub active_tab_id: Option<String>,
    pub split_tab_id: Option<String>,
    pub active_workspace_id: String,
    pub layout_mode: LayoutMode,
    pub show_bookmarks_bar: bool,
    pub drawer: SidebarDrawer,
    pub overlay: OverlayKind,
    pub omnibox_query: String,
    pub omnibox_rect: Option<LayoutRect>,
    pub omnibox_active_index: i32,
    pub omnibox_suggestions: Vec<OmniboxSuggestion>,
    pub notice: Option<String>,
    pub width: f64,
    pub height: f64,
    pub split_ratio: f64,
    pub tab_order: Vec<String>,
}

pub struct BrowserState {
    pub paths: SuitePaths,
    pub profile_slug: String,
    pub profile_dir: PathBuf,
    pub extensions_dir: PathBuf,
    pub is_incognito: bool,
    pub env_spec: WebViewEnvSpec,
    pub db: Arc<BrowserDb>,
    pub shield: RwLock<ShieldEngine>,
    pub shield_enabled: AtomicBool,
    pub shield_allowlist: RwLock<HashSet<String>>,
    pub total_blocked: AtomicU64,
    pub default_search_engine: RwLock<String>,
    pub hibernation_timeout_secs: AtomicU64,
    pub google_suggest_enabled: RwLock<bool>,
    pub network_settings: RwLock<NetworkSettings>,
    pub network_restart_required: AtomicBool,
    pub memory_profile: RwLock<MemoryProfile>,
    pub max_tabs_per_window: AtomicUsize,
    pub max_ram_budget_mb: AtomicU64,
    pub is_minimized: AtomicBool,
    pub suite_config: RwLock<SuiteConfig>,
    pub workspaces_cache: RwLock<Vec<WorkspaceRecord>>,
    pub enabled_userscripts: RwLock<Vec<UserscriptRecord>>,
    pub windows: Mutex<HashMap<String, WindowRuntime>>,
    pub tabs: Mutex<HashMap<String, TabRuntime>>,
    pub closed_tabs: Mutex<Vec<ClosedTabEntry>>,
    pub emit_pending: Mutex<HashSet<String>>,
    pub trim_generation: AtomicU64,
    pub bg_discard_generation: AtomicU64,
    pub last_high_water_relief: Mutex<Option<Instant>>,
    pub high_water_relief_in_flight: AtomicBool,
}

impl Drop for BrowserState {
    fn drop(&mut self) {
        if self.is_incognito && self.profile_dir.starts_with(std::env::temp_dir()) {
            let _ = std::fs::remove_dir_all(&self.profile_dir);
        }
    }
}

impl BrowserState {
    pub fn new(
        paths: SuitePaths,
        profile_slug: String,
        is_incognito: bool,
    ) -> stancraft_core::error::CoreResult<Arc<Self>> {
        let profile_dir = if is_incognito {
            std::env::temp_dir().join(format!("beyondcraft-incognito-{}", Uuid::new_v4().simple()))
        } else {
            paths.profiles_dir.join(&profile_slug)
        };
        let extensions_dir = profile_dir.join("extensions");
        std::fs::create_dir_all(&profile_dir)?;
        std::fs::create_dir_all(&extensions_dir)?;

        let db = if is_incognito {
            Arc::new(BrowserDb::open_in_memory()?)
        } else {
            Arc::new(BrowserDb::open(&profile_dir.join("beyondcraft.db"))?)
        };

        let allowlist: HashSet<String> = db
            .list_shield_allowlist()
            .unwrap_or_default()
            .into_iter()
            .collect();

        let custom_rules: Vec<String> = db
            .get_setting("shield_custom_rules")
            .ok()
            .flatten()
            .map(|raw| raw.lines().map(ToOwned::to_owned).collect())
            .unwrap_or_default();

        let shield_enabled = db
            .get_setting("shield_enabled")
            .ok()
            .flatten()
            .map(|v| v != "false")
            .unwrap_or(true);

        // Inherit user's saved search engine, autocomplete, and network settings read-only in Incognito
        let (incognito_engine, incognito_suggest, incognito_network) = if is_incognito {
            let base_db_path = paths.profiles_dir.join(&profile_slug).join("beyondcraft.db");
            if base_db_path.exists() {
                BrowserDb::open(&base_db_path)
                    .ok()
                    .map(|base_db| {
                        (
                            base_db.get_setting("default_search_engine").ok().flatten(),
                            base_db
                                .get_setting("google_suggest_enabled")
                                .ok()
                                .flatten()
                                .map(|v| v == "true"),
                            base_db
                                .get_setting("network_settings")
                                .ok()
                                .flatten()
                                .and_then(|raw| serde_json::from_str::<NetworkSettings>(&raw).ok())
                                .and_then(|cfg| validate_network_settings(&cfg).ok()),
                        )
                    })
                    .unwrap_or((None, None, None))
            } else {
                (None, None, None)
            }
        } else {
            (None, None, None)
        };

        let default_search_engine = incognito_engine
            .or_else(|| db.get_setting("default_search_engine").ok().flatten())
            .unwrap_or_else(|| "google".to_string());

        // One-time migration to v7: clean single default engine + local-only omnibox default
        // (stops bare reqwest Google Suggest pings that trigger /sorry reCAPTCHA) + default Cloudflare DoH
        if !is_incognito {
            let perf_ver = db.get_setting("perf_profile_version").ok().flatten();
            if perf_ver.as_deref() != Some("7") {
                let _ = db.set_setting("memory_profile", MemoryProfile::TurboLite.as_str());
                let _ = db.set_setting("max_ram_budget_mb", "0");
                let _ = db.set_setting("hibernation_timeout_secs", "0");
                let _ = db.set_setting("max_tabs_per_window", "0");
                let _ = db.set_setting("eco_mode", "false");
                let _ = db.set_setting("google_suggest_enabled", "false");
                if db.get_setting("network_settings").ok().flatten().is_none() {
                    if let Ok(raw) = serde_json::to_string(&NetworkSettings::default()) {
                        let _ = db.set_setting("network_settings", &raw);
                    }
                }
                let _ = db.set_setting("perf_profile_version", "7");
            }
        }

        let memory_profile = MemoryProfile::TurboLite;

        let hibernation_timeout_secs = db
            .get_setting("hibernation_timeout_secs")
            .ok()
            .flatten()
            .and_then(|v| v.parse::<u64>().ok())
            .unwrap_or(0);

        let google_suggest_enabled = incognito_suggest
            .or_else(|| {
                db.get_setting("google_suggest_enabled")
                    .ok()
                    .flatten()
                    .map(|v| v == "true")
            })
            .unwrap_or(false);

        let network_settings = incognito_network
            .or_else(|| {
                db.get_setting("network_settings")
                    .ok()
                    .flatten()
                    .and_then(|raw| serde_json::from_str::<NetworkSettings>(&raw).ok())
                    .and_then(|cfg| validate_network_settings(&cfg).ok())
            })
            .unwrap_or_default();

        let max_tabs_per_window = db
            .get_setting("max_tabs_per_window")
            .ok()
            .flatten()
            .and_then(|v| v.parse::<usize>().ok())
            .map(|n| n.min(50))
            .unwrap_or(0);

        let max_ram_budget_mb = db
            .get_setting("max_ram_budget_mb")
            .ok()
            .flatten()
            .and_then(|v| v.parse::<u64>().ok())
            .map(|mb| if mb == 0 { 0 } else { mb.clamp(50, 512) })
            .unwrap_or(0);

        let workspaces_cache = db.list_workspaces().unwrap_or_default();
        let enabled_userscripts = db
            .list_userscripts()
            .unwrap_or_default()
            .into_iter()
            .filter(|s| s.enabled)
            .collect();

        let suite_config = load_config(&paths.config_path).unwrap_or_default();
        let shield = ShieldEngine::new_with_baseline(&paths.adblock_dir, &custom_rules);
        let env_spec = build_canonical_env_spec_with_network(
            &profile_dir,
            is_incognito,
            memory_profile,
            &network_settings,
        );
        // Sync Chromium Local State Secure DNS (DoH) BEFORE any WebView2 environment boots
        let _ = sync_webview2_local_state_doh(&env_spec.data_directory, &network_settings);

        Ok(Arc::new(Self {
            paths,
            profile_slug,
            profile_dir,
            extensions_dir,
            is_incognito,
            env_spec,
            db,
            shield: RwLock::new(shield),
            shield_enabled: AtomicBool::new(shield_enabled),
            shield_allowlist: RwLock::new(allowlist),
            total_blocked: AtomicU64::new(0),
            default_search_engine: RwLock::new(default_search_engine),
            hibernation_timeout_secs: AtomicU64::new(hibernation_timeout_secs),
            google_suggest_enabled: RwLock::new(google_suggest_enabled),
            network_settings: RwLock::new(network_settings),
            network_restart_required: AtomicBool::new(false),
            memory_profile: RwLock::new(memory_profile),
            max_tabs_per_window: AtomicUsize::new(max_tabs_per_window),
            max_ram_budget_mb: AtomicU64::new(max_ram_budget_mb),
            is_minimized: AtomicBool::new(false),
            suite_config: RwLock::new(suite_config),
            workspaces_cache: RwLock::new(workspaces_cache),
            enabled_userscripts: RwLock::new(enabled_userscripts),
            windows: Mutex::new(HashMap::new()),
            tabs: Mutex::new(HashMap::new()),
            closed_tabs: Mutex::new(Vec::new()),
            emit_pending: Mutex::new(HashSet::new()),
            trim_generation: AtomicU64::new(0),
            bg_discard_generation: AtomicU64::new(0),
            last_high_water_relief: Mutex::new(None),
            high_water_relief_in_flight: AtomicBool::new(false),
        }))
    }

    pub fn refresh_workspaces_cache(&self) {
        if let Ok(list) = self.db.list_workspaces() {
            *self.workspaces_cache.write().expect("workspaces cache") = list;
        }
    }

    pub fn refresh_userscripts_cache(&self) {
        if let Ok(list) = self.db.list_userscripts() {
            *self.enabled_userscripts.write().expect("userscripts cache") =
                list.into_iter().filter(|s| s.enabled).collect();
        }
    }

    /// Runs a generation-counted pass after `delay_ms`:
    /// - If the user enabled a hard RAM cap (`max_ram_budget_mb > 0`), enforces the kernel WS cap.
    /// - In default Turbo Lite (`max_ram_budget_mb == 0`), trims ONLY non-renderer infrastructure
    ///   processes so active JS & GPU run 100% unthrottled.
    pub fn schedule_ram_governor_pass(
        self: &Arc<Self>,
        app: AppHandle,
        window_id: String,
        delay_ms: u64,
    ) {
        let gen = self.trim_generation.fetch_add(1, Ordering::AcqRel) + 1;
        let st = Arc::clone(self);
        tauri::async_runtime::spawn(async move {
            tokio::time::sleep(std::time::Duration::from_millis(delay_ms)).await;
            if st.trim_generation.load(Ordering::Acquire) != gen {
                return;
            }
            let budget = st.max_ram_budget_mb.load(Ordering::Relaxed);
            if budget > 0 {
                let rep = enforce_process_tree_ram_cap(budget);
                let high_water = budget.saturating_sub(8) * 1024 * 1024;
                if rep.total_private_bytes >= high_water {
                    let _ = st.run_auto_hibernation(&app, true);
                    let _ = enforce_process_tree_ram_cap(budget);
                }
            } else {
                let _ = trim_infrastructure_processes();
            }
            st.emit_window_state_debounced(&app, &window_id);
        });
    }

    /// One-shot post-load infrastructure release after `NavigationCompleted`:
    /// Trims ONLY non-rendering infrastructure processes (`RustHost`, `WebViewBrowser`, `Utility`,
    /// `Crashpad`) on a background blocking thread — NEVER evicts active `Renderer` or `Gpu`
    /// working-set pages so scrolling, typing, and video stay 100% fault-free and lag-free!
    pub fn schedule_post_load_release(
        self: &Arc<Self>,
        app: AppHandle,
        window_id: String,
        delay_ms: u64,
    ) {
        let gen = self.trim_generation.fetch_add(1, Ordering::AcqRel) + 1;
        let st = Arc::clone(self);
        tauri::async_runtime::spawn(async move {
            tokio::time::sleep(std::time::Duration::from_millis(delay_ms)).await;
            if st.trim_generation.load(Ordering::Acquire) != gen {
                return;
            }
            let budget = st.max_ram_budget_mb.load(Ordering::Relaxed);
            let _ = tokio::task::spawn_blocking(move || {
                if budget > 0 {
                    let _ = enforce_process_tree_ram_cap(budget);
                } else {
                    let _ = trim_infrastructure_processes();
                }
            })
            .await;
            st.emit_window_state_debounced(&app, &window_id);
        });
    }

    /// Zero-stutter adaptive high-water memory relief for heavy streaming/SPA portals.
    /// Uses Chromium's native `SetMemoryUsageTargetLevel(LOW)` (`MEMORY_PRESSURE_LEVEL_MODERATE`)
    /// so Chromium cleanly decommits genuinely dead V8/Blink/ImageDecodeCache/MSE pages with
    /// ZERO soft page faults on active frames, restores `NORMAL` on active/split tabs after 800ms,
    /// and trims ONLY non-rendering infrastructure processes (never touching active Renderer/GPU WS).
    pub fn run_high_water_memory_relief(
        self: &Arc<Self>,
        app: &AppHandle,
        threshold_mb: u64,
    ) -> bool {
        if self.high_water_relief_in_flight.load(Ordering::Acquire) {
            return false;
        }
        {
            let guard = self.last_high_water_relief.lock().expect("high_water_relief");
            if let Some(prev) = *guard {
                if prev.elapsed().as_secs() < HIGH_WATER_RELIEF_COOLDOWN_SECS {
                    return false;
                }
            }
        }

        let total_private_bytes = sample_fresh_process_tree_private_bytes();
        if !should_trigger_high_water_relief(total_private_bytes, threshold_mb) {
            return false;
        }

        if self
            .high_water_relief_in_flight
            .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
            .is_err()
        {
            return false;
        }
        {
            let mut guard = self.last_high_water_relief.lock().expect("high_water_relief");
            *guard = Some(Instant::now());
        }

        let live_tab_ids: Vec<String> = {
            let tabs = self.tabs.lock().expect("tabs");
            tabs.values()
                .filter(|t| !t.snapshot.is_hibernated)
                .map(|t| t.snapshot.id.clone())
                .collect()
        };

        for tid in &live_tab_ids {
            if let Some(wv) = app.get_webview(tid) {
                set_memory_usage_target_level(&wv, true);
            }
        }

        let st = Arc::clone(self);
        let app_c = app.clone();
        tauri::async_runtime::spawn(async move {
            // Allow Chromium 800ms to complete V8 Major GC + Blink ImageDecodeCache & Skia cache eviction
            tokio::time::sleep(std::time::Duration::from_millis(800)).await;

            let (active_ids, window_ids): (Vec<String>, Vec<String>) = {
                let wins = st.windows.lock().expect("windows");
                let mut active = Vec::new();
                let mut wids = Vec::with_capacity(wins.len());
                for (wid, w) in wins.iter() {
                    wids.push(wid.clone());
                    if let Some(tid) = &w.active_tab_id {
                        active.push(tid.clone());
                    }
                    if let Some(tid) = &w.split_tab_id {
                        active.push(tid.clone());
                    }
                }
                (active, wids)
            };

            // Restore NORMAL target on active/split tabs while leaving inactive background tabs at LOW
            for tid in active_ids {
                if let Some(wv) = app_c.get_webview(&tid) {
                    set_memory_usage_target_level(&wv, false);
                }
            }

            // Wait 400ms, then gently trim ONLY non-rendering infrastructure processes off the UI thread
            tokio::time::sleep(std::time::Duration::from_millis(400)).await;
            if !st.is_minimized.load(Ordering::Relaxed) {
                let _ = tokio::task::spawn_blocking(trim_infrastructure_processes).await;
            }
            st.high_water_relief_in_flight.store(false, Ordering::Release);

            for wid in window_ids {
                st.emit_window_state_debounced(&app_c, &wid);
            }
        });

        true
    }

    /// Only runs background tab deep-discard when auto-hibernation is explicitly enabled (`timeout > 0`).
    /// When `hibernation_timeout_secs == 0` (default), all tabs stay live for 0 ms instant switching!
    pub fn schedule_background_tab_discard(
        self: &Arc<Self>,
        app: AppHandle,
        window_id: String,
    ) {
        let budget = self.max_ram_budget_mb.load(Ordering::Relaxed);
        let timeout_secs = self.hibernation_timeout_secs.load(Ordering::Relaxed);
        if timeout_secs == 0 {
            return;
        }
        if budget > 100 && timeout_secs > 60 {
            return;
        }

        let bg_live: Vec<String> = {
            let wins = self.windows.lock().expect("windows");
            let tabs = self.tabs.lock().expect("tabs");
            let Some(win) = wins.get(&window_id) else {
                return;
            };
            win.tab_order
                .iter()
                .filter(|tid| {
                    win.active_tab_id.as_deref() != Some(tid.as_str())
                        && win.split_tab_id.as_deref() != Some(tid.as_str())
                        && tabs
                            .get(*tid)
                            .map(|t| {
                                !t.snapshot.is_hibernated
                                    && !t.snapshot.is_audible
                                    && !t.snapshot.is_pinned
                                    && !Self::is_internal_url(&t.snapshot.url)
                            })
                            .unwrap_or(false)
                })
                .cloned()
                .collect()
        };

        if bg_live.is_empty() {
            return;
        }

        for tid in &bg_live {
            if let Some(wv) = app.get_webview(tid) {
                capture_tab_scroll_y(&wv, Arc::clone(self), tid.clone());
            }
        }

        let delay_ms = if budget > 0 && budget <= 100 {
            let current_mem = collect_browser_memory_snapshot(1, 0, bg_live.len() + 1, budget);
            if current_mem.total_memory_bytes
                >= budget.saturating_sub(12).saturating_mul(1024 * 1024)
            {
                250
            } else {
                3000
            }
        } else {
            // TurboLite full-speed mode: 15s grace so quick tab-switching is 0ms instant,
            // then deep-discard inactive background tabs cleanly to 0.0 MB!
            timeout_secs.clamp(5, 15).saturating_mul(1000)
        };

        let gen = self.bg_discard_generation.fetch_add(1, Ordering::AcqRel) + 1;
        let st = Arc::clone(self);
        tauri::async_runtime::spawn(async move {
            tokio::time::sleep(std::time::Duration::from_millis(delay_ms)).await;
            if st.bg_discard_generation.load(Ordering::Acquire) != gen {
                return;
            }
            let mut discarded_any = false;
            for tid in bg_live {
                if st.hibernate_tab(&app, &tid) {
                    discarded_any = true;
                }
            }
            if discarded_any {
                let b = st.max_ram_budget_mb.load(Ordering::Relaxed);
                if b > 0 {
                    let _ = enforce_process_tree_ram_cap(b);
                }
                st.emit_window_state_debounced(&app, &window_id);
            }
        });
    }

    pub fn webview_url_for_tab(url: &str, window_id: &str) -> WebviewUrl {
        if let Some(page) = url.strip_prefix("beyondcraft://") {
            let route = crate::omnibox::validate_internal_page(page).unwrap_or_else(|_| "newtab".to_string());
            return WebviewUrl::App(PathBuf::from(format!("index.html#/{route}?win={window_id}")));
        }
        if let Ok(parsed) = url::Url::parse(url) {
            return WebviewUrl::External(parsed);
        }
        WebviewUrl::App(PathBuf::from(format!("index.html#/newtab?win={window_id}")))
    }

    pub fn is_internal_url(url: &str) -> bool {
        url.starts_with("beyondcraft://")
    }

    pub fn build_window_snapshot(&self, window_id: &str) -> Option<BrowserWindowSnapshot> {
        let windows = self.windows.lock().expect("windows lock");
        let win = windows.get(window_id)?;
        let tabs_map = self.tabs.lock().expect("tabs lock");

        let tabs: Vec<TabSnapshot> = win
            .tab_order
            .iter()
            .filter_map(|tid| tabs_map.get(tid).map(|t| t.snapshot.clone()))
            .collect();

        let total_tabs = tabs_map.len();
        let hibernated_tabs = tabs_map.values().filter(|t| t.snapshot.is_hibernated).count();
        let active_tabs = total_tabs.saturating_sub(hibernated_tabs);
        drop(tabs_map);

        let workspaces = self.workspaces_cache.read().expect("workspaces cache").clone();
        let suite_config = self.suite_config.read().expect("suite_config").clone();
        let shield_enabled = self.shield_enabled.load(Ordering::Relaxed);
        let shield = self
            .shield
            .read()
            .expect("shield read")
            .stats(shield_enabled, self.total_blocked.load(Ordering::Relaxed));
        let max_ram_budget_mb = self.max_ram_budget_mb.load(Ordering::Relaxed);
        let max_tabs_per_window = self.max_tabs_per_window.load(Ordering::Relaxed);
        let memory = collect_browser_memory_snapshot(
            active_tabs,
            hibernated_tabs,
            total_tabs,
            max_ram_budget_mb,
        );
        let memory_profile = *self.memory_profile.read().expect("memory_profile");

        Some(BrowserWindowSnapshot {
            window_id: win.window_id.clone(),
            active_tab_id: win.active_tab_id.clone(),
            split_tab_id: win.split_tab_id.clone(),
            active_workspace_id: win.active_workspace_id.clone(),
            layout_mode: win.layout_mode,
            show_bookmarks_bar: win.show_bookmarks_bar,
            drawer: win.drawer,
            overlay: win.overlay.clone(),
            omnibox_query: win.omnibox_query.clone(),
            tabs,
            workspaces,
            suite_config,
            profile_slug: self.profile_slug.clone(),
            is_incognito: self.is_incognito,
            shield,
            memory,
            default_search_engine: self.default_search_engine.read().expect("engine").clone(),
            hibernation_timeout_secs: self.hibernation_timeout_secs.load(Ordering::Relaxed),
            google_suggest_enabled: *self.google_suggest_enabled.read().expect("suggest"),
            memory_profile,
            eco_mode: matches!(memory_profile, MemoryProfile::UltraLite | MemoryProfile::EcoCpu),
            max_tabs_per_window,
            max_ram_budget_mb,
            network_settings: self.network_settings.read().expect("network").clone(),
            network_restart_required: self.network_restart_required.load(Ordering::Relaxed),
            notice: win.notice.clone(),
        })
    }

    pub fn emit_window_state(&self, app: &AppHandle, window_id: &str) {
        if let Some(snap) = self.build_window_snapshot(window_id) {
            let _ = app.emit("beyondcraft://state-updated", &snap);
        }
    }

    /// Coalesces bursts of WebView2 navigation/title/favicon events into at most 1 snapshot emission per 50ms.
    pub fn emit_window_state_debounced(self: &Arc<Self>, app: &AppHandle, window_id: &str) {
        {
            let mut pending = self.emit_pending.lock().expect("emit_pending");
            if !pending.insert(window_id.to_string()) {
                return;
            }
        }
        let st = Arc::clone(self);
        let app_c = app.clone();
        let wid = window_id.to_string();
        tauri::async_runtime::spawn(async move {
            tokio::time::sleep(std::time::Duration::from_millis(50)).await;
            {
                let mut pending = st.emit_pending.lock().expect("emit_pending");
                pending.remove(&wid);
            }
            st.emit_window_state(&app_c, &wid);
        });
    }

    pub fn persist_session(&self) {
        if self.is_incognito {
            return;
        }
        let windows = self.windows.lock().expect("windows");
        if windows.is_empty() {
            return;
        }
        let tabs = self.tabs.lock().expect("tabs");
        let mut records = Vec::new();
        let mut order = 0i64;
        for (wid, win) in windows.iter() {
            for tid in &win.tab_order {
                if let Some(tab) = tabs.get(tid) {
                    records.push(SavedTabRecord {
                        id: tab.snapshot.id.clone(),
                        window_id: wid.clone(),
                        workspace_id: tab.snapshot.workspace_id.clone(),
                        url: tab.snapshot.url.clone(),
                        title: tab.snapshot.title.clone(),
                        is_pinned: tab.snapshot.is_pinned,
                        sort_order: order,
                    });
                    order += 1;
                }
            }
        }
        drop(tabs);
        drop(windows);
        if !records.is_empty() {
            let _ = self.db.save_session_tabs(&records);
        }
    }

    pub fn sync_window_layout(&self, app: &AppHandle, window_id: &str) {
        let (cfg, overlay_kind, active_tab, split_tab, tab_order) = {
            let windows = self.windows.lock().expect("windows");
            let Some(win) = windows.get(window_id) else {
                return;
            };
            let modal_overlay_open =
                !matches!(win.overlay, OverlayKind::None | OverlayKind::Omnibox);
            let floating_omnibox = if win.overlay == OverlayKind::Omnibox {
                win.omnibox_rect.or(Some(LayoutRect {
                    x: (win.width * 0.14).max(120.0),
                    y: 74.0,
                    width: (win.width * 0.62).clamp(320.0, 760.0),
                    height: 228.0,
                }))
            } else {
                None
            };
            (
                WindowLayoutConfig {
                    window_width: win.width,
                    window_height: win.height,
                    mode: win.layout_mode,
                    show_bookmarks_bar: win.show_bookmarks_bar,
                    drawer: win.drawer,
                    split_active: win.split_tab_id.is_some(),
                    split_ratio: win.split_ratio,
                    overlay_open: modal_overlay_open,
                    omnibox_rect: floating_omnibox,
                },
                win.overlay.clone(),
                win.active_tab_id.clone(),
                win.split_tab_id.clone(),
                win.tab_order.clone(),
            )
        };

        let computed = compute_window_layout(&cfg);

        // 1. Top bar
        if let Some(top_wv) = app.get_webview(&format!("{window_id}-top")) {
            let _ = top_wv.set_position(LogicalPosition::new(computed.top_bar.x, computed.top_bar.y));
            let _ = top_wv.set_size(LogicalSize::new(computed.top_bar.width, computed.top_bar.height));
            set_webview_clipsiblings(&top_wv, false);
        }

        // 2. Sidebar (lazy-mounted on first use; suspended immediately when hidden to save RAM)
        let side_label = format!("{window_id}-sidebar");
        if let Some(rect) = computed.sidebar {
            let side_wv = if let Some(existing) = app.get_webview(&side_label) {
                Some(existing)
            } else if let Some(win) = app.get_window(window_id) {
                let side_builder = configure_webview_builder(
                    tauri::webview::WebviewBuilder::new(
                        &side_label,
                        WebviewUrl::App(PathBuf::from(format!(
                            "index.html#/chrome-sidebar?win={window_id}"
                        ))),
                    ),
                    &self.env_spec,
                );
                win.add_child(
                    side_builder,
                    LogicalPosition::new(rect.x, rect.y),
                    LogicalSize::new(rect.width, rect.height),
                )
                .ok()
            } else {
                None
            };
            if let Some(wv) = side_wv {
                apply_lean_webview_settings(&wv, true);
                let _ = wv.set_position(LogicalPosition::new(rect.x, rect.y));
                let _ = wv.set_size(LogicalSize::new(rect.width, rect.height));
                set_webview_clipsiblings(&wv, false);
                resume_tab_webview(&wv, true);
            }
        } else if let Some(side_wv) = app.get_webview(&side_label) {
            // Destroy hidden sidebar webview cleanly (0 MB RAM + prevents suspended WebView2 blocking WM_CLOSE)
            let _ = side_wv.close();
        }

        // 3. Tabs: strict two-pass hide-then-show so inactive Win32 child HWNDs are
        // hidden via ShowWindow(SW_HIDE) before the active/split tab is shown.
        // For floating Omnibox dropdown, tabs STAY VISIBLE & UNMOVED underneath!
        let hide_tabs_for_modal = cfg.overlay_open;
        for tid in &tab_order {
            let is_primary = !hide_tabs_for_modal && active_tab.as_deref() == Some(tid.as_str());
            let is_secondary = !hide_tabs_for_modal
                && split_tab.as_deref() == Some(tid.as_str())
                && computed.secondary_content.is_some();
            if !is_primary && !is_secondary {
                if let Some(tab_wv) = app.get_webview(tid) {
                    set_webview_visible(&tab_wv, false);
                    set_memory_usage_target_level(&tab_wv, true);
                }
            }
        }
        if !hide_tabs_for_modal {
            if let Some(tid) = active_tab.as_deref() {
                if let Some(tab_wv) = app.get_webview(tid) {
                    let r = computed.primary_content;
                    let _ = tab_wv.set_position(LogicalPosition::new(r.x, r.y));
                    let _ = tab_wv.set_size(LogicalSize::new(r.width, r.height));
                    set_webview_clipsiblings(&tab_wv, false);
                    set_memory_usage_target_level(&tab_wv, false);
                    set_webview_visible(&tab_wv, true);
                }
            }
            if let (Some(tid), Some(r)) = (split_tab.as_deref(), computed.secondary_content) {
                if active_tab.as_deref() != Some(tid) {
                    if let Some(tab_wv) = app.get_webview(tid) {
                        let _ = tab_wv.set_position(LogicalPosition::new(r.x, r.y));
                        let _ = tab_wv.set_size(LogicalSize::new(r.width, r.height));
                        set_webview_clipsiblings(&tab_wv, false);
                        set_memory_usage_target_level(&tab_wv, false);
                        set_webview_visible(&tab_wv, true);
                    }
                }
            }
        }

        // 4. Overlay surface: floating borderless dropdown for Omnibox (focused(false) so it NEVER
        // steals typing focus from top bar!), or full-viewport modal for CommandPalette/Find/HUDs.
        let ov_label = format!("{window_id}-overlay");
        if let Some(rect) = computed.overlay {
            let is_omnibox = overlay_kind == OverlayKind::Omnibox;
            let ov_wv = if let Some(existing) = app.get_webview(&ov_label) {
                Some(existing)
            } else if let Some(win) = app.get_window(window_id) {
                let overlay_builder = configure_webview_builder(
                    tauri::webview::WebviewBuilder::new(
                        &ov_label,
                        WebviewUrl::App(PathBuf::from(format!(
                            "index.html#/chrome-overlay?win={window_id}"
                        ))),
                    )
                    .focused(!is_omnibox),
                    &self.env_spec,
                );
                win.add_child(
                    overlay_builder,
                    LogicalPosition::new(rect.x, rect.y),
                    LogicalSize::new(rect.width, rect.height),
                )
                .ok()
            } else {
                None
            };
            if let Some(wv) = ov_wv {
                apply_lean_webview_settings(&wv, true);
                let _ = wv.set_position(LogicalPosition::new(rect.x, rect.y));
                let _ = wv.set_size(LogicalSize::new(rect.width, rect.height));
                resume_tab_webview(&wv, true);
                raise_overlay_webview(&wv);
                if !is_omnibox {
                    let _ = wv.set_focus();
                }
            }
        } else if let Some(ov_wv) = app.get_webview(&ov_label) {
            // Destroy closed overlay webview cleanly (0 MB RAM + prevents suspended WebView2 blocking WM_CLOSE)
            let _ = ov_wv.close();
        }
    }

    /// Ultra-fast path for opening, resizing, or closing the floating Omnibox dropdown
    /// without touching `top_bar`, `sidebar`, or any tab HWNDs (zero flicker, zero keystroke lag).
    pub fn sync_omnibox_overlay_only(&self, app: &AppHandle, window_id: &str) {
        let (is_omnibox, rect_opt) = {
            let windows = self.windows.lock().expect("windows");
            let Some(win) = windows.get(window_id) else {
                return;
            };
            if win.overlay == OverlayKind::Omnibox {
                let rect = win.omnibox_rect.unwrap_or(LayoutRect {
                    x: (win.width * 0.14).max(120.0),
                    y: 74.0,
                    width: (win.width * 0.62).clamp(320.0, 760.0),
                    height: 228.0,
                });
                let max_h = (win.height - rect.y - 12.0).max(80.0);
                let max_w = (win.width - 16.0).max(240.0);
                let clamped = LayoutRect {
                    x: rect.x.clamp(8.0, (win.width - 248.0).max(8.0)),
                    y: rect.y.max(40.0),
                    width: rect.width.clamp(240.0, max_w),
                    height: rect.height.clamp(48.0, max_h),
                };
                (true, Some(clamped))
            } else {
                (false, None)
            }
        };

        let ov_label = format!("{window_id}-overlay");
        if is_omnibox {
            let Some(rect) = rect_opt else {
                return;
            };
            let ov_wv = if let Some(existing) = app.get_webview(&ov_label) {
                Some(existing)
            } else if let Some(win) = app.get_window(window_id) {
                let overlay_builder = configure_webview_builder(
                    tauri::webview::WebviewBuilder::new(
                        &ov_label,
                        WebviewUrl::App(PathBuf::from(format!(
                            "index.html#/chrome-overlay?win={window_id}"
                        ))),
                    )
                    .focused(false),
                    &self.env_spec,
                );
                win.add_child(
                    overlay_builder,
                    LogicalPosition::new(rect.x, rect.y),
                    LogicalSize::new(rect.width, rect.height),
                )
                .ok()
            } else {
                None
            };
            if let Some(wv) = ov_wv {
                apply_lean_webview_settings(&wv, true);
                let _ = wv.set_position(LogicalPosition::new(rect.x, rect.y));
                let _ = wv.set_size(LogicalSize::new(rect.width, rect.height));
                resume_tab_webview(&wv, true);
                raise_overlay_webview(&wv);
            }
        } else if let Some(ov_wv) = app.get_webview(&ov_label) {
            let _ = ov_wv.close();
        }
    }

    pub fn create_browser_window(
        self: &Arc<Self>,
        app: &AppHandle,
        initial_urls: Vec<String>,
    ) -> Result<String, String> {
        let urls = if initial_urls.is_empty() {
            vec!["beyondcraft://newtab".to_string()]
        } else {
            initial_urls
        };
        let records: Vec<SavedTabRecord> = urls
            .into_iter()
            .enumerate()
            .map(|(idx, url)| SavedTabRecord {
                id: format!("init-{idx}"),
                window_id: String::new(),
                workspace_id: "main".to_string(),
                url,
                title: String::new(),
                is_pinned: false,
                sort_order: idx as i64,
            })
            .collect();
        self.create_browser_window_from_saved(app, records)
    }

    pub fn create_browser_window_from_saved(
        self: &Arc<Self>,
        app: &AppHandle,
        saved_tabs: Vec<SavedTabRecord>,
    ) -> Result<String, String> {
        let wid = format!("win-{}", &Uuid::new_v4().simple().to_string()[..8]);
        let width = 1320.0;
        let height = 840.0;

        let mut window_builder = tauri::window::WindowBuilder::new(app, &wid)
            .title(if self.is_incognito {
                "BeyondCraft (Incognito)"
            } else {
                "BeyondCraft"
            })
            .inner_size(width, height)
            .min_inner_size(760.0, 520.0)
            .decorations(false)
            .center();
        if let Some(icon) = app.default_window_icon().cloned() {
            window_builder = window_builder.icon(icon).map_err(|e| e.to_string())?;
        }
        let window = window_builder.build().map_err(|e| e.to_string())?;

        // Mount only Top Chrome eagerly (with LOW memory target); Sidebar and Overlay are lazy-mounted on demand!
        let top_builder = configure_webview_builder(
            tauri::webview::WebviewBuilder::new(
                format!("{wid}-top"),
                WebviewUrl::App(PathBuf::from(format!("index.html#/chrome-top?win={wid}"))),
            ),
            &self.env_spec,
        );
        let top_wv = window
            .add_child(
                top_builder,
                LogicalPosition::new(0.0, 0.0),
                LogicalSize::new(width, 106.0),
            )
            .map_err(|e| e.to_string())?;
        apply_lean_webview_settings(&top_wv, true);
        set_memory_usage_target_level(&top_wv, true);
        attach_chrome_accelerator_hook(&top_wv, Arc::clone(self), app.clone(), wid.clone());

        {
            let mut windows = self.windows.lock().expect("windows");
            windows.insert(
                wid.clone(),
                WindowRuntime {
                    window_id: wid.clone(),
                    active_tab_id: None,
                    split_tab_id: None,
                    active_workspace_id: "main".to_string(),
                    layout_mode: LayoutMode::Horizontal,
                    show_bookmarks_bar: true,
                    drawer: SidebarDrawer::None,
                    overlay: OverlayKind::None,
                    omnibox_query: String::new(),
                    omnibox_rect: None,
                    omnibox_active_index: -1,
                    omnibox_suggestions: Vec::new(),
                    notice: None,
                    width,
                    height,
                    split_ratio: 0.5,
                    tab_order: Vec::new(),
                },
            );
        }

        // Attach resize & close listeners
        let state_ref = Arc::clone(self);
        let app_ref = app.clone();
        let wid_ref = wid.clone();
        window.on_window_event(move |event| match event {
            WindowEvent::Resized(size) => {
                if size.width == 0 && size.height == 0 {
                    // Window minimized on Windows: engage Windows 11 Efficiency Mode (EcoQoS) & trim RAM off the UI thread
                    if !state_ref.is_minimized.swap(true, Ordering::AcqRel) {
                        tauri::async_runtime::spawn_blocking(|| {
                            let _ = set_process_tree_efficiency_mode(true);
                            let _ = purge_process_tree_working_set();
                        });
                    }
                    return;
                }
                if state_ref.is_minimized.swap(false, Ordering::AcqRel) {
                    tauri::async_runtime::spawn_blocking(|| {
                        let _ = set_process_tree_efficiency_mode(false);
                    });
                }
                let scale = app_ref
                    .get_window(&wid_ref)
                    .and_then(|w| w.scale_factor().ok())
                    .unwrap_or(1.0);
                let logical_w = (size.width as f64) / scale;
                let logical_h = (size.height as f64) / scale;
                if logical_w > 100.0 && logical_h > 100.0 {
                    if let Ok(mut wins) = state_ref.windows.lock() {
                        if let Some(w) = wins.get_mut(&wid_ref) {
                            w.width = logical_w;
                            w.height = logical_h;
                        }
                    }
                    state_ref.sync_window_layout(&app_ref, &wid_ref);
                }
            }
            WindowEvent::CloseRequested { .. } => {
                let still_open = state_ref
                    .windows
                    .lock()
                    .map(|w| w.contains_key(&wid_ref))
                    .unwrap_or(false);
                if still_open {
                    state_ref.persist_session();
                }
                let (tab_ids, is_last) = {
                    let mut wins = state_ref.windows.lock().expect("windows");
                    let removed = wins.remove(&wid_ref);
                    let tids = removed.map(|r| r.tab_order).unwrap_or_default();
                    if let Ok(mut tabs) = state_ref.tabs.lock() {
                        for tid in &tids {
                            tabs.remove(tid);
                        }
                    }
                    (tids, wins.is_empty())
                };
                for label in [
                    format!("{wid_ref}-overlay"),
                    format!("{wid_ref}-sidebar"),
                ] {
                    if let Some(wv) = app_ref.get_webview(&label) {
                        let _ = wv.close();
                    }
                }
                for tid in tab_ids {
                    if let Some(wv) = app_ref.get_webview(&tid) {
                        let _ = wv.close();
                    }
                }
                if is_last {
                    app_ref.exit(0);
                }
            }
            _ => {}
        });

        let valid_workspaces: HashSet<String> = self
            .workspaces_cache
            .read()
            .expect("workspaces cache")
            .iter()
            .map(|w| w.id.clone())
            .collect();

        let max_tabs = self.max_tabs_per_window.load(Ordering::Relaxed);
        let records = if saved_tabs.is_empty() {
            vec![SavedTabRecord {
                id: "init-0".to_string(),
                window_id: wid.clone(),
                workspace_id: "main".to_string(),
                url: "beyondcraft://newtab".to_string(),
                title: String::new(),
                is_pinned: false,
                sort_order: 0,
            }]
        } else if max_tabs > 0 && saved_tabs.len() > max_tabs {
            saved_tabs[saved_tabs.len() - max_tabs..].to_vec()
        } else {
            saved_tabs
        };

        let sleep_enabled = self.hibernation_timeout_secs.load(Ordering::Relaxed) > 0;
        let last_idx = records.len().saturating_sub(1);
        for (idx, rec) in records.into_iter().enumerate() {
            let ws = if valid_workspaces.contains(&rec.workspace_id) {
                rec.workspace_id
            } else {
                "main".to_string()
            };
            if idx == last_idx || !sleep_enabled {
                if idx == last_idx {
                    if let Ok(mut wins) = self.windows.lock() {
                        if let Some(w) = wins.get_mut(&wid) {
                            w.active_workspace_id = ws.clone();
                        }
                    }
                }
                let _ = self.open_tab_with_meta(
                    app,
                    &wid,
                    &rec.url,
                    Some(ws),
                    idx == last_idx,
                    rec.is_pinned,
                );
            } else {
                // Lazy 0-MB session restore only when user explicitly enabled auto-sleep
                let title_override = (!rec.title.trim().is_empty()).then_some(rec.title.as_str());
                let _ = self.open_hibernated_tab_with_meta(
                    &wid,
                    &rec.url,
                    Some(ws),
                    title_override,
                    rec.is_pinned,
                );
            }
        }

        self.sync_window_layout(app, &wid);
        self.emit_window_state(app, &wid);
        Ok(wid)
    }

    /// Closes a browser window safely on the main thread, persisting session state,
    /// closing all child webviews cleanly, destroying the window, and exiting the app if it was the last window.
    pub fn close_browser_window(&self, app: &AppHandle, window_id: &str) {
        let still_open = self
            .windows
            .lock()
            .map(|w| w.contains_key(window_id))
            .unwrap_or(false);
        if still_open {
            self.persist_session();
        }
        let (tab_ids, is_last) = {
            let mut wins = self.windows.lock().expect("windows");
            let removed = wins.remove(window_id);
            let tids = removed.map(|r| r.tab_order).unwrap_or_default();
            if let Ok(mut tabs) = self.tabs.lock() {
                for tid in &tids {
                    tabs.remove(tid);
                }
            }
            (tids, wins.is_empty())
        };

        for label in [
            format!("{window_id}-overlay"),
            format!("{window_id}-sidebar"),
            format!("{window_id}-top"),
        ] {
            if let Some(wv) = app.get_webview(&label) {
                let _ = wv.close();
            }
        }
        for tid in tab_ids {
            if let Some(wv) = app.get_webview(&tid) {
                let _ = wv.close();
            }
        }
        if let Some(win) = app.get_window(window_id) {
            let _ = win.destroy();
        }
        if is_last {
            app.exit(0);
        }
    }

    /// Persists all open tabs, spawns a fresh BeyondCraft instance with `--wait-pid <current_pid>`
    /// so the relaunched process cleanly initializes WebView2 with updated Secure DNS / Proxy
    /// settings after this instance releases its Named Pipe, then closes all windows and exits.
    pub fn relaunch_profile(&self, app: &AppHandle) -> Result<(), String> {
        self.persist_session();
        let net_cfg = self.network_settings.read().expect("network").clone();
        let _ = sync_webview2_local_state_doh(&self.env_spec.data_directory, &net_cfg);

        let exe = std::env::current_exe().map_err(|e| e.to_string())?;
        let mut cmd = std::process::Command::new(exe);
        cmd.arg("--wait-pid").arg(std::process::id().to_string());
        if self.is_incognito {
            cmd.arg("--incognito");
        } else {
            cmd.arg("--profile").arg(&self.profile_slug);
        }
        cmd.spawn().map_err(|e| e.to_string())?;

        let all_wids: Vec<String> = self.windows.lock().expect("windows").keys().cloned().collect();
        for wid in all_wids {
            self.close_browser_window(app, &wid);
        }
        app.exit(0);
        Ok(())
    }

    pub fn open_tab(
        self: &Arc<Self>,
        app: &AppHandle,
        window_id: &str,
        url: &str,
        workspace_id: Option<String>,
        activate: bool,
    ) -> Result<String, String> {
        self.open_tab_with_meta(app, window_id, url, workspace_id, activate, false)
    }

    pub fn open_tab_with_meta(
        self: &Arc<Self>,
        app: &AppHandle,
        window_id: &str,
        url: &str,
        workspace_id: Option<String>,
        activate: bool,
        is_pinned: bool,
    ) -> Result<String, String> {
        let Some(window) = app.get_window(window_id) else {
            return Err(format!("Window not found: {window_id}"));
        };

        // Enforce per-window hard tab budget (default 10 tabs) via Smart LRU Auto-Archive
        let max_tabs = self.max_tabs_per_window.load(Ordering::Relaxed);
        if max_tabs > 0 {
            let needs_eviction = {
                let wins = self.windows.lock().expect("windows");
                wins.get(window_id)
                    .map(|w| w.tab_order.len() >= max_tabs)
                    .unwrap_or(false)
            };
            if needs_eviction {
                let evict_target = {
                    let wins = self.windows.lock().expect("windows");
                    let tabs = self.tabs.lock().expect("tabs");
                    wins.get(window_id).and_then(|w| {
                        let meta: HashMap<String, TabEvictionMeta> = w
                            .tab_order
                            .iter()
                            .filter_map(|id| {
                                tabs.get(id).map(|t| {
                                    (
                                        id.clone(),
                                        TabEvictionMeta {
                                            is_pinned: t.snapshot.is_pinned,
                                            is_audible: t.snapshot.is_audible,
                                            is_hibernated: t.snapshot.is_hibernated,
                                        },
                                    )
                                })
                            })
                            .collect();
                        select_eviction_candidate_for_tab_cap(
                            &w.tab_order,
                            w.active_tab_id.as_deref(),
                            w.split_tab_id.as_deref(),
                            &meta,
                        )
                    })
                };

                if let Some(evict_id) = evict_target {
                    if let Some(wv) = app.get_webview(&evict_id) {
                        let _ = wv.close();
                    }
                    let archived_title = if let Some(rt) = self.tabs.lock().expect("tabs").remove(&evict_id) {
                        let title = rt.snapshot.title.clone();
                        let mut closed = self.closed_tabs.lock().expect("closed");
                        closed.push(ClosedTabEntry {
                            workspace_id: rt.snapshot.workspace_id,
                            url: rt.snapshot.url,
                            title: rt.snapshot.title,
                        });
                        if closed.len() > 40 {
                            closed.remove(0);
                        }
                        title
                    } else {
                        "Tab".to_string()
                    };
                    if let Ok(mut wins) = self.windows.lock() {
                        if let Some(win) = wins.get_mut(window_id) {
                            win.tab_order.retain(|id| id != &evict_id);
                            if win.split_tab_id.as_deref() == Some(evict_id.as_str()) {
                                win.split_tab_id = None;
                            }
                            win.notice = Some(format!(
                                "Tab limit {max_tabs}/{max_tabs}: archived \"{archived_title}\" (Ctrl+Shift+T to reopen)"
                            ));
                        }
                    }
                } else {
                    if let Ok(mut wins) = self.windows.lock() {
                        if let Some(win) = wins.get_mut(window_id) {
                            win.notice = Some(format!(
                                "Tab limit {max_tabs}/{max_tabs} reached: close or unpin a tab first"
                            ));
                        }
                    }
                    self.emit_window_state(app, window_id);
                    return Err(format!("Maximum tab limit ({max_tabs}) reached"));
                }
            }
        }

        let tid = format!("tab-{}", &Uuid::new_v4().simple().to_string()[..10]);
        let ws = workspace_id.unwrap_or_else(|| {
            self.windows
                .lock()
                .expect("windows")
                .get(window_id)
                .map(|w| w.active_workspace_id.clone())
                .unwrap_or_else(|| "main".to_string())
        });

        let initial_title = if let Some(p) = url.strip_prefix("beyondcraft://") {
            crate::omnibox::internal_page_title(p)
        } else {
            url.to_string()
        };

        let is_external_http = !Self::is_internal_url(url)
            && (url.starts_with("http://") || url.starts_with("https://"));
        let (wv_url, deferred_external_url) = if is_external_http {
            (
                WebviewUrl::External(
                    url::Url::parse("about:blank").expect("about:blank is valid"),
                ),
                Some(url.to_string()),
            )
        } else {
            (Self::webview_url_for_tab(url, window_id), None)
        };
        let builder = configure_webview_builder(
            tauri::webview::WebviewBuilder::new(&tid, wv_url),
            &self.env_spec,
        );
        let tab_wv = window
            .add_child(
                builder,
                LogicalPosition::new(0.0, 106.0),
                LogicalSize::new(1000.0, 680.0),
            )
            .map_err(|e| e.to_string())?;

        {
            let mut tabs = self.tabs.lock().expect("tabs");
            tabs.insert(
                tid.clone(),
                TabRuntime {
                    snapshot: TabSnapshot {
                        id: tid.clone(),
                        window_id: window_id.to_string(),
                        workspace_id: ws,
                        title: initial_title,
                        url: url.to_string(),
                        favicon_url: None,
                        is_loading: !Self::is_internal_url(url),
                        can_go_back: false,
                        can_go_forward: false,
                        is_pinned,
                        is_muted: false,
                        is_audible: false,
                        is_hibernated: false,
                        zoom_factor: 1.0,
                        blocked_count: 0,
                    },
                    last_active_at: Instant::now(),
                    saved_scroll_y: 0.0,
                },
            );
        }

        attach_tab_com_hooks(
            &tab_wv,
            Arc::clone(self),
            app.clone(),
            window_id.to_string(),
            tid.clone(),
            deferred_external_url,
        );

        {
            let mut windows = self.windows.lock().expect("windows");
            if let Some(win) = windows.get_mut(window_id) {
                win.tab_order.push(tid.clone());
                if activate || win.active_tab_id.is_none() {
                    win.active_tab_id = Some(tid.clone());
                    win.overlay = OverlayKind::None;
                }
            }
        }

        self.sync_window_layout(app, window_id);
        if activate {
            self.focus_active_tab(app, window_id);
        }
        self.emit_window_state(app, window_id);
        self.schedule_background_tab_discard(app.clone(), window_id.to_string());
        self.schedule_ram_governor_pass(app.clone(), window_id.to_string(), 350);
        let st_bg = Arc::clone(self);
        tauri::async_runtime::spawn(async move {
            st_bg.persist_session();
        });
        Ok(tid)
    }

    /// Registers a sleeping tab with 0 MB of WebView2 memory until the user activates it.
    pub fn open_hibernated_tab(
        &self,
        window_id: &str,
        url: &str,
        workspace_id: Option<String>,
    ) -> String {
        self.open_hibernated_tab_with_meta(window_id, url, workspace_id, None, false)
    }

    pub fn open_hibernated_tab_with_meta(
        &self,
        window_id: &str,
        url: &str,
        workspace_id: Option<String>,
        title_override: Option<&str>,
        is_pinned: bool,
    ) -> String {
        let tid = format!("tab-{}", &Uuid::new_v4().simple().to_string()[..10]);
        let ws = workspace_id.unwrap_or_else(|| {
            self.windows
                .lock()
                .expect("windows")
                .get(window_id)
                .map(|w| w.active_workspace_id.clone())
                .unwrap_or_else(|| "main".to_string())
        });
        let initial_title = if let Some(t) = title_override.map(str::trim).filter(|s| !s.is_empty()) {
            t.to_string()
        } else if let Some(p) = url.strip_prefix("beyondcraft://") {
            crate::omnibox::internal_page_title(p)
        } else {
            url.to_string()
        };

        {
            let mut tabs = self.tabs.lock().expect("tabs");
            tabs.insert(
                tid.clone(),
                TabRuntime {
                    snapshot: TabSnapshot {
                        id: tid.clone(),
                        window_id: window_id.to_string(),
                        workspace_id: ws,
                        title: initial_title,
                        url: url.to_string(),
                        favicon_url: None,
                        is_loading: false,
                        can_go_back: false,
                        can_go_forward: false,
                        is_pinned,
                        is_muted: false,
                        is_audible: false,
                        is_hibernated: true,
                        zoom_factor: 1.0,
                        blocked_count: 0,
                    },
                    last_active_at: Instant::now(),
                    saved_scroll_y: 0.0,
                },
            );
        }
        {
            let mut windows = self.windows.lock().expect("windows");
            if let Some(win) = windows.get_mut(window_id) {
                win.tab_order.push(tid.clone());
            }
        }
        tid
    }

    /// Ensures a live WebView2 exists for `tab_id` (recreating it seamlessly if deep-discarded).
    pub fn ensure_tab_webview(
        self: &Arc<Self>,
        app: &AppHandle,
        window_id: &str,
        tab_id: &str,
    ) -> bool {
        if let Some(wv) = app.get_webview(tab_id) {
            resume_tab_webview(&wv, false);
            return true;
        }
        let Some(window) = app.get_window(window_id) else {
            return false;
        };
        let meta = self.tabs.lock().expect("tabs").get(tab_id).map(|t| {
            (
                t.snapshot.url.clone(),
                t.snapshot.zoom_factor,
                t.snapshot.is_muted,
            )
        });
        let Some((url, zoom, muted)) = meta else {
            return false;
        };

        let is_external_http = !Self::is_internal_url(&url)
            && (url.starts_with("http://") || url.starts_with("https://"));
        let (wv_url, deferred_external_url) = if is_external_http {
            (
                WebviewUrl::External(
                    url::Url::parse("about:blank").expect("about:blank is valid"),
                ),
                Some(url.clone()),
            )
        } else {
            (Self::webview_url_for_tab(&url, window_id), None)
        };
        let builder = configure_webview_builder(
            tauri::webview::WebviewBuilder::new(tab_id, wv_url),
            &self.env_spec,
        );
        let Ok(tab_wv) = window.add_child(
            builder,
            LogicalPosition::new(0.0, 106.0),
            LogicalSize::new(1000.0, 680.0),
        ) else {
            return false;
        };

        attach_tab_com_hooks(
            &tab_wv,
            Arc::clone(self),
            app.clone(),
            window_id.to_string(),
            tab_id.to_string(),
            deferred_external_url,
        );
        if (zoom - 1.0).abs() > f64::EPSILON {
            set_zoom_for_webview(&tab_wv, zoom);
        }
        if muted {
            set_muted_for_webview(&tab_wv, true);
        }
        if let Ok(mut tabs) = self.tabs.lock() {
            if let Some(tab) = tabs.get_mut(tab_id) {
                tab.snapshot.is_hibernated = false;
                tab.snapshot.is_loading = !Self::is_internal_url(&url);
                tab.last_active_at = Instant::now();
            }
        }
        true
    }

    /// Transfers WebView2 input focus back to the active tab when no overlay is open,
    /// ensuring mouse wheel and keyboard scrolling work immediately after switching tabs
    /// or dismissing transient overlays.
    pub fn focus_active_tab(&self, app: &AppHandle, window_id: &str) {
        let target_tid = {
            let wins = self.windows.lock().expect("windows");
            wins.get(window_id).and_then(|w| {
                if w.overlay == OverlayKind::None {
                    w.active_tab_id.clone()
                } else {
                    None
                }
            })
        };
        if let Some(tid) = target_tid {
            if let Some(tab_wv) = app.get_webview(&tid) {
                focus_webview(&tab_wv);
            }
        }
    }

    pub fn activate_tab(self: &Arc<Self>, app: &AppHandle, window_id: &str, tab_id: &str) {
        let mut was_hibernated = false;
        if let Ok(mut tabs) = self.tabs.lock() {
            if let Some(tab) = tabs.get_mut(tab_id) {
                was_hibernated = tab.snapshot.is_hibernated;
                tab.snapshot.is_hibernated = false;
                tab.last_active_at = Instant::now();
            }
        }

        if was_hibernated || app.get_webview(tab_id).is_none() {
            let _ = self.ensure_tab_webview(app, window_id, tab_id);
        }

        if let Ok(mut wins) = self.windows.lock() {
            if let Some(win) = wins.get_mut(window_id) {
                win.active_tab_id = Some(tab_id.to_string());
                win.overlay = OverlayKind::None;
            }
        }

        self.sync_window_layout(app, window_id);
        self.focus_active_tab(app, window_id);
        self.emit_window_state(app, window_id);
        self.schedule_background_tab_discard(app.clone(), window_id.to_string());
        self.schedule_ram_governor_pass(app.clone(), window_id.to_string(), 350);
    }

    pub fn close_tab(self: &Arc<Self>, app: &AppHandle, window_id: &str, tab_id: &str) {
        if let Some(wv) = app.get_webview(tab_id) {
            let _ = wv.close();
        }

        let removed_tab = self.tabs.lock().expect("tabs").remove(tab_id);
        if let Some(rt) = removed_tab {
            let mut closed = self.closed_tabs.lock().expect("closed");
            closed.push(ClosedTabEntry {
                workspace_id: rt.snapshot.workspace_id,
                url: rt.snapshot.url,
                title: rt.snapshot.title,
            });
            if closed.len() > 40 {
                closed.remove(0);
            }
        }

        let tab_workspaces: HashMap<String, String> = self
            .tabs
            .lock()
            .expect("tabs")
            .iter()
            .map(|(k, v)| (k.clone(), v.snapshot.workspace_id.clone()))
            .collect();

        let mut needs_replacement = false;
        let mut next_active_to_wake: Option<String> = None;
        if let Ok(mut wins) = self.windows.lock() {
            if let Some(win) = wins.get_mut(window_id) {
                let idx = win.tab_order.iter().position(|id| id == tab_id);
                win.tab_order.retain(|id| id != tab_id);
                if win.split_tab_id.as_deref() == Some(tab_id) {
                    win.split_tab_id = None;
                }
                if win.active_tab_id.as_deref() == Some(tab_id) {
                    let chosen = select_next_tab_after_close(
                        &win.tab_order,
                        idx.unwrap_or(0),
                        &win.active_workspace_id,
                        &tab_workspaces,
                    );
                    if let Some(next_id) = chosen {
                        win.active_tab_id = Some(next_id.clone());
                        next_active_to_wake = Some(next_id);
                    } else {
                        win.active_tab_id = None;
                        needs_replacement = true;
                    }
                }
            }
        }

        if needs_replacement {
            let _ = self.open_tab(app, window_id, "beyondcraft://newtab", None, true);
        } else {
            if let Some(next_tid) = next_active_to_wake {
                let _ = self.ensure_tab_webview(app, window_id, &next_tid);
            }
            self.sync_window_layout(app, window_id);
            self.focus_active_tab(app, window_id);
            self.emit_window_state(app, window_id);
            let st_bg = Arc::clone(self);
            tauri::async_runtime::spawn(async move {
                st_bg.persist_session();
            });
        }
    }

    /// Deep-discard hibernation: destroys the inactive tab's WebView2 completely (0 MB RAM)
    /// while preserving all tab metadata in the strip; clicking the tab seamlessly recreates it.
    pub fn hibernate_tab(&self, app: &AppHandle, tab_id: &str) -> bool {
        let (window_id, is_active) = {
            let tabs = self.tabs.lock().expect("tabs");
            let Some(tab) = tabs.get(tab_id) else {
                return false;
            };
            let wid = tab.snapshot.window_id.clone();
            let active = self
                .windows
                .lock()
                .expect("windows")
                .get(&wid)
                .map(|w| {
                    w.active_tab_id.as_deref() == Some(tab_id)
                        || w.split_tab_id.as_deref() == Some(tab_id)
                })
                .unwrap_or(false);
            (wid, active)
        };

        if is_active {
            return false;
        }

        if let Some(wv) = app.get_webview(tab_id) {
            set_webview_visible(&wv, false);
            let _ = wv.close();
        }
        if let Ok(mut tabs) = self.tabs.lock() {
            if let Some(tab) = tabs.get_mut(tab_id) {
                tab.snapshot.is_hibernated = true;
                tab.snapshot.is_loading = false;
            }
        }
        let budget = self.max_ram_budget_mb.load(Ordering::Relaxed);
        if budget > 0 {
            let _ = enforce_process_tree_ram_cap(budget);
        }
        self.emit_window_state(app, &window_id);
        true
    }

    pub fn run_auto_hibernation(&self, app: &AppHandle, force_all_idle: bool) -> usize {
        let timeout = if force_all_idle {
            1
        } else {
            self.hibernation_timeout_secs.load(Ordering::Relaxed)
        };
        let active_set: HashSet<String> = {
            let wins = self.windows.lock().expect("windows");
            let mut set = HashSet::new();
            for w in wins.values() {
                if let Some(id) = &w.active_tab_id {
                    set.insert(id.clone());
                }
                if let Some(id) = &w.split_tab_id {
                    set.insert(id.clone());
                }
            }
            set
        };

        let inputs: Vec<HibernationCandidateInput> = {
            let tabs = self.tabs.lock().expect("tabs");
            tabs.values()
                .map(|t| HibernationCandidateInput {
                    tab_id: t.snapshot.id.clone(),
                    is_active: active_set.contains(&t.snapshot.id),
                    is_pinned: t.snapshot.is_pinned,
                    is_audible: t.snapshot.is_audible,
                    is_hibernated: t.snapshot.is_hibernated,
                    is_internal: Self::is_internal_url(&t.snapshot.url),
                    idle_seconds: if force_all_idle {
                        10
                    } else {
                        t.last_active_at.elapsed().as_secs()
                    },
                })
                .collect()
        };

        let targets = select_hibernation_candidates(&inputs, timeout);
        let mut count = 0usize;
        for tid in targets {
            if self.hibernate_tab(app, &tid) {
                count += 1;
            }
        }
        count
    }
}

/// Picks the oldest evictable tab when enforcing the per-window hard tab cap (default 10).
/// Prefers hibernated tabs first, then oldest live inactive tab; never evicts active, split, pinned, or audible tabs.
pub fn select_eviction_candidate_for_tab_cap(
    tab_order: &[String],
    active_tab_id: Option<&str>,
    split_tab_id: Option<&str>,
    meta: &HashMap<String, TabEvictionMeta>,
) -> Option<String> {
    let is_evictable = |tid: &String| -> Option<TabEvictionMeta> {
        if active_tab_id == Some(tid.as_str()) || split_tab_id == Some(tid.as_str()) {
            return None;
        }
        let m = meta.get(tid)?;
        if m.is_pinned || m.is_audible {
            return None;
        }
        Some(*m)
    };

    if let Some(hib) = tab_order
        .iter()
        .find(|tid| is_evictable(tid).map(|m| m.is_hibernated).unwrap_or(false))
    {
        return Some(hib.clone());
    }

    tab_order
        .iter()
        .find(|tid| is_evictable(tid).is_some())
        .cloned()
}

/// Picks the closest remaining tab within `active_workspace_id` after closing a tab at `closed_idx`.
/// Returns `None` when no tabs remain in `active_workspace_id` so the caller opens a fresh workspace NewTab.
pub fn select_next_tab_after_close(
    remaining_order: &[String],
    closed_idx: usize,
    active_workspace_id: &str,
    tab_workspaces: &HashMap<String, String>,
) -> Option<String> {
    let ws_tabs: Vec<(usize, &String)> = remaining_order
        .iter()
        .enumerate()
        .filter(|(_, tid)| {
            tab_workspaces
                .get(*tid)
                .map(|ws| ws == active_workspace_id)
                .unwrap_or(false)
        })
        .collect();
    if ws_tabs.is_empty() {
        return None;
    }
    ws_tabs
        .iter()
        .find(|(pos, _)| *pos >= closed_idx)
        .or_else(|| ws_tabs.last())
        .map(|(_, tid)| (*tid).clone())
}

/// Determines whether dismissing an overlay should programmatically restore keyboard
/// and wheel focus to the active tab webview. Omnibox dismissals are excluded so clearing
/// the address bar with Backspace never steals focus away from the omnibox input.
pub fn should_focus_active_tab_after_overlay(prev: &OverlayKind, next: &OverlayKind) -> bool {
    *next == OverlayKind::None
        && matches!(
            prev,
            OverlayKind::CommandPalette
                | OverlayKind::Find
                | OverlayKind::Shield
                | OverlayKind::Performance
                | OverlayKind::Profiles
                | OverlayKind::Extensions
        )
}

#[cfg(test)]
mod tests {
    use super::*;
    use stancraft_core::paths::resolve_suite_paths;
    use tempfile::TempDir;

    #[test]
    fn incognito_state_uses_isolated_temp_dir_not_default_profile() {
        let suite = TempDir::new().expect("suite");
        let appdata = TempDir::new().expect("appdata");
        let paths = resolve_suite_paths(suite.path(), appdata.path()).expect("paths");
        let default_profile = paths.profiles_dir.join("default");

        let st = BrowserState::new(paths, "default".to_string(), true).expect("incognito state");
        assert!(st.is_incognito);
        assert_ne!(st.profile_dir, default_profile);
        assert!(!st.env_spec.data_directory.starts_with(&default_profile));
        assert!(!st.extensions_dir.starts_with(&default_profile));
    }

    #[test]
    fn internal_webview_url_scopes_window_id() {
        let url = BrowserState::webview_url_for_tab("beyondcraft://settings", "win-abc");
        match url {
            WebviewUrl::App(p) => {
                assert_eq!(p.to_string_lossy(), "index.html#/settings?win=win-abc");
            }
            _ => panic!("expected App URL"),
        }
    }

    #[test]
    fn select_next_tab_after_close_stays_within_active_workspace() {
        let order = vec![
            "tab-main-1".to_string(),
            "tab-work-1".to_string(),
            "tab-work-2".to_string(),
        ];
        let mut ws_map = HashMap::new();
        ws_map.insert("tab-main-1".to_string(), "main".to_string());
        ws_map.insert("tab-work-1".to_string(), "work".to_string());
        ws_map.insert("tab-work-2".to_string(), "work".to_string());

        // Closing the second tab in "work" picks the remaining "work" tab, never jumping to "main"
        assert_eq!(
            select_next_tab_after_close(&order, 2, "work", &ws_map),
            Some("tab-work-2".to_string())
        );

        // Closing the last tab in "empty_ws" returns None instead of focusing a tab in another workspace
        assert_eq!(
            select_next_tab_after_close(&order, 0, "research", &ws_map),
            None
        );
    }

    #[test]
    fn default_memory_profile_is_turbo_lite_full_speed_zero_throttle() {
        let suite = TempDir::new().expect("suite");
        let appdata = TempDir::new().expect("appdata");
        let paths = resolve_suite_paths(suite.path(), appdata.path()).expect("paths");
        let st = BrowserState::new(paths, "default".to_string(), false).expect("state");
        assert_eq!(*st.memory_profile.read().expect("mp"), MemoryProfile::TurboLite);
        assert_eq!(st.hibernation_timeout_secs.load(Ordering::Relaxed), 0);
        assert_eq!(st.max_tabs_per_window.load(Ordering::Relaxed), 0);
        assert_eq!(st.max_ram_budget_mb.load(Ordering::Relaxed), 0);
        assert!(!*st.google_suggest_enabled.read().expect("suggest"));
        let net = st.network_settings.read().expect("net");
        assert_eq!(net.doh_mode, crate::network::SecureDnsMode::Secure);
        assert_eq!(net.doh_provider, "cloudflare");
        assert_eq!(net.proxy_mode, crate::network::ProxyMode::System);
    }

    #[test]
    fn tab_cap_eviction_prefers_oldest_hibernated_and_protects_pinned_audible_active() {
        let order = vec![
            "t-pinned".to_string(),
            "t-audible".to_string(),
            "t-live".to_string(),
            "t-hib".to_string(),
            "t-active".to_string(),
        ];
        let mut meta = HashMap::new();
        meta.insert(
            "t-pinned".to_string(),
            TabEvictionMeta { is_pinned: true, is_audible: false, is_hibernated: true },
        );
        meta.insert(
            "t-audible".to_string(),
            TabEvictionMeta { is_pinned: false, is_audible: true, is_hibernated: false },
        );
        meta.insert(
            "t-live".to_string(),
            TabEvictionMeta { is_pinned: false, is_audible: false, is_hibernated: false },
        );
        meta.insert(
            "t-hib".to_string(),
            TabEvictionMeta { is_pinned: false, is_audible: false, is_hibernated: true },
        );
        meta.insert(
            "t-active".to_string(),
            TabEvictionMeta { is_pinned: false, is_audible: false, is_hibernated: false },
        );

        assert_eq!(
            select_eviction_candidate_for_tab_cap(&order, Some("t-active"), None, &meta),
            Some("t-hib".to_string())
        );

        meta.get_mut("t-hib").expect("hib").is_hibernated = false;
        assert_eq!(
            select_eviction_candidate_for_tab_cap(&order, Some("t-active"), None, &meta),
            Some("t-live".to_string())
        );

        let protected = vec!["t-pinned".to_string(), "t-audible".to_string(), "t-active".to_string()];
        assert_eq!(
            select_eviction_candidate_for_tab_cap(&protected, Some("t-active"), None, &meta),
            None
        );
    }

    #[test]
    fn incognito_inherits_default_profile_search_engine_read_only() {
        let suite = TempDir::new().expect("suite");
        let appdata = TempDir::new().expect("appdata");
        let paths = resolve_suite_paths(suite.path(), appdata.path()).expect("paths");

        let normal = BrowserState::new(paths.clone(), "default".to_string(), false).expect("normal");
        normal
            .db
            .set_setting("default_search_engine", "duckduckgo")
            .expect("save ddg");
        drop(normal);

        let incog = BrowserState::new(paths, "default".to_string(), true).expect("incog");
        assert!(incog.is_incognito);
        assert_eq!(
            incog.default_search_engine.read().expect("eng").as_str(),
            "duckduckgo"
        );
    }

    #[test]
    fn overlay_dismissal_restores_tab_focus_without_stealing_omnibox_typing() {
        assert!(should_focus_active_tab_after_overlay(
            &OverlayKind::CommandPalette,
            &OverlayKind::None
        ));
        assert!(should_focus_active_tab_after_overlay(
            &OverlayKind::Find,
            &OverlayKind::None
        ));
        assert!(should_focus_active_tab_after_overlay(
            &OverlayKind::Shield,
            &OverlayKind::None
        ));
        assert!(should_focus_active_tab_after_overlay(
            &OverlayKind::Performance,
            &OverlayKind::None
        ));
        assert!(should_focus_active_tab_after_overlay(
            &OverlayKind::Profiles,
            &OverlayKind::None
        ));
        assert!(should_focus_active_tab_after_overlay(
            &OverlayKind::Extensions,
            &OverlayKind::None
        ));
        assert!(!should_focus_active_tab_after_overlay(
            &OverlayKind::Omnibox,
            &OverlayKind::None
        ));
        assert!(!should_focus_active_tab_after_overlay(
            &OverlayKind::None,
            &OverlayKind::CommandPalette
        ));
    }
}
