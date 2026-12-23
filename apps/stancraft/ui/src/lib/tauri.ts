// File: apps/stancraft/ui/src/lib/tauri.ts

import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import type { ThemeMode } from "@stancraft/ui";

export type StorageMode = "portable" | "appdata";
export type AppSource = "workspace_binary" | "local_path" | "git_hub_release";
export type AssetKind = "portable_zip" | "standalone_exe" | "external_installer";

export interface SuitePaths {
  suite_root: string;
  data_root: string;
  config_path: string;
  registry_path: string;
  apps_dir: string;
  profiles_dir: string;
  adblock_dir: string;
  downloads_dir: string;
  storage_mode: StorageMode;
}

export interface SuiteConfig {
  theme: ThemeMode;
  storage_mode: StorageMode;
  accent_style: string;
  launch_on_startup: boolean;
  minimize_to_tray: boolean;
}

export interface ProcessStats {
  is_running: boolean;
  pids: number[];
  memory_bytes: number;
  cpu_percent: number;
}

export interface AppEntry {
  id: string;
  name: string;
  tagline: string;
  description: string;
  category: string;
  source: AppSource;
  executable_path: string;
  original_executable_path: string | null;
  cli_path: string | null;
  github_repo: string | null;
  installed_version: string;
  latest_version: string | null;
  icon_key: string;
  launch_args: string[];
  pinned: boolean;
  updated_at: string | null;
}

export interface AppRuntimeCard {
  entry: AppEntry;
  exists_on_disk: boolean;
  disk_bytes: number;
  process: ProcessStats;
}

export interface SuiteSnapshot {
  paths: SuitePaths;
  config: SuiteConfig;
  apps: AppRuntimeCard[];
  beyondcraft_running: boolean;
}

export interface AddLocalAppInput {
  name: string;
  tagline: string;
  description: string;
  category: string;
  executable_path: string;
  github_repo: string | null;
  launch_args: string[];
}

export interface ReleaseCheckResult {
  repo: string;
  latest_version: string;
  update_available: boolean;
  release_url: string;
  asset_name: string | null;
  asset_url: string | null;
  asset_kind: AssetKind | null;
  checksum_url: string | null;
  published_at: string | null;
}

export interface InstallOutcome {
  installed_version: string;
  install_dir: string;
  executable_path: string;
  sha256_hex: string;
  checksum_verified: boolean;
  asset_kind: AssetKind;
}

export interface DownloadProgressPayload {
  app_id: string;
  downloaded_bytes: number;
  total_bytes: number | null;
}

export interface StanCraftApi {
  getSuiteSnapshot: () => Promise<SuiteSnapshot>;
  launchApp: (appId: string) => Promise<number>;
  stopApp: (appId: string) => Promise<number>;
  openAppFolder: (appId: string) => Promise<void>;
  openDataFolder: () => Promise<void>;
  addLocalApp: (input: AddLocalAppInput) => Promise<AppEntry>;
  deleteApp: (appId: string) => Promise<void>;
  checkAppUpdate: (appId: string) => Promise<ReleaseCheckResult>;
  previewGitHubRepo: (repo: string) => Promise<ReleaseCheckResult>;
  installGitHubApp: (args: {
    repo: string;
    appId?: string;
    name?: string;
    tagline?: string;
  }) => Promise<InstallOutcome>;
  launchExternalInstaller: (installerPath: string) => Promise<number>;
  revertAppToOriginal: (appId: string) => Promise<AppEntry>;
  updateSuiteConfig: (config: SuiteConfig) => Promise<SuiteConfig>;
  switchSuiteStorage: (
    target: StorageMode,
    copyData: boolean,
    stopRunning: boolean,
  ) => Promise<SuitePaths>;
  windowMinimize: () => Promise<void>;
  windowToggleMaximize: () => Promise<void>;
  windowCloseOrTray: () => Promise<void>;
  onDownloadProgress: (cb: (payload: DownloadProgressPayload) => void) => Promise<UnlistenFn>;
}

export const tauriApi: StanCraftApi = {
  getSuiteSnapshot: () => invoke<SuiteSnapshot>("get_suite_snapshot"),
  launchApp: (appId) => invoke<number>("launch_app", { appId }),
  stopApp: (appId) => invoke<number>("stop_app", { appId }),
  openAppFolder: (appId) => invoke<void>("open_app_folder", { appId }),
  openDataFolder: () => invoke<void>("open_data_folder"),
  addLocalApp: (input) => invoke<AppEntry>("add_local_app", { input }),
  deleteApp: (appId) => invoke<void>("delete_app", { appId }),
  checkAppUpdate: (appId) => invoke<ReleaseCheckResult>("check_app_update", { appId }),
  previewGitHubRepo: (repo) => invoke<ReleaseCheckResult>("preview_github_repo", { repo }),
  installGitHubApp: ({ repo, appId, name, tagline }) =>
    invoke<InstallOutcome>("install_github_app", {
      repo,
      appId: appId ?? null,
      name: name ?? null,
      tagline: tagline ?? null,
    }),
  launchExternalInstaller: (installerPath) =>
    invoke<number>("launch_external_installer", { installerPath }),
  revertAppToOriginal: (appId) => invoke<AppEntry>("revert_app_to_original", { appId }),
  updateSuiteConfig: (config) => invoke<SuiteConfig>("update_suite_config", { config }),
  switchSuiteStorage: (target, copyData, stopRunning) =>
    invoke<SuitePaths>("switch_suite_storage", { target, copyData, stopRunning }),
  windowMinimize: () => invoke<void>("window_minimize"),
  windowToggleMaximize: () => invoke<void>("window_toggle_maximize"),
  windowCloseOrTray: () => invoke<void>("window_close_or_tray"),
  onDownloadProgress: (cb) =>
    listen<DownloadProgressPayload>("stancraft://download-progress", (e) => cb(e.payload)),
};

export function formatBytes(bytes: number): string {
  if (bytes <= 0) {
    return "0 B";
  }
  const units = ["B", "KB", "MB", "GB"];
  let val = bytes;
  let idx = 0;
  while (val >= 1024 && idx < units.length - 1) {
    val /= 1024;
    idx += 1;
  }
  return `${val >= 100 || idx === 0 ? val.toFixed(0) : val.toFixed(1)} ${units[idx]}`;
}
