// File: apps/beyondcraft/ui/src/pages/NewTabPage.tsx

import { useEffect, useState } from "react";
import { Cpu, Layers, Moon, Puzzle, Search, Settings, Shield } from "lucide-react";
import { Badge, Card, Kbd } from "@stancraft/ui";
import { extractDomain, formatRam, type BeyondCraftApi } from "../lib/tauri";
import type { Bookmark, BrowserWindowSnapshot } from "../types/browser";
import beyondcraftIcon from "../assets/beyondcraft-icon.png";

const DEFAULT_SHORTCUTS = [
  { title: "Google", url: "https://www.google.com" },
  { title: "GitHub", url: "https://github.com" },
  { title: "YouTube", url: "https://www.youtube.com" },
  { title: "Rust Docs", url: "https://doc.rust-lang.org" },
];

function formatClock(now: Date): { time: string; date: string } {
  const time = now.toLocaleTimeString([], { hour: "2-digit", minute: "2-digit", hour12: false });
  const date = now.toLocaleDateString([], { weekday: "short", month: "short", day: "numeric" });
  return { time, date };
}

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
  const [clock, setClock] = useState(() => formatClock(new Date()));

  useEffect(() => {
    const id = window.setInterval(() => setClock(formatClock(new Date())), 30000);
    return () => window.clearInterval(id);
  }, []);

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

  const totalRamMb = snapshot.memory.total_memory_bytes / (1024 * 1024);
  const ramBudgetMb = snapshot.max_ram_budget_mb;
  const ramPct = ramBudgetMb > 0 ? Math.min(100, Math.round((totalRamMb / ramBudgetMb) * 100)) : 0;

  return (
    <div className="sc-dot-grid flex min-h-screen flex-col items-center justify-center bg-sc-bg px-6 py-10 text-sc-fg">
      <div className="w-full max-w-2xl space-y-7">
        {/* Header: Brand + Live Clock */}
        <div className="flex items-center justify-between gap-4">
          <div className="flex items-center gap-3.5">
            <img
              src={beyondcraftIcon}
              alt="BeyondCraft"
              className="h-12 w-12 rounded-xl border border-sc-border-strong shadow-lg"
            />
            <div>
              <div className="flex items-center gap-2">
                <h1 className="text-lg font-semibold tracking-tight text-sc-fg">BeyondCraft</h1>
                {ramBudgetMb > 0 ? (
                  <Badge tone="ok">{ramBudgetMb} MB Guard</Badge>
                ) : (
                  <Badge tone="ok">Turbo Lite · 100% Speed</Badge>
                )}
              </div>
              <p className="mt-0.5 font-mono text-2xs uppercase tracking-widest text-sc-fg-muted">
                {snapshot.is_incognito
                  ? "Incognito · Zero Disk Persistence"
                  : `Rust Core · Profile: ${snapshot.profile_slug}`}
              </p>
            </div>
          </div>
          <div className="text-right font-mono">
            <div className="text-2xl font-semibold tracking-tight text-sc-fg">{clock.time}</div>
            <div className="text-2xs uppercase tracking-wider text-sc-fg-muted">{clock.date}</div>
          </div>
        </div>

        {/* Elevated Omnibox Search */}
        <form
          onSubmit={(e) => {
            e.preventDefault();
            if (query.trim()) {
              navigate(query);
            }
          }}
          className="flex h-12 items-center gap-2.5 rounded-lg border border-sc-border-strong bg-sc-surface px-4 shadow-md transition-all duration-150 focus-within:border-sc-fg focus-within:ring-2 focus-within:ring-sc-fg/10"
        >
          <Search className="h-4 w-4 shrink-0 text-sc-fg-muted" />
          <input
            autoFocus
            type="text"
            value={query}
            onChange={(e) => setQuery(e.target.value)}
            placeholder="Search Google or enter URL (!yt, !gh, !ddg, beyondcraft://...)"
            className="w-full bg-transparent text-sm text-sc-fg placeholder:text-sc-fg-muted focus:outline-none"
          />
          <div className="hidden shrink-0 items-center gap-1 sm:flex">
            <Kbd>Ctrl+K</Kbd>
          </div>
        </form>

        {/* Live Efficiency Telemetry Strip */}
        <div className="grid grid-cols-3 gap-3 font-mono">
          <Card className="p-3.5 transition-colors hover:border-sc-border-strong">
            <div className="flex items-center justify-between text-2xs text-sc-fg-muted">
              <span className="inline-flex items-center gap-1.5">
                <Cpu className="h-3.5 w-3.5 text-sc-fg" />
                <span>{ramBudgetMb > 0 ? "RAM Guard" : "Live Browser RAM"}</span>
              </span>
              {ramBudgetMb > 0 ? (
                <span className="text-sc-ok">{ramPct}%</span>
              ) : (
                <span className="text-sc-ok">Full JIT</span>
              )}
            </div>
            <div className="mt-1.5 text-base font-semibold text-sc-fg">
              {ramBudgetMb > 0
                ? `${formatRam(snapshot.memory.total_memory_bytes)} / ${ramBudgetMb} MB`
                : formatRam(snapshot.memory.total_memory_bytes)}
            </div>
            {ramBudgetMb > 0 ? (
              <div className="mt-2 h-1 w-full overflow-hidden rounded-full bg-sc-border">
                <div
                  className={`h-full rounded-full transition-all duration-300 ${
                    ramPct >= 88 ? "bg-sc-warn" : "bg-sc-ok"
                  }`}
                  style={{ width: `${ramPct}%` }}
                />
              </div>
            ) : (
              <div className="mt-1.5 text-2xs text-sc-fg-muted">Zero-bloat Chrome engine</div>
            )}
          </Card>

          <Card className="p-3.5 transition-colors hover:border-sc-border-strong">
            <div className="flex items-center gap-1.5 text-2xs text-sc-fg-muted">
              <Layers className="h-3.5 w-3.5 text-sc-fg" />
              <span>Tab Budget</span>
            </div>
            <div className="mt-1.5 flex items-baseline gap-2">
              <span className="text-base font-semibold text-sc-fg">
                {snapshot.max_tabs_per_window > 0
                  ? `${snapshot.tabs.length} / ${snapshot.max_tabs_per_window}`
                  : snapshot.tabs.length}
              </span>
              {snapshot.memory.hibernated_tabs > 0 ? (
                <span className="inline-flex items-center gap-0.5 text-2xs text-sc-warn">
                  <Moon className="h-2.5 w-2.5" /> {snapshot.memory.hibernated_tabs} sleep
                </span>
              ) : (
                <span className="text-2xs text-sc-ok">0ms instant</span>
              )}
            </div>
            <div className="mt-1.5 text-2xs text-sc-fg-muted">
              {snapshot.hibernation_timeout_secs === 0
                ? "Auto-sleep OFF · instant switch"
                : `Auto-sleep after ${snapshot.hibernation_timeout_secs}s`}
            </div>
          </Card>

          <Card className="p-3.5 transition-colors hover:border-sc-border-strong">
            <div className="flex items-center gap-1.5 text-2xs text-sc-fg-muted">
              <Shield className="h-3.5 w-3.5 text-sc-ok" />
              <span>Shield Blocked</span>
            </div>
            <div className="mt-1.5 text-base font-semibold text-sc-fg">
              {snapshot.shield.total_blocked}
            </div>
            <div className="mt-1.5 text-2xs text-sc-fg-muted">
              {snapshot.shield.filter_rules_count} active rules
            </div>
          </Card>
        </div>

        {/* Speed Dial */}
        <div>
          <div className="mb-2 flex items-center justify-between font-mono text-2xs uppercase tracking-wider text-sc-fg-muted">
            <span>Quick Access</span>
            <span>!yt · !gh · !w · !r</span>
          </div>
          <div className="grid grid-cols-2 gap-2.5 sm:grid-cols-4">
            {speedDial.map((item) => {
              const host = extractDomain(item.url);
              const initial = (item.title || host || "B").trim().charAt(0).toUpperCase();
              return (
                <button
                  key={item.url}
                  type="button"
                  onClick={() => navigate(item.url)}
                  className="group flex items-center gap-2.5 rounded-lg border border-sc-border bg-sc-surface px-3 py-2.5 text-left transition-all duration-150 hover:-translate-y-0.5 hover:border-sc-border-strong hover:bg-sc-hover"
                >
                  <span className="flex h-7 w-7 shrink-0 items-center justify-center rounded-md border border-sc-border-strong bg-sc-bg font-mono text-xs font-semibold text-sc-fg">
                    {initial}
                  </span>
                  <div className="min-w-0">
                    <div className="truncate text-xs font-medium text-sc-fg">{item.title}</div>
                    <div className="truncate font-mono text-2xs text-sc-fg-muted">
                      {host || item.url}
                    </div>
                  </div>
                </button>
              );
            })}
          </div>
        </div>

        {/* Quick Footer Navigation */}
        <div className="flex flex-wrap items-center justify-center gap-5 pt-1 font-mono text-2xs text-sc-fg-muted">
          <button
            type="button"
            onClick={() => navigate("beyondcraft://extensions")}
            className="inline-flex items-center gap-1.5 transition-colors hover:text-sc-fg"
          >
            <Puzzle className="h-3 w-3" /> Extensions & Userscripts
          </button>
          <button
            type="button"
            onClick={() => navigate("beyondcraft://performance")}
            className="inline-flex items-center gap-1.5 transition-colors hover:text-sc-fg"
          >
            <Cpu className="h-3 w-3" /> Performance & 70 MB Cap
          </button>
          <button
            type="button"
            onClick={() => navigate("beyondcraft://settings")}
            className="inline-flex items-center gap-1.5 transition-colors hover:text-sc-fg"
          >
            <Settings className="h-3 w-3" /> Settings & Import
          </button>
        </div>
      </div>
    </div>
  );
}
