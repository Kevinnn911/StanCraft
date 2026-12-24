// File: apps/beyondcraft/ui/src/pages/PerformancePage.tsx

import { Cpu, X } from "lucide-react";
import { Badge, Button, Card } from "@stancraft/ui";
import { formatRam, type BeyondCraftApi } from "../lib/tauri";
import type { BrowserWindowSnapshot } from "../types/browser";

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
        <div className="flex items-center justify-between gap-4">
          <div>
            <h1 className="text-base font-semibold">Task Manager & Memory</h1>
            <p className="mt-0.5 text-xs text-sc-fg-muted">
              Real-time browser memory usage across the Rust host and WebView2 processes.
            </p>
          </div>
          <Button
            variant="primary"
            size="md"
            onClick={() => void api.purgeBrowserRam(snapshot.window_id)}
          >
            <Cpu className="h-3.5 w-3.5" />
            <span>Optimize Memory</span>
          </Button>
        </div>

        <div className="grid grid-cols-2 gap-3 font-mono sm:grid-cols-4">
          <Card className="p-3.5">
            <div className="text-2xs text-sc-fg-muted">Total Memory</div>
            <div className="mt-1 text-lg font-semibold">
              {formatRam(snapshot.memory.total_memory_bytes)}
            </div>
          </Card>
          <Card className="p-3.5">
            <div className="text-2xs text-sc-fg-muted">Rust Host</div>
            <div className="mt-1 text-lg font-semibold">
              {formatRam(snapshot.memory.host_memory_bytes)}
            </div>
          </Card>
          <Card className="p-3.5">
            <div className="text-2xs text-sc-fg-muted">WebView2 Engine</div>
            <div className="mt-1 text-lg font-semibold">
              {formatRam(snapshot.memory.webview_memory_bytes)}
            </div>
          </Card>
          <Card className="p-3.5">
            <div className="text-2xs text-sc-fg-muted">Processes / Tabs</div>
            <div className="mt-1 text-lg font-semibold">
              {snapshot.memory.webview_process_count + 1} / {snapshot.tabs.length}
            </div>
          </Card>
        </div>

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
                      {tab.blocked_count > 0 ? (
                        <Badge tone="neutral">{tab.blocked_count} blocked</Badge>
                      ) : null}
                    </div>
                    <div className="mt-0.5 truncate font-mono text-2xs text-sc-fg-muted">
                      {tab.url}
                    </div>
                  </div>
                  <div className="flex shrink-0 items-center gap-1.5">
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
                      aria-label={`Close ${tab.title}`}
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
