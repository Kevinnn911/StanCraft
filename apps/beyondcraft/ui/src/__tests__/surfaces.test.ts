// File: apps/beyondcraft/ui/src/__tests__/surfaces.test.ts

import { describe, expect, it, vi } from "vitest";
import { fireEvent, render, screen } from "@testing-library/svelte";
import ChromeTop from "../surfaces/ChromeTop.svelte";
import ChromeSidebar from "../surfaces/ChromeSidebar.svelte";
import ChromeOverlay from "../surfaces/ChromeOverlay.svelte";
import type { BeyondCraftApi } from "../lib/tauri";
import type { BrowserWindowSnapshot } from "../types/browser";

function makeSnapshot(overrides: Partial<BrowserWindowSnapshot> = {}): BrowserWindowSnapshot {
  return {
    window_id: "win-1",
    active_tab_id: "tab-1",
    split_tab_id: null,
    active_workspace_id: "main",
    layout_mode: "horizontal",
    show_bookmarks_bar: true,
    drawer: "none",
    overlay: "none",
    omnibox_query: "",
    tabs: [
      {
        id: "tab-1",
        window_id: "win-1",
        workspace_id: "main",
        title: "Google",
        url: "https://www.google.com",
        favicon_url: null,
        is_loading: false,
        can_go_back: true,
        can_go_forward: false,
        is_pinned: false,
        is_muted: false,
        is_audible: false,
        is_hibernated: false,
        zoom_factor: 1.0,
        blocked_count: 14,
      },
      {
        id: "tab-2",
        window_id: "win-1",
        workspace_id: "main",
        title: "GitHub",
        url: "https://github.com",
        favicon_url: null,
        is_loading: false,
        can_go_back: false,
        can_go_forward: false,
        is_pinned: false,
        is_muted: false,
        is_audible: false,
        is_hibernated: true,
        zoom_factor: 1.0,
        blocked_count: 2,
      },
    ],
    workspaces: [
      { id: "main", name: "Main", icon: "layers", sort_order: 0 },
      { id: "work", name: "Work", icon: "briefcase", sort_order: 1 },
    ],
    suite_config: {
      theme: "dark",
      storage_mode: "portable",
      accent_style: "monochrome",
      launch_on_startup: false,
      minimize_to_tray: true,
    },
    profile_slug: "default",
    is_incognito: false,
    shield: {
      enabled: true,
      total_blocked: 16,
      filter_rules_count: 55,
      custom_rules_count: 0,
      last_updated: null,
    },
    memory: {
      total_memory_bytes: 52 * 1024 * 1024,
      host_memory_bytes: 3 * 1024 * 1024,
      webview_memory_bytes: 49 * 1024 * 1024,
      webview_process_count: 2,
      active_tabs: 1,
      hibernated_tabs: 1,
      total_tabs: 2,
      estimated_saved_bytes: 95 * 1024 * 1024,
      max_ram_budget_mb: 70,
      governor_active: true,
    },
    default_search_engine: "google",
    hibernation_timeout_secs: 0,
    google_suggest_enabled: false,
    memory_profile: "turbo_lite",
    eco_mode: false,
    max_tabs_per_window: 0,
    max_ram_budget_mb: 0,
    network_settings: {
      doh_mode: "secure",
      doh_provider: "cloudflare",
      doh_custom_url: "",
      proxy_mode: "system",
      proxy_server: "",
      proxy_bypass_list: "localhost;127.0.0.1;::1;*.local;tauri.localhost",
    },
    network_restart_required: false,
    notice: null,
    ...overrides,
  };
}

