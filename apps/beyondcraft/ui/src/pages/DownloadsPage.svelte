<!-- File: apps/beyondcraft/ui/src/pages/DownloadsPage.svelte -->
<script lang="ts">
  import { Download, FolderOpen } from "@lucide/svelte";
  import { Badge, Button, Card } from "@stancraft/ui";
  import { formatRam, type BeyondCraftApi } from "../lib/tauri";
  import type { DownloadRecord } from "../types/browser";

  export interface Props {
    api: BeyondCraftApi;
  }

  let { api }: Props = $props();

  let items = $state<DownloadRecord[]>([]);

  $effect(() => {
    let active = true;
    const load = (): void => {
      void api
        .listDownloads()
        .then((rows) => {
          if (active) {
            items = rows;
          }
        })
        .catch(() => {});
    };
    load();
    let unlisten: (() => void) | null = null;
    void api
      .onDownloadsUpdated(() => {
        if (active) {
          load();
        }
      })
      .then((fn) => {
        unlisten = fn;
      })
      .catch(() => {});
    return () => {
      active = false;
      unlisten?.();
    };
  });
</script>

<div class="min-h-screen bg-sc-bg px-6 py-8 text-sc-fg">
  <div class="mx-auto max-w-4xl space-y-5">
    <div>
      <h1 class="text-base font-semibold">Downloads</h1>
      <p class="mt-0.5 text-xs text-sc-fg-muted">
        Files downloaded through BeyondCraft WebView2 sessions.
      </p>
    </div>

    <Card class="divide-y divide-sc-border overflow-hidden">
      {#if items.length === 0}
        <div class="p-8 text-center text-xs text-sc-fg-muted">No downloads recorded yet.</div>
      {:else}
        {#each items as dl (dl.id)}
          <div class="flex items-center justify-between px-4 py-3 text-xs">
            <div class="flex min-w-0 items-center gap-2.5 pr-4">
              <Download class="h-4 w-4 shrink-0 text-sc-fg-muted" />
              <div class="min-w-0">
                <div class="flex items-center gap-2">
                  <span class="truncate font-medium">{dl.filename}</span>
                  <Badge
                    tone={dl.state === "completed"
                      ? "ok"
                      : dl.state === "interrupted"
                        ? "err"
                        : "warn"}
                  >
                    {dl.state}
                  </Badge>
                </div>
                <div class="mt-0.5 truncate font-mono text-2xs text-sc-fg-muted">
                  {formatRam(dl.received_bytes)} / {formatRam(dl.total_bytes)} · {dl.save_path}
                </div>
              </div>
            </div>
            <Button
              variant="secondary"
              size="xs"
              onclick={() => void api.revealDownloadPath(dl.save_path)}
            >
              <FolderOpen class="h-3 w-3" /> Show in Folder
            </Button>
          </div>
        {/each}
      {/if}
    </Card>
  </div>
</div>
