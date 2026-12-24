// File: apps/stancraft/ui/src/__tests__/App.test.ts

import { describe, expect, it, vi } from "vitest";
import { fireEvent, render, screen, waitFor } from "@testing-library/svelte";
import App from "../App.svelte";
import type { StanCraftApi, SuiteSnapshot } from "../lib/tauri";

function makeSnapshot(beyondcraftRunning = false): SuiteSnapshot {
  return {
    paths: {
      suite_root: "C:\\CraftbyAlbert",
      data_root: "C:\\CraftbyAlbert\\.stancraft",
      config_path: "C:\\CraftbyAlbert\\.stancraft\\config.json",
      registry_path: "C:\\CraftbyAlbert\\.stancraft\\registry.json",
      apps_dir: "C:\\CraftbyAlbert\\.stancraft\\apps",
      profiles_dir: "C:\\CraftbyAlbert\\.stancraft\\profiles",
      adblock_dir: "C:\\CraftbyAlbert\\.stancraft\\adblock",
      downloads_dir: "C:\\CraftbyAlbert\\.stancraft\\downloads",
      storage_mode: "portable",
    },
    config: {
      theme: "dark",
      storage_mode: "portable",
      accent_style: "monochrome",
      launch_on_startup: false,
      minimize_to_tray: true,
    },
    beyondcraft_running: beyondcraftRunning,
    apps: [
      {
        entry: {
          id: "beyondcraft",
          name: "BeyondCraft",
          tagline: "Lightweight Rust browser with MV3 & tab hibernation",
          description: "Fast daily-driver browser",
          category: "Browser",
          source: "workspace_binary",
          executable_path: "C:\\CraftbyAlbert\\dist\\beyondcraft.exe",
          original_executable_path: null,
          cli_path: null,
          github_repo: null,
          installed_version: "0.1.0",
          latest_version: null,
          icon_key: "globe",
          launch_args: [],
          pinned: true,
          updated_at: null,
        },
        exists_on_disk: true,
        disk_bytes: 12 * 1024 * 1024,
        process: {
          is_running: beyondcraftRunning,
          pids: beyondcraftRunning ? [4242] : [],
          memory_bytes: beyondcraftRunning ? 68 * 1024 * 1024 : 0,
          cpu_percent: beyondcraftRunning ? 1.2 : 0,
        },
      },
      {
        entry: {
          id: "craft-anything",
          name: "Craft Anything",
          tagline: "Inspect & rebuild any software with AI tools",
          description: "Detected local binary",
          category: "Developer",
          source: "local_path",
          executable_path: "C:\\CraftbyAlbert\\Craft Anything\\craft-anything.exe",
          original_executable_path: "C:\\CraftbyAlbert\\Craft Anything\\craft-anything.exe",
          cli_path: "C:\\CraftbyAlbert\\Craft Anything\\craft-anything-cli.exe",
          github_repo: "storytold/craft-anything",
          installed_version: "0.7.0",
          latest_version: null,
          icon_key: "wrench",
          launch_args: [],
          pinned: true,
          updated_at: null,
        },
        exists_on_disk: true,
        disk_bytes: 106 * 1024 * 1024,
        process: { is_running: false, pids: [], memory_bytes: 0, cpu_percent: 0 },
      },
    ],
  };
}

