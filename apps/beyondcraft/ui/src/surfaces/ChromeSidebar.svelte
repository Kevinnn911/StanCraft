<!-- File: apps/beyondcraft/ui/src/surfaces/ChromeSidebar.svelte -->
<script lang="ts">
  import { fly } from "svelte/transition";
  import {
    Bookmark as BookmarkIcon,
    Clock,
    Columns2,
    Download,
    Globe,
    Layers,
    Pin,
    Plus,
    X,
  } from "@lucide/svelte";
  import { Button, Input, prefersReducedMotion } from "@stancraft/ui";
  import { formatRam, type BeyondCraftApi } from "../lib/tauri";
  import type {
    Bookmark,
    BrowserWindowSnapshot,
    DownloadRecord,
    HistoryEntry,
  } from "../types/browser";

  export interface Props {
    snapshot: BrowserWindowSnapshot;
    bookmarks: Bookmark[];
    history: HistoryEntry[];
    downloads: DownloadRecord[];
    api: BeyondCraftApi;
  }

  let { snapshot, bookmarks, history, downloads, api }: Props = $props();

  let newWsName = $state("");
  let creatingWs = $state(false);
  let dur = $derived(prefersReducedMotion() ? 0 : 120);

  let workspaceTabs = $derived(
    snapshot.tabs.filter((t) => t.workspace_id === snapshot.active_workspace_id),
  );
  let pinnedTabs = $derived(workspaceTabs.filter((t) => t.is_pinned));
  let regularTabs = $derived(workspaceTabs.filter((t) => !t.is_pinned));

  const drawerTabs: { id: "bookmarks" | "history" | "downloads"; label: string }[] = [
    { id: "bookmarks", label: "Bookmarks" },
    { id: "history", label: "History" },
    { id: "downloads", label: "Downloads" },
  ];
</script>

