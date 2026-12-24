<!-- File: apps/stancraft/ui/src/components/AppCard.svelte -->
<script lang="ts">
  import {
    Box,
    Download,
    FolderOpen,
    Globe,
    Play,
    RefreshCw,
    RotateCcw,
    Square,
    Terminal,
    Trash2,
    Wrench,
  } from "@lucide/svelte";
  import { Badge, Button, Card } from "@stancraft/ui";
  import { formatBytes, type AppRuntimeCard, type ReleaseCheckResult } from "../lib/tauri";
  import beyondcraftIcon from "../assets/beyondcraft-icon.png";

  export interface Props {
    card: AppRuntimeCard;
    updateCheck?: ReleaseCheckResult;
    checking: boolean;
    installing: boolean;
    onlaunch: (appId: string) => void;
    onstop: (appId: string) => void;
    onopenfolder: (appId: string) => void;
    oncheckupdate: (appId: string) => void;
    oninstallupdate: (appId: string, repo: string) => void;
    onrevertoriginal: (appId: string) => void;
    ondelete: (appId: string) => void;
  }

  let {
    card,
    updateCheck,
    checking,
    installing,
    onlaunch,
    onstop,
    onopenfolder,
    oncheckupdate,
    oninstallupdate,
    onrevertoriginal,
    ondelete,
  }: Props = $props();

  let entry = $derived(card.entry);
  let proc = $derived(card.process);
  let hasUpdate = $derived(Boolean(updateCheck?.update_available));
  let canRevert = $derived(
    entry.original_executable_path !== null &&
      entry.original_executable_path !== entry.executable_path,
  );
</script>

<Card class="sc-card-lift flex flex-col justify-between p-4 hover:border-sc-border-strong">
  <div>
    <div class="flex items-start justify-between gap-3">
      <div class="flex items-center gap-2.5">
        <div class="flex h-8 w-8 shrink-0 items-center justify-center overflow-hidden rounded border border-sc-border-strong bg-sc-bg text-sc-fg">
          {#if entry.id === "beyondcraft"}
            <img
              src={beyondcraftIcon}
              alt="BeyondCraft"
              class="h-7 w-7 rounded object-contain"
            />
          {:else if entry.icon_key === "globe"}
            <Globe class="h-4 w-4" />
          {:else if entry.icon_key === "wrench"}
            <Wrench class="h-4 w-4" />
          {:else if entry.icon_key === "terminal"}
            <Terminal class="h-4 w-4" />
          {:else}
            <Box class="h-4 w-4" />
          {/if}
        </div>
        <div class="min-w-0">
          <div class="flex items-center gap-2">
            <h3 class="truncate text-sm font-semibold text-sc-fg">{entry.name}</h3>
            <Badge tone="neutral">v{entry.installed_version}</Badge>
          </div>
          <div class="mt-0.5 flex flex-wrap items-center gap-2 text-2xs text-sc-fg-muted">
            {#if proc.is_running}
              <span class="inline-flex items-center gap-1 font-mono text-sc-ok">
                <span class="h-1.5 w-1.5 rounded-full bg-sc-ok"></span>
                Running · {formatBytes(proc.memory_bytes)} RAM
              </span>
            {:else if card.exists_on_disk}
              <span class="font-mono">Ready · {formatBytes(card.disk_bytes)}</span>
            {:else}
              <span class="font-mono text-sc-warn">Binary not built yet</span>
            {/if}
            {#if entry.cli_path}
              <Badge tone="neutral">CLI</Badge>
            {/if}
          </div>
        </div>
      </div>

      <Badge tone={hasUpdate ? "warn" : "neutral"}>
        {hasUpdate && updateCheck ? `v${updateCheck.latest_version} available` : entry.category}
      </Badge>
    </div>

    <p class="mt-3 text-xs leading-relaxed text-sc-fg-secondary">{entry.tagline}</p>

    <div
      data-selectable="true"
      class="mt-2 truncate font-mono text-2xs text-sc-fg-muted"
      title={entry.executable_path}
    >
      {entry.executable_path}
    </div>
  </div>

  <div class="mt-4 flex flex-wrap items-center justify-between gap-2 border-t border-sc-border pt-3">
    <div class="flex items-center gap-1.5">
      <Button
        variant="primary"
        size="sm"
        disabled={!card.exists_on_disk}
        onclick={() => onlaunch(entry.id)}
      >
        <Play class="h-3 w-3" />
        <span>{proc.is_running ? "Focus / New" : "Launch"}</span>
      </Button>
      {#if proc.is_running}
        <Button variant="danger" size="sm" onclick={() => onstop(entry.id)}>
          <Square class="h-3 w-3" />
          <span>Stop</span>
        </Button>
      {/if}
    </div>

    <div class="flex items-center gap-1">
      {#if entry.github_repo && hasUpdate}
        <Button
          variant="secondary"
          size="xs"
          disabled={installing}
          onclick={() => entry.github_repo && oninstallupdate(entry.id, entry.github_repo)}
        >
          <Download class="h-3 w-3" />
          <span>{installing ? "Installing..." : "Update"}</span>
        </Button>
      {:else if entry.github_repo}
        <Button
          variant="ghost"
          size="xs"
          disabled={checking}
          onclick={() => oncheckupdate(entry.id)}
        >
          <RefreshCw class={`h-3 w-3 ${checking ? "animate-spin" : ""}`} />
          <span>Check Upd</span>
        </Button>
      {/if}

      {#if canRevert}
        <Button
          variant="ghost"
          size="xs"
          title="Revert to original local executable"
          onclick={() => onrevertoriginal(entry.id)}
        >
          <RotateCcw class="h-3 w-3" />
        </Button>
      {/if}

      <Button
        variant="ghost"
        size="xs"
        title="Open containing folder"
        onclick={() => onopenfolder(entry.id)}
      >
        <FolderOpen class="h-3 w-3" />
      </Button>

      {#if entry.id !== "beyondcraft"}
        <Button
          variant="ghost"
          size="xs"
          title="Remove from launcher"
          onclick={() => ondelete(entry.id)}
        >
          <Trash2 class="h-3 w-3" />
        </Button>
      {/if}
    </div>
  </div>
</Card>
