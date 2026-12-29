// File: apps/beyondcraft/ui/src/lib/tauri.ts

import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import type {
  Bookmark,
  BrowserMemorySnapshot,
  BrowserWindowSnapshot,
  DetectedBrowserProfile,
  DownloadRecord,
  ExtensionManifestSummary,
  HistoryEntry,
  ImportSummary,
  LayoutMode,
  MemoryProfile,
  NetworkSettings,
  OmniboxSuggestion,
  OverlayKind,
  ProfileInfo,
  ShieldStats,
  SidebarDrawer,
  SuiteConfig,
  UserscriptRecord,
  WorkspaceRecord,
} from "../types/browser";

export interface OmniboxPopupPayload {
  window_id: string;
  query: string;
  active_index: number;
  suggestions: OmniboxSuggestion[];
}

export interface BeyondCraftApi {
  getWindowSnapshot: (windowId?: string) => Promise<BrowserWindowSnapshot>;
  onStateUpdated: (cb: (snap: BrowserWindowSnapshot) => void) => Promise<UnlistenFn>;
  onDownloadsUpdated: (cb: () => void) => Promise<UnlistenFn>;
  onBookmarksUpdated: (cb: () => void) => Promise<UnlistenFn>;
  onFocusOmnibox: (cb: (windowId: string) => void) => Promise<UnlistenFn>;
  onOmniboxUpdated?: (cb: (payload: OmniboxPopupPayload) => void) => Promise<UnlistenFn>;
  syncOmniboxPopup?: (input: {
    window_id?: string;
    open: boolean;
    query: string;
    x?: number;
    y?: number;
    width?: number;
    height?: number;
    active_index: number;
    suggestions: OmniboxSuggestion[];
  }) => Promise<void>;
  getOmniboxPopupState?: (windowId?: string) => Promise<OmniboxPopupPayload>;
  openTab: (args: {
    windowId?: string;
    url?: string;
    workspaceId?: string;
    activate?: boolean;
  }) => Promise<string>;
  activateTab: (windowId: string | undefined, tabId: string) => Promise<void>;
  closeTab: (windowId: string | undefined, tabId: string) => Promise<void>;
  reopenClosedTab: (windowId?: string) => Promise<string | null>;
  navigateOmnibox: (args: {
    windowId?: string;
    tabId?: string;
    input: string;
  }) => Promise<string>;
  getOmniboxSuggestions: (windowId: string | undefined, query: string) => Promise<OmniboxSuggestion[]>;
  tabGoBack: (tabId: string) => Promise<void>;
  tabGoForward: (tabId: string) => Promise<void>;
  tabReload: (tabId: string) => Promise<void>;
  tabTogglePin: (windowId: string | undefined, tabId: string) => Promise<void>;
  tabToggleMute: (windowId: string | undefined, tabId: string) => Promise<void>;
  tabSetZoom: (windowId: string | undefined, tabId: string, zoom: number) => Promise<void>;
  tabOpenDevtools: (tabId: string) => Promise<void>;
  tabFindInPage: (windowId: string | undefined, query: string, backwards?: boolean) => Promise<void>;
  hibernateTab: (tabId: string) => Promise<boolean>;
  hibernateAllIdleTabs: () => Promise<number>;
  purgeBrowserRam: (windowId?: string) => Promise<BrowserMemorySnapshot>;
  setLayoutMode: (windowId: string | undefined, mode: LayoutMode) => Promise<void>;
  toggleBookmarksBar: (windowId?: string) => Promise<void>;
  setSidebarDrawer: (windowId: string | undefined, drawer: SidebarDrawer) => Promise<void>;
  setOverlay: (
    windowId: string | undefined,
    overlay: OverlayKind,
    omniboxQuery?: string,
  ) => Promise<void>;
  toggleSplitView: (windowId?: string, secondaryTabId?: string) => Promise<void>;
  switchWorkspace: (windowId: string | undefined, workspaceId: string) => Promise<void>;
  createWorkspace: (
    windowId: string | undefined,
    name: string,
    icon?: string,
  ) => Promise<WorkspaceRecord>;
  newBrowserWindow: (url?: string) => Promise<string>;
  launchProfileWindow: (profileSlug: string | null, incognito: boolean) => Promise<void>;
  listBrowserProfiles: () => Promise<ProfileInfo[]>;
  createBrowserProfile: (slug: string) => Promise<ProfileInfo>;
  listBookmarks: () => Promise<Bookmark[]>;
  addBookmark: (input: {
    window_id?: string;
    parent_id?: string | null;
    title: string;
    url?: string | null;
    favicon_url?: string | null;
    is_folder: boolean;
    on_toolbar: boolean;
  }) => Promise<Bookmark>;
  deleteBookmark: (windowId: string | undefined, id: string) => Promise<void>;
  listHistory: (query?: string, limit?: number) => Promise<HistoryEntry[]>;
  clearHistory: () => Promise<void>;
  listDownloads: () => Promise<DownloadRecord[]>;
  revealDownloadPath: (path: string) => Promise<void>;
  toggleShield: (windowId: string | undefined, enabled: boolean) => Promise<ShieldStats>;
  toggleShieldDomainAllowlist: (
    windowId: string | undefined,
    domain: string,
    allowed: boolean,
  ) => Promise<string[]>;
  getShieldConfig: () => Promise<[string[], string]>;
  saveShieldCustomRules: (rulesText: string) => Promise<ShieldStats>;
  refreshShieldFilterLists: () => Promise<ShieldStats>;
  listExtensions: () => Promise<ExtensionManifestSummary[]>;
  installExtensionFromCws: (input: string) => Promise<ExtensionManifestSummary>;
  installExtensionUnpacked: (folderPath: string) => Promise<ExtensionManifestSummary>;
  toggleExtensionEnabled: (nameOrId: string, enabled: boolean) => Promise<void>;
  removeExtension: (extId: string, name: string) => Promise<void>;
  listUserscripts: () => Promise<UserscriptRecord[]>;
  saveUserscript: (id: string | null, sourceCode: string, enabled: boolean) => Promise<UserscriptRecord>;
  deleteUserscript: (id: string) => Promise<void>;
  detectImportableBrowsers: () => Promise<DetectedBrowserProfile[]>;
  importBookmarks: (windowId: string | undefined, filePath: string) => Promise<ImportSummary>;
  updateBrowserSettings: (args: {
    windowId?: string;
    defaultSearchEngine?: string;
    hibernationTimeoutSecs?: number;
    googleSuggestEnabled?: boolean;
    memoryProfile?: MemoryProfile;
    ecoMode?: boolean;
    maxTabsPerWindow?: number;
    maxRamBudgetMb?: number;
    networkSettings?: NetworkSettings;
    suiteConfig?: SuiteConfig;
  }) => Promise<void>;
  relaunchBrowser?: () => Promise<void>;
  dismissWindowNotice: (windowId?: string) => Promise<void>;
  windowMinimize: (windowId: string) => Promise<void>;
  windowToggleMaximize: (windowId: string) => Promise<void>;
  windowClose: (windowId: string) => Promise<void>;
  windowStartDragging: (windowId: string) => Promise<void>;
}

