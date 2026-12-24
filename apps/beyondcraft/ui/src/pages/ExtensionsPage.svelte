<!-- File: apps/beyondcraft/ui/src/pages/ExtensionsPage.svelte -->
<script lang="ts">
  import { AlertTriangle, Code2, Download, FolderInput, Puzzle, Trash2 } from "@lucide/svelte";
  import { Badge, Button, Card, Input, Toggle } from "@stancraft/ui";
  import type { BeyondCraftApi } from "../lib/tauri";
  import type {
    BrowserWindowSnapshot,
    ExtensionManifestSummary,
    UserscriptRecord,
  } from "../types/browser";

  const SAMPLE_USERSCRIPT = `// ==UserScript==
// @name        Clean Reading Width
// @namespace   beyondcraft.local
// @version     1.0.0
// @match       https://en.wikipedia.org/*
// @run-at      document-end
// ==/UserScript==
GM_addStyle('body { letter-spacing: 0.01em; }');
`;

  export interface Props {
    snapshot: BrowserWindowSnapshot;
    api: BeyondCraftApi;
  }

  let { snapshot, api }: Props = $props();

  let tab = $state<"mv3" | "userscripts">("mv3");
  let extensions = $state<ExtensionManifestSummary[]>([]);
  let userscripts = $state<UserscriptRecord[]>([]);
  let cwsInput = $state("");
  let unpackedPath = $state("");
  let scriptSource = $state(SAMPLE_USERSCRIPT);
  let busy = $state(false);
  let status = $state<string | null>(null);

  async function loadAll(): Promise<void> {
    try {
      const [exts, scripts] = await Promise.all([api.listExtensions(), api.listUserscripts()]);
      extensions = exts;
      userscripts = scripts;
    } catch (err) {
      status = String(err);
    }
  }

  $effect(() => {
    void loadAll();
  });

  async function handleInstallCws(e: SubmitEvent): Promise<void> {
    e.preventDefault();
    if (!cwsInput.trim()) {
      return;
    }
    busy = true;
    status = null;
    try {
      const ext = await api.installExtensionFromCws(cwsInput.trim());
      status = `Installed MV3 extension: ${ext.name} v${ext.version}`;
      cwsInput = "";
      await loadAll();
    } catch (err) {
      status = `CRX3 install failed: ${String(err)}`;
    } finally {
      busy = false;
    }
  }

  async function handleInstallUnpacked(e: SubmitEvent): Promise<void> {
    e.preventDefault();
    if (!unpackedPath.trim()) {
      return;
    }
    busy = true;
    status = null;
    try {
      const ext = await api.installExtensionUnpacked(unpackedPath.trim());
      status = `Loaded unpacked MV3 extension: ${ext.name} v${ext.version}`;
      unpackedPath = "";
      await loadAll();
    } catch (err) {
      status = `Unpacked load failed: ${String(err)}`;
    } finally {
      busy = false;
    }
  }

  async function handleSaveUserscript(): Promise<void> {
    busy = true;
    status = null;
    try {
      const rec = await api.saveUserscript(null, scriptSource, true);
      status = `Saved userscript: ${rec.name} v${rec.version}`;
      await loadAll();
    } catch (err) {
      status = String(err);
    } finally {
      busy = false;
    }
  }
</script>

