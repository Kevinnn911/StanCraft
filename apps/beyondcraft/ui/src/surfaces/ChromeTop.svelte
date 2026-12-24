<!-- File: apps/beyondcraft/ui/src/surfaces/ChromeTop.svelte -->
<script lang="ts">
  import { untrack } from "svelte";
  import {
    ArrowLeft,
    ArrowRight,
    BookOpen,
    Columns2,
    Cpu,
    Globe,
    Lock,
    Maximize2,
    Minus,
    PanelLeft,
    Pin,
    Plus,
    Puzzle,
    RotateCw,
    Search,
    Settings,
    Shield,
    ShieldOff,
    Square,
    Star,
    User,
    Volume2,
    VolumeX,
    X,
  } from "@lucide/svelte";
  import { Badge, Kbd } from "@stancraft/ui";
  import { extractDomain, formatRam, searchEngineLabel, type BeyondCraftApi } from "../lib/tauri";
  import type {
    Bookmark,
    BrowserWindowSnapshot,
    LayoutMode,
    OmniboxSuggestion,
  } from "../types/browser";
  import beyondcraftIcon from "../assets/beyondcraft-icon.png";

  export interface Props {
    snapshot: BrowserWindowSnapshot;
    bookmarks: Bookmark[];
    api: BeyondCraftApi;
  }

  let { snapshot, bookmarks, api }: Props = $props();

  let activeTab = $derived(
    snapshot.tabs.find((t) => t.id === snapshot.active_tab_id) ?? null,
  );
  let workspaceTabViews = $derived(
    snapshot.tabs
      .filter((t) => t.workspace_id === snapshot.active_workspace_id)
      .map((tab) => ({
        tab,
        isActive: tab.id === snapshot.active_tab_id,
        isSplit: tab.id === snapshot.split_tab_id,
        showFavicon: Boolean(tab.favicon_url && !failedFavicons[tab.favicon_url]),
      })),
  );
  let toolbarBookmarks = $derived(
    bookmarks.filter((b) => !b.is_folder && b.on_toolbar && b.url).slice(0, 12),
  );

  let omniboxText = $state("");
  let editing = $state(false);
  let dropdownOpen = $state(false);
  let suggestions = $state<OmniboxSuggestion[]>([]);
  let activeSuggestionIdx = $state(-1);
  let inputEl = $state<HTMLInputElement | null>(null);
  let failedFavicons = $state<Record<string, boolean>>({});
  let lastSyncedTabKey = "";
  let prevSnapshotOverlay = "none";
  let suggestReqGen = 0;

  // Sync URL into omnibox ONLY when active tab identity or URL genuinely changes and user is not editing
  $effect(() => {
    const tabId = activeTab?.id ?? "";
    const url = activeTab?.url ?? "";
    const nextKey = `${tabId}|${url}`;
    if (!editing && nextKey !== lastSyncedTabKey) {
      lastSyncedTabKey = nextKey;
      omniboxText = url === "beyondcraft://newtab" ? "" : url;
    }
  });

  // Debounced inline omnibox suggestions (zero focus loss, zero keystroke spam)
  $effect(() => {
    const winId = snapshot.window_id;
    const isOpen = dropdownOpen;
    const q = omniboxText.trim();
    if (!isOpen || !q) {
      suggestions = [];
      activeSuggestionIdx = -1;
      return;
    }
    const gen = ++suggestReqGen;
    const delayMs = q.length < 2 ? 0 : 160;
    const timer = window.setTimeout(() => {
      void api
        .getOmniboxSuggestions(winId, q)
        .then((res) => {
          if (gen === suggestReqGen) {
            suggestions = res;
            activeSuggestionIdx = -1;
          }
        })
        .catch(() => {});
    }, delayMs);
    return () => window.clearTimeout(timer);
  });

  $effect(() => {
    const winId = snapshot.window_id;
    let active = true;
    let unlisten: (() => void) | null = null;
    void api
      .onFocusOmnibox((targetWinId) => {
        if (!active || (targetWinId && targetWinId !== winId)) {
          return;
        }
        editing = true;
        window.setTimeout(() => {
          inputEl?.focus();
          inputEl?.select();
        }, 0);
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

  // Close inline dropdown ONLY when Rust transitions away from "omnibox" (e.g., tab switch or Cmd+K)
  $effect(() => {
    const ov = snapshot.overlay;
    if (prevSnapshotOverlay === "omnibox" && ov !== "omnibox" && untrack(() => dropdownOpen)) {
      dropdownOpen = false;
      suggestions = [];
      activeSuggestionIdx = -1;
    }
    prevSnapshotOverlay = ov;
  });

  let isBookmarked = $derived(
    Boolean(activeTab?.url && bookmarks.some((b) => !b.is_folder && b.url === activeTab.url)),
  );
  let isHttps = $derived(Boolean(activeTab?.url.startsWith("https://")));
  let engineName = $derived(searchEngineLabel(snapshot.default_search_engine));
  let showInlineDropdown = $derived(
    (dropdownOpen || snapshot.overlay === "omnibox") && omniboxText.trim().length > 0,
  );
  let nextLayoutMode = $derived<LayoutMode>(
    snapshot.layout_mode === "horizontal"
      ? "vertical"
      : snapshot.layout_mode === "vertical"
        ? "zen"
        : "horizontal",
  );
  let layoutTooltip = $derived(
    snapshot.layout_mode === "horizontal"
      ? "Switch to Vertical Sidebar Tabs"
      : snapshot.layout_mode === "vertical"
        ? "Switch to Zen Compact Mode"
        : "Switch to Classic Horizontal Tabs",
  );

  function closeInlineDropdown(restoreUrl: boolean): void {
    const wasOpen = dropdownOpen || snapshot.overlay === "omnibox";
    dropdownOpen = false;
    suggestions = [];
    activeSuggestionIdx = -1;
    editing = false;
    if (restoreUrl) {
      const url = activeTab?.url ?? "";
      omniboxText = url === "beyondcraft://newtab" ? "" : url;
      lastSyncedTabKey = `${activeTab?.id ?? ""}|${url}`;
    }
    if (wasOpen) {
      void api.setOverlay(snapshot.window_id, "none", "");
    }
  }

  function submitNavigation(targetInput: string): void {
    const trimmed = targetInput.trim();
    if (!trimmed) {
      return;
    }
    dropdownOpen = false;
    suggestions = [];
    activeSuggestionIdx = -1;
    editing = false;
    // Preserve typed text until navigation updates activeTab.url (prevents blank flash)
    omniboxText = trimmed;
    lastSyncedTabKey = `${activeTab?.id ?? ""}|${activeTab?.url ?? ""}`;
    inputEl?.blur();
    void api.navigateOmnibox({
      windowId: snapshot.window_id,
      tabId: activeTab?.id,
      input: trimmed,
    });
  }

  function handleNavigateSubmit(e: SubmitEvent): void {
    e.preventDefault();
    const chosen = activeSuggestionIdx >= 0 ? suggestions[activeSuggestionIdx] : undefined;
    submitNavigation(chosen ? chosen.url : omniboxText);
  }

  function handleToggleBookmark(): void {
    if (!activeTab || activeTab.url.startsWith("beyondcraft://")) {
      return;
    }
    const existing = bookmarks.find((b) => !b.is_folder && b.url === activeTab.url);
    if (existing) {
      void api.deleteBookmark(snapshot.window_id, existing.id);
    } else {
      void api.addBookmark({
        window_id: snapshot.window_id,
        title: activeTab.title || extractDomain(activeTab.url) || activeTab.url,
        url: activeTab.url,
        is_folder: false,
        on_toolbar: true,
      });
    }
  }
</script>

{#snippet windowControls()}
  <div class="flex shrink-0 items-center gap-0.5 pl-1">
    <button
      type="button"
      aria-label="Minimize window"
      onclick={() => void api.windowMinimize(snapshot.window_id)}
      class="flex h-7 w-8 items-center justify-center rounded text-sc-fg-secondary transition-colors hover:bg-sc-hover hover:text-sc-fg"
    >
      <Minus class="h-3.5 w-3.5" />
    </button>
    <button
      type="button"
      aria-label="Maximize window"
      onclick={() => void api.windowToggleMaximize(snapshot.window_id)}
      class="flex h-7 w-8 items-center justify-center rounded text-sc-fg-secondary transition-colors hover:bg-sc-hover hover:text-sc-fg"
    >
      <Square class="h-3 w-3" />
    </button>
    <button
      type="button"
      aria-label="Close window"
      onclick={() => void api.windowClose(snapshot.window_id)}
      class="flex h-7 w-8 items-center justify-center rounded text-sc-fg-secondary transition-colors hover:bg-sc-hover hover:text-sc-err"
    >
      <X class="h-3.5 w-3.5" />
    </button>
  </div>
{/snippet}

<div class="flex h-full flex-col justify-start border-b border-sc-border bg-sc-bg text-sc-fg select-none">
  <!-- Row 1: Horizontal Tab Strip (Classic Chrome Default) -->
  {#if snapshot.layout_mode === "horizontal"}
    <!-- svelte-ignore a11y_no_static_element_interactions -->
    <div
      onmousedown={(e) => {
        if (e.target === e.currentTarget) {
          void api.windowStartDragging(snapshot.window_id);
        }
      }}
      class="flex h-9 shrink-0 items-center gap-1 border-b border-sc-border bg-sc-bg px-2"
    >
      <div class="mr-1 flex shrink-0 items-center gap-1.5">
        <img
          src={beyondcraftIcon}
          alt="BeyondCraft"
          class="h-5 w-5 shrink-0 rounded object-contain"
        />
        {#if snapshot.is_incognito}
          <span class="rounded border border-sc-border-strong bg-sc-surface px-1.5 py-0.5 font-mono text-2xs text-sc-fg">
            INCOGNITO
          </span>
        {/if}
      </div>

      <div class="sc-no-scrollbar flex min-w-0 flex-1 items-center gap-1 overflow-x-auto">
        {#each workspaceTabViews as { tab, isActive, isSplit, showFavicon } (tab.id)}
          <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
          <div
            onclick={() => void api.activateTab(snapshot.window_id, tab.id)}
            onauxclick={(e) => {
              if (e.button === 1) {
                e.preventDefault();
                void api.closeTab(snapshot.window_id, tab.id);
              }
            }}
            class={`group relative flex h-7 max-w-[215px] shrink-0 cursor-pointer items-center gap-1.5 rounded-md border px-2 text-xs transition-all duration-150 ${
              tab.is_pinned ? "w-9 justify-center px-0" : "min-w-[112px]"
            } ${
              isActive
                ? "sc-tab-active border-sc-border-strong bg-sc-surface font-medium text-sc-fg"
                : isSplit
                  ? "border-sc-border-strong/60 bg-sc-hover text-sc-fg"
                  : "border-transparent bg-transparent text-sc-fg-secondary hover:bg-sc-hover/80 hover:text-sc-fg"
            }`}
          >
            {#if isActive}
              <span class="pointer-events-none absolute inset-x-2 top-0 h-[1.5px] rounded-full bg-sc-fg/90"></span>
            {/if}
            {#if tab.is_pinned}
              <Pin class="h-3 w-3 shrink-0" />
            {:else if showFavicon && tab.favicon_url}
              <img
                src={tab.favicon_url}
                alt=""
                loading="lazy"
                onerror={() => {
                  if (tab.favicon_url) {
                    failedFavicons = { ...failedFavicons, [tab.favicon_url]: true };
                  }
                }}
                class={`h-3.5 w-3.5 shrink-0 rounded-sm object-contain ${tab.is_loading ? "opacity-60" : ""}`}
              />
            {:else}
              <Globe class={`h-3 w-3 shrink-0 ${tab.is_loading ? "animate-pulse" : ""}`} />
            {/if}
            {#if !tab.is_pinned}
              <span class="min-w-0 flex-1 truncate">{tab.title || "New Tab"}</span>
            {/if}
            {#if tab.is_audible}
              <button
                type="button"
                title={tab.is_muted ? "Unmute tab" : "Mute tab"}
                onclick={(e) => {
                  e.stopPropagation();
                  void api.tabToggleMute(snapshot.window_id, tab.id);
                }}
                class="rounded p-0.5 hover:bg-sc-active"
              >
                {#if tab.is_muted}
                  <VolumeX class="h-3 w-3 text-sc-fg-muted" />
                {:else}
                  <Volume2 class="h-3 w-3 text-sc-fg" />
                {/if}
              </button>
            {/if}
            {#if !tab.is_pinned}
              <button
                type="button"
                aria-label={`Close ${tab.title}`}
                onclick={(e) => {
                  e.stopPropagation();
                  void api.closeTab(snapshot.window_id, tab.id);
                }}
                class="rounded p-0.5 text-sc-fg-muted transition-colors hover:bg-sc-active hover:text-sc-fg"
              >
                <X class="h-3 w-3" />
              </button>
            {/if}
          </div>
        {/each}

        <button
          type="button"
          title="New Tab (Ctrl+T)"
          onclick={() => void api.openTab({ windowId: snapshot.window_id })}
          class="flex h-7 w-7 shrink-0 items-center justify-center rounded-md text-sc-fg-secondary transition-colors hover:bg-sc-hover hover:text-sc-fg"
        >
          <Plus class="h-3.5 w-3.5" />
        </button>
      </div>

      {@render windowControls()}
    </div>
  {/if}

  <!-- Row 2: Navigation Bar + Smart Omnibox + Controls -->
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <div
    onmousedown={(e) => {
      if (e.target === e.currentTarget && snapshot.layout_mode !== "horizontal") {
        void api.windowStartDragging(snapshot.window_id);
      }
    }}
    class="relative flex h-10 shrink-0 items-center gap-1.5 bg-sc-surface px-2"
  >
    {#if activeTab?.is_loading}
      <div class="pointer-events-none absolute inset-x-0 bottom-0 h-[2px] overflow-hidden bg-sc-border/40">
        <div class="sc-loading-bar h-full w-1/3 bg-sc-fg/85"></div>
      </div>
    {/if}
    <div class="flex shrink-0 items-center gap-0.5">
      <button
        type="button"
        title={layoutTooltip}
        onclick={() => void api.setLayoutMode(snapshot.window_id, nextLayoutMode)}
        class="flex h-7 w-7 items-center justify-center rounded text-sc-fg-secondary transition-colors hover:bg-sc-hover hover:text-sc-fg"
      >
        {#if snapshot.layout_mode === "zen"}
          <Maximize2 class="h-3.5 w-3.5" />
        {:else}
          <PanelLeft class="h-3.5 w-3.5" />
        {/if}
      </button>
      <button
        type="button"
        title="Back (Alt+Left)"
        disabled={!activeTab?.can_go_back}
        onclick={() => activeTab && void api.tabGoBack(activeTab.id)}
        class="flex h-7 w-7 items-center justify-center rounded text-sc-fg-secondary transition-colors hover:bg-sc-hover hover:text-sc-fg disabled:opacity-30"
      >
        <ArrowLeft class="h-3.5 w-3.5" />
      </button>
      <button
        type="button"
        title="Forward (Alt+Right)"
        disabled={!activeTab?.can_go_forward}
        onclick={() => activeTab && void api.tabGoForward(activeTab.id)}
        class="flex h-7 w-7 items-center justify-center rounded text-sc-fg-secondary transition-colors hover:bg-sc-hover hover:text-sc-fg disabled:opacity-30"
      >
        <ArrowRight class="h-3.5 w-3.5" />
      </button>
      <button
        type="button"
        title="Reload (Ctrl+R)"
        onclick={() => activeTab && void api.tabReload(activeTab.id)}
        class="flex h-7 w-7 items-center justify-center rounded text-sc-fg-secondary transition-colors hover:bg-sc-hover hover:text-sc-fg"
      >
        <RotateCw class={`h-3.5 w-3.5 ${activeTab?.is_loading ? "animate-spin" : ""}`} />
      </button>
    </div>

    <form onsubmit={handleNavigateSubmit} class="relative flex min-w-0 flex-1 items-center">
      <div class="flex h-7 w-full items-center gap-1.5 rounded-md border border-sc-border bg-sc-bg px-2.5 transition-all duration-150 focus-within:border-sc-border-strong focus-within:ring-2 focus-within:ring-sc-fg/15">
        {#if isHttps && !editing}
          <Lock class="h-3 w-3 shrink-0 text-sc-ok" />
        {:else}
          <Search class="h-3 w-3 shrink-0 text-sc-fg-muted" />
        {/if}
        <input
          bind:this={inputEl}
          type="text"
          aria-label="Address bar"
          value={omniboxText}
          placeholder={`Search ${engineName} or enter URL (!yt, !gh, !ddg)`}
          onfocus={(e) => {
            editing = true;
            e.currentTarget.select();
          }}
          onblur={() => {
            if (dropdownOpen || snapshot.overlay === "omnibox") {
              closeInlineDropdown(true);
            } else {
              editing = false;
            }
          }}
          onkeydown={(e) => {
            if (e.key === "Escape") {
              e.preventDefault();
              closeInlineDropdown(true);
              e.currentTarget.blur();
            } else if (e.key === "ArrowDown" && suggestions.length > 0) {
              e.preventDefault();
              activeSuggestionIdx = (activeSuggestionIdx + 1) % suggestions.length;
            } else if (e.key === "ArrowUp" && suggestions.length > 0) {
              e.preventDefault();
              activeSuggestionIdx =
                activeSuggestionIdx <= 0 ? suggestions.length - 1 : activeSuggestionIdx - 1;
            }
          }}
          oninput={(e) => {
            const val = e.currentTarget.value;
            editing = true;
            omniboxText = val;
            if (val.trim().length > 0) {
              if (!dropdownOpen) {
                dropdownOpen = true;
                void api.setOverlay(snapshot.window_id, "omnibox", val);
              }
            } else if (dropdownOpen || snapshot.overlay === "omnibox") {
              dropdownOpen = false;
              suggestions = [];
              activeSuggestionIdx = -1;
              void api.setOverlay(snapshot.window_id, "none", "");
            }
          }}
          class="min-w-0 flex-1 bg-transparent font-mono text-xs text-sc-fg placeholder:font-sans placeholder:text-sc-fg-muted focus:outline-none"
        />
        <button
          type="button"
          title={isBookmarked ? "Remove bookmark" : "Bookmark this page (Ctrl+D)"}
          onclick={handleToggleBookmark}
          class="rounded p-0.5 text-sc-fg-muted transition-colors hover:text-sc-fg"
        >
          <Star class={`h-3.5 w-3.5 ${isBookmarked ? "fill-current text-sc-fg" : ""}`} />
        </button>
      </div>
    </form>

    <div class="flex shrink-0 items-center gap-1">
      <button
        type="button"
        title="Beyonder Shield (Ad & Tracker Blocker)"
        onclick={() =>
          void api.setOverlay(
            snapshot.window_id,
            snapshot.overlay === "shield" ? "none" : "shield",
          )}
        class="flex h-7 items-center gap-1 rounded border border-sc-border bg-sc-bg px-2 font-mono text-2xs text-sc-fg-secondary transition-colors hover:border-sc-border-strong hover:text-sc-fg"
      >
        {#if snapshot.shield.enabled}
          <Shield class="h-3 w-3 text-sc-ok" />
        {:else}
          <ShieldOff class="h-3 w-3 text-sc-fg-muted" />
        {/if}
        <span>{activeTab?.blocked_count ?? 0}</span>
      </button>

      <button
        type="button"
        title="MV3 Extensions & Userscripts"
        onclick={() =>
          void api.setOverlay(
            snapshot.window_id,
            snapshot.overlay === "extensions" ? "none" : "extensions",
          )}
        class="flex h-7 w-7 items-center justify-center rounded text-sc-fg-secondary transition-colors hover:bg-sc-hover hover:text-sc-fg"
      >
        <Puzzle class="h-3.5 w-3.5" />
      </button>

      <button
        type="button"
        title="Toggle Split View"
        onclick={() => void api.toggleSplitView(snapshot.window_id)}
        class={`flex h-7 w-7 items-center justify-center rounded transition-colors ${
          snapshot.split_tab_id
            ? "bg-sc-active text-sc-fg"
            : "text-sc-fg-secondary hover:bg-sc-hover hover:text-sc-fg"
        }`}
      >
        <Columns2 class="h-3.5 w-3.5" />
      </button>

      <button
        type="button"
        title="Toggle Library Drawer (Bookmarks / History / Downloads)"
        onclick={() =>
          void api.setSidebarDrawer(
            snapshot.window_id,
            snapshot.drawer === "none" ? "bookmarks" : "none",
          )}
        class={`flex h-7 w-7 items-center justify-center rounded transition-colors ${
          snapshot.drawer !== "none"
            ? "bg-sc-active text-sc-fg"
            : "text-sc-fg-secondary hover:bg-sc-hover hover:text-sc-fg"
        }`}
      >
        <BookOpen class="h-3.5 w-3.5" />
      </button>

      <button
        type="button"
        title="Task Manager & Live Memory"
        onclick={() =>
          void api.setOverlay(
            snapshot.window_id,
            snapshot.overlay === "performance" ? "none" : "performance",
          )}
        class="flex h-7 items-center gap-1.5 rounded-md border border-sc-border bg-sc-bg px-2 font-mono text-2xs text-sc-fg-secondary transition-colors hover:border-sc-border-strong hover:text-sc-fg"
      >
        <span class="h-1.5 w-1.5 shrink-0 rounded-full bg-sc-ok"></span>
        <Cpu class="h-3 w-3 shrink-0" />
        <span>{formatRam(snapshot.memory.total_memory_bytes)}</span>
      </button>

      <button
        type="button"
        title="Profiles & Incognito"
        onclick={() =>
          void api.setOverlay(
            snapshot.window_id,
            snapshot.overlay === "profiles" ? "none" : "profiles",
          )}
        class="flex h-7 items-center gap-1 rounded px-2 text-2xs text-sc-fg-secondary transition-colors hover:bg-sc-hover hover:text-sc-fg"
      >
        <User class="h-3.5 w-3.5" />
        <span class="hidden font-mono sm:inline">{snapshot.profile_slug}</span>
      </button>

      <button
        type="button"
        title="Settings (beyondcraft://settings)"
        onclick={() =>
          void api.openTab({
            windowId: snapshot.window_id,
            url: "beyondcraft://settings",
          })}
        class="flex h-7 w-7 items-center justify-center rounded text-sc-fg-secondary transition-colors hover:bg-sc-hover hover:text-sc-fg"
      >
        <Settings class="h-3.5 w-3.5" />
      </button>
    </div>

    {#if snapshot.layout_mode !== "horizontal"}
      {@render windowControls()}
    {/if}
  </div>

  <!-- Row 3: Bookmarks Bar -->
  {#if snapshot.show_bookmarks_bar && snapshot.layout_mode !== "zen"}
    <div class="flex h-7 shrink-0 items-center justify-between border-t border-sc-border bg-sc-bg px-2.5 text-2xs">
      <div class="sc-no-scrollbar flex min-w-0 items-center gap-1 overflow-x-auto">
        {#if snapshot.notice}
          <div class="flex items-center gap-2 rounded border border-sc-border-strong bg-sc-surface px-2 py-0.5 font-mono text-2xs text-sc-fg">
            <span class="truncate">{snapshot.notice}</span>
            <button
              type="button"
              onclick={() => void api.reopenClosedTab(snapshot.window_id)}
              class="shrink-0 underline hover:text-sc-ok"
            >
              Undo
            </button>
            <button
              type="button"
              aria-label="Dismiss notice"
              onclick={() => void api.dismissWindowNotice(snapshot.window_id)}
              class="shrink-0 text-sc-fg-muted hover:text-sc-fg"
            >
              <X class="h-2.5 w-2.5" />
            </button>
          </div>
        {:else if toolbarBookmarks.length === 0}
          <span class="text-sc-fg-muted">
            Star a site or import Chrome bookmarks in Settings
          </span>
        {:else}
          {#each toolbarBookmarks as bm (bm.id)}
            <button
              type="button"
              onclick={() =>
                bm.url &&
                void api.navigateOmnibox({
                  windowId: snapshot.window_id,
                  tabId: activeTab?.id,
                  input: bm.url,
                })}
              class="max-w-[140px] truncate rounded px-2 py-0.5 text-sc-fg-secondary transition-colors hover:bg-sc-hover hover:text-sc-fg"
            >
              {bm.title}
            </button>
          {/each}
        {/if}
      </div>
      <div class="flex shrink-0 items-center gap-1 pl-2 font-mono text-2xs text-sc-fg-muted">
        <button
          type="button"
          onclick={() =>
            void api.openTab({
              windowId: snapshot.window_id,
              url: "beyondcraft://bookmarks",
            })}
          class="rounded px-1.5 py-0.5 transition-colors hover:bg-sc-hover hover:text-sc-fg"
        >
          Bookmarks
        </button>
        <button
          type="button"
          onclick={() =>
            void api.openTab({
              windowId: snapshot.window_id,
              url: "beyondcraft://history",
            })}
          class="rounded px-1.5 py-0.5 transition-colors hover:bg-sc-hover hover:text-sc-fg"
        >
          History
        </button>
        <button
          type="button"
          onclick={() =>
            void api.openTab({
              windowId: snapshot.window_id,
              url: "beyondcraft://downloads",
            })}
          class="rounded px-1.5 py-0.5 transition-colors hover:bg-sc-hover hover:text-sc-fg"
        >
          Downloads
        </button>
        <button
          type="button"
          onclick={() =>
            void api.openTab({
              windowId: snapshot.window_id,
              url: "beyondcraft://extensions",
            })}
          class="rounded px-1.5 py-0.5 transition-colors hover:bg-sc-hover hover:text-sc-fg"
        >
          Extensions
        </button>
      </div>
    </div>
  {/if}

  <!-- Row 4: Inline Chrome-Native Omnibox Suggestions Tray (zero focus loss, active webpage stays visible below) -->
  {#if showInlineDropdown}
    <div
      role="listbox"
      aria-label="Omnibox suggestions"
      class="flex min-h-0 flex-1 flex-col border-t border-sc-border bg-sc-surface px-3 py-1.5"
    >
      <div class="mx-auto flex min-h-0 w-full max-w-3xl flex-1 flex-col overflow-hidden rounded-md border border-sc-border-strong bg-sc-bg shadow-lg">
        <div class="min-h-0 flex-1 overflow-y-auto py-1">
          <!-- Primary immediate search/navigate action row -->
          <button
            type="button"
            onmousedown={(e) => e.preventDefault()}
            onmouseenter={() => {
              activeSuggestionIdx = -1;
            }}
            onclick={() => submitNavigation(omniboxText)}
            class={`flex w-full items-center justify-between px-3 py-1.5 text-left text-xs transition-colors ${
              activeSuggestionIdx === -1
                ? "bg-sc-active text-sc-fg"
                : "text-sc-fg-secondary hover:bg-sc-hover"
            }`}
          >
            <div class="flex min-w-0 items-center gap-2 pr-3">
              <Search class="h-3.5 w-3.5 shrink-0 text-sc-fg-muted" />
              <span class="truncate font-medium text-sc-fg">{omniboxText.trim()}</span>
              <span class="truncate font-mono text-2xs text-sc-fg-muted">
                - Search {engineName} or go to URL
              </span>
            </div>
            <Kbd>Enter</Kbd>
          </button>

          {#each suggestions as s, idx (`${s.kind}-${s.url}-${idx}`)}
            <button
              type="button"
              onmousedown={(e) => e.preventDefault()}
              onmouseenter={() => {
                activeSuggestionIdx = idx;
              }}
              onclick={() => submitNavigation(s.url)}
              class={`flex w-full items-center justify-between px-3 py-1.5 text-left text-xs transition-colors ${
                idx === activeSuggestionIdx
                  ? "bg-sc-active text-sc-fg"
                  : "text-sc-fg-secondary hover:bg-sc-hover"
              }`}
            >
              <div class="flex min-w-0 items-center gap-2 pr-3">
                <Globe class="h-3.5 w-3.5 shrink-0 text-sc-fg-muted" />
                <div class="min-w-0">
                  <div class="truncate font-medium text-sc-fg">{s.label}</div>
                  <div class="truncate font-mono text-2xs text-sc-fg-muted">{s.detail}</div>
                </div>
              </div>
              <Badge tone="neutral">{s.kind}</Badge>
            </button>
          {/each}
        </div>
      </div>
    </div>
  {/if}
</div>