function makeMockApi(): BeyondCraftApi {
  return {
    getWindowSnapshot: vi.fn().mockResolvedValue(makeSnapshot()),
    onStateUpdated: vi.fn().mockResolvedValue(() => {}),
    onDownloadsUpdated: vi.fn().mockResolvedValue(() => {}),
    onBookmarksUpdated: vi.fn().mockResolvedValue(() => {}),
    onFocusOmnibox: vi.fn().mockResolvedValue(() => {}),
    openTab: vi.fn().mockResolvedValue("tab-3"),
    activateTab: vi.fn().mockResolvedValue(undefined),
    closeTab: vi.fn().mockResolvedValue(undefined),
    reopenClosedTab: vi.fn().mockResolvedValue(null),
    navigateOmnibox: vi.fn().mockResolvedValue("https://www.google.com"),
    getOmniboxSuggestions: vi.fn().mockResolvedValue([
      {
        kind: "search",
        label: "rust browser",
        url: "https://google.com/search?q=rust",
        detail: "Google Search",
      },
    ]),
    tabGoBack: vi.fn().mockResolvedValue(undefined),
    tabGoForward: vi.fn().mockResolvedValue(undefined),
    tabReload: vi.fn().mockResolvedValue(undefined),
    tabTogglePin: vi.fn().mockResolvedValue(undefined),
    tabToggleMute: vi.fn().mockResolvedValue(undefined),
    tabSetZoom: vi.fn().mockResolvedValue(undefined),
    tabOpenDevtools: vi.fn().mockResolvedValue(undefined),
    tabFindInPage: vi.fn().mockResolvedValue(undefined),
    hibernateTab: vi.fn().mockResolvedValue(true),
    hibernateAllIdleTabs: vi.fn().mockResolvedValue(1),
    purgeBrowserRam: vi.fn().mockResolvedValue(makeSnapshot().memory),
    setLayoutMode: vi.fn().mockResolvedValue(undefined),
    toggleBookmarksBar: vi.fn().mockResolvedValue(undefined),
    setSidebarDrawer: vi.fn().mockResolvedValue(undefined),
    setOverlay: vi.fn().mockResolvedValue(undefined),
    toggleSplitView: vi.fn().mockResolvedValue(undefined),
    switchWorkspace: vi.fn().mockResolvedValue(undefined),
    createWorkspace: vi.fn().mockResolvedValue({
      id: "ws-3",
      name: "Dev",
      icon: "layers",
      sort_order: 2,
    }),
    newBrowserWindow: vi.fn().mockResolvedValue("win-2"),
    launchProfileWindow: vi.fn().mockResolvedValue(undefined),
    listBrowserProfiles: vi.fn().mockResolvedValue([]),
    createBrowserProfile: vi.fn().mockResolvedValue({
      slug: "work",
      display_name: "Work",
      path: "",
      is_incognito: false,
    }),
    listBookmarks: vi.fn().mockResolvedValue([]),
    addBookmark: vi.fn().mockResolvedValue({
      id: "bm-1",
      parent_id: null,
      title: "Google",
      url: "https://www.google.com",
      is_folder: false,
      on_toolbar: true,
      created_at: "",
    }),
    deleteBookmark: vi.fn().mockResolvedValue(undefined),
    listHistory: vi.fn().mockResolvedValue([]),
    clearHistory: vi.fn().mockResolvedValue(undefined),
    listDownloads: vi.fn().mockResolvedValue([]),
    revealDownloadPath: vi.fn().mockResolvedValue(undefined),
    toggleShield: vi.fn().mockResolvedValue(makeSnapshot().shield),
    toggleShieldDomainAllowlist: vi.fn().mockResolvedValue([]),
    getShieldConfig: vi.fn().mockResolvedValue([[], ""]),
    saveShieldCustomRules: vi.fn().mockResolvedValue(makeSnapshot().shield),
    refreshShieldFilterLists: vi.fn().mockResolvedValue(makeSnapshot().shield),
    listExtensions: vi.fn().mockResolvedValue([]),
    installExtensionFromCws: vi.fn().mockRejectedValue(new Error("mock")),
    installExtensionUnpacked: vi.fn().mockRejectedValue(new Error("mock")),
    toggleExtensionEnabled: vi.fn().mockResolvedValue(undefined),
    removeExtension: vi.fn().mockResolvedValue(undefined),
    listUserscripts: vi.fn().mockResolvedValue([]),
    saveUserscript: vi.fn().mockRejectedValue(new Error("mock")),
    deleteUserscript: vi.fn().mockResolvedValue(undefined),
    detectImportableBrowsers: vi.fn().mockResolvedValue([]),
    importBookmarks: vi.fn().mockResolvedValue({ folders_imported: 1, bookmarks_imported: 5 }),
    updateBrowserSettings: vi.fn().mockResolvedValue(undefined),
    relaunchBrowser: vi.fn().mockResolvedValue(undefined),
    dismissWindowNotice: vi.fn().mockResolvedValue(undefined),
    windowMinimize: vi.fn().mockResolvedValue(undefined),
    windowToggleMaximize: vi.fn().mockResolvedValue(undefined),
    windowClose: vi.fn().mockResolvedValue(undefined),
    windowStartDragging: vi.fn().mockResolvedValue(undefined),
  };
}

