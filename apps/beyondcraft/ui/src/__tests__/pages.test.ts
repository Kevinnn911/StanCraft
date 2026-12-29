// File: apps/beyondcraft/ui/src/__tests__/pages.test.ts

import { describe, expect, it, vi } from "vitest";
import { fireEvent, render, screen } from "@testing-library/svelte";
import NewTabPage from "../pages/NewTabPage.svelte";
import DownloadsPage from "../pages/DownloadsPage.svelte";
import ExtensionsPage from "../pages/ExtensionsPage.svelte";
import PerformancePage from "../pages/PerformancePage.svelte";
import SettingsPage from "../pages/SettingsPage.svelte";
import type { BeyondCraftApi } from "../lib/tauri";
import type { BrowserWindowSnapshot } from "../types/browser";

const snapshot: BrowserWindowSnapshot = {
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
      title: "New Tab",
      url: "beyondcraft://newtab",
      favicon_url: null,
      is_loading: false,
      can_go_back: false,
      can_go_forward: false,
      is_pinned: false,
      is_muted: false,
      is_audible: false,
      is_hibernated: false,
      zoom_factor: 1.0,
      blocked_count: 0,
    },
    {
      id: "tab-2",
      window_id: "win-1",
      workspace_id: "main",
      title: "Rust Docs",
      url: "https://doc.rust-lang.org",
      favicon_url: null,
      is_loading: false,
      can_go_back: false,
      can_go_forward: false,
      is_pinned: false,
      is_muted: false,
      is_audible: false,
      is_hibernated: true,
      zoom_factor: 1.0,
      blocked_count: 5,
    },
  ],
  workspaces: [{ id: "main", name: "Main", icon: "layers", sort_order: 0 }],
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
    total_blocked: 42,
    filter_rules_count: 55,
    custom_rules_count: 2,
    last_updated: null,
  },
  memory: {
    total_memory_bytes: 48 * 1024 * 1024,
    host_memory_bytes: 3 * 1024 * 1024,
    webview_memory_bytes: 45 * 1024 * 1024,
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
};

