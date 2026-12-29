<!-- File: apps/beyondcraft/ui/src/pages/SettingsPage.svelte -->
<script lang="ts">
  import { Download, Globe, RefreshCw, RotateCcw, Shield } from "@lucide/svelte";
  import { Badge, Button, Card, Input, Toggle, type ThemeMode } from "@stancraft/ui";
  import { searchEngineLabel, type BeyondCraftApi } from "../lib/tauri";
  import type {
    BrowserWindowSnapshot,
    DetectedBrowserProfile,
    NetworkSettings,
    ProxyMode,
    SecureDnsMode,
  } from "../types/browser";

  const SEARCH_ENGINES = [
    { id: "google", label: "Google" },
    { id: "duckduckgo", label: "DuckDuckGo" },
    { id: "bing", label: "Bing" },
    { id: "brave", label: "Brave Search" },
  ];

  const THEMES: { id: ThemeMode; label: string }[] = [
    { id: "dark", label: "Dark (Obsidian)" },
    { id: "light", label: "Light (Daylight)" },
    { id: "system", label: "System Auto" },
  ];

  const DOH_OPTIONS: Array<{ id: string; mode: SecureDnsMode; label: string; detail: string }> = [
    { id: "cloudflare", mode: "secure", label: "Cloudflare (1.1.1.1)", detail: "Fast encrypted DoH" },
    { id: "quad9", mode: "secure", label: "Quad9 (9.9.9.9)", detail: "Privacy & threat blocking" },
    { id: "google", mode: "secure", label: "Google (8.8.8.8)", detail: "Global DoH resolver" },
    { id: "automatic", mode: "automatic", label: "System Default", detail: "Windows DNS" },
    { id: "custom", mode: "secure", label: "Custom DoH", detail: "Custom https:// endpoint" },
  ];

  const FILTER_PLACEHOLDER = "||ads.example.com^\nexample.com##.promo-banner";

  export interface Props {
    snapshot: BrowserWindowSnapshot;
    api: BeyondCraftApi;
  }

  let { snapshot, api }: Props = $props();

  let browsers = $state<DetectedBrowserProfile[]>([]);
  let customPath = $state("");
  let customRules = $state("");
  let status = $state<string | null>(null);
  let busy = $state(false);

  let dohMode = $state<SecureDnsMode>("secure");
  let dohProvider = $state("cloudflare");
  let dohCustomUrl = $state("");
  let proxyMode = $state<ProxyMode>("system");
  let proxyServer = $state("");
  let proxyBypassList = $state("localhost;127.0.0.1;::1;*.local;tauri.localhost");
  let networkDirty = $state(false);
  let lastSyncedNetworkKey = "";

  $effect(() => {
    const net = snapshot.network_settings;
    if (!net) {
      return;
    }
    const key = JSON.stringify(net);
    if (!networkDirty && key !== lastSyncedNetworkKey) {
      lastSyncedNetworkKey = key;
      dohMode = net.doh_mode;
      dohProvider = net.doh_mode === "automatic" ? "automatic" : net.doh_provider;
      dohCustomUrl = net.doh_custom_url;
      proxyMode = net.proxy_mode;
      proxyServer = net.proxy_server;
      proxyBypassList = net.proxy_bypass_list;
    }
  });

  $effect(() => {
    void api
      .detectImportableBrowsers()
      .then((res) => {
        browsers = res;
      })
      .catch(() => {});
    void api
      .getShieldConfig()
      .then(([, rules]) => {
        customRules = rules;
      })
      .catch(() => {});
  });

  let activeDohChoice = $derived(dohMode === "automatic" ? "automatic" : dohProvider);
  let needsRestartBanner = $derived(networkDirty || snapshot.network_restart_required);

  function buildNetworkPayload(): NetworkSettings {
    return {
      doh_mode: dohMode,
      doh_provider: dohProvider === "automatic" ? "cloudflare" : dohProvider,
      doh_custom_url: dohCustomUrl.trim(),
      proxy_mode: proxyMode,
      proxy_server: proxyServer.trim(),
      proxy_bypass_list: proxyBypassList.trim(),
    };
  }

  async function saveNetworkSettings(andRestart: boolean): Promise<void> {
    busy = true;
    status = null;
    try {
      const payload = buildNetworkPayload();
      await api.updateBrowserSettings({
        windowId: snapshot.window_id,
        networkSettings: payload,
      });
      networkDirty = false;
      lastSyncedNetworkKey = JSON.stringify(payload);
      if (andRestart && api.relaunchBrowser) {
        status = "Saving tabs and restarting BeyondCraft with updated network settings...";
        await api.relaunchBrowser();
      } else {
        status = "Network & Privacy settings saved. Click Save & Restart BeyondCraft to apply.";
      }
    } catch (err) {
      status = `Network settings error: ${String(err)}`;
    } finally {
      busy = false;
    }
  }

  async function handleImport(path: string): Promise<void> {
    busy = true;
    status = null;
    try {
      const res = await api.importBookmarks(snapshot.window_id, path);
      status = `Imported ${res.bookmarks_imported} bookmarks across ${res.folders_imported} folders.`;
    } catch (err) {
      status = `Import failed: ${String(err)}`;
    } finally {
      busy = false;
    }
  }
