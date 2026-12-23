// File: apps/beyondcraft/ui/src/pages/PerformancePage.tsx

import { Cpu, Moon, X } from "lucide-react";
import { Badge, Button, Card, Toggle } from "@stancraft/ui";
import { formatRam, type BeyondCraftApi } from "../lib/tauri";
import type { BrowserWindowSnapshot } from "../types/browser";

const TIMEOUT_OPTIONS = [
  { secs: 60, label: "1 min" },
  { secs: 120, label: "2 min" },
  { secs: 300, label: "5 min" },
  { secs: 600, label: "10 min" },
  { secs: 1800, label: "30 min" },
  { secs: 0, label: "Never" },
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
            <div className="text-2xs text-sc-fg-muted">Total Browser RAM</div>
            <div className="mt-1 text-lg font-semibold">
              {formatRam(snapshot.memory.total_memory_bytes)}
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

        <Card className="p-4">
          <div className="flex flex-wrap items-center justify-between gap-3">
            <div className="flex items-center gap-2">
              <Cpu className="h-4 w-4" />
              <div>
                <div className="text-xs font-semibold">Auto-Hibernation Idle Timeout</div>
                <div className="text-2xs text-sc-fg-muted">
                  Inactive, non-pinned, non-audible tabs freeze automatically after this period.
                </div>
              </div>
            </div>
            <div className="flex gap-1.5">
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

          <div className="mt-4 flex items-center justify-between border-t border-sc-border pt-3">
            <div>
              <div className="text-xs font-semibold">Ultra-Lean Eco Mode (Default ON — Sub-100 MB Profile)</div>
              <div className="text-2xs text-sc-fg-muted">
                Disables heavy GPU tile pools (--disable-gpu) alongside V8 --lite-mode and auto working-set trim. Turn off if you need hardware WebGL/4K acceleration (restart to apply).
              </div>
            </div>
            <Toggle
              checked={snapshot.eco_mode}
              onChange={(val) =>
                void api.updateBrowserSettings({
                  windowId: snapshot.window_id,
                  ecoMode: val,
                })
              }
              label="Ultra-Lean Eco Mode"
            />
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