export const browserApi: BeyondCraftApi = {
  getWindowSnapshot: (windowId) => invoke("get_window_snapshot", { windowId: windowId ?? null }),
  onStateUpdated: (cb) =>
    listen<BrowserWindowSnapshot>("beyondcraft://state-updated", (e) => cb(e.payload)),
  onDownloadsUpdated: (cb) => listen("beyondcraft://downloads-updated", () => cb()),
  onBookmarksUpdated: (cb) => listen("beyondcraft://bookmarks-updated", () => cb()),
  onFocusOmnibox: (cb) =>
    listen<string>("beyondcraft://focus-omnibox", (e) => cb(e.payload)),
  onOmniboxUpdated: (cb) =>
    listen<OmniboxPopupPayload>("beyondcraft://omnibox-updated", (e) => cb(e.payload)),
  syncOmniboxPopup: (input) => invoke("sync_omnibox_popup", { input }),
  getOmniboxPopupState: (windowId) =>
    invoke("get_omnibox_popup_state", { windowId: windowId ?? null }),
  openTab: ({ windowId, url, workspaceId, activate }) =>
    invoke("open_tab", {
      windowId: windowId ?? null,
      url: url ?? null,
      workspaceId: workspaceId ?? null,
      activate: activate ?? true,
    }),
  activateTab: (windowId, tabId) =>
    invoke("activate_tab", { windowId: windowId ?? null, tabId }),
  closeTab: (windowId, tabId) => invoke("close_tab", { windowId: windowId ?? null, tabId }),
  reopenClosedTab: (windowId) => invoke("reopen_closed_tab", { windowId: windowId ?? null }),
  navigateOmnibox: ({ windowId, tabId, input }) =>
    invoke("navigate_omnibox", {
      windowId: windowId ?? null,
      tabId: tabId ?? null,
      input,
    }),
  getOmniboxSuggestions: (windowId, query) =>
    invoke("get_omnibox_suggestions", { windowId: windowId ?? null, query }),
  tabGoBack: (tabId) => invoke("tab_go_back", { tabId }),
  tabGoForward: (tabId) => invoke("tab_go_forward", { tabId }),
  tabReload: (tabId) => invoke("tab_reload", { tabId }),
  tabTogglePin: (windowId, tabId) =>
    invoke("tab_toggle_pin", { windowId: windowId ?? null, tabId }),
  tabToggleMute: (windowId, tabId) =>
    invoke("tab_toggle_mute", { windowId: windowId ?? null, tabId }),
  tabSetZoom: (windowId, tabId, zoom) =>
    invoke("tab_set_zoom", { windowId: windowId ?? null, tabId, zoom }),
  tabOpenDevtools: (tabId) => invoke("tab_open_devtools", { tabId }),
  tabFindInPage: (windowId, query, backwards) =>
    invoke("tab_find_in_page", {
      windowId: windowId ?? null,
      query,
      backwards: backwards ?? false,
    }),
  hibernateTab: (tabId) => invoke("hibernate_tab", { tabId }),
  hibernateAllIdleTabs: () => invoke("hibernate_all_idle_tabs"),
  purgeBrowserRam: (windowId) => invoke("purge_browser_ram", { windowId: windowId ?? null }),
  setLayoutMode: (windowId, mode) =>
    invoke("set_layout_mode", { windowId: windowId ?? null, mode }),
  toggleBookmarksBar: (windowId) => invoke("toggle_bookmarks_bar", { windowId: windowId ?? null }),
  setSidebarDrawer: (windowId, drawer) =>
    invoke("set_sidebar_drawer", { windowId: windowId ?? null, drawer }),
  setOverlay: (windowId, overlay, omniboxQuery) =>
    invoke("set_overlay", {
      windowId: windowId ?? null,
      overlay,
      omniboxQuery: omniboxQuery ?? null,
    }),
  toggleSplitView: (windowId, secondaryTabId) =>
    invoke("toggle_split_view", {
      windowId: windowId ?? null,
      secondaryTabId: secondaryTabId ?? null,
    }),
  switchWorkspace: (windowId, workspaceId) =>
    invoke("switch_workspace", { windowId: windowId ?? null, workspaceId }),
  createWorkspace: (windowId, name, icon) =>
    invoke("create_workspace", { windowId: windowId ?? null, name, icon: icon ?? null }),
  newBrowserWindow: (url) => invoke("new_browser_window", { url: url ?? null }),
  launchProfileWindow: (profileSlug, incognito) =>
    invoke("launch_profile_window", { profileSlug, incognito }),
  listBrowserProfiles: () => invoke("list_browser_profiles"),
  createBrowserProfile: (slug) => invoke("create_browser_profile", { slug }),
  listBookmarks: () => invoke("list_bookmarks"),
  addBookmark: (input) =>
    invoke("add_bookmark", {
      input: {
        window_id: input.window_id ?? null,
        parent_id: input.parent_id ?? null,
        title: input.title,
        url: input.url ?? null,
        favicon_url: input.favicon_url ?? null,
        is_folder: input.is_folder,
        on_toolbar: input.on_toolbar,
      },
    }),
  deleteBookmark: (windowId, id) =>
    invoke("delete_bookmark", { windowId: windowId ?? null, id }),
  listHistory: (query, limit) =>
    invoke("list_history", { query: query ?? null, limit: limit ?? 200 }),
  clearHistory: () => invoke("clear_history"),
  listDownloads: () => invoke("list_downloads"),
  revealDownloadPath: (path) => invoke("reveal_download_path", { path }),
  toggleShield: (windowId, enabled) =>
    invoke("toggle_shield", { windowId: windowId ?? null, enabled }),
  toggleShieldDomainAllowlist: (windowId, domain, allowed) =>
    invoke("toggle_shield_domain_allowlist", { windowId: windowId ?? null, domain, allowed }),
  getShieldConfig: () => invoke("get_shield_config"),
  saveShieldCustomRules: (rulesText) => invoke("save_shield_custom_rules", { rulesText }),
  refreshShieldFilterLists: () => invoke("refresh_shield_filter_lists"),
  listExtensions: () => invoke("list_extensions"),
  installExtensionFromCws: (input) => invoke("install_extension_from_cws", { input }),
  installExtensionUnpacked: (folderPath) => invoke("install_extension_unpacked", { folderPath }),
  toggleExtensionEnabled: (nameOrId, enabled) =>
    invoke("toggle_extension_enabled", { nameOrId, enabled }),
  removeExtension: (extId, name) => invoke("remove_extension", { extId, name }),
  listUserscripts: () => invoke("list_userscripts"),
  saveUserscript: (id, sourceCode, enabled) =>
    invoke("save_userscript", { id, sourceCode, enabled }),
  deleteUserscript: (id) => invoke("delete_userscript", { id }),
  detectImportableBrowsers: () => invoke("detect_importable_browsers"),
  importBookmarks: (windowId, filePath) =>
    invoke("import_bookmarks", { windowId: windowId ?? null, filePath }),
  updateBrowserSettings: ({
    windowId,
    defaultSearchEngine,
    hibernationTimeoutSecs,
    googleSuggestEnabled,
    memoryProfile,
    ecoMode,
    maxTabsPerWindow,
    maxRamBudgetMb,
    networkSettings,
    suiteConfig,
  }) =>
    invoke("update_browser_settings", {
      input: {
        window_id: windowId ?? null,
        default_search_engine: defaultSearchEngine ?? null,
        hibernation_timeout_secs: hibernationTimeoutSecs ?? null,
        google_suggest_enabled: googleSuggestEnabled ?? null,
        memory_profile: memoryProfile ?? null,
        eco_mode: ecoMode ?? null,
        max_tabs_per_window: maxTabsPerWindow ?? null,
        max_ram_budget_mb: maxRamBudgetMb ?? null,
        network_settings: networkSettings ?? null,
        suite_config: suiteConfig ?? null,
      },
    }),
  relaunchBrowser: () => invoke("relaunch_browser"),
  dismissWindowNotice: (windowId) =>
    invoke("dismiss_window_notice", { windowId: windowId ?? null }),
  windowMinimize: (windowId) => invoke("browser_window_minimize", { windowId }),
  windowToggleMaximize: (windowId) => invoke("browser_window_toggle_maximize", { windowId }),
  windowClose: (windowId) => invoke("browser_window_close", { windowId }),
  windowStartDragging: (windowId) => invoke("browser_window_start_dragging", { windowId }),
};

export function formatRam(bytes: number): string {
  if (bytes <= 0) {
    return "0 MB";
  }
  const mb = bytes / (1024 * 1024);
  if (mb >= 1024) {
    return `${(mb / 1024).toFixed(2)} GB`;
  }
  return `${mb.toFixed(0)} MB`;
}

export function extractDomain(rawUrl: string): string {
  try {
    return new URL(rawUrl).hostname;
  } catch {
    return "";
  }
}

export function searchEngineLabel(engine: string): string {
  switch (engine.trim().toLowerCase()) {
    case "duckduckgo":
    case "ddg":
      return "DuckDuckGo";
    case "bing":
      return "Bing";
    case "brave":
      return "Brave Search";
    default:
      return "Google";
  }
}
