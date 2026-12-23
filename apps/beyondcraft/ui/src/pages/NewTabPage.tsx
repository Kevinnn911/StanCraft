// File: apps/beyondcraft/ui/src/pages/NewTabPage.tsx

import { useState } from "react";
import { Cpu, Globe, Moon, Puzzle, Search, Settings, Shield } from "lucide-react";
import { Card } from "@stancraft/ui";
import { formatRam, type BeyondCraftApi } from "../lib/tauri";
import type { Bookmark, BrowserWindowSnapshot } from "../types/browser";
import beyondcraftIcon from "../assets/beyondcraft-icon.png";

const DEFAULT_SHORTCUTS = [
  { title: "Google", url: "https://www.google.com" },
  { title: "GitHub", url: "https://github.com" },
  { title: "YouTube", url: "https://www.youtube.com" },
  { title: "Rust Docs", url: "https://doc.rust-lang.org" },
];

export function NewTabPage({
  snapshot,
  bookmarks,
  api,
}: {
  snapshot: BrowserWindowSnapshot;
  bookmarks: Bookmark[];
  api: BeyondCraftApi;
}): JSX.Element {
  const [query, setQuery] = useState("");

  const speedDial =
    bookmarks.filter((b) => !b.is_folder && b.url).slice(0, 8).length > 0
      ? bookmarks
          .filter((b) => !b.is_folder && b.url)
          .slice(0, 8)
          .map((b) => ({ title: b.title, url: b.url! }))
      : DEFAULT_SHORTCUTS;

  const navigate = (input: string): void => {
    void api.navigateOmnibox({
      windowId: snapshot.window_id,
      tabId: snapshot.active_tab_id ?? undefined,
      input,
    });
  };

  return (
    <div className="flex min-h-screen flex-col items-center justify-center bg-sc-bg px-6 py-12 text-sc-fg">
      <div className="w-full max-w-2xl space-y-8">
        <div className="text-center">
          <img
            src={beyondcraftIcon}
            alt="BeyondCraft"
            className="mx-auto mb-3 h-14 w-14 rounded-xl shadow-lg"
          />
          <h1 className="text-xl font-semibold tracking-tight text-sc-fg">BeyondCraft</h1>
          <p className="mt-1 font-mono text-2xs uppercase tracking-widest text-sc-fg-muted">
            {snapshot.is_incognito
              ? "Incognito · In-Memory Zero Persistence"
              : `Rust Core · Profile: ${snapshot.profile_slug}`}
          </p>
        </div>

        <form
          onSubmit={(e) => {
            e.preventDefault();
            if (query.trim()) {
              navigate(query);
            }
          }}
          className="flex h-11 items-center gap-2.5 rounded-md border border-sc-border-strong bg-sc-surface px-4 focus-within:border-sc-fg"
        >
          <Search className="h-4 w-4 text-sc-fg-muted" />
          <input
            autoFocus
            type="text"
            value={query}
            onChange={(e) => setQuery(e.target.value)}
            placeholder="Search Google or enter URL (!yt, !gh, !ddg, beyondcraft://...)"
            className="w-full bg-transparent text-sm text-sc-fg placeholder:text-sc-fg-muted focus:outline-none"
          />
        </form>

        {/* Live Beyonder Telemetry Strip */}
        <div className="grid grid-cols-3 gap-3 font-mono">
          <Card className="p-3.5">
            <div className="flex items-center gap-1.5 text-2xs text-sc-fg-muted">
              <Shield className="h-3.5 w-3.5 text-sc-ok" />
              <span>Ads & Trackers Blocked</span>
            </div>
            <div className="mt-1 text-lg font-semibold text-sc-fg">
              {snapshot.shield.total_blocked}
            </div>
          </Card>
          <Card className="p-3.5">
            <div className="flex items-center gap-1.5 text-2xs text-sc-fg-muted">
              <Cpu className="h-3.5 w-3.5 text-sc-fg" />
              <span>Total Browser RAM</span>
            </div>
            <div className="mt-1 text-lg font-semibold text-sc-fg">
              {formatRam(snapshot.memory.total_memory_bytes)}
            </div>
          </Card>
          <Card className="p-3.5">
            <div className="flex items-center gap-1.5 text-2xs text-sc-fg-muted">
              <Moon className="h-3.5 w-3.5 text-sc-warn" />
              <span>Sleeping Tabs</span>
            </div>
            <div className="mt-1 text-lg font-semibold text-sc-fg">
              {snapshot.memory.hibernated_tabs}
            </div>
          </Card>
        </div>

        {/* Speed Dial */}
        <div>
          <div className="mb-2 font-mono text-2xs uppercase tracking-wider text-sc-fg-muted">
            Quick Access
          </div>
          <div className="grid grid-cols-2 gap-2 sm:grid-cols-4">
            {speedDial.map((item) => (
              <button
                key={item.url}
                type="button"
                onClick={() => navigate(item.url)}
                className="flex items-center gap-2 rounded-md border border-sc-border bg-sc-surface px-3 py-2.5 text-left text-xs text-sc-fg-secondary transition-colors hover:border-sc-border-strong hover:text-sc-fg"
              >
                <Globe className="h-3.5 w-3.5 shrink-0" />
                <span className="truncate font-medium">{item.title}</span>
              </button>
            ))}
          </div>
        </div>

        <div className="flex flex-wrap items-center justify-center gap-4 pt-2 font-mono text-2xs text-sc-fg-muted">
          <button
            type="button"
            onClick={() => navigate("beyondcraft://extensions")}
            className="inline-flex items-center gap-1 hover:text-sc-fg"
          >
            <Puzzle className="h-3 w-3" /> Extensions & Userscripts
          </button>
          <button
            type="button"
            onClick={() => navigate("beyondcraft://performance")}
            className="inline-flex items-center gap-1 hover:text-sc-fg"
          >
            <Cpu className="h-3 w-3" /> Performance HUD
          </button>
          <button
            type="button"
            onClick={() => navigate("beyondcraft://settings")}
            className="inline-flex items-center gap-1 hover:text-sc-fg"
          >
            <Settings className="h-3 w-3" /> Settings & Import
          </button>
        </div>
      </div>
    </div>
  );
}