describe("BeyondCraft Svelte 5 Adaptive Surfaces", () => {
  it("ChromeTop renders minimal production horizontal tabs, shield counter, dynamic search engine placeholder, and opens Extensions tab directly", async () => {
    const api = makeMockApi();
    render(ChromeTop, {
      props: {
        snapshot: makeSnapshot({ default_search_engine: "duckduckgo" }),
        bookmarks: [],
        api,
      },
    });

    expect(screen.getByText("Google")).toBeInTheDocument();
    expect(screen.getByText("GitHub")).toBeInTheDocument();
    expect(screen.getByText("14")).toBeInTheDocument();
    // Always-on RAM pill & cluttered layout toggles removed from ChromeTop
    expect(screen.queryByText("52 MB")).not.toBeInTheDocument();
    expect(screen.getByPlaceholderText(/Search DuckDuckGo or enter URL/i)).toBeInTheDocument();

    await fireEvent.click(screen.getByTitle("Extensions & Userscripts (beyondcraft://extensions)"));
    expect(api.openTab).toHaveBeenCalledWith({
      windowId: "win-1",
      url: "beyondcraft://extensions",
    });
  });

  it("ChromeSidebar renders workspaces and vertical tab list without sleep clutter", async () => {
    const api = makeMockApi();
    render(ChromeSidebar, {
      props: {
        snapshot: makeSnapshot({ layout_mode: "vertical" }),
        bookmarks: [],
        history: [],
        downloads: [],
        api,
      },
    });

    expect(screen.getByText("Main")).toBeInTheDocument();
    expect(screen.getByText("Work")).toBeInTheDocument();
    expect(screen.queryByText(/Hibernate Idle Tabs/i)).not.toBeInTheDocument();
    await fireEvent.click(screen.getByText("Work"));
    expect(api.switchWorkspace).toHaveBeenCalledWith("win-1", "work");
  });

  it("ChromeOverlay renders Command Palette with keyboard navigation, dynamic DuckDuckGo omnibox text, and Find bar", async () => {
    const api = makeMockApi();
    const { rerender } = render(ChromeOverlay, {
      props: {
        snapshot: makeSnapshot({ overlay: "command_palette" }),
        api,
      },
    });
    const paletteInput = screen.getByPlaceholderText(/Search tabs, commands, or navigate/i);
    await fireEvent.keyDown(paletteInput, { key: "ArrowDown" });
    await fireEvent.keyDown(paletteInput, { key: "Enter" });
    expect(api.newBrowserWindow).toHaveBeenCalledTimes(1);

    vi.mocked(api.getOmniboxSuggestions).mockResolvedValueOnce([]);
    await rerender({
      snapshot: makeSnapshot({
        overlay: "omnibox",
        omnibox_query: "rust",
        default_search_engine: "duckduckgo",
      }),
      api,
    });
    expect(screen.getByText(/search DuckDuckGo/i)).toBeInTheDocument();

    await rerender({
      snapshot: makeSnapshot({ overlay: "find" }),
      api,
    });
    expect(screen.getByPlaceholderText("Find in page...")).toBeInTheDocument();
  });

  it("ChromeTop syncs floating omnibox popup without wiping text on snapshot updates and supports Escape", async () => {
    const api = makeMockApi();
    const syncOmniboxPopup = vi.fn().mockResolvedValue(undefined);
    api.syncOmniboxPopup = syncOmniboxPopup;
    const { rerender } = render(ChromeTop, {
      props: { snapshot: makeSnapshot(), bookmarks: [], api },
    });
    const input = screen.getByLabelText("Address bar") as HTMLInputElement;
    expect(input.getAttribute("spellcheck")).toBe("false");
    await fireEvent.focus(input);
    await fireEvent.input(input, { target: { value: "rust lang" } });
    expect(input.value).toBe("rust lang");
    expect(syncOmniboxPopup).toHaveBeenCalledWith(
      expect.objectContaining({ window_id: "win-1", open: true, query: "rust lang" }),
    );

    // Even if a background snapshot update arrives while typing, omnibox text MUST stay intact
    await rerender({
      snapshot: makeSnapshot({ overlay: "omnibox", omnibox_query: "rust lang" }),
      bookmarks: [],
      api,
    });
    expect(input.value).toBe("rust lang");

    await fireEvent.keyDown(input, { key: "Escape" });
    expect(syncOmniboxPopup).toHaveBeenLastCalledWith(
      expect.objectContaining({ window_id: "win-1", open: false }),
    );
  });
});