function makeApi(): BeyondCraftApi {
  return {
    getWindowSnapshot: vi.fn().mockResolvedValue(snapshot),
    onStateUpdated: vi.fn().mockResolvedValue(() => {}),
    onDownloadsUpdated: vi.fn().mockResolvedValue(() => {}),
    onBookmarksUpdated: vi.fn().mockResolvedValue(() => {}),
    onFocusOmnibox: vi.fn().mockResolvedValue(() => {}),
    openTab: vi.fn().mockResolvedValue("tab-9"),
    activateTab: vi.fn().mockResolvedValue(undefined),
    closeTab: vi.fn().mockResolvedValue(undefined),
    reopenClosedTab: vi.fn().mockResolvedValue(null),
    navigateOmnibox: vi.fn().mockResolvedValue("https://www.google.com/search?q=rust"),
    getOmniboxSuggestions: vi.fn().mockResolvedValue([]),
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
    purgeBrowserRam: vi.fn().mockResolvedValue(snapshot.memory),
    setLayoutMode: vi.fn().mockResolvedValue(undefined),
    toggleBookmarksBar: vi.fn().mockResolvedValue(undefined),
    setSidebarDrawer: vi.fn().mockResolvedValue(undefined),
    setOverlay: vi.fn().mockResolvedValue(undefined),
    toggleSplitView: vi.fn().mockResolvedValue(undefined),
    switchWorkspace: vi.fn().mockResolvedValue(undefined),
    createWorkspace: vi.fn().mockResolvedValue({
      id: "w2",
      name: "Work",
      icon: "layers",
      sort_order: 1,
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
      id: "b1",
      parent_id: null,
      title: "Google",
      url: "https://google.com",
      is_folder: false,
      on_toolbar: true,
      created_at: "",
    }),
    deleteBookmark: vi.fn().mockResolvedValue(undefined),
    listHistory: vi.fn().mockResolvedValue([]),
    clearHistory: vi.fn().mockResolvedValue(undefined),
    listDownloads: vi.fn().mockResolvedValue([]),
    revealDownloadPath: vi.fn().mockResolvedValue(undefined),
    toggleShield: vi.fn().mockResolvedValue(snapshot.shield),
    toggleShieldDomainAllowlist: vi.fn().mockResolvedValue([]),
    getShieldConfig: vi.fn().mockResolvedValue([[], ""]),
    saveShieldCustomRules: vi.fn().mockResolvedValue(snapshot.shield),
    refreshShieldFilterLists: vi.fn().mockResolvedValue(snapshot.shield),
    listExtensions: vi.fn().mockResolvedValue([
      {
        id: "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
        name: "Dark Helper",
        version: "1.4.0",
        description: "Darkens sites",
        manifest_version: 3,
        default_popup: "popup.html",
        options_page: null,
        permissions: ["storage", "tabs"],
        compatibility_warnings: ["Uses Chrome API 'tabs'"],
        install_path: "C:\\ext",
        enabled: true,
      },
    ]),
    installExtensionFromCws: vi.fn().mockRejectedValue(new Error("offline")),
    installExtensionUnpacked: vi.fn().mockRejectedValue(new Error("missing")),
    toggleExtensionEnabled: vi.fn().mockResolvedValue(undefined),
    removeExtension: vi.fn().mockResolvedValue(undefined),
    listUserscripts: vi.fn().mockResolvedValue([]),
    saveUserscript: vi.fn().mockResolvedValue({
      id: "u1",
      name: "Script",
      namespace: "local",
      version: "1.0",
      source_code: "",
      enabled: true,
      updated_at: "",
    }),
    deleteUserscript: vi.fn().mockResolvedValue(undefined),
    detectImportableBrowsers: vi.fn().mockResolvedValue([
      { browser_name: "Microsoft Edge", bookmarks_path: "C:\\Edge\\Bookmarks" },
    ]),
    importBookmarks: vi.fn().mockResolvedValue({ folders_imported: 2, bookmarks_imported: 12 }),
    updateBrowserSettings: vi.fn().mockResolvedValue(undefined),
    relaunchBrowser: vi.fn().mockResolvedValue(undefined),
    dismissWindowNotice: vi.fn().mockResolvedValue(undefined),
    windowMinimize: vi.fn().mockResolvedValue(undefined),
    windowToggleMaximize: vi.fn().mockResolvedValue(undefined),
    windowClose: vi.fn().mockResolvedValue(undefined),
    windowStartDragging: vi.fn().mockResolvedValue(undefined),
  };
}

