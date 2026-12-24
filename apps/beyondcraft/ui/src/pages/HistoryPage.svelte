<!-- File: apps/beyondcraft/ui/src/pages/HistoryPage.svelte -->
<script lang="ts">
  import { Clock, Trash2 } from "@lucide/svelte";
  import { Badge, Button, Card, Input } from "@stancraft/ui";
  import type { BeyondCraftApi } from "../lib/tauri";
  import type { BrowserWindowSnapshot, HistoryEntry } from "../types/browser";

  export interface Props {
    snapshot: BrowserWindowSnapshot;
    api: BeyondCraftApi;
  }

  let { snapshot, api }: Props = $props();

  let query = $state("");
  let entries = $state<HistoryEntry[]>([]);

  async function load(q: string): Promise<void> {
    entries = await api.listHistory(q.trim() || undefined, 250);
  }

  $effect(() => {
    void load(query);
  });
</script>

<div class="min-h-screen bg-sc-bg px-6 py-8 text-sc-fg">
  <div class="mx-auto max-w-4xl space-y-5">
    <div class="flex items-center justify-between">
      <div>
        <h1 class="text-base font-semibold">Browsing History</h1>
        <p class="mt-0.5 text-xs text-sc-fg-muted">
          Stored locally in SQLite WAL (or strictly in-memory during Incognito).
        </p>
      </div>
      <Button
        variant="danger"
        size="sm"
        onclick={async () => {
          await api.clearHistory();
          await load(query);
        }}
      >
        <Trash2 class="h-3.5 w-3.5" /> Clear History
      </Button>
    </div>

    <Input placeholder="Filter history by title or URL..." bind:value={query} />

    <Card class="divide-y divide-sc-border overflow-hidden">
      {#if entries.length === 0}
        <div class="p-8 text-center text-xs text-sc-fg-muted">No history entries.</div>
      {:else}
        {#each entries as h (h.id)}
          <button
            type="button"
            onclick={() =>
              void api.navigateOmnibox({
                windowId: snapshot.window_id,
                tabId: snapshot.active_tab_id ?? undefined,
                input: h.url,
              })}
            class="flex w-full items-center justify-between px-4 py-2.5 text-left text-xs transition-colors hover:bg-sc-hover"
          >
            <div class="flex min-w-0 items-center gap-2.5 pr-4">
              <Clock class="h-3.5 w-3.5 shrink-0 text-sc-fg-muted" />
              <div class="min-w-0">
                <div class="truncate font-medium text-sc-fg">{h.title || h.url}</div>
                <div class="truncate font-mono text-2xs text-sc-fg-muted">{h.url}</div>
              </div>
            </div>
            <Badge tone="neutral">{h.visit_count}x</Badge>
          </button>
        {/each}
      {/if}
    </Card>
  </div>
</div>
