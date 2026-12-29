<!-- File: apps/beyondcraft/ui/src/pages/NewTabPage.svelte -->
<script lang="ts">
  import { Search } from "@lucide/svelte";
  import SiteLogo from "../components/SiteLogo.svelte";
  import { extractDomain, searchEngineLabel, type BeyondCraftApi } from "../lib/tauri";
  import type { Bookmark, BrowserWindowSnapshot } from "../types/browser";

  interface QuickAccessItem {
    title: string;
    url: string;
    faviconUrl: string | null;
    host: string;
  }

  const DEFAULT_SHORTCUTS: Array<{ title: string; url: string; faviconUrl: string | null }> = [
    { title: "Google", url: "https://www.google.com", faviconUrl: null },
    { title: "GitHub", url: "https://github.com", faviconUrl: null },
    { title: "YouTube", url: "https://www.youtube.com", faviconUrl: null },
    { title: "Rust Docs", url: "https://doc.rust-lang.org", faviconUrl: null },
  ];

  export interface Props {
    snapshot: BrowserWindowSnapshot;
    bookmarks: Bookmark[];
    api: BeyondCraftApi;
  }

  let { snapshot, bookmarks, api }: Props = $props();

  let query = $state("");
  let searchEl = $state<HTMLInputElement | null>(null);

  $effect(() => {
    window.setTimeout(() => searchEl?.focus(), 0);
  });

  let speedDial = $derived.by<QuickAccessItem[]>(() => {
    const saved = bookmarks
      .filter((b) => !b.is_folder && b.url)
      .slice(0, 8)
      .map((b) => ({
        title: b.title,
        url: b.url ?? "",
        faviconUrl: b.favicon_url ?? null,
      }));
    const raw = saved.length > 0 ? saved : DEFAULT_SHORTCUTS;
    return raw.map((item) => ({
      ...item,
      host: extractDomain(item.url),
    }));
  });

  let engineName = $derived(searchEngineLabel(snapshot.default_search_engine));

  function navigate(input: string): void {
    void api.navigateOmnibox({
      windowId: snapshot.window_id,
      tabId: snapshot.active_tab_id ?? undefined,
      input,
    });
  }
</script>

<div class="flex h-screen w-full flex-col overflow-y-auto bg-sc-bg px-6 py-8 text-sc-fg">
  <div class="mx-auto my-auto w-full max-w-2xl space-y-6">
    <!-- Minimal Production Header -->
    <div class="flex items-baseline justify-between gap-4">
      <h1 class="text-base font-semibold tracking-tight text-sc-fg">BeyondCraft</h1>
      <span class="font-mono text-2xs uppercase tracking-wider text-sc-fg-muted">
        {snapshot.is_incognito ? "Incognito" : engineName}
      </span>
    </div>

    <!-- Flat Focused Search Bar -->
    <form
      onsubmit={(e) => {
        e.preventDefault();
        if (query.trim()) {
          navigate(query);
        }
      }}
      class="flex h-11 items-center gap-2.5 rounded-md border border-sc-border-strong bg-sc-surface px-3.5 focus-within:border-sc-fg"
    >
      <Search class="h-4 w-4 shrink-0 text-sc-fg-muted" />
      <input
        bind:this={searchEl}
        type="text"
        spellcheck={false}
        autocomplete="off"
        bind:value={query}
        placeholder={`Search ${engineName} or enter URL (!yt, !gh, !ddg)`}
        class="w-full bg-transparent text-sm text-sc-fg placeholder:text-sc-fg-muted focus:outline-none"
      />
    </form>

    <!-- Compact Quick Access with Zero-Cost Inline Vector Logos -->
    <div class="grid grid-cols-2 gap-2 sm:grid-cols-4">
      {#each speedDial as item (item.url)}
        <button
          type="button"
          onclick={() => navigate(item.url)}
          class="flex items-center gap-2.5 rounded-md border border-sc-border bg-sc-surface px-3 py-2 text-left hover:border-sc-border-strong hover:bg-sc-hover"
        >
          <span class="flex h-7 w-7 shrink-0 items-center justify-center rounded border border-sc-border bg-sc-bg">
            <SiteLogo url={item.url} title={item.title} faviconUrl={item.faviconUrl} size={16} />
          </span>
          <div class="min-w-0">
            <div class="truncate text-xs font-medium text-sc-fg">{item.title}</div>
            <div class="truncate font-mono text-2xs text-sc-fg-muted">
              {item.host || item.url}
            </div>
          </div>
        </button>
      {/each}
    </div>

    <!-- Minimal Text Links -->
    <div class="flex flex-wrap items-center justify-center gap-5 pt-1 font-mono text-2xs text-sc-fg-muted">
      <button type="button" onclick={() => navigate("beyondcraft://bookmarks")} class="hover:text-sc-fg">
        Bookmarks
      </button>
      <button type="button" onclick={() => navigate("beyondcraft://history")} class="hover:text-sc-fg">
        History
      </button>
      <button type="button" onclick={() => navigate("beyondcraft://downloads")} class="hover:text-sc-fg">
        Downloads
      </button>
      <button type="button" onclick={() => navigate("beyondcraft://extensions")} class="hover:text-sc-fg">
        Extensions
      </button>
      <button type="button" onclick={() => navigate("beyondcraft://performance")} class="hover:text-sc-fg">
        Task Manager
      </button>
      <button type="button" onclick={() => navigate("beyondcraft://settings")} class="hover:text-sc-fg">
        Settings
      </button>
    </div>
  </div>
</div>
