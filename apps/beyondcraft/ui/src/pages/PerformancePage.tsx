// File: apps/beyondcraft/ui/src/pages/PerformancePage.tsx

import { Cpu, Moon, X } from "lucide-react";
import { Badge, Button, Card } from "@stancraft/ui";
import { formatRam, type BeyondCraftApi } from "../lib/tauri";
import type { BrowserWindowSnapshot, MemoryProfile } from "../types/browser";

const TIMEOUT_OPTIONS = [
  { secs: 20, label: "20s (Turbo)" },
  { secs: 30, label: "30s" },
  { secs: 60, label: "1 min" },
  { secs: 120, label: "2 min" },
  { secs: 300, label: "5 min" },
  { secs: 0, label: "Never" },
];

const RAM_CEILING_OPTIONS = [
  { mb: 0, label: "Smart Auto (Zero Lag)" },
  { mb: 70, label: "70 MB Hard Cap" },
  { mb: 100, label: "100 MB Hard Cap" },
  { mb: 60, label: "60 MB (Extreme)" },
];

const MAX_TABS_OPTIONS = [
  { count: 5, label: "5 Tabs" },
  { count: 10, label: "10 Tabs (Default)" },
  { count: 20, label: "20 Tabs" },
  { count: 0, label: "Unlimited" },
];

const MEMORY_PROFILES: {
  id: MemoryProfile;
  title: string;
  subtitle: string;
  details: string;
}[] = [
  {
    id: "turbo_lite",
    title: "Turbo Lite (Default)",
    subtitle: "100% Chrome Speed · Zero Bloat",
    details: "Full V8 JIT (Maglev/TurboFan) + bytecode cache + full HW GPU, strips 20+ bloat subsystems + 0 MB background tabs.",
  },
  {
    id: "ultra_lite",
    title: "Strict 70 MB Mode",
    subtitle: "Low-RAM Capped GPU",
    details: "GPU capped at 16 MB + V8 64 MB lite-mode, 1 renderer. Lowest RAM; trades some JS JIT speed.",
  },
  {
    id: "eco_cpu",
    title: "Eco CPU-Only",
    subtitle: "Minimum Idle RAM",
    details: "Disables GPU compositing (--disable-gpu) for older GPUs and minimal idle RAM.",
  },
  {
    id: "balanced",
    title: "Balanced",
    subtitle: "Light GPU + Optimize-for-Size",
    details: "Hardware GPU (32 MB pool), V8 192 MB optimize-for-size, up to 2 renderers, 60s sleep.",
  },
  {
    id: "performance",
    title: "Performance",
    subtitle: "Max Multi-Tab Concurrency",
    details: "Full GPU + full V8 JIT with 5-minute tab sleep for heavy simultaneous multi-tab workloads.",
  },
];