<div class="min-h-screen bg-sc-bg px-6 py-8 text-sc-fg">
  <div class="mx-auto max-w-4xl space-y-6">
    <div class="flex items-center justify-between">
      <div>
        <h1 class="text-base font-semibold">Extensions &amp; Userscripts</h1>
        <p class="mt-0.5 text-xs text-sc-fg-muted">
          Native WebView2 Manifest V3 runtime with direct Chrome Web Store CRX3 unpacking and safe Userscripts.
        </p>
      </div>
      <div class="flex gap-1 rounded border border-sc-border bg-sc-surface p-1">
        <button
          type="button"
          onclick={() => {
            tab = "mv3";
          }}
          class={`inline-flex items-center gap-1.5 rounded px-3 py-1 text-xs font-medium transition-colors ${
            tab === "mv3" ? "bg-sc-active text-sc-fg" : "text-sc-fg-muted hover:text-sc-fg"
          }`}
        >
          <Puzzle class="h-3.5 w-3.5" /> MV3 Extensions ({extensions.length})
        </button>
        <button
          type="button"
          onclick={() => {
            tab = "userscripts";
          }}
          class={`inline-flex items-center gap-1.5 rounded px-3 py-1 text-xs font-medium transition-colors ${
            tab === "userscripts"
              ? "bg-sc-active text-sc-fg"
              : "text-sc-fg-muted hover:text-sc-fg"
          }`}
        >
          <Code2 class="h-3.5 w-3.5" /> Userscripts ({userscripts.length})
        </button>
      </div>
    </div>

    {#if status}
      <div class="rounded border border-sc-border-strong bg-sc-surface px-3 py-2 font-mono text-2xs text-sc-fg-secondary">
        {status}
      </div>
    {/if}

    {#if tab === "mv3"}
      <div class="space-y-4">
        <div class="grid grid-cols-1 gap-3 md:grid-cols-2">
          <Card class="p-4">
            <div class="mb-2 flex items-center gap-1.5 text-xs font-semibold">
              <Download class="h-3.5 w-3.5" /> Install from Chrome Web Store (.crx3)
            </div>
            <form onsubmit={handleInstallCws} class="flex gap-2">
              <Input
                placeholder="Paste Chrome Web Store URL or 32-char ID..."
                bind:value={cwsInput}
              />
              <Button variant="primary" size="sm" type="submit" disabled={busy}>Install</Button>
            </form>
          </Card>

          <Card class="p-4">
            <div class="mb-2 flex items-center gap-1.5 text-xs font-semibold">
              <FolderInput class="h-3.5 w-3.5" /> Load Unpacked MV3 Folder
            </div>
            <form onsubmit={handleInstallUnpacked} class="flex gap-2">
              <Input placeholder="C:\Path\To\ExtensionFolder" bind:value={unpackedPath} />
              <Button variant="secondary" size="sm" type="submit" disabled={busy}>Load</Button>
            </form>
          </Card>
        </div>

        <div class="space-y-2.5">
          {#if extensions.length === 0}
            <Card class="p-8 text-center text-xs text-sc-fg-muted">
              No Manifest V3 extensions installed in profile &ldquo;{snapshot.profile_slug}&rdquo;.
            </Card>
          {:else}
            {#each extensions as ext (ext.id)}
              <Card class="space-y-2 p-4">
                <div class="flex items-start justify-between gap-3">
                  <div>
                    <div class="flex items-center gap-2">
                      <span class="text-sm font-semibold">{ext.name}</span>
                      <Badge tone="neutral">v{ext.version}</Badge>
                      <Badge tone="ok">MV{ext.manifest_version}</Badge>
                    </div>
                    <p class="mt-1 text-xs text-sc-fg-secondary">
                      {ext.description || "No description provided."}
                    </p>
                    <div class="mt-1 font-mono text-2xs text-sc-fg-muted">ID: {ext.id}</div>
                  </div>

                  <div class="flex items-center gap-2">
                    {#if ext.default_popup}
                      <Button
                        variant="secondary"
                        size="xs"
                        onclick={() =>
                          void api.openTab({
                            windowId: snapshot.window_id,
                            url: `chrome-extension://${ext.id}/${ext.default_popup}`,
                          })}
                      >
                        Open Popup
                      </Button>
                    {/if}
                    {#if ext.options_page}
                      <Button
                        variant="secondary"
                        size="xs"
                        onclick={() =>
                          void api.openTab({
                            windowId: snapshot.window_id,
                            url: `chrome-extension://${ext.id}/${ext.options_page}`,
                          })}
                      >
                        Options
                      </Button>
                    {/if}
                    <Toggle
                      checked={ext.enabled}
                      onchange={async (next) => {
                        try {
                          await api.toggleExtensionEnabled(ext.id, next);
                          await loadAll();
                        } catch (err) {
                          status = String(err);
                        }
                      }}
                      label={`Toggle ${ext.name}`}
                    />
                    <Button
                      variant="danger"
                      size="xs"
                      onclick={async () => {
                        await api.removeExtension(ext.id, ext.name);
                        await loadAll();
                      }}
                    >
                      <Trash2 class="h-3 w-3" />
                    </Button>
                  </div>
                </div>

                {#if ext.compatibility_warnings.length > 0}
                  <div class="rounded border border-sc-warn/40 bg-sc-bg p-2.5 text-2xs text-sc-warn">
                    <div class="flex items-center gap-1.5 font-medium">
                      <AlertTriangle class="h-3.5 w-3.5" /> WebView2 Compatibility Notes
                    </div>
                    <ul class="mt-1 list-disc space-y-0.5 pl-4">
                      {#each ext.compatibility_warnings as w (w)}
                        <li>{w}</li>
                      {/each}
                    </ul>
                  </div>
                {/if}
              </Card>
            {/each}
          {/if}
        </div>
      </div>
    {:else}
      <div class="space-y-4">
        <Card class="space-y-3 p-4">
          <div class="flex items-center justify-between">
            <div>
              <div class="text-xs font-semibold">Add Userscript (.user.js)</div>
              <div class="text-2xs text-sc-fg-muted">
                Supports @match, @include, @exclude, @run-at, GM_info, GM_addStyle, and scoped SQLite GM_getValue/GM_setValue.
              </div>
            </div>
            <Button variant="primary" size="sm" disabled={busy} onclick={handleSaveUserscript}>
              Save Userscript
            </Button>
          </div>
          <textarea
            rows={9}
            bind:value={scriptSource}
            class="w-full rounded border border-sc-border bg-sc-bg p-3 font-mono text-xs text-sc-fg focus:border-sc-border-strong focus:outline-none"
          ></textarea>
        </Card>

        <div class="space-y-2">
          {#each userscripts as s (s.id)}
            <Card class="flex items-center justify-between p-3.5">
              <div>
                <div class="flex items-center gap-2">
                  <span class="text-xs font-semibold">{s.name}</span>
                  <Badge tone="neutral">v{s.version}</Badge>
                </div>
                <div class="mt-0.5 font-mono text-2xs text-sc-fg-muted">{s.namespace}</div>
              </div>
              <div class="flex items-center gap-2">
                <Toggle
                  checked={s.enabled}
                  onchange={async (next) => {
                    await api.saveUserscript(s.id, s.source_code, next);
                    await loadAll();
                  }}
                  label={`Toggle ${s.name}`}
                />
                <Button
                  variant="danger"
                  size="xs"
                  onclick={async () => {
                    await api.deleteUserscript(s.id);
                    await loadAll();
                  }}
                >
                  <Trash2 class="h-3 w-3" />
                </Button>
              </div>
            </Card>
          {/each}
        </div>
      </div>
    {/if}
  </div>
</div>
