// File: apps/beyondcraft/ui/src/App.tsx

import { useCallback, useEffect, useState } from "react";
import { useTheme } from "@stancraft/ui";
import { browserApi, type BeyondCraftApi } from "./lib/tauri";
import type {
  Bookmark,
  BrowserWindowSnapshot,
  DownloadRecord,
  HistoryEntry,
} from "./types/browser";
import { ChromeTop } from "./surfaces/ChromeTop";
import { ChromeSidebar } from "./surfaces/ChromeSidebar";
import { ChromeOverlay } from "./surfaces/ChromeOverlay";
import { NewTabPage } from "./pages/NewTabPage";
import { SettingsPage } from "./pages/SettingsPage";
import { ExtensionsPage } from "./pages/ExtensionsPage";
import { HistoryPage } from "./pages/HistoryPage";
import { BookmarksPage } from "./pages/BookmarksPage";
import { DownloadsPage } from "./pages/DownloadsPage";
import { PerformancePage } from "./pages/PerformancePage";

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

  const refreshAll = useCallback(async () => {
    try {
      const snap = await api.getWindowSnapshot(loc.windowId);
      setSnapshot(snap);
      const [bms, hist, dls] = await Promise.all([
        api.listBookmarks(),
        api.listHistory(undefined, 80),
        api.listDownloads(),
      ]);
      setBookmarks(bms);
      setHistory(hist);
      setDownloads(dls);
    } catch {
      // Initial mount race before window state registers
    }
  }, [api, loc.windowId]);

  useEffect(() => {
    void refreshAll();
    let active = true;
    let unlisten: (() => void) | null = null;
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

    const shouldPoll = loc.route === "chrome-top" || loc.route === "performance";
    const interval = shouldPoll
      ? window.setInterval(() => {
          void api
            .getWindowSnapshot(loc.windowId)
            .then((next) => active && setSnapshot(next))
            .catch(() => {});
        }, 5000)
      : null;

    return () => {
      active = false;
      unlisten?.();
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

  switch (loc.route) {
    case "chrome-top":
      return <ChromeTop snapshot={snapshot} bookmarks={bookmarks} api={api} />;
    case "chrome-sidebar":
      return (
        <ChromeSidebar
          snapshot={snapshot}
          bookmarks={bookmarks}
          history={history}
          downloads={downloads}
          api={api}
        />
      );
    case "chrome-overlay":
      return <ChromeOverlay snapshot={snapshot} api={api} />;
    case "settings":
      return <SettingsPage snapshot={snapshot} api={api} />;
    case "extensions":
      return <ExtensionsPage snapshot={snapshot} api={api} />;
    case "history":
      return <HistoryPage snapshot={snapshot} api={api} />;
    case "bookmarks":
      return <BookmarksPage snapshot={snapshot} api={api} />;
    case "downloads":
      return <DownloadsPage api={api} />;
    case "performance":
      return <PerformancePage snapshot={snapshot} api={api} />;
    default:
      return <NewTabPage snapshot={snapshot} bookmarks={bookmarks} api={api} />;
  }
}