</script>

<div class="min-h-screen bg-sc-bg px-6 py-8 text-sc-fg">
  <div class="mx-auto max-w-4xl space-y-6">
    <div>
      <h1 class="text-base font-semibold">BeyondCraft Settings</h1>
      <p class="mt-0.5 text-xs text-sc-fg-muted">
        Appearance synced with StanCraft Suite, Network &amp; Secure DNS, search engine, Beyonder Shield filters, and Chrome/Edge importer.
      </p>
    </div>

    {#if status}
      <div class="rounded border border-sc-border-strong bg-sc-surface px-3 py-2 font-mono text-2xs text-sc-fg-secondary">
        {status}
      </div>
    {/if}

    <!-- Network & Privacy (Secure DNS + Per-Browser Proxy) -->
    <Card class="space-y-4 p-4">
      <div class="flex flex-wrap items-center justify-between gap-2">
        <div class="flex items-center gap-2">
          <Globe class="h-4 w-4 text-sc-ok" />
          <div>
            <div class="text-xs font-semibold">Network &amp; Privacy (Secure DNS &amp; Per-Browser Proxy)</div>
            <div class="text-2xs text-sc-fg-muted">
              Standard Chromium DNS-over-HTTPS (RFC 8484) and optional per-browser SOCKS5/HTTPS proxy.
            </div>
          </div>
        </div>
        <Badge tone={dohMode === "secure" ? "ok" : "neutral"}>
          {dohMode === "secure"
            ? `DoH: ${dohProvider.toUpperCase()}`
            : "DNS: System"}
          {proxyMode === "manual" ? " · Proxy Active" : ""}
        </Badge>
      </div>

      <!-- Secure DNS (DoH) -->
      <div class="space-y-2 border-t border-sc-border pt-3">
        <div class="text-xs font-medium">Encrypted DNS (Secure DNS / DoH)</div>
        <div class="text-2xs text-sc-fg-muted">
          Encrypts DNS lookups directly inside BeyondCraft without VPN slowdown. Resolves ISP DNS blocks while keeping full native speed.
        </div>
        <div class="flex flex-wrap gap-2 pt-1">
          {#each DOH_OPTIONS as opt (opt.id)}
            <button
              type="button"
              onclick={() => {
                dohMode = opt.mode;
                dohProvider = opt.id;
                networkDirty = true;
              }}
              class={`rounded border px-3 py-1.5 text-xs transition-colors ${
                activeDohChoice === opt.id
                  ? "border-sc-accent-bg bg-sc-accent-bg font-medium text-sc-accent-fg"
                  : "border-sc-border bg-sc-bg text-sc-fg-secondary hover:border-sc-border-strong"
              }`}
            >
              {opt.label}
            </button>
          {/each}
        </div>

        {#if activeDohChoice === "custom"}
          <div class="pt-1">
            <label for="doh-custom-url" class="mb-1 block text-2xs text-sc-fg-secondary">
              Custom DoH HTTPS Endpoint
            </label>
            <Input
              id="doh-custom-url"
              placeholder="https://dns.example.com/dns-query"
              bind:value={dohCustomUrl}
              oninput={() => {
                networkDirty = true;
              }}
            />
          </div>
        {/if}
      </div>

      <!-- Per-Browser Custom Proxy -->
      <div class="space-y-2.5 border-t border-sc-border pt-3">
        <div class="flex flex-wrap items-center justify-between gap-2">
          <div>
            <div class="text-xs font-medium">Per-Browser Proxy (Optional)</div>
            <div class="text-2xs text-sc-fg-muted">
              Routes only BeyondCraft traffic through your own SOCKS5/HTTPS/HTTP proxy (Windows system network stays untouched).
            </div>
          </div>
          <div class="flex gap-1.5">
            <button
              type="button"
              onclick={() => {
                proxyMode = "system";
                networkDirty = true;
              }}
              class={`rounded border px-2.5 py-1 text-2xs transition-colors ${
                proxyMode === "system"
                  ? "border-sc-accent-bg bg-sc-accent-bg font-medium text-sc-accent-fg"
                  : "border-sc-border bg-sc-bg text-sc-fg-secondary hover:border-sc-border-strong"
              }`}
            >
              Direct (System)
            </button>
            <button
              type="button"
              onclick={() => {
                proxyMode = "manual";
                networkDirty = true;
              }}
              class={`rounded border px-2.5 py-1 text-2xs transition-colors ${
                proxyMode === "manual"
                  ? "border-sc-accent-bg bg-sc-accent-bg font-medium text-sc-accent-fg"
                  : "border-sc-border bg-sc-bg text-sc-fg-secondary hover:border-sc-border-strong"
              }`}
            >
              Manual Proxy
            </button>
          </div>
        </div>

        {#if proxyMode === "manual"}
          <div class="grid gap-2.5 pt-1 sm:grid-cols-2">
            <div>
              <label for="proxy-server-input" class="mb-1 block text-2xs text-sc-fg-secondary">
                Proxy Server (socks5://, https://, or http://)
              </label>
              <Input
                id="proxy-server-input"
                placeholder="socks5://127.0.0.1:1080"
                bind:value={proxyServer}
                oninput={() => {
                  networkDirty = true;
                }}
              />
            </div>
            <div>
              <label for="proxy-bypass-input" class="mb-1 block text-2xs text-sc-fg-secondary">
                Bypass List (semicolon-separated)
              </label>
              <Input
                id="proxy-bypass-input"
                placeholder="localhost;127.0.0.1;::1;*.local;tauri.localhost"
                bind:value={proxyBypassList}
                oninput={() => {
                  networkDirty = true;
                }}
              />
            </div>
          </div>
        {/if}
      </div>

      <!-- Save & 1-Click Relaunch Action Bar -->
      <div class="flex flex-wrap items-center justify-between gap-2 border-t border-sc-border pt-3">
        <div class="font-mono text-2xs text-sc-fg-muted">
          {#if needsRestartBanner}
            Pending network change: relaunch BeyondCraft (tabs are preserved) to activate WebView2 DNS/Proxy.
          {:else}
            Active profile syncs Secure DNS automatically on startup.
          {/if}
        </div>
        <div class="flex items-center gap-2">
          <Button
            variant="secondary"
            size="xs"
            disabled={busy}
            onclick={() => void saveNetworkSettings(false)}
          >
            Save Only
          </Button>
          <Button
            variant="primary"
            size="xs"
            disabled={busy}
            onclick={() => void saveNetworkSettings(true)}
          >
            <RotateCcw class="h-3 w-3" />
            <span>Save &amp; Restart BeyondCraft</span>
          </Button>
        </div>
      </div>
    </Card>

    <!-- Appearance & Layout -->
    <Card class="space-y-4 p-4">
      <div class="text-xs font-semibold">Appearance &amp; Adaptive Layout</div>
      <div class="flex flex-wrap gap-2">
        {#each THEMES as t (t.id)}
          <button
            type="button"
            onclick={() =>
              void api.updateBrowserSettings({
                windowId: snapshot.window_id,
                suiteConfig: { ...snapshot.suite_config, theme: t.id },
              })}
            class={`rounded border px-3 py-1.5 text-xs transition-colors ${
              snapshot.suite_config.theme === t.id
                ? "border-sc-accent-bg bg-sc-accent-bg font-medium text-sc-accent-fg"
                : "border-sc-border bg-sc-bg text-sc-fg-secondary hover:border-sc-border-strong"
            }`}
          >
            {t.label}
          </button>
        {/each}
      </div>

      <div class="flex items-center justify-between border-t border-sc-border pt-3">
        <div>
          <div class="text-xs font-medium">Show Bookmarks Bar</div>
          <div class="text-2xs text-sc-fg-muted">
            Display quick bookmarks strip below the omnibox.
          </div>
        </div>
        <Toggle
          checked={snapshot.show_bookmarks_bar}
          onchange={() => void api.toggleBookmarksBar(snapshot.window_id)}
          label="Show Bookmarks Bar"
        />
      </div>
    </Card>

    <!-- Search & Omnibox -->
    <Card class="space-y-4 p-4">
      <div class="flex items-center justify-between">
        <div class="text-xs font-semibold">Search Engine &amp; Browser Integrity</div>
        <Badge tone="ok">Clean Desktop Mode · {searchEngineLabel(snapshot.default_search_engine)}</Badge>
      </div>
      <div class="flex flex-wrap gap-2">
        {#each SEARCH_ENGINES as eng (eng.id)}
          <button
            type="button"
            onclick={async () => {
              await api.updateBrowserSettings({
                windowId: snapshot.window_id,
                defaultSearchEngine: eng.id,
              });
              status = `Default search engine set to ${eng.label}.`;
            }}
            class={`rounded border px-3 py-1.5 text-xs transition-colors ${
              snapshot.default_search_engine === eng.id
                ? "border-sc-accent-bg bg-sc-accent-bg font-medium text-sc-accent-fg"
                : "border-sc-border bg-sc-bg text-sc-fg-secondary hover:border-sc-border-strong"
            }`}
          >
            {eng.label}
          </button>
        {/each}
      </div>

      <div class="flex items-center justify-between border-t border-sc-border pt-3">
        <div>
          <div class="text-xs font-medium">
            Remote {searchEngineLabel(snapshot.default_search_engine)} Autocomplete Suggestions
          </div>
          <div class="text-2xs text-sc-fg-muted">
            Off by default to prevent non-browser suggest pings from triggering Google reCAPTCHA. Local history, bookmarks, and open-tab suggestions always stay instant.
          </div>
        </div>
        <Toggle
          checked={snapshot.google_suggest_enabled}
          onchange={(val) =>
            void api.updateBrowserSettings({
              windowId: snapshot.window_id,
              googleSuggestEnabled: val,
            })}
          label="Remote Search Autocomplete Suggestions"
        />
      </div>
    </Card>

    <!-- Beyonder Shield -->
    <Card class="space-y-3 p-4">
      <div class="flex items-center justify-between">
        <div class="flex items-center gap-2">
          <Shield class="h-4 w-4 text-sc-ok" />
          <div>
            <div class="text-xs font-semibold">Beyonder Shield (Network + Cosmetic CSS)</div>
            <div class="font-mono text-2xs text-sc-fg-muted">
              {snapshot.shield.filter_rules_count} active filter rules · {snapshot.shield.total_blocked} blocked this session
            </div>
          </div>
        </div>
        <Button
          variant="secondary"
          size="sm"
          disabled={busy}
          onclick={async () => {
            busy = true;
            try {
              const res = await api.refreshShieldFilterLists();
              status = `Updated EasyList + EasyPrivacy (${res.filter_rules_count} active rules).`;
            } catch (err) {
              status = `Filter update failed: ${String(err)}`;
            } finally {
              busy = false;
            }
          }}
        >
          <RefreshCw class={`h-3.5 w-3.5 ${busy ? "animate-spin" : ""}`} />
          <span>Update EasyList</span>
        </Button>
      </div>

      <div>
        <label for="shield-custom-rules" class="mb-1 block text-2xs text-sc-fg-secondary">
          Custom Adblock Plus Filter Rules (one per line)
        </label>
        <textarea
          id="shield-custom-rules"
          rows={4}
          bind:value={customRules}
          placeholder={FILTER_PLACEHOLDER}
          class="w-full rounded border border-sc-border bg-sc-bg p-2.5 font-mono text-xs text-sc-fg focus:border-sc-border-strong focus:outline-none"
        ></textarea>
        <div class="mt-2">
          <Button
            variant="primary"
            size="xs"
            onclick={async () => {
              const res = await api.saveShieldCustomRules(customRules);
              status = `Saved ${res.custom_rules_count} custom Shield rules.`;
            }}
          >
            Save Filter Rules
          </Button>
        </div>
      </div>
    </Card>

    <!-- Chrome / Edge / HTML Bookmark Importer -->
    <Card class="space-y-3 p-4">
      <div class="flex items-center gap-2">
        <Download class="h-4 w-4" />
        <div class="text-xs font-semibold">Import Bookmarks (Chrome / Edge / HTML)</div>
      </div>

      {#if browsers.length > 0}
        <div class="space-y-1.5">
          {#each browsers as b (b.bookmarks_path)}
            <div class="flex items-center justify-between rounded border border-sc-border bg-sc-bg px-3 py-2 text-xs">
              <div>
                <span class="font-medium">{b.browser_name}</span>
                <div class="font-mono text-2xs text-sc-fg-muted">{b.bookmarks_path}</div>
              </div>
              <Button
                variant="primary"
                size="xs"
                disabled={busy}
                onclick={() => void handleImport(b.bookmarks_path)}
              >
                1-Click Import
              </Button>
            </div>
          {/each}
        </div>
      {:else}
        <Badge tone="neutral">No default local Chrome/Edge profile detected</Badge>
      {/if}

      <div class="flex gap-2 pt-1">
        <Input
          placeholder="C:\Path\To\bookmarks.html or Bookmarks JSON"
          bind:value={customPath}
        />
        <Button
          variant="secondary"
          size="sm"
          disabled={busy || !customPath.trim()}
          onclick={() => void handleImport(customPath.trim())}
        >
          Import File
        </Button>
      </div>
    </Card>
  </div>
</div>
