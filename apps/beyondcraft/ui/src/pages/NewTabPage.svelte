<!-- File: apps/beyondcraft/ui/src/pages/NewTabPage.svelte -->
<script lang="ts">
  import {
    Bookmark as BookmarkIcon,
    Clock,
    Cpu,
    Download,
    Layers,
    Puzzle,
    Search,
    Settings,
    Shield,
  } from "@lucide/svelte";
  import { Card, Kbd } from "@stancraft/ui";
  import SiteLogo from "../components/SiteLogo.svelte";
  import { extractDomain, formatRam, searchEngineLabel, type BeyondCraftApi } from "../lib/tauri";
  import type { Bookmark, BrowserWindowSnapshot } from "../types/browser";
  import beyondcraftIcon from "../assets/beyondcraft-icon.png";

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

  function formatClock(now: Date): { time: string; date: string } {
    const time = now.toLocaleTimeString([], { hour: "2-digit", minute: "2-digit", hour12: false });
    const date = now.toLocaleDateString([], { weekday: "short", month: "short", day: "numeric" });
    return { time, date };
  }

  export interface Props {
    snapshot: BrowserWindowSnapshot;
    bookmarks: Bookmark[];
    api: BeyondCraftApi;
  }

  let { snapshot, bookmarks, api }: Props = $props();

  let query = $state("");
  let clock = $state(formatClock(new Date()));
  let searchEl = $state<HTMLInputElement | null>(null);
  let glowLayerEl = $state<HTMLDivElement | null>(null);
  let bloomLayerEl = $state<HTMLDivElement | null>(null);

  let rafPending = false;
  let lastPointerX = -999;
  let lastPointerY = -999;

  function handlePointerMove(e: PointerEvent): void {
    lastPointerX = e.clientX;
    lastPointerY = e.clientY;
    if (rafPending) {
      return;
    }
    rafPending = true;
    window.requestAnimationFrame(() => {
      rafPending = false;
      const xPx = `${Math.round(lastPointerX)}px`;
      const yPx = `${Math.round(lastPointerY)}px`;
      if (glowLayerEl) {
        glowLayerEl.style.setProperty("--dot-x", xPx);
        glowLayerEl.style.setProperty("--dot-y", yPx);
        glowLayerEl.style.opacity = "1";
      }
      if (bloomLayerEl) {
        bloomLayerEl.style.setProperty("--dot-x", xPx);
        bloomLayerEl.style.setProperty("--dot-y", yPx);
        bloomLayerEl.style.opacity = "1";
      }
    });
  }

  function handlePointerLeave(): void {
    if (glowLayerEl) {
      glowLayerEl.style.opacity = "0";
    }
    if (bloomLayerEl) {
      bloomLayerEl.style.opacity = "0";
    }
  }

  $effect(() => {
    window.setTimeout(() => searchEl?.focus(), 0);
    const id = window.setInterval(() => {
      clock = formatClock(new Date());
    }, 30000);
    return () => window.clearInterval(id);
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

<!-- svelte-ignore a11y_no_static_element_interactions -->
<div
  onpointermove={handlePointerMove}
  onpointerleave={handlePointerLeave}
  class="sc-dot-grid relative flex h-screen w-full flex-col overflow-y-auto bg-sc-bg px-6 py-6 text-sc-fg sm:py-8"
>
  <!-- GPU-composited cursor-illuminated dot matrix spotlight (zero reflow, zero Svelte re-renders on pointermove) -->
  <div
    bind:this={bloomLayerEl}
    aria-hidden="true"
    data-testid="dot-grid-bloom"
    class="sc-dot-grid-bloom pointer-events-none fixed inset-0 z-0 opacity-0"
  ></div>
  <div
    bind:this={glowLayerEl}
    aria-hidden="true"
    data-testid="dot-grid-glow"
    class="sc-dot-grid-glow pointer-events-none fixed inset-0 z-0 opacity-0"
  ></div>

  <div class="relative z-10 mx-auto my-auto w-full max-w-2xl space-y-6 sm:space-y-7">
    <!-- Header: Brand + Live Clock -->
    <div class="flex items-center justify-between gap-4">
      <div class="flex items-center gap-3.5">
        <img
          src={beyondcraftIcon}
          alt="BeyondCraft"
          class="h-12 w-12 rounded-xl border border-sc-border-strong shadow-lg"
        />
        <div>
          <h1 class="text-lg font-semibold tracking-tight text-sc-fg">BeyondCraft</h1>
          <p class="mt-0.5 font-mono text-2xs uppercase tracking-widest text-sc-fg-muted">
            {snapshot.is_incognito
              ? "Incognito · Private Session"
              : `Profile: ${snapshot.profile_slug} · Search: ${engineName}`}
          </p>
        </div>
      </div>
      <div class="text-right font-mono">
        <div class="text-2xl font-semibold tracking-tight text-sc-fg">{clock.time}</div>
        <div class="text-2xs uppercase tracking-wider text-sc-fg-muted">{clock.date}</div>
      </div>
    </div>

    <!-- Elevated Omnibox Search -->
    <form
      onsubmit={(e) => {
        e.preventDefault();
        if (query.trim()) {
          navigate(query);
        }
      }}
      class="flex h-12 items-center gap-2.5 rounded-lg border border-sc-border-strong bg-sc-surface/95 px-4 shadow-md transition-all duration-150 focus-within:border-sc-fg focus-within:ring-2 focus-within:ring-sc-fg/15"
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
      <div class="hidden shrink-0 items-center gap-1 sm:flex">
        <Kbd>Ctrl+K</Kbd>
      </div>
    </form>

    <!-- Clean Live Telemetry Strip -->
    <div class="grid grid-cols-3 gap-3 font-mono">
      <Card class="bg-sc-surface/95 p-3.5 hover:border-sc-border-strong">
        <div class="flex items-center gap-1.5 text-2xs text-sc-fg-muted">
          <Shield class="h-3.5 w-3.5 text-sc-ok" />
          <span>Ads &amp; Trackers Blocked</span>
        </div>
        <div class="mt-1.5 text-base font-semibold text-sc-fg">
          {snapshot.shield.total_blocked}
        </div>
      </Card>

      <Card class="bg-sc-surface/95 p-3.5 hover:border-sc-border-strong">
        <div class="flex items-center gap-1.5 text-2xs text-sc-fg-muted">
          <Cpu class="h-3.5 w-3.5 text-sc-fg" />
          <span>Live Memory</span>
        </div>
        <div class="mt-1.5 text-base font-semibold text-sc-fg">
          {formatRam(snapshot.memory.total_memory_bytes)}
        </div>
      </Card>

      <Card class="bg-sc-surface/95 p-3.5 hover:border-sc-border-strong">
        <div class="flex items-center gap-1.5 text-2xs text-sc-fg-muted">
          <Layers class="h-3.5 w-3.5 text-sc-fg" />
          <span>Open Tabs</span>
        </div>
        <div class="mt-1.5 text-base font-semibold text-sc-fg">{snapshot.tabs.length}</div>
      </Card>
    </div>

    <!-- Quick Access Speed Dial with Authentic Site Logos -->
    <div>
      <div class="mb-2 flex items-center justify-between font-mono text-2xs uppercase tracking-wider text-sc-fg-muted">
        <span>Quick Access</span>
        <span>!yt · !gh · !w · !ddg</span>
      </div>
      <div class="grid grid-cols-2 gap-2.5 sm:grid-cols-4">
        {#each speedDial as item (item.url)}
          <button
            type="button"
            onclick={() => navigate(item.url)}
            class="sc-card-lift group flex items-center gap-2.5 rounded-lg border border-sc-border bg-sc-surface/95 px-3 py-2.5 text-left hover:border-sc-border-strong hover:bg-sc-hover"
          >
            <span class="flex h-8 w-8 shrink-0 items-center justify-center rounded-md border border-sc-border-strong bg-sc-bg">
              <SiteLogo url={item.url} title={item.title} faviconUrl={item.faviconUrl} size={18} />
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
    </div>

    <!-- Quick Footer Navigation -->
    <div class="flex flex-wrap items-center justify-center gap-4 pt-1 font-mono text-2xs text-sc-fg-muted">
      <button
        type="button"
        onclick={() => navigate("beyondcraft://bookmarks")}
        class="inline-flex items-center gap-1.5 transition-colors hover:text-sc-fg"
      >
        <BookmarkIcon class="h-3 w-3" /> Bookmarks
      </button>
      <button
        type="button"
        onclick={() => navigate("beyondcraft://history")}
        class="inline-flex items-center gap-1.5 transition-colors hover:text-sc-fg"
      >
        <Clock class="h-3 w-3" /> History
      </button>
      <button
        type="button"
        onclick={() => navigate("beyondcraft://downloads")}
        class="inline-flex items-center gap-1.5 transition-colors hover:text-sc-fg"
      >
        <Download class="h-3 w-3" /> Downloads
      </button>
      <button
        type="button"
        onclick={() => navigate("beyondcraft://extensions")}
        class="inline-flex items-center gap-1.5 transition-colors hover:text-sc-fg"
      >
        <Puzzle class="h-3 w-3" /> Extensions
      </button>
      <button
        type="button"
        onclick={() => navigate("beyondcraft://performance")}
        class="inline-flex items-center gap-1.5 transition-colors hover:text-sc-fg"
      >
        <Cpu class="h-3 w-3" /> Task Manager
      </button>
      <button
        type="button"
        onclick={() => navigate("beyondcraft://settings")}
        class="inline-flex items-center gap-1.5 transition-colors hover:text-sc-fg"
      >
        <Settings class="h-3 w-3" /> Settings
      </button>
    </div>
  </div>
</div>
