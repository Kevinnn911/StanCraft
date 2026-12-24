<!-- File: apps/stancraft/ui/src/components/Sidebar.svelte -->
<script lang="ts">
  import { Activity, ArrowDownCircle, HardDrive, Layers, Settings } from "@lucide/svelte";
  import type { StorageMode } from "../lib/tauri";
  import type { NavSection } from "../types/nav";

  export interface Props {
    active: NavSection;
    onselect: (section: NavSection) => void;
    totalCount: number;
    runningCount: number;
    updatesCount: number;
    storageMode: StorageMode;
  }

  let { active, onselect, totalCount, runningCount, updatesCount, storageMode }: Props = $props();

  function btnClass(id: NavSection): string {
    return `flex w-full items-center justify-between rounded px-2.5 py-1.5 text-xs transition-colors ${
      active === id
        ? "bg-sc-active font-medium text-sc-fg"
        : "text-sc-fg-secondary hover:bg-sc-hover hover:text-sc-fg"
    }`;
  }
</script>

<aside class="flex w-52 shrink-0 flex-col justify-between border-r border-sc-border bg-sc-bg p-3">
  <div class="space-y-5">
    <div>
      <div class="mb-1.5 px-2 font-mono text-2xs uppercase tracking-wider text-sc-fg-muted">
        Suite
      </div>
      <nav class="space-y-0.5">
        <button type="button" onclick={() => onselect("all")} class={btnClass("all")}>
          <span class="flex items-center gap-2">
            <Layers class="h-3.5 w-3.5" />
            <span>All Apps</span>
          </span>
          <span class="font-mono text-2xs text-sc-fg-muted">{totalCount}</span>
        </button>
        <button type="button" onclick={() => onselect("running")} class={btnClass("running")}>
          <span class="flex items-center gap-2">
            <Activity class="h-3.5 w-3.5" />
            <span>Running</span>
          </span>
          <span class="font-mono text-2xs text-sc-fg-muted">{runningCount}</span>
        </button>
        <button type="button" onclick={() => onselect("updates")} class={btnClass("updates")}>
          <span class="flex items-center gap-2">
            <ArrowDownCircle class="h-3.5 w-3.5" />
            <span>Updates</span>
          </span>
          <span class="font-mono text-2xs text-sc-fg-muted">{updatesCount}</span>
        </button>
      </nav>
    </div>

    <div>
      <div class="mb-1.5 px-2 font-mono text-2xs uppercase tracking-wider text-sc-fg-muted">
        System
      </div>
      <nav class="space-y-0.5">
        <button type="button" onclick={() => onselect("storage")} class={btnClass("storage")}>
          <span class="flex items-center gap-2">
            <HardDrive class="h-3.5 w-3.5" />
            <span>Storage</span>
          </span>
        </button>
        <button type="button" onclick={() => onselect("settings")} class={btnClass("settings")}>
          <span class="flex items-center gap-2">
            <Settings class="h-3.5 w-3.5" />
            <span>Settings</span>
          </span>
        </button>
      </nav>
    </div>
  </div>

  <div class="rounded border border-sc-border bg-sc-surface px-2.5 py-2">
    <div class="font-mono text-2xs uppercase tracking-wider text-sc-fg-muted">Data Root</div>
    <div class="mt-0.5 text-xs font-medium text-sc-fg">
      {storageMode === "portable" ? "Portable Mode" : "Windows AppData"}
    </div>
  </div>
</aside>
