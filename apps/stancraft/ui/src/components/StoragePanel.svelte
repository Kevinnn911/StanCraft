<!-- File: apps/stancraft/ui/src/components/StoragePanel.svelte -->
<script lang="ts">
  import { AlertTriangle, FolderOpen, HardDrive } from "@lucide/svelte";
  import { Badge, Button, Card, Toggle } from "@stancraft/ui";
  import type { StorageMode, SuitePaths } from "../lib/tauri";

  export interface Props {
    paths: SuitePaths;
    beyondcraftRunning: boolean;
    onopendatafolder: () => void;
    onswitchstorage: (target: StorageMode, copyData: boolean, stopRunning: boolean) => Promise<void>;
  }

  let { paths, beyondcraftRunning, onopendatafolder, onswitchstorage }: Props = $props();

  let copyExisting = $state(true);
  let busy = $state(false);
  let message = $state<string | null>(null);

  let targetMode = $derived<StorageMode>(
    paths.storage_mode === "portable" ? "appdata" : "portable",
  );

  async function handleSwitch(stopRunning: boolean): Promise<void> {
    busy = true;
    message = null;
    try {
      await onswitchstorage(targetMode, copyExisting, stopRunning);
      message = `Switched active storage root to ${targetMode.toUpperCase()} mode.`;
    } catch (err) {
      message = String(err);
    } finally {
      busy = false;
    }
  }
</script>

<div class="space-y-4">
  <div class="flex items-center justify-between">
    <div>
      <h2 class="text-sm font-semibold text-sc-fg">Suite Storage &amp; Portability</h2>
      <p class="mt-0.5 text-xs text-sc-fg-muted">
        Controls where StanCraft config, registry, downloaded apps, and BeyondCraft profiles live.
      </p>
    </div>
    <Button variant="secondary" onclick={onopendatafolder}>
      <FolderOpen class="h-3.5 w-3.5" />
      <span>Open Data Folder</span>
    </Button>
  </div>

  <Card class="p-4">
    <div class="flex items-center justify-between">
      <div class="flex items-center gap-2">
        <HardDrive class="h-4 w-4 text-sc-fg" />
        <span class="text-xs font-semibold text-sc-fg">Active Data Root</span>
      </div>
      <Badge tone="ok">{paths.storage_mode.toUpperCase()}</Badge>
    </div>

    <div class="mt-3 space-y-1.5 font-mono text-2xs text-sc-fg-secondary">
      <div data-selectable="true">Suite Root: {paths.suite_root}</div>
      <div data-selectable="true">Data Root: {paths.data_root}</div>
      <div data-selectable="true">Profiles: {paths.profiles_dir}</div>
      <div data-selectable="true">Managed Apps: {paths.apps_dir}</div>
    </div>
  </Card>

  <Card class="space-y-3 p-4">
    <div class="flex items-center justify-between">
      <div>
        <div class="text-xs font-semibold text-sc-fg">
          Switch to {targetMode === "appdata" ? "Windows AppData" : "Portable Workspace"}
        </div>
        <p class="mt-0.5 text-2xs text-sc-fg-muted">
          Non-destructive switch via .stancraft-root.json. Old data is never deleted.
        </p>
      </div>
      <div class="flex items-center gap-2">
        <span class="text-2xs text-sc-fg-secondary">Copy existing data</span>
        <Toggle
          checked={copyExisting}
          onchange={(next) => {
            copyExisting = next;
          }}
          label="Copy existing profiles and config"
        />
      </div>
    </div>

    {#if beyondcraftRunning}
      <div class="flex items-center justify-between rounded border border-sc-warn/50 bg-sc-bg p-3">
        <div class="flex items-center gap-2 text-xs text-sc-warn">
          <AlertTriangle class="h-4 w-4 shrink-0" />
          <span>
            BeyondCraft is currently running and holds SQLite/WebView2 locks. Stop it before switching.
          </span>
        </div>
        <Button variant="primary" size="sm" disabled={busy} onclick={() => void handleSwitch(true)}>
          Stop BeyondCraft &amp; Switch
        </Button>
      </div>
    {:else}
      <div>
        <Button variant="primary" size="sm" disabled={busy} onclick={() => void handleSwitch(false)}>
          {busy
            ? "Switching..."
            : `Switch to ${targetMode === "appdata" ? "AppData" : "Portable"} Mode`}
        </Button>
      </div>
    {/if}

    {#if message}
      <div class="font-mono text-2xs text-sc-fg-secondary">{message}</div>
    {/if}
  </Card>
</div>
