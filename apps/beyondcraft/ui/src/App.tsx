// File: apps/beyondcraft/ui/src/App.tsx

import { lazy, Suspense, useCallback, useEffect, useState } from "react";
import { useTheme } from "@stancraft/ui";
import { browserApi, type BeyondCraftApi } from "./lib/tauri";
import type {
  Bookmark,
  BrowserWindowSnapshot,
  DownloadRecord,
  HistoryEntry,
} from "./types/browser";

const ChromeTop = lazy(() =>
  import("./surfaces/ChromeTop").then((m) => ({ default: m.ChromeTop })),
);
const ChromeSidebar = lazy(() =>
  import("./surfaces/ChromeSidebar").then((m) => ({ default: m.ChromeSidebar })),
);
const ChromeOverlay = lazy(() =>
  import("./surfaces/ChromeOverlay").then((m) => ({ default: m.ChromeOverlay })),
);
const NewTabPage = lazy(() =>
  import("./pages/NewTabPage").then((m) => ({ default: m.NewTabPage })),
);
const SettingsPage = lazy(() =>
  import("./pages/SettingsPage").then((m) => ({ default: m.SettingsPage })),
);
const ExtensionsPage = lazy(() =>
  import("./pages/ExtensionsPage").then((m) => ({ default: m.ExtensionsPage })),
);
const HistoryPage = lazy(() =>
  import("./pages/HistoryPage").then((m) => ({ default: m.HistoryPage })),
);
const BookmarksPage = lazy(() =>
  import("./pages/BookmarksPage").then((m) => ({ default: m.BookmarksPage })),
);
const DownloadsPage = lazy(() =>
  import("./pages/DownloadsPage").then((m) => ({ default: m.DownloadsPage })),
);
const PerformancePage = lazy(() =>
  import("./pages/PerformancePage").then((m) => ({ default: m.PerformancePage })),
);

function parseHashRoute(): { route: string; windowId?: string } {
  const raw = window.location.hash.replace(/^#\/?/, "");
  const [routePart, queryPart] = raw.split("?");
  const params = new URLSearchParams(queryPart ?? "");
  const win = params.get("win") ?? undefined;
  return { route: routePart || "newtab", windowId: win };
}

export function App({ api = browserApi }: { api?: BeyondCraftApi }): JSX.Element {
  const [loc, setLoc] = useState(parseHashRoute);
  const [snapshot, setSnapshot] = useState<BrowserWindowSnapshot | null>(null);
  const [bookmarks, setBookmarks] = useState<Bookmark[]>([]);
  const [history, setHistory] = useState<HistoryEntry[]>([]);
  const [downloads, setDownloads] = useState<DownloadRecord[]>([]);

  useTheme(snapshot?.suite_config.theme ?? "dark");

  useEffect(() => {
    const onHashChange = (): void => setLoc(parseHashRoute());
    window.addEventListener("hashchange", onHashChange);
    return () => window.removeEventListener("hashchange", onHashChange);
  }, []);

  // Route-scoped SQLite loading: avoids querying history/downloads on ChromeTop or unrelated pages
  const refreshAll = useCallback(async () => {
    try {
      const snap = await api.getWindowSnapshot(loc.windowId);
      setSnapshot(snap);
      if (loc.route === "chrome-sidebar") {
        const [bms, hist, dls] = await Promise.all([
          api.listBookmarks(),
          api.listHistory(undefined, 80),
          api.listDownloads(),
        ]);
        setBookmarks(bms);
        setHistory(hist);
        setDownloads(dls);
      } else if (loc.route === "chrome-top" || loc.route === "newtab") {
        const bms = await api.listBookmarks();
        setBookmarks(bms);
      }
    } catch {
      // Initial mount race before window state registers
    }
  }, [api, loc.route, loc.windowId]);

  useEffect(() => {
    void refreshAll();
    let active = true;
    let unlisten: (() => void) | null = null;
    let unlistenDownloads: (() => void) | null = null;
    let unlistenBookmarks: (() => void) | null = null;
    void api
      .onStateUpdated((next) => {
        if (!active) {
          return;
        }
        if (!loc.windowId || next.window_id === loc.windowId) {
          setSnapshot(next);
        }
      })
      .then((fn) => {
        unlisten = fn;
      })
      .catch(() => {});

    if (loc.route === "chrome-top" || loc.route === "newtab" || loc.route === "chrome-sidebar") {
      void api
        .onBookmarksUpdated(() => {
          if (!active) {
            return;
          }
          void api
            .listBookmarks()
            .then((rows) => {
              if (active) {
                setBookmarks(rows);
              }
            })
            .catch(() => {});
        })
        .then((fn) => {
          unlistenBookmarks = fn;
        })
        .catch(() => {});
    }

    if (loc.route === "chrome-sidebar") {
      void api
        .onDownloadsUpdated(() => {
          if (!active) {
            return;
          }
          void api
            .listDownloads()
            .then((rows) => {
              if (active) {
                setDownloads(rows);
              }
            })
            .catch(() => {});
        })
        .then((fn) => {
          unlistenDownloads = fn;
        })
        .catch(() => {});
    }

    const shouldPoll = loc.route === "chrome-top" || loc.route === "performance";
    const interval = shouldPoll
      ? window.setInterval(() => {
          if (document.hidden) {
            return;
          }
          void api
            .getWindowSnapshot(loc.windowId)
            .then((next) => active && setSnapshot(next))
            .catch(() => {});
        }, 10000)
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
  }, [api, loc.route, loc.windowId, refreshAll]);

  if (!snapshot) {
    return (
      <div className="flex h-screen items-center justify-center bg-sc-bg font-mono text-xs text-sc-fg-muted">
        Initializing BeyondCraft...
      </div>
    );
  }

  let content: JSX.Element;
  switch (loc.route) {
    case "chrome-top":
      content = <ChromeTop snapshot={snapshot} bookmarks={bookmarks} api={api} />;
      break;
    case "chrome-sidebar":
      content = (
        <ChromeSidebar
          snapshot={snapshot}
          bookmarks={bookmarks}
          history={history}
          downloads={downloads}
          api={api}
        />
      );
      break;
    case "chrome-overlay":
      content = <ChromeOverlay snapshot={snapshot} api={api} />;
      break;
    case "settings":
      content = <SettingsPage snapshot={snapshot} api={api} />;
      break;
    case "extensions":
      content = <ExtensionsPage snapshot={snapshot} api={api} />;
      break;
    case "history":
      content = <HistoryPage snapshot={snapshot} api={api} />;
      break;
    case "bookmarks":
      content = <BookmarksPage snapshot={snapshot} api={api} />;
      break;
    case "downloads":
      content = <DownloadsPage api={api} />;
      break;
    case "performance":
      content = <PerformancePage snapshot={snapshot} api={api} />;
      break;
    default:
      content = <NewTabPage snapshot={snapshot} bookmarks={bookmarks} api={api} />;
      break;
  }

  return <Suspense fallback={<div className="h-screen bg-sc-bg" />}>{content}</Suspense>;
}
