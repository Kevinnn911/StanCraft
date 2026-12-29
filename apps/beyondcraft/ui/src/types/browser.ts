// File: apps/beyondcraft/ui/src/types/browser.ts

import type { ThemeMode } from "@stancraft/ui";

export type LayoutMode = "horizontal" | "vertical" | "zen";
export type SidebarDrawer = "none" | "bookmarks" | "history" | "downloads" | "extensions";
export type MemoryProfile = "turbo_lite" | "ultra_lite" | "eco_cpu" | "balanced" | "performance";
export type OverlayKind =
  | "none"
  | "omnibox"
  | "command_palette"
  | "shield"
  | "performance"
  | "profiles"
  | "find"
  | "extensions";

export interface SuiteConfig {
  theme: ThemeMode;
  storage_mode: "portable" | "appdata";
  accent_style: string;
  launch_on_startup: boolean;
  minimize_to_tray: boolean;
}

export interface TabSnapshot {
  id: string;
  window_id: string;
  workspace_id: string;
  title: string;
  url: string;
  favicon_url: string | null;
  is_loading: boolean;
  can_go_back: boolean;
  can_go_forward: boolean;
  is_pinned: boolean;
  is_muted: boolean;
  is_audible: boolean;
  is_hibernated: boolean;
  zoom_factor: number;
  blocked_count: number;
}

export interface WorkspaceRecord {
  id: string;
  name: string;
  icon: string;
  sort_order: number;
}

export interface ShieldStats {
  enabled: boolean;
  total_blocked: number;
  filter_rules_count: number;
  custom_rules_count: number;
  last_updated: string | null;
}

export interface BrowserMemorySnapshot {
  total_memory_bytes: number;
  host_memory_bytes: number;
  webview_memory_bytes: number;
  webview_process_count: number;
  active_tabs: number;
  hibernated_tabs: number;
  total_tabs: number;
  estimated_saved_bytes: number;
  max_ram_budget_mb: number;
  governor_active: boolean;
}

export type SecureDnsMode = "secure" | "automatic" | "off";

export type ProxyMode = "system" | "manual";

export interface NetworkSettings {
  doh_mode: SecureDnsMode;
  doh_provider: string;
  doh_custom_url: string;
  proxy_mode: ProxyMode;
  proxy_server: string;
  proxy_bypass_list: string;
}

export interface BrowserWindowSnapshot {
  window_id: string;
  active_tab_id: string | null;
  split_tab_id: string | null;
  active_workspace_id: string;
  layout_mode: LayoutMode;
  show_bookmarks_bar: boolean;
  drawer: SidebarDrawer;
  overlay: OverlayKind;
  omnibox_query: string;
  tabs: TabSnapshot[];
  workspaces: WorkspaceRecord[];
  suite_config: SuiteConfig;
  profile_slug: string;
  is_incognito: boolean;
  shield: ShieldStats;
  memory: BrowserMemorySnapshot;
  default_search_engine: string;
  hibernation_timeout_secs: number;
  google_suggest_enabled: boolean;
  memory_profile: MemoryProfile;
  eco_mode: boolean;
  max_tabs_per_window: number;
  max_ram_budget_mb: number;
  network_settings: NetworkSettings;
  network_restart_required: boolean;
  notice: string | null;
}

export interface OmniboxSuggestion {
  kind: string;
  label: string;
  url: string;
  detail: string;
}

export interface Bookmark {
  id: string;
  parent_id: string | null;
  title: string;
  url: string | null;
  favicon_url?: string | null;
  is_folder: boolean;
  on_toolbar: boolean;
  created_at: string;
}

export interface HistoryEntry {
  id: string;
  url: string;
  title: string;
  visit_count: number;
  last_visited_at: string;
}

export interface DownloadRecord {
  id: string;
  filename: string;
  url: string;
  save_path: string;
  total_bytes: number;
  received_bytes: number;
  state: string;
  created_at: string;
}

export interface ExtensionManifestSummary {
  id: string;
  name: string;
  version: string;
  description: string;
  manifest_version: number;
  default_popup: string | null;
  options_page: string | null;
  permissions: string[];
  compatibility_warnings: string[];
  install_path: string;
  enabled: boolean;
}

export interface UserscriptRecord {
  id: string;
  name: string;
  namespace: string;
  version: string;
  source_code: string;
  enabled: boolean;
  updated_at: string;
}

export interface ProfileInfo {
  slug: string;
  display_name: string;
  path: string;
  is_incognito: boolean;
}

export interface DetectedBrowserProfile {
  browser_name: string;
  bookmarks_path: string;
}

export interface ImportSummary {
  folders_imported: number;
  bookmarks_imported: number;
}