function makeMockApi(snapshot: SuiteSnapshot): StanCraftApi {
  return {
    getSuiteSnapshot: vi.fn().mockResolvedValue(snapshot),
    launchApp: vi.fn().mockResolvedValue(1001),
    stopApp: vi.fn().mockResolvedValue(1),
    openAppFolder: vi.fn().mockResolvedValue(undefined),
    openDataFolder: vi.fn().mockResolvedValue(undefined),
    addLocalApp: vi.fn().mockResolvedValue(snapshot.apps[0]!.entry),
    deleteApp: vi.fn().mockResolvedValue(undefined),
    checkAppUpdate: vi.fn().mockResolvedValue({
      repo: "storytold/craft-anything",
      latest_version: "0.8.0",
      update_available: true,
      release_url: "https://github.com/storytold/craft-anything/releases/latest",
      asset_name: "craft-anything-win-x64.zip",
      asset_url: "https://example.com/craft.zip",
      asset_kind: "portable_zip",
      checksum_url: null,
      published_at: null,
    }),
    previewGitHubRepo: vi.fn().mockResolvedValue({
      repo: "owner/tool",
      latest_version: "1.0.0",
      update_available: true,
      release_url: "https://github.com/owner/tool",
      asset_name: "tool-x64.zip",
      asset_url: "https://example.com/tool.zip",
      asset_kind: "portable_zip",
      checksum_url: null,
      published_at: null,
    }),
    installGitHubApp: vi.fn().mockResolvedValue({
      installed_version: "0.8.0",
      install_dir: "C:\\CraftbyAlbert\\.stancraft\\apps\\craft-anything",
      executable_path: "C:\\CraftbyAlbert\\.stancraft\\apps\\craft-anything\\craft-anything.exe",
      sha256_hex: "abc123",
      checksum_verified: true,
      asset_kind: "portable_zip",
    }),
    launchExternalInstaller: vi.fn().mockResolvedValue(2002),
    revertAppToOriginal: vi.fn().mockResolvedValue(snapshot.apps[1]!.entry),
    updateSuiteConfig: vi.fn().mockImplementation(async (cfg) => cfg),
    switchSuiteStorage: vi.fn().mockResolvedValue(snapshot.paths),
    windowMinimize: vi.fn().mockResolvedValue(undefined),
    windowToggleMaximize: vi.fn().mockResolvedValue(undefined),
    windowCloseOrTray: vi.fn().mockResolvedValue(undefined),
    onDownloadProgress: vi.fn().mockResolvedValue(() => {}),
  };
}

describe("StanCraft Svelte 5 Launcher App", () => {
  it("renders BeyondCraft and Craft Anything cards with running RAM telemetry", async () => {
    const api = makeMockApi(makeSnapshot(true));
    render(App, { props: { api } });

    expect(await screen.findByText("BeyondCraft")).toBeInTheDocument();
    expect(screen.getByText("Craft Anything")).toBeInTheDocument();
    expect(screen.getByText(/Running · 68\.0 MB RAM/)).toBeInTheDocument();
    expect(screen.getByText(/SUITE TELEMETRY · 1 active · 68\.0 MB RAM/)).toBeInTheDocument();
    expect(screen.getByText("v0.7.0")).toBeInTheDocument();
  });

  it("opens Command Palette on Ctrl+K and launches app", async () => {
    const api = makeMockApi(makeSnapshot(false));
    render(App, { props: { api } });
    await screen.findByText("BeyondCraft");

    await fireEvent.keyDown(window, { key: "k", ctrlKey: true });
    expect(screen.getByRole("dialog", { name: "Command palette" })).toBeInTheDocument();
    await fireEvent.click(screen.getByText("Launch BeyondCraft"));
    await waitFor(() => expect(api.launchApp).toHaveBeenCalledWith("beyondcraft"));
  });

  it("shows running-process guard when switching storage while BeyondCraft is active", async () => {
    const api = makeMockApi(makeSnapshot(true));
    render(App, { props: { api } });
    await screen.findByText("BeyondCraft");

    await fireEvent.click(screen.getByRole("button", { name: /Storage/i }));
    expect(screen.getByText(/BeyondCraft is currently running/i)).toBeInTheDocument();
    expect(screen.getByRole("button", { name: /Stop BeyondCraft & Switch/i })).toBeInTheDocument();
  });

  it("switches Add App modal between Local Executable and GitHub Release tabs", async () => {
    const api = makeMockApi(makeSnapshot(false));
    render(App, { props: { api } });
    await screen.findByText("BeyondCraft");

    await fireEvent.click(screen.getByRole("button", { name: /Add App/i }));
    expect(screen.getByText("Local Executable")).toBeInTheDocument();
    await fireEvent.click(screen.getByRole("button", { name: "GitHub Release" }));
    expect(screen.getByPlaceholderText("owner/repository")).toBeInTheDocument();
  });
});