{#if snapshot.drawer !== "none"}
  <div
    in:fly={{ x: -10, duration: dur }}
    class="flex h-full flex-col border-r border-sc-border bg-sc-surface text-sc-fg"
  >
    <div class="flex h-9 items-center justify-between border-b border-sc-border px-2">
      <div class="flex items-center gap-0.5">
        {#each drawerTabs as dt (dt.id)}
          <button
            type="button"
            onclick={() => void api.setSidebarDrawer(snapshot.window_id, dt.id)}
            class={`rounded px-2 py-1 font-mono text-2xs transition-colors ${
              snapshot.drawer === dt.id
                ? "bg-sc-active font-medium text-sc-fg"
                : "text-sc-fg-muted hover:text-sc-fg"
            }`}
          >
            {dt.label}
          </button>
        {/each}
      </div>
      <button
        type="button"
        aria-label="Close library drawer"
        onclick={() => void api.setSidebarDrawer(snapshot.window_id, "none")}
        class="rounded p-1 text-sc-fg-muted transition-colors hover:bg-sc-hover hover:text-sc-fg"
      >
        <X class="h-3.5 w-3.5" />
      </button>
    </div>

    <div class="flex-1 space-y-1 overflow-y-auto p-2">
      {#if snapshot.drawer === "bookmarks"}
        {#each bookmarks.filter((b) => !b.is_folder && b.url) as bm (bm.id)}
          <button
            type="button"
            onclick={() =>
              bm.url && void api.openTab({ windowId: snapshot.window_id, url: bm.url })}
            class="flex w-full items-center gap-2 rounded px-2 py-1.5 text-left text-xs text-sc-fg-secondary transition-colors hover:bg-sc-hover hover:text-sc-fg"
          >
            <BookmarkIcon class="h-3 w-3 shrink-0" />
            <span class="truncate">{bm.title}</span>
          </button>
        {/each}
      {:else if snapshot.drawer === "history"}
        {#each history as h (h.id)}
          <button
            type="button"
            onclick={() => void api.openTab({ windowId: snapshot.window_id, url: h.url })}
            class="flex w-full items-center gap-2 rounded px-2 py-1.5 text-left text-xs text-sc-fg-secondary transition-colors hover:bg-sc-hover hover:text-sc-fg"
          >
            <Clock class="h-3 w-3 shrink-0" />
            <span class="truncate">{h.title || h.url}</span>
          </button>
        {/each}
      {:else if snapshot.drawer === "downloads"}
        {#each downloads as d (d.id)}
          <div class="flex items-center justify-between rounded border border-sc-border bg-sc-bg px-2.5 py-2 text-xs">
            <div class="min-w-0 pr-2">
              <div class="truncate font-medium text-sc-fg">{d.filename}</div>
              <div class="font-mono text-2xs text-sc-fg-muted">{d.state}</div>
            </div>
            <button
              type="button"
              onclick={() => void api.revealDownloadPath(d.save_path)}
              class="rounded p-1 text-sc-fg-muted transition-colors hover:bg-sc-hover hover:text-sc-fg"
            >
              <Download class="h-3.5 w-3.5" />
            </button>
          </div>
        {/each}
      {/if}
    </div>
  </div>
{:else}
  <div class="flex h-full flex-col justify-between border-r border-sc-border bg-sc-bg text-sc-fg">
    <div class="flex min-h-0 flex-1 flex-col p-2">
      <!-- Workspaces Strip -->
      <div class="mb-3">
        <div class="mb-1.5 flex items-center justify-between px-1">
          <span class="font-mono text-2xs uppercase tracking-wider text-sc-fg-muted">
            Workspaces
          </span>
          <button
            type="button"
            title="Create workspace"
            onclick={() => {
              creatingWs = !creatingWs;
            }}
            class="rounded p-0.5 text-sc-fg-muted transition-colors hover:bg-sc-hover hover:text-sc-fg"
          >
            <Plus class="h-3 w-3" />
          </button>
        </div>

        {#if creatingWs}
          <form
            class="mb-2 flex gap-1"
            onsubmit={(e) => {
              e.preventDefault();
              if (newWsName.trim()) {
                void api.createWorkspace(snapshot.window_id, newWsName.trim());
                newWsName = "";
                creatingWs = false;
              }
            }}
          >
            <Input placeholder="Space name..." bind:value={newWsName} class="h-7 text-2xs" />
            <Button variant="primary" size="xs" type="submit">Add</Button>
          </form>
        {/if}

        <div class="flex flex-wrap gap-1">
          {#each snapshot.workspaces as ws (ws.id)}
            <button
              type="button"
              onclick={() => void api.switchWorkspace(snapshot.window_id, ws.id)}
              class={`inline-flex items-center gap-1 rounded border px-2 py-1 text-2xs transition-colors ${
                ws.id === snapshot.active_workspace_id
                  ? "border-sc-border-strong bg-sc-active font-medium text-sc-fg"
                  : "border-sc-border bg-sc-surface text-sc-fg-secondary hover:text-sc-fg"
              }`}
            >
              <Layers class="h-2.5 w-2.5" />
              <span>{ws.name}</span>
            </button>
          {/each}
        </div>
      </div>

      <!-- Pinned Tabs -->
      {#if pinnedTabs.length > 0}
        <div class="mb-3">
          <div class="mb-1 px-1 font-mono text-2xs uppercase tracking-wider text-sc-fg-muted">
            Pinned
          </div>
          <div class="grid grid-cols-4 gap-1">
            {#each pinnedTabs as tab (tab.id)}
              <button
                type="button"
                title={tab.title}
                onclick={() => void api.activateTab(snapshot.window_id, tab.id)}
                class={`flex h-8 items-center justify-center rounded border text-xs transition-colors ${
                  tab.id === snapshot.active_tab_id
                    ? "sc-tab-active border-sc-border-strong bg-sc-active text-sc-fg"
                    : "border-sc-border bg-sc-surface text-sc-fg-secondary hover:bg-sc-hover"
                }`}
              >
                <Pin class="h-3 w-3" />
              </button>
            {/each}
          </div>
        </div>
      {/if}

      <!-- Vertical Tabs -->
      <div class="mb-1 flex items-center justify-between px-1">
        <span class="font-mono text-2xs uppercase tracking-wider text-sc-fg-muted">
          Tabs ({regularTabs.length})
        </span>
        <button
          type="button"
          title="New Tab"
          onclick={() => void api.openTab({ windowId: snapshot.window_id })}
          class="rounded p-0.5 text-sc-fg-muted transition-colors hover:bg-sc-hover hover:text-sc-fg"
        >
          <Plus class="h-3 w-3" />
        </button>
      </div>

      <div class="min-h-0 flex-1 space-y-0.5 overflow-y-auto">
        {#each regularTabs as tab (tab.id)}
          <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
          <div
            onclick={() => void api.activateTab(snapshot.window_id, tab.id)}
            class={`group flex cursor-pointer items-center gap-1.5 rounded-md px-2 py-1.5 text-xs transition-all duration-150 ${
              tab.id === snapshot.active_tab_id
                ? "sc-tab-active bg-sc-active font-medium text-sc-fg"
                : "text-sc-fg-secondary hover:bg-sc-hover hover:text-sc-fg"
            }`}
          >
            {#if tab.favicon_url}
              <img
                src={tab.favicon_url}
                alt=""
                loading="lazy"
                class="h-3.5 w-3.5 shrink-0 rounded-sm object-contain"
              />
            {:else}
              <Globe class="h-3 w-3 shrink-0" />
            {/if}
            <span class="min-w-0 flex-1 truncate">{tab.title || "New Tab"}</span>
            <button
              type="button"
              title="Open in Split View"
              onclick={(e) => {
                e.stopPropagation();
                void api.toggleSplitView(snapshot.window_id, tab.id);
              }}
              class="hidden rounded p-0.5 text-sc-fg-muted hover:bg-sc-surface hover:text-sc-fg group-hover:inline-flex"
            >
              <Columns2 class="h-3 w-3" />
            </button>
            <button
              type="button"
              title="Close tab"
              onclick={(e) => {
                e.stopPropagation();
                void api.closeTab(snapshot.window_id, tab.id);
              }}
              class="rounded p-0.5 text-sc-fg-muted hover:bg-sc-surface hover:text-sc-fg"
            >
              <X class="h-3 w-3" />
            </button>
          </div>
        {/each}
      </div>
    </div>

    <!-- Sidebar Library & Memory Footer -->
    <div class="border-t border-sc-border bg-sc-surface p-2.5">
      <div class="mb-2 flex items-center justify-between gap-1">
        <button
          type="button"
          title="Bookmarks"
          onclick={() => void api.setSidebarDrawer(snapshot.window_id, "bookmarks")}
          class="flex flex-1 items-center justify-center gap-1 rounded border border-sc-border bg-sc-bg py-1 text-2xs text-sc-fg-secondary transition-colors hover:border-sc-border-strong hover:text-sc-fg"
        >
          <BookmarkIcon class="h-3 w-3" />
        </button>
        <button
          type="button"
          title="History"
          onclick={() => void api.setSidebarDrawer(snapshot.window_id, "history")}
          class="flex flex-1 items-center justify-center gap-1 rounded border border-sc-border bg-sc-bg py-1 text-2xs text-sc-fg-secondary transition-colors hover:border-sc-border-strong hover:text-sc-fg"
        >
          <Clock class="h-3 w-3" />
        </button>
        <button
          type="button"
          title="Downloads"
          onclick={() => void api.setSidebarDrawer(snapshot.window_id, "downloads")}
          class="flex flex-1 items-center justify-center gap-1 rounded border border-sc-border bg-sc-bg py-1 text-2xs text-sc-fg-secondary transition-colors hover:border-sc-border-strong hover:text-sc-fg"
        >
          <Download class="h-3 w-3" />
        </button>
      </div>
      <div class="flex items-center justify-between font-mono text-2xs text-sc-fg-secondary">
        <span>Memory: {formatRam(snapshot.memory.total_memory_bytes)}</span>
        <span>{snapshot.tabs.length} tabs</span>
      </div>
    </div>
  </div>
{/if}
