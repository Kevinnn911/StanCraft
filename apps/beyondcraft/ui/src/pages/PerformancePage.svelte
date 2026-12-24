<!-- File: apps/beyondcraft/ui/src/pages/PerformancePage.svelte -->
<script lang="ts">
  import { Cpu, X } from "@lucide/svelte";
  import { Badge, Button, Card } from "@stancraft/ui";
  import { formatRam, type BeyondCraftApi } from "../lib/tauri";
  import type { BrowserWindowSnapshot } from "../types/browser";

  export interface Props {
    snapshot: BrowserWindowSnapshot;
    api: BeyondCraftApi;
  }

  let { snapshot, api }: Props = $props();
</script>

<div class="min-h-screen bg-sc-bg px-6 py-8 text-sc-fg">
  <div class="mx-auto max-w-4xl space-y-6">
    <div class="flex items-center justify-between gap-4">
      <div>
        <h1 class="text-base font-semibold">Task Manager &amp; Memory</h1>
        <p class="mt-0.5 text-xs text-sc-fg-muted">
          Real-time browser memory usage across the Rust host and WebView2 processes.
        </p>
      </div>
      <Button
        variant="primary"
        size="md"
        onclick={() => void api.purgeBrowserRam(snapshot.window_id)}
      >
        <Cpu class="h-3.5 w-3.5" />
        <span>Optimize Memory</span>
      </Button>
    </div>

    <div class="grid grid-cols-2 gap-3 font-mono sm:grid-cols-4">
      <Card class="p-3.5">
        <div class="text-2xs text-sc-fg-muted">Total Memory</div>
        <div class="mt-1 text-lg font-semibold">
          {formatRam(snapshot.memory.total_memory_bytes)}
        </div>
      </Card>
      <Card class="p-3.5">
        <div class="text-2xs text-sc-fg-muted">Rust Host</div>
        <div class="mt-1 text-lg font-semibold">
          {formatRam(snapshot.memory.host_memory_bytes)}
        </div>
      </Card>
      <Card class="p-3.5">
        <div class="text-2xs text-sc-fg-muted">WebView2 Engine</div>
        <div class="mt-1 text-lg font-semibold">
          {formatRam(snapshot.memory.webview_memory_bytes)}
        </div>
      </Card>
      <Card class="p-3.5">
        <div class="text-2xs text-sc-fg-muted">Processes / Tabs</div>
        <div class="mt-1 text-lg font-semibold">
          {snapshot.memory.webview_process_count + 1} / {snapshot.tabs.length}
        </div>
      </Card>
    </div>

    <Card class="overflow-hidden">
      <div class="border-b border-sc-border px-4 py-2.5 font-mono text-2xs uppercase tracking-wider text-sc-fg-muted">
        Open Tabs ({snapshot.tabs.length})
      </div>
      <div class="divide-y divide-sc-border">
        {#each snapshot.tabs as tab (tab.id)}
          <div class="flex items-center justify-between px-4 py-2.5 text-xs">
            <div class="min-w-0 pr-3">
              <div class="flex items-center gap-2">
                <span class="truncate font-medium">{tab.title}</span>
                {#if tab.id === snapshot.active_tab_id}
                  <Badge tone="ok">Active</Badge>
                {/if}
                {#if tab.blocked_count > 0}
                  <Badge tone="neutral">{tab.blocked_count} blocked</Badge>
                {/if}
              </div>
              <div class="mt-0.5 truncate font-mono text-2xs text-sc-fg-muted">
                {tab.url}
              </div>
            </div>
            <div class="flex shrink-0 items-center gap-1.5">
              {#if tab.id !== snapshot.active_tab_id}
                <Button
                  variant="ghost"
                  size="xs"
                  onclick={() => void api.activateTab(snapshot.window_id, tab.id)}
                >
                  Focus
                </Button>
              {/if}
              <Button
                variant="ghost"
                size="xs"
                aria-label={`Close ${tab.title}`}
                onclick={() => void api.closeTab(snapshot.window_id, tab.id)}
              >
                <X class="h-3.5 w-3.5" />
              </Button>
            </div>
          </div>
        {/each}
      </div>
    </Card>
  </div>
</div>
