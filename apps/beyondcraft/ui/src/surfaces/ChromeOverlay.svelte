<!-- File: apps/beyondcraft/ui/src/surfaces/ChromeOverlay.svelte -->
<script lang="ts">
  import { fade, fly } from "svelte/transition";
  import {
    ChevronDown,
    ChevronUp,
    Cpu,
    Globe,
    Plus,
    Puzzle,
    Search,
    Shield,
    User,
    X,
  } from "@lucide/svelte";
  import { Badge, Button, Input, Kbd, Toggle, prefersReducedMotion } from "@stancraft/ui";
  import { extractDomain, formatRam, searchEngineLabel, type BeyondCraftApi } from "../lib/tauri";
  import type {
    BrowserWindowSnapshot,
    ExtensionManifestSummary,
    OmniboxSuggestion,
    ProfileInfo,
  } from "../types/browser";

  export interface Props {
    snapshot: BrowserWindowSnapshot;
    api: BeyondCraftApi;
  }

  let { snapshot, api }: Props = $props();

  let query = $state("");
  let suggestions = $state<OmniboxSuggestion[]>([]);
  let activeIndex = $state(-1);
  let profiles = $state<ProfileInfo[]>([]);
  let newProfileSlug = $state("");
  let extensions = $state<ExtensionManifestSummary[]>([]);
  let allowlist = $state<string[]>([]);
  let paletteInputEl = $state<HTMLInputElement | null>(null);
  let findInputEl = $state<HTMLInputElement | null>(null);
  let dur = $derived(prefersReducedMotion() ? 0 : 120);

  function closeOverlay(): void {
    void api.setOverlay(snapshot.window_id, "none");
  }

  $effect(() => {
    void snapshot.overlay;
    query = snapshot.omnibox_query;
    activeIndex = snapshot.overlay === "omnibox" ? -1 : 0;
    if (snapshot.overlay === "command_palette") {
      window.setTimeout(() => paletteInputEl?.focus(), 0);
    } else if (snapshot.overlay === "find") {
      window.setTimeout(() => findInputEl?.focus(), 0);
    }
  });

  // Live zero-latency sync from ChromeTop for the floating Omnibox dropdown
  $effect(() => {
    if (snapshot.overlay !== "omnibox") {
      return;
    }
    const winId = snapshot.window_id;
    let active = true;
    let unlisten: (() => void) | null = null;
    if (api.getOmniboxPopupState) {
      void api
        .getOmniboxPopupState(winId)
        .then((payload) => {
          if (active) {
            query = payload.query;
            activeIndex = payload.active_index;
            suggestions = payload.suggestions.slice(0, 6);
          }
        })
        .catch(() => {});
    }
    if (api.onOmniboxUpdated) {
      void api
        .onOmniboxUpdated((payload) => {
          if (active && payload.window_id === winId) {
            query = payload.query;
            activeIndex = payload.active_index;
            suggestions = payload.suggestions.slice(0, 6);
          }
        })
        .then((fn) => {
          unlisten = fn;
        })
        .catch(() => {});
    }
    return () => {
      active = false;
      unlisten?.();
    };
  });

  $effect(() => {
    const onKey = (e: KeyboardEvent): void => {
      if (e.key === "Escape") {
        e.preventDefault();
        closeOverlay();
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  });

  $effect(() => {
    const ov = snapshot.overlay;
    const winId = snapshot.window_id;
    const q = query;
    if (ov === "omnibox" && !api.getOmniboxPopupState) {
      void api
        .getOmniboxSuggestions(winId, q)
        .then((res) => {
          suggestions = res.slice(0, 6);
          activeIndex = -1;
        })
        .catch(() => {});
    } else if (ov === "profiles") {
      void api
        .listBrowserProfiles()
        .then((res) => {
          profiles = res;
        })
        .catch(() => {});
    } else if (ov === "extensions") {
      void api
        .listExtensions()
        .then((res) => {
          extensions = res;
        })
        .catch(() => {});
    } else if (ov === "shield") {
      void api
        .getShieldConfig()
        .then(([domains]) => {
          allowlist = domains;
        })
        .catch(() => {});
    }
  });

  $effect(() => {
    void query;
    if (snapshot.overlay !== "omnibox") {
      activeIndex = 0;
    }
  });

  let activeTab = $derived(
    snapshot.tabs.find((t) => t.id === snapshot.active_tab_id) ?? null,
  );
  let currentDomain = $derived(activeTab ? extractDomain(activeTab.url) : "");
  let domainAllowed = $derived(Boolean(currentDomain && allowlist.includes(currentDomain)));
  let engineName = $derived(searchEngineLabel(snapshot.default_search_engine));

  let paletteCommands = $derived.by(() => {
    const base: { id: string; label: string; shortcut?: string; run: () => void }[] = [
      {
        id: "cmd-new-tab",
        label: "New Tab",
        shortcut: "Ctrl+T",
        run: () => void api.openTab({ windowId: snapshot.window_id }),
      },
      {
        id: "cmd-new-win",
        label: "New Window",
        shortcut: "Ctrl+N",
        run: () => void api.newBrowserWindow(),
      },
      {
        id: "cmd-incognito",
        label: "New Incognito Window",
        shortcut: "Ctrl+Shift+N",
        run: () => void api.launchProfileWindow(null, true),
      },
      {
        id: "cmd-vertical",
        label: "Toggle Vertical Sidebar Tabs",
        run: () =>
          void api.setLayoutMode(
            snapshot.window_id,
            snapshot.layout_mode === "vertical" ? "horizontal" : "vertical",
          ),
      },
      {
        id: "cmd-zen",
        label: "Toggle Zen Compact Mode",
        run: () =>
          void api.setLayoutMode(
            snapshot.window_id,
            snapshot.layout_mode === "zen" ? "horizontal" : "zen",
          ),
      },
      {
        id: "cmd-split",
        label: "Toggle Split View",
        run: () => void api.toggleSplitView(snapshot.window_id),
      },
      {
        id: "cmd-bookmarks",
        label: "Open Bookmarks (beyondcraft://bookmarks)",
        run: () =>
          void api.openTab({ windowId: snapshot.window_id, url: "beyondcraft://bookmarks" }),
      },
      {
        id: "cmd-history",
        label: "Open History (beyondcraft://history)",
        shortcut: "Ctrl+H",
        run: () =>
          void api.openTab({ windowId: snapshot.window_id, url: "beyondcraft://history" }),
      },
      {
        id: "cmd-downloads",
        label: "Open Downloads (beyondcraft://downloads)",
        shortcut: "Ctrl+J",
        run: () =>
          void api.openTab({ windowId: snapshot.window_id, url: "beyondcraft://downloads" }),
      },
      {
        id: "cmd-ext",
        label: "Open Extensions & Userscripts (beyondcraft://extensions)",
        run: () =>
          void api.openTab({ windowId: snapshot.window_id, url: "beyondcraft://extensions" }),
      },
      {
        id: "cmd-perf",
        label: "Open Task Manager & Memory (beyondcraft://performance)",
        run: () =>
          void api.openTab({ windowId: snapshot.window_id, url: "beyondcraft://performance" }),
      },
      {
        id: "cmd-settings",
        label: "Open Browser Settings (beyondcraft://settings)",
        run: () =>
          void api.openTab({ windowId: snapshot.window_id, url: "beyondcraft://settings" }),
      },
      ...snapshot.tabs.map((t) => ({
        id: `tab-${t.id}`,
        label: `Switch Tab: ${t.title}`,
        run: () => void api.activateTab(snapshot.window_id, t.id),
      })),
    ];
    const q = query.trim().toLowerCase();
    return q ? base.filter((item) => item.label.toLowerCase().includes(q)) : base;
  });
</script>

{#if snapshot.overlay === "omnibox"}
  <!-- 1. FLOATING BORDERLESS OMNIBOX DROPDOWN (flush edge-to-edge over visible webpage, zero backdrop) -->
  <div
    role="listbox"
    aria-label="Omnibox suggestions"
    class="flex h-screen w-screen flex-col overflow-hidden rounded-md border border-sc-border-strong bg-sc-surface py-1 text-sc-fg"
  >
    <button
      type="button"
      onmouseenter={() => {
        activeIndex = -1;
      }}
      onclick={() =>
        query.trim() &&
        void api.navigateOmnibox({
          windowId: snapshot.window_id,
          tabId: activeTab?.id,
          input: query.trim(),
        })}
      class={`flex h-[42px] w-full shrink-0 items-center justify-between px-3 text-left text-xs transition-colors ${
        activeIndex === -1
          ? "bg-sc-active text-sc-fg"
          : "text-sc-fg-secondary hover:bg-sc-hover"
      }`}
    >
      <div class="flex min-w-0 items-center gap-2 pr-3">
        <Search class="h-3.5 w-3.5 shrink-0 text-sc-fg-muted" />
        <span class="truncate font-medium text-sc-fg">
          {query.trim() || `Search ${engineName}`}
        </span>
        <span class="truncate font-mono text-2xs text-sc-fg-muted">
          - Search {engineName} or go to URL
        </span>
      </div>
      <Kbd>Enter</Kbd>
    </button>

    {#each suggestions.slice(0, 6) as s, idx (`${s.kind}-${s.url}-${idx}`)}
      <button
        type="button"
        onmouseenter={() => {
          activeIndex = idx;
        }}
        onclick={() =>
          void api.navigateOmnibox({
            windowId: snapshot.window_id,
            tabId: activeTab?.id,
            input: s.url,
          })}
        class={`flex h-[44px] w-full shrink-0 items-center justify-between px-3 text-left text-xs transition-colors ${
          idx === activeIndex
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
{:else if snapshot.overlay !== "none"}
  <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
  <div
    in:fade={{ duration: dur }}
    onclick={closeOverlay}
    class="sc-dot-grid flex h-full w-full items-start justify-center bg-sc-bg p-4 text-sc-fg"
  >
    <!-- 2. COMMAND PALETTE (Ctrl+K) -->
    {#if snapshot.overlay === "command_palette"}
      <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
      <div
        in:fly={{ y: -8, duration: dur }}
        onclick={(e) => e.stopPropagation()}
        class="mt-8 w-full max-w-xl overflow-hidden rounded-lg border border-sc-border-strong bg-sc-surface shadow-2xl"
      >
        <div class="flex items-center gap-2 border-b border-sc-border px-3 py-2.5">
          <Search class="h-4 w-4 text-sc-fg-muted" />
          <input
            bind:this={paletteInputEl}
            type="text"
            bind:value={query}
            onkeydown={(e) => {
              if (e.key === "ArrowDown" && paletteCommands.length > 0) {
                e.preventDefault();
                activeIndex = (activeIndex + 1) % paletteCommands.length;
              } else if (e.key === "ArrowUp" && paletteCommands.length > 0) {
                e.preventDefault();
                activeIndex =
                  (activeIndex - 1 + paletteCommands.length) % paletteCommands.length;
              } else if (e.key === "Enter" && paletteCommands.length > 0) {
                e.preventDefault();
                const chosen = paletteCommands[activeIndex] ?? paletteCommands[0];
                chosen?.run();
                closeOverlay();
              }
            }}
            placeholder="Search tabs, commands, or navigate..."
            class="w-full bg-transparent text-xs text-sc-fg placeholder:text-sc-fg-muted focus:outline-none"
          />
          <Kbd>Esc</Kbd>
        </div>
        <div class="max-h-80 overflow-y-auto py-1">
          {#each paletteCommands as cmd, idx (cmd.id)}
            <button
              type="button"
              onmouseenter={() => {
                activeIndex = idx;
              }}
              onclick={() => {
                cmd.run();
                closeOverlay();
              }}
              class={`flex w-full items-center justify-between px-3 py-2 text-left text-xs transition-colors ${
                idx === activeIndex
                  ? "bg-sc-active text-sc-fg"
                  : "text-sc-fg-secondary hover:bg-sc-hover hover:text-sc-fg"
              }`}
            >
              <span class="truncate">{cmd.label}</span>
              {#if cmd.shortcut}
                <Kbd>{cmd.shortcut}</Kbd>
              {/if}
            </button>
          {/each}
        </div>
      </div>

    <!-- 3. FIND IN PAGE -->
    {:else if snapshot.overlay === "find"}
      <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
      <div
        in:fly={{ y: -6, duration: dur }}
        onclick={(e) => e.stopPropagation()}
        class="ml-auto flex items-center gap-1.5 rounded-md border border-sc-border-strong bg-sc-surface px-3 py-2 shadow-xl"
      >
        <Input
          bind:el={findInputEl}
          placeholder="Find in page..."
          bind:value={query}
          oninput={(e) => {
            void api.tabFindInPage(snapshot.window_id, e.currentTarget.value, false);
          }}
          onkeydown={(e) => {
            if (e.key === "Enter") {
              void api.tabFindInPage(snapshot.window_id, query, e.shiftKey);
            }
          }}
          class="w-56"
        />
        <Button
          variant="ghost"
          size="xs"
          onclick={() => void api.tabFindInPage(snapshot.window_id, query, true)}
        >
          <ChevronUp class="h-3.5 w-3.5" />
        </Button>
        <Button
          variant="ghost"
          size="xs"
          onclick={() => void api.tabFindInPage(snapshot.window_id, query, false)}
        >
          <ChevronDown class="h-3.5 w-3.5" />
        </Button>
        <Button variant="ghost" size="xs" onclick={closeOverlay}>
          <X class="h-3.5 w-3.5" />
        </Button>
      </div>

    <!-- 4. BEYONDER SHIELD POPOVER -->
    {:else if snapshot.overlay === "shield"}
      <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
      <div
        in:fly={{ y: -6, duration: dur }}
        onclick={(e) => e.stopPropagation()}
        class="ml-auto w-80 space-y-3 rounded-md border border-sc-border-strong bg-sc-surface p-4 shadow-2xl"
      >
        <div class="flex items-center justify-between">
          <div class="flex items-center gap-2">
            <Shield class="h-4 w-4 text-sc-ok" />
            <span class="text-xs font-semibold">Beyonder Shield</span>
          </div>
          <Toggle
            checked={snapshot.shield.enabled}
            onchange={(val) => void api.toggleShield(snapshot.window_id, val)}
            label="Enable Beyonder Shield"
          />
        </div>

        <div class="grid grid-cols-2 gap-2 font-mono">
          <div class="rounded border border-sc-border bg-sc-bg p-2.5">
            <div class="text-2xs text-sc-fg-muted">This Tab</div>
            <div class="mt-0.5 text-sm font-semibold">{activeTab?.blocked_count ?? 0}</div>
          </div>
          <div class="rounded border border-sc-border bg-sc-bg p-2.5">
            <div class="text-2xs text-sc-fg-muted">Session Total</div>
            <div class="mt-0.5 text-sm font-semibold">{snapshot.shield.total_blocked}</div>
          </div>
        </div>

        {#if currentDomain}
          <div class="flex items-center justify-between rounded border border-sc-border bg-sc-bg px-3 py-2 text-xs">
            <span class="truncate font-mono text-2xs">{currentDomain}</span>
            <Button
              variant="secondary"
              size="xs"
              onclick={() =>
                void api.toggleShieldDomainAllowlist(
                  snapshot.window_id,
                  currentDomain,
                  !domainAllowed,
                )}
            >
              {domainAllowed ? "Resume Shield" : "Allow Site"}
            </Button>
          </div>
        {/if}

        <div class="flex justify-between pt-1">
          <Button
            variant="ghost"
            size="xs"
            onclick={() => {
              void api.openTab({ windowId: snapshot.window_id, url: "beyondcraft://settings" });
              closeOverlay();
            }}
          >
            Filter Rules ({snapshot.shield.filter_rules_count})
          </Button>
          <Button variant="ghost" size="xs" onclick={closeOverlay}>Close</Button>
        </div>
      </div>

    <!-- 5. TASK MANAGER / LIVE MEMORY HUD -->
    {:else if snapshot.overlay === "performance"}
      <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
      <div
        in:fly={{ y: -6, duration: dur }}
        onclick={(e) => e.stopPropagation()}
        class="ml-auto w-80 space-y-3 rounded-lg border border-sc-border-strong bg-sc-surface p-4 shadow-2xl"
      >
        <div class="flex items-center justify-between">
          <div class="flex items-center gap-2">
            <Cpu class="h-4 w-4 text-sc-fg" />
            <span class="text-xs font-semibold">Live Memory</span>
          </div>
          <div class="flex items-center gap-1.5">
            <Badge tone="ok">{formatRam(snapshot.memory.total_memory_bytes)}</Badge>
            <button
              type="button"
              aria-label="Close memory panel"
              onclick={closeOverlay}
              class="rounded p-0.5 text-sc-fg-muted hover:bg-sc-hover hover:text-sc-fg"
            >
              <X class="h-3.5 w-3.5" />
            </button>
          </div>
        </div>

        <div class="grid grid-cols-2 gap-2 font-mono text-2xs">
          <div class="rounded border border-sc-border bg-sc-bg p-2">
            <div class="text-sc-fg-muted">Open Tabs</div>
            <div class="mt-0.5 text-xs font-semibold text-sc-fg">
              {snapshot.memory.total_tabs}
            </div>
          </div>
          <div class="rounded border border-sc-border bg-sc-bg p-2">
            <div class="text-sc-fg-muted">Host / WebView2</div>
            <div class="mt-0.5 text-xs font-semibold text-sc-fg">
              {formatRam(snapshot.memory.host_memory_bytes)} /
              {formatRam(snapshot.memory.webview_memory_bytes)}
            </div>
          </div>
        </div>

        <div class="flex gap-2">
          <Button
            variant="secondary"
            size="sm"
            class="flex-1"
            onclick={() => void api.purgeBrowserRam(snapshot.window_id)}
          >
            <Cpu class="h-3.5 w-3.5" />
            <span>Optimize Memory</span>
          </Button>
          <Button
            variant="primary"
            size="sm"
            class="flex-1"
            onclick={() => {
              void api.openTab({
                windowId: snapshot.window_id,
                url: "beyondcraft://performance",
              });
              closeOverlay();
            }}
          >
            Task Manager
          </Button>
        </div>
      </div>

    <!-- 6. PROFILES & INCOGNITO -->
    {:else if snapshot.overlay === "profiles"}
      <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
      <div
        in:fly={{ y: -6, duration: dur }}
        onclick={(e) => e.stopPropagation()}
        class="ml-auto w-80 space-y-3 rounded-md border border-sc-border-strong bg-sc-surface p-4 shadow-2xl"
      >
        <div class="flex items-center justify-between">
          <div class="flex items-center gap-2">
            <User class="h-4 w-4" />
            <span class="text-xs font-semibold">Profiles ({snapshot.profile_slug})</span>
          </div>
          <Button
            variant="secondary"
            size="xs"
            onclick={() => {
              void api.launchProfileWindow(null, true);
              closeOverlay();
            }}
          >
            Incognito
          </Button>
        </div>

        <div class="space-y-1">
          {#each profiles as p (p.slug)}
            <button
              type="button"
              onclick={() => {
                void api.launchProfileWindow(p.slug, false);
                closeOverlay();
              }}
              class="flex w-full items-center justify-between rounded border border-sc-border bg-sc-bg px-3 py-1.5 text-xs transition-colors hover:border-sc-border-strong"
            >
              <span>{p.display_name}</span>
              {#if p.slug === snapshot.profile_slug}
                <Badge tone="ok">Current</Badge>
              {/if}
            </button>
          {/each}
        </div>

        <form
          class="flex gap-1.5"
          onsubmit={async (e) => {
            e.preventDefault();
            if (!newProfileSlug.trim()) {
              return;
            }
            await api.createBrowserProfile(newProfileSlug.trim());
            newProfileSlug = "";
            profiles = await api.listBrowserProfiles();
          }}
        >
          <Input placeholder="new-profile-slug" bind:value={newProfileSlug} />
          <Button variant="primary" size="sm" type="submit">
            <Plus class="h-3.5 w-3.5" />
          </Button>
        </form>
      </div>

    <!-- 7. EXTENSIONS QUICK MENU -->
    {:else if snapshot.overlay === "extensions"}
      <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
      <div
        in:fly={{ y: -6, duration: dur }}
        onclick={(e) => e.stopPropagation()}
        class="ml-auto w-80 space-y-3 rounded-md border border-sc-border-strong bg-sc-surface p-4 shadow-2xl"
      >
        <div class="flex items-center justify-between">
          <div class="flex items-center gap-2">
            <Puzzle class="h-4 w-4" />
            <span class="text-xs font-semibold">MV3 Extensions ({extensions.length})</span>
          </div>
          <Button
            variant="secondary"
            size="xs"
            onclick={() => {
              void api.openTab({
                windowId: snapshot.window_id,
                url: "beyondcraft://extensions",
              });
              closeOverlay();
            }}
          >
            Manage
          </Button>
        </div>

        {#if extensions.length === 0}
          <div class="rounded border border-dashed border-sc-border p-3 text-center text-2xs text-sc-fg-muted">
            No MV3 extensions installed yet. Click Manage to install via Chrome Web Store URL/ID or unpacked folder.
          </div>
        {:else}
          <div class="max-h-56 space-y-1.5 overflow-y-auto">
            {#each extensions as ext (ext.id)}
              <div class="flex items-center justify-between rounded border border-sc-border bg-sc-bg px-2.5 py-1.5 text-xs">
                <div class="min-w-0 pr-2">
                  <div class="truncate font-medium">{ext.name}</div>
                  <div class="font-mono text-2xs text-sc-fg-muted">v{ext.version}</div>
                </div>
                {#if ext.default_popup}
                  <Button
                    variant="ghost"
                    size="xs"
                    onclick={() => {
                      void api.openTab({
                        windowId: snapshot.window_id,
                        url: `chrome-extension://${ext.id}/${ext.default_popup}`,
                      });
                      closeOverlay();
                    }}
                  >
                    Popup
                  </Button>
                {/if}
              </div>
            {/each}
          </div>
        {/if}
      </div>
    {/if}
  </div>
{/if}