describe("BeyondCraft Svelte 5 Internal Pages", () => {
  it("NewTabPage respects DuckDuckGo search engine placeholder, renders real Quick Access logos, and illuminates dot grid on pointer move", async () => {
    const api = makeApi();
    const { container } = render(NewTabPage, {
      props: {
        snapshot: { ...snapshot, default_search_engine: "duckduckgo" },
        bookmarks: [],
        api,
      },
    });

    expect(screen.getByText("42")).toBeInTheDocument();
    // Authentic brand SVG logos for default Quick Access shortcuts
    expect(container.querySelector('[data-brand="google"]')).toBeInTheDocument();
    expect(container.querySelector('[data-brand="github"]')).toBeInTheDocument();
    expect(container.querySelector('[data-brand="youtube"]')).toBeInTheDocument();
    expect(container.querySelector('[data-brand="rust"]')).toBeInTheDocument();

    // Interactive cursor-illuminated dot-grid spotlight layer exists and fades smoothly on leave
    const glowLayer = screen.getByTestId("dot-grid-glow");
    expect(glowLayer).toBeInTheDocument();
    await fireEvent.pointerMove(container.firstElementChild!, { clientX: 240, clientY: 180 });
    await fireEvent.pointerLeave(container.firstElementChild!);
    expect(glowLayer.style.opacity).toBe("0");

    const input = screen.getByPlaceholderText(/Search DuckDuckGo or enter URL/i);
    await fireEvent.input(input, { target: { value: "rust async runtime" } });
    await fireEvent.submit(input.closest("form")!);
    expect(api.navigateOmnibox).toHaveBeenCalledWith({
      windowId: "win-1",
      tabId: "tab-1",
      input: "rust async runtime",
    });
  });

  it("NewTabPage renders saved bookmark real favicon for custom sites", () => {
    const api = makeApi();
    const { container } = render(NewTabPage, {
      props: {
        snapshot,
        bookmarks: [
          {
            id: "bm-custom",
            parent_id: null,
            title: "My Portal",
            url: "https://portal.example.org/home",
            favicon_url: "https://portal.example.org/icon.png",
            is_folder: false,
            on_toolbar: true,
            created_at: "",
          },
        ],
        api,
      },
    });
    const img = container.querySelector('img[src="https://portal.example.org/icon.png"]');
    expect(img).toBeInTheDocument();
  });

  it("ExtensionsPage displays MV3 compatibility warnings and switches to Userscripts tab", async () => {
    const api = makeApi();
    render(ExtensionsPage, { props: { snapshot, api } });

    expect(await screen.findByText("Dark Helper")).toBeInTheDocument();
    expect(screen.getByText(/Uses Chrome API 'tabs'/i)).toBeInTheDocument();

    await fireEvent.click(screen.getByRole("button", { name: /Userscripts/i }));
    expect(screen.getByRole("button", { name: /Save Userscript/i })).toBeInTheDocument();
  });

  it("PerformancePage renders clean Task Manager without Eco/Profile/Hard-Cap clutter", async () => {
    const api = makeApi();
    render(PerformancePage, { props: { snapshot, api } });

    expect(screen.getByText("Task Manager & Memory")).toBeInTheDocument();
    expect(screen.queryByText(/Eco Mode/i)).not.toBeInTheDocument();
    expect(screen.queryByText(/Hard Cap/i)).not.toBeInTheDocument();

    await fireEvent.click(screen.getByRole("button", { name: /Optimize Memory/i }));
    expect(api.purgeBrowserRam).toHaveBeenCalledWith("win-1");
  });

  it("DownloadsPage refreshes live when beyondcraft://downloads-updated fires", async () => {
    const listenerRef: { current: (() => void) | null } = { current: null };
    const api = makeApi();
    api.onDownloadsUpdated = vi.fn().mockImplementation(async (cb: () => void) => {
      listenerRef.current = cb;
      return () => {};
    });
    api.listDownloads = vi
      .fn()
      .mockResolvedValueOnce([])
      .mockResolvedValueOnce([
        {
          id: "dl-9",
          filename: "beyondcraft-release.zip",
          url: "https://example.com/beyondcraft-release.zip",
          save_path: "C:\\Downloads\\beyondcraft-release.zip",
          total_bytes: 2 * 1024 * 1024,
          received_bytes: 2 * 1024 * 1024,
          state: "completed",
          created_at: "2026-12-23T00:00:00Z",
        },
      ]);

    render(DownloadsPage, { props: { api } });
    expect(await screen.findByText(/No downloads recorded yet/i)).toBeInTheDocument();

    listenerRef.current?.();
    expect(await screen.findByText("beyondcraft-release.zip")).toBeInTheDocument();
  });

  it("SettingsPage switches search engine, updates Secure DNS & Manual SOCKS5 Proxy, and triggers Save & Restart", async () => {
    const api = makeApi();
    render(SettingsPage, { props: { snapshot, api } });

    expect(await screen.findByText("Microsoft Edge")).toBeInTheDocument();
    expect(screen.getByText("Beyonder Shield (Network + Cosmetic CSS)")).toBeInTheDocument();

    await fireEvent.click(screen.getByRole("button", { name: "DuckDuckGo" }));
    expect(api.updateBrowserSettings).toHaveBeenCalledWith({
      windowId: "win-1",
      defaultSearchEngine: "duckduckgo",
    });

    await fireEvent.click(screen.getByRole("button", { name: "Quad9 (9.9.9.9)" }));
    await fireEvent.click(screen.getByRole("button", { name: "Manual Proxy" }));
    const proxyInput = screen.getByLabelText(/Proxy Server/i);
    await fireEvent.input(proxyInput, { target: { value: "socks5://127.0.0.1:1080" } });
    await fireEvent.click(screen.getByRole("button", { name: /Save & Restart BeyondCraft/i }));

    expect(api.updateBrowserSettings).toHaveBeenLastCalledWith({
      windowId: "win-1",
      networkSettings: expect.objectContaining({
        doh_mode: "secure",
        doh_provider: "quad9",
        proxy_mode: "manual",
        proxy_server: "socks5://127.0.0.1:1080",
      }),
    });
    expect(api.relaunchBrowser).toHaveBeenCalledTimes(1);
  });
});