export function PerformancePage({
  snapshot,
  api,
}: {
  snapshot: BrowserWindowSnapshot;
  api: BeyondCraftApi;
}): JSX.Element {
  return (
    <div className="min-h-screen bg-sc-bg px-6 py-8 text-sc-fg">
      <div className="mx-auto max-w-4xl space-y-6">
        <div className="flex items-center justify-between">
          <div>
            <h1 className="text-base font-semibold">Performance & Native Tab Hibernation</h1>
            <p className="mt-0.5 text-xs text-sc-fg-muted">
              Real-time Rust process tree telemetry with native Chromium TrySuspend memory reclamation.
            </p>
          </div>
          <div className="flex items-center gap-2">
            <Button
              variant="secondary"
              size="md"
              onClick={() => void api.purgeBrowserRam(snapshot.window_id)}
            >
              <Cpu className="h-3.5 w-3.5" />
              <span>Purge RAM Now</span>
            </Button>
            <Button variant="primary" size="md" onClick={() => void api.hibernateAllIdleTabs()}>
              <Moon className="h-3.5 w-3.5" />
              <span>Hibernate All Idle Tabs</span>
            </Button>
          </div>
        </div>

        <div className="grid grid-cols-2 gap-3 font-mono sm:grid-cols-4">
          <Card className="p-3.5">
            <div className="flex items-center justify-between text-2xs text-sc-fg-muted">
              <span>Total Browser RAM</span>
              {snapshot.max_ram_budget_mb > 0 ? <Badge tone="ok">Kernel Cap</Badge> : null}
            </div>
            <div className="mt-1 text-lg font-semibold">
              {snapshot.max_ram_budget_mb > 0
                ? `${formatRam(snapshot.memory.total_memory_bytes)} / ${snapshot.max_ram_budget_mb} MB`
                : formatRam(snapshot.memory.total_memory_bytes)}
            </div>
          </Card>
          <Card className="p-3.5">
            <div className="text-2xs text-sc-fg-muted">Rust Host / WebView2</div>
            <div className="mt-1 text-sm font-semibold">
              {formatRam(snapshot.memory.host_memory_bytes)} /{" "}
              {formatRam(snapshot.memory.webview_memory_bytes)}
            </div>
          </Card>
          <Card className="p-3.5">
            <div className="text-2xs text-sc-fg-muted">WebView2 Processes</div>
            <div className="mt-1 text-lg font-semibold">{snapshot.memory.webview_process_count}</div>
          </Card>
          <Card className="p-3.5">
            <div className="text-2xs text-sc-fg-muted">Est. Hibernation Savings</div>
            <div className="mt-1 text-lg font-semibold text-sc-ok">
              ~{formatRam(snapshot.memory.estimated_saved_bytes)}
            </div>
          </Card>
        </div>

        <Card className="space-y-4 p-4">
          {/* Hard Kernel RAM Ceiling (Instant Live Enforcement) */}
          <div className="flex flex-wrap items-center justify-between gap-3">
            <div>
              <div className="text-xs font-semibold">
                Hard Kernel RAM Ceiling (Windows NT Working-Set Governor)
              </div>
              <div className="text-2xs text-sc-fg-muted">
                Enforces an OS-level physical RAM envelope across all processes immediately without restart or tab crashes.
              </div>
            </div>
            <div className="flex flex-wrap gap-1.5">
              {RAM_CEILING_OPTIONS.map((opt) => (
                <button
                  key={opt.mb}
                  type="button"
                  onClick={() =>
                    void api.updateBrowserSettings({
                      windowId: snapshot.window_id,
                      maxRamBudgetMb: opt.mb,
                    })
                  }
                  className={`rounded border px-2.5 py-1 font-mono text-2xs transition-colors ${
                    snapshot.max_ram_budget_mb === opt.mb
                      ? "border-sc-accent-bg bg-sc-accent-bg font-medium text-sc-accent-fg"
                      : "border-sc-border bg-sc-bg text-sc-fg-secondary hover:border-sc-border-strong"
                  }`}
                >
                  {opt.label}
                </button>
              ))}
            </div>
          </div>

          {/* Max Tabs Budget */}
          <div className="flex flex-wrap items-center justify-between gap-3 border-t border-sc-border pt-3">
            <div>
              <div className="text-xs font-semibold">Max Tabs per Window (Smart LRU Auto-Archive)</div>
              <div className="text-2xs text-sc-fg-muted">
                When the limit is reached, opening a new tab automatically archives the oldest sleeping tab to Ctrl+Shift+T.
              </div>
            </div>
            <div className="flex flex-wrap gap-1.5">
              {MAX_TABS_OPTIONS.map((opt) => (
                <button
                  key={opt.count}
                  type="button"
                  onClick={() =>
                    void api.updateBrowserSettings({
                      windowId: snapshot.window_id,
                      maxTabsPerWindow: opt.count,
                    })
                  }
                  className={`rounded border px-2.5 py-1 font-mono text-2xs transition-colors ${
                    snapshot.max_tabs_per_window === opt.count
                      ? "border-sc-accent-bg bg-sc-accent-bg font-medium text-sc-accent-fg"
                      : "border-sc-border bg-sc-bg text-sc-fg-secondary hover:border-sc-border-strong"
                  }`}
                >
                  {opt.label}
                </button>
              ))}
            </div>
          </div>

          <div className="flex flex-wrap items-center justify-between gap-3 border-t border-sc-border pt-3">
            <div className="flex items-center gap-2">
              <Cpu className="h-4 w-4" />
              <div>
                <div className="text-xs font-semibold">Auto-Hibernation Idle Timeout</div>
                <div className="text-2xs text-sc-fg-muted">
                  Inactive, non-pinned, non-audible tabs freeze automatically after this period.
                </div>
              </div>
            </div>
            <div className="flex flex-wrap gap-1.5">
              {TIMEOUT_OPTIONS.map((opt) => (
                <button
                  key={opt.secs}
                  type="button"
                  onClick={() =>
                    void api.updateBrowserSettings({
                      windowId: snapshot.window_id,
                      hibernationTimeoutSecs: opt.secs,
                    })
                  }
                  className={`rounded border px-2.5 py-1 font-mono text-2xs ${
                    snapshot.hibernation_timeout_secs === opt.secs
                      ? "border-sc-accent-bg bg-sc-accent-bg font-medium text-sc-accent-fg"
                      : "border-sc-border bg-sc-bg text-sc-fg-secondary hover:border-sc-border-strong"
                  }`}
                >
                  {opt.label}
                </button>
              ))}
            </div>
          </div>

          <div className="border-t border-sc-border pt-3">
            <div className="mb-2.5">
              <div className="text-xs font-semibold">Engine Memory Profile (restart to apply Chromium flags)</div>
              <div className="text-2xs text-sc-fg-muted">
                Choose the RAM vs GPU acceleration balance for WebView2 renderer and V8 heap limits.
              </div>
            </div>
            <div className="grid grid-cols-1 gap-2 sm:grid-cols-2">
              {MEMORY_PROFILES.map((profile) => {
                const selected = snapshot.memory_profile === profile.id;
                return (
                  <button
                    key={profile.id}
                    type="button"
                    onClick={() =>
                      void api.updateBrowserSettings({
                        windowId: snapshot.window_id,
                        memoryProfile: profile.id,
                      })
                    }
                    className={`rounded border p-3 text-left transition-colors ${
                      selected
                        ? "border-sc-accent-bg bg-sc-active text-sc-fg"
                        : "border-sc-border bg-sc-bg text-sc-fg-secondary hover:border-sc-border-strong"
                    }`}
                  >
                    <div className="flex items-center justify-between gap-2">
                      <span className="text-xs font-semibold text-sc-fg">{profile.title}</span>
                      {selected ? <Badge tone="ok">Active</Badge> : null}
                    </div>
                    <div className="mt-0.5 font-mono text-2xs text-sc-fg-muted">
                      {profile.subtitle}
                    </div>
                    <div className="mt-1.5 text-2xs leading-relaxed text-sc-fg-muted">
                      {profile.details}
                    </div>
                  </button>
                );
              })}
            </div>
          </div>
        </Card>

        <Card className="overflow-hidden">
          <div className="border-b border-sc-border px-4 py-2.5 font-mono text-2xs uppercase tracking-wider text-sc-fg-muted">
            Open Tabs ({snapshot.tabs.length})
          </div>
          <div className="divide-y divide-sc-border">
            {snapshot.tabs.map((tab) => {
              const isActive = tab.id === snapshot.active_tab_id;
              return (
                <div key={tab.id} className="flex items-center justify-between px-4 py-2.5 text-xs">
                  <div className="min-w-0 pr-3">
                    <div className="flex items-center gap-2">
                      <span className="truncate font-medium">{tab.title}</span>
                      {isActive ? <Badge tone="ok">Active</Badge> : null}
                      {tab.is_hibernated ? <Badge tone="warn">Hibernated</Badge> : null}
                      {tab.blocked_count > 0 ? (
                        <Badge tone="neutral">{tab.blocked_count} blocked</Badge>
                      ) : null}
                    </div>
                    <div className="mt-0.5 truncate font-mono text-2xs text-sc-fg-muted">
                      {tab.url}
                    </div>
                  </div>
                  <div className="flex shrink-0 items-center gap-1.5">
                    {!isActive && !tab.is_hibernated ? (
                      <Button variant="secondary" size="xs" onClick={() => void api.hibernateTab(tab.id)}>
                        <Moon className="h-3 w-3" /> Sleep
                      </Button>
                    ) : null}
                    {!isActive ? (
                      <Button
                        variant="ghost"
                        size="xs"
                        onClick={() => void api.activateTab(snapshot.window_id, tab.id)}
                      >
                        Focus
                      </Button>
                    ) : null}
                    <Button
                      variant="ghost"
                      size="xs"
                      onClick={() => void api.closeTab(snapshot.window_id, tab.id)}
                    >
                      <X className="h-3.5 w-3.5" />
                    </Button>
                  </div>
                </div>
              );
            })}
          </div>
        </Card>
      </div>
    </div>
  );
}
