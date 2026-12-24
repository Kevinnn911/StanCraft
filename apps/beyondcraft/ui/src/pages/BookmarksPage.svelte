<!-- File: apps/beyondcraft/ui/src/pages/BookmarksPage.svelte -->
<script lang="ts">
  import { Bookmark as BookmarkIcon, Folder, Plus, Trash2 } from "@lucide/svelte";
  import { Button, Card, Input } from "@stancraft/ui";
  import type { BeyondCraftApi } from "../lib/tauri";
  import type { Bookmark, BrowserWindowSnapshot } from "../types/browser";

  export interface Props {
    snapshot: BrowserWindowSnapshot;
    api: BeyondCraftApi;
  }

  let { snapshot, api }: Props = $props();

  let items = $state<Bookmark[]>([]);
  let title = $state("");
  let url = $state("");

  async function load(): Promise<void> {
    items = await api.listBookmarks();
  }

  $effect(() => {
    void load();
  });

  async function handleAdd(e: SubmitEvent): Promise<void> {
    e.preventDefault();
    if (!title.trim() || !url.trim()) {
      return;
    }
    await api.addBookmark({
      window_id: snapshot.window_id,
      title: title.trim(),
      url: url.trim(),
      is_folder: false,
      on_toolbar: true,
    });
    title = "";
    url = "";
    await load();
  }
</script>

<div class="min-h-screen bg-sc-bg px-6 py-8 text-sc-fg">
  <div class="mx-auto max-w-4xl space-y-5">
    <div>
      <h1 class="text-base font-semibold">Bookmarks Manager</h1>
      <p class="mt-0.5 text-xs text-sc-fg-muted">
        Organize toolbar pins and imported Chrome/Edge bookmarks.
      </p>
    </div>

    <Card class="p-4">
      <form onsubmit={handleAdd} class="grid grid-cols-1 gap-2 sm:grid-cols-3">
        <Input placeholder="Title" bind:value={title} />
        <Input placeholder="https://example.com" bind:value={url} />
        <Button variant="primary" size="md" type="submit">
          <Plus class="h-3.5 w-3.5" /> Add Bookmark
        </Button>
      </form>
    </Card>

    <Card class="divide-y divide-sc-border overflow-hidden">
      {#if items.length === 0}
        <div class="p-8 text-center text-xs text-sc-fg-muted">No bookmarks saved yet.</div>
      {:else}
        {#each items as bm (bm.id)}
          <div class="flex items-center justify-between px-4 py-2.5 text-xs">
            <button
              type="button"
              disabled={bm.is_folder || !bm.url}
              onclick={() =>
                bm.url &&
                void api.navigateOmnibox({
                  windowId: snapshot.window_id,
                  tabId: snapshot.active_tab_id ?? undefined,
                  input: bm.url,
                })}
              class="flex min-w-0 flex-1 items-center gap-2.5 pr-4 text-left hover:text-sc-fg disabled:cursor-default"
            >
              {#if bm.is_folder}
                <Folder class="h-3.5 w-3.5 shrink-0 text-sc-fg-muted" />
              {:else}
                <BookmarkIcon class="h-3.5 w-3.5 shrink-0 text-sc-fg-muted" />
              {/if}
              <div class="min-w-0">
                <div class="truncate font-medium">{bm.title}</div>
                {#if bm.url}
                  <div class="truncate font-mono text-2xs text-sc-fg-muted">{bm.url}</div>
                {/if}
              </div>
            </button>
            <Button
              variant="ghost"
              size="xs"
              onclick={async () => {
                await api.deleteBookmark(snapshot.window_id, bm.id);
                await load();
              }}
            >
              <Trash2 class="h-3.5 w-3.5" />
            </Button>
          </div>
        {/each}
      {/if}
    </Card>
  </div>
</div>
