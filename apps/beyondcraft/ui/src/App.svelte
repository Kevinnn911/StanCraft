<!-- File: apps/beyondcraft/ui/src/App.svelte -->
<script lang="ts">
  import type { Component } from "svelte";
  import { bindThemeEffect } from "@stancraft/ui";
  import { browserApi, type BeyondCraftApi } from "./lib/tauri";
  import type {
    Bookmark,
    BrowserWindowSnapshot,
    DownloadRecord,
    HistoryEntry,
  } from "./types/browser";

  let { api = browserApi }: { api?: BeyondCraftApi } = $props();

  function parseHashRoute(): { route: string; windowId?: string } {
    const raw = window.location.hash.replace(/^#\/?/, "");
    const [routePart, queryPart] = raw.split("?");
    const params = new URLSearchParams(queryPart ?? "");
    const win = params.get("win") ?? undefined;
    return { route: routePart || "newtab", windowId: win };
  }

  let loc = $state(parseHashRoute());
  let snapshot = $state<BrowserWindowSnapshot | null>(null);
  let bookmarks = $state<Bookmark[]>([]);
  let history = $state<HistoryEntry[]>([]);
  let downloads = $state<DownloadRecord[]>([]);

  type LoadedRoute =
    | { kind: "chrome-top"; comp: Component<{ snapshot: BrowserWindowSnapshot; bookmarks: Bookmark[]; api: BeyondCraftApi }> }
    | { kind: "chrome-sidebar"; comp: Component<{ snapshot: BrowserWindowSnapshot; bookmarks: Bookmark[]; history: HistoryEntry[]; downloads: DownloadRecord[]; api: BeyondCraftApi }> }
    | { kind: "chrome-overlay"; comp: Component<{ snapshot: BrowserWindowSnapshot; api: BeyondCraftApi }> }
    | { kind: "settings"; comp: Component<{ snapshot: BrowserWindowSnapshot; api: BeyondCraftApi }> }
    | { kind: "extensions"; comp: Component<{ snapshot: BrowserWindowSnapshot; api: BeyondCraftApi }> }
    | { kind: "history"; comp: Component<{ snapshot: BrowserWindowSnapshot; api: BeyondCraftApi }> }
    | { kind: "bookmarks"; comp: Component<{ snapshot: BrowserWindowSnapshot; api: BeyondCraftApi }> }
    | { kind: "downloads"; comp: Component<{ api: BeyondCraftApi }> }
    | { kind: "performance"; comp: Component<{ snapshot: BrowserWindowSnapshot; api: BeyondCraftApi }> }
    | { kind: "newtab"; comp: Component<{ snapshot: BrowserWindowSnapshot; bookmarks: Bookmark[]; api: BeyondCraftApi }> };

  let loadedRoute = $state<LoadedRoute | null>(null);

  bindThemeEffect(() => snapshot?.suite_config.theme ?? "dark");

  $effect(() => {
    const onHashChange = (): void => {
      loc = parseHashRoute();
    };
    window.addEventListener("hashchange", onHashChange);
    return () => window.removeEventListener("hashchange", onHashChange);
  });

  // Dynamic route-scoped lazy chunk loading so each WebView2 surface parses only its own tiny Svelte bundle
  $effect(() => {
    const route = loc.route;
    let active = true;
    const load = async (): Promise<void> => {
      let next: LoadedRoute;
      switch (route) {
        case "chrome-top":
          next = { kind: "chrome-top", comp: (await import("./surfaces/ChromeTop.svelte")).default };
          break;
        case "chrome-sidebar":
          next = { kind: "chrome-sidebar", comp: (await import("./surfaces/ChromeSidebar.svelte")).default };
          break;
        case "chrome-overlay":
          next = { kind: "chrome-overlay", comp: (await import("./surfaces/ChromeOverlay.svelte")).default };
          break;
        case "settings":
          next = { kind: "settings", comp: (await import("./pages/SettingsPage.svelte")).default };
          break;
        case "extensions":
          next = { kind: "extensions", comp: (await import("./pages/ExtensionsPage.svelte")).default };
          break;
        case "history":
          next = { kind: "history", comp: (await import("./pages/HistoryPage.svelte")).default };
          break;
        case "bookmarks":
          next = { kind: "bookmarks", comp: (await import("./pages/BookmarksPage.svelte")).default };
          break;
        case "downloads":
          next = { kind: "downloads", comp: (await import("./pages/DownloadsPage.svelte")).default };
          break;
        case "performance":
          next = { kind: "performance", comp: (await import("./pages/PerformancePage.svelte")).default };
          break;
        default:
          next = { kind: "newtab", comp: (await import("./pages/NewTabPage.svelte")).default };
          break;
      }
      if (active) {
        loadedRoute = next;
      }
    };
    void load();
    return () => {
      active = false;
    };
  });

  // Route-scoped SQLite loading & Tauri event subscriptions
  $effect(() => {
    const route = loc.route;
    const windowId = loc.windowId;
    let active = true;
    let unlisten: (() => void) | null = null;
    let unlistenDownloads: (() => void) | null = null;
    let unlistenBookmarks: (() => void) | null = null;

    const refreshAll = async (): Promise<void> => {
      try {
        const snap = await api.getWindowSnapshot(windowId);
        if (!active) {
          return;
        }
        snapshot = snap;
        if (route === "chrome-sidebar") {
          const [bms, hist, dls] = await Promise.all([
            api.listBookmarks(),
            api.listHistory(undefined, 80),
            api.listDownloads(),
          ]);
          if (active) {
            bookmarks = bms;
            history = hist;
            downloads = dls;
          }
        } else if (route === "newtab" || (route === "chrome-top" && snap.show_bookmarks_bar)) {
          const bms = await api.listBookmarks();
          if (active) {
            bookmarks = bms;
          }
        }
      } catch {
        // Initial mount race before window state registers
      }
    };

    void refreshAll();

    void api
      .onStateUpdated((next) => {
        if (!active) {
          return;
        }
        if (!windowId || next.window_id === windowId) {
          snapshot = next;
        }
      })
      .then((fn) => {
        unlisten = fn;
      })
      .catch(() => {});

    if (route === "chrome-top" || route === "newtab" || route === "chrome-sidebar") {
      void api
        .onBookmarksUpdated(() => {
          if (!active) {
            return;
          }
          void api
            .listBookmarks()
            .then((rows) => {
              if (active) {
                bookmarks = rows;
              }
            })
            .catch(() => {});
        })
        .then((fn) => {
          unlistenBookmarks = fn;
        })
        .catch(() => {});
    }

    if (route === "chrome-sidebar") {
      void api
        .onDownloadsUpdated(() => {
          if (!active) {
            return;
          }
          void api
            .listDownloads()
            .then((rows) => {
              if (active) {
                downloads = rows;
              }
            })
            .catch(() => {});
        })
        .then((fn) => {
          unlistenDownloads = fn;
        })
        .catch(() => {});
    }

    // Zero polling on ChromeTop / NewTab (0 background IPC wakeups); poll on-demand ONLY inside Task Manager
    const shouldPoll = route === "performance";
    const interval = shouldPoll
      ? window.setInterval(() => {
          if (document.hidden) {
            return;
          }
          void api
            .getWindowSnapshot(windowId)
            .then((next) => {
              if (active) {
                snapshot = next;
              }
            })
            .catch(() => {});
        }, 3000)
      : null;

    return () => {
      active = false;
      unlisten?.();
      unlistenDownloads?.();
      unlistenBookmarks?.();
      if (interval !== null) {
        window.clearInterval(interval);
      }
    };
  });
</script>

{#if !snapshot || !loadedRoute}
  {#if loc.route === "chrome-overlay"}
    <div class="h-screen w-screen rounded-md border border-sc-border-strong bg-sc-surface"></div>
  {:else}
    <div class="flex h-screen items-center justify-center bg-sc-bg font-mono text-xs text-sc-fg-muted">
      Initializing BeyondCraft...
    </div>
  {/if}
{:else if loadedRoute.kind === "chrome-top"}
  <loadedRoute.comp {snapshot} {bookmarks} {api} />
{:else if loadedRoute.kind === "chrome-sidebar"}
  <loadedRoute.comp {snapshot} {bookmarks} {history} {downloads} {api} />
{:else if loadedRoute.kind === "chrome-overlay"}
  <loadedRoute.comp {snapshot} {api} />
{:else if loadedRoute.kind === "settings"}
  <loadedRoute.comp {snapshot} {api} />
{:else if loadedRoute.kind === "extensions"}
  <loadedRoute.comp {snapshot} {api} />
{:else if loadedRoute.kind === "history"}
  <loadedRoute.comp {snapshot} {api} />
{:else if loadedRoute.kind === "bookmarks"}
  <loadedRoute.comp {snapshot} {api} />
{:else if loadedRoute.kind === "downloads"}
  <loadedRoute.comp {api} />
{:else if loadedRoute.kind === "performance"}
  <loadedRoute.comp {snapshot} {api} />
{:else}
  <loadedRoute.comp {snapshot} {bookmarks} {api} />
{/if}
