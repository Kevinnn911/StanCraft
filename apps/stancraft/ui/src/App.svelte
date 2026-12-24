<!-- File: apps/stancraft/ui/src/App.svelte -->
<script lang="ts">
  import { Plus, RefreshCw } from "@lucide/svelte";
  import { Button, CommandDialog, bindThemeEffect, type CommandItem } from "@stancraft/ui";
  import {
    formatBytes,
    tauriApi,
    type DownloadProgressPayload,
    type ReleaseCheckResult,
    type StanCraftApi,
    type SuiteSnapshot,
  } from "./lib/tauri";
  import type { NavSection } from "./types/nav";
  import Titlebar from "./components/Titlebar.svelte";
  import Sidebar from "./components/Sidebar.svelte";
  import AppCard from "./components/AppCard.svelte";
  import AddAppModal from "./components/AddAppModal.svelte";
  import StoragePanel from "./components/StoragePanel.svelte";
  import SettingsPanel from "./components/SettingsPanel.svelte";

  let { api = tauriApi }: { api?: StanCraftApi } = $props();

  let snapshot = $state<SuiteSnapshot | null>(null);
  let nav = $state<NavSection>("all");
  let commandOpen = $state(false);
  let addOpen = $state(false);
  let updateChecks = $state<Record<string, ReleaseCheckResult>>({});
  let checkingId = $state<string | null>(null);
  let installingId = $state<string | null>(null);
  let downloadProgress = $state<DownloadProgressPayload | null>(null);
  let statusBanner = $state<string | null>(null);

  bindThemeEffect(() => snapshot?.config.theme ?? "dark");

  async function refreshSnapshot(): Promise<void> {
    try {
      snapshot = await api.getSuiteSnapshot();
    } catch (err) {
      statusBanner = `Failed to load suite state: ${String(err)}`;
    }
  }

  $effect(() => {
    void refreshSnapshot();
    const timer = window.setInterval(() => {
      void refreshSnapshot();
    }, 3000);
    return () => window.clearInterval(timer);
  });

  $effect(() => {
    let active = true;
    let unlisten: (() => void) | null = null;
    void api
      .onDownloadProgress((payload) => {
        if (active) {
          downloadProgress = payload;
        }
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

  $effect(() => {
    const onKeyDown = (e: KeyboardEvent): void => {
      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "k") {
        e.preventDefault();
        commandOpen = !commandOpen;
      }
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  });

  let apps = $derived(snapshot?.apps ?? []);
  let runningApps = $derived(apps.filter((a) => a.process.is_running));
  let updatableApps = $derived(
    apps.filter((a) => Boolean(updateChecks[a.entry.id]?.update_available)),
  );
  let visibleApps = $derived(
    nav === "running" ? runningApps : nav === "updates" ? updatableApps : apps,
  );
  let totalSuiteRam = $derived(
    runningApps.reduce((acc, a) => acc + a.process.memory_bytes, 0),
  );

  async function handleLaunch(appId: string): Promise<void> {
    try {
      await api.launchApp(appId);
      statusBanner = `Launched ${appId}`;
      window.setTimeout(() => void refreshSnapshot(), 600);
    } catch (err) {
      statusBanner = String(err);
    }
  }

  async function handleStop(appId: string): Promise<void> {
    try {
      await api.stopApp(appId);
      statusBanner = `Stopped ${appId}`;
      window.setTimeout(() => void refreshSnapshot(), 400);
    } catch (err) {
      statusBanner = String(err);
    }
  }

  async function handleCheckUpdate(appId: string): Promise<void> {
    checkingId = appId;
    statusBanner = null;
    try {
      const res = await api.checkAppUpdate(appId);
      updateChecks = { ...updateChecks, [appId]: res };
      statusBanner = res.update_available
        ? `Update v${res.latest_version} available for ${appId}`
        : `${appId} is up to date (v${res.latest_version})`;
    } catch (err) {
      statusBanner = `Update check failed: ${String(err)}`;
    } finally {
      checkingId = null;
    }
  }

  async function handleInstallUpdate(appId: string, repo: string): Promise<void> {
    installingId = appId;
    downloadProgress = null;
    try {
      const out = await api.installGitHubApp({ repo, appId });
      statusBanner = `Installed ${appId} v${out.installed_version} (SHA-256 ${
        out.checksum_verified ? "verified" : out.sha256_hex.slice(0, 12)
      })`;
      await refreshSnapshot();
    } catch (err) {
      statusBanner = `Install failed: ${String(err)}`;
    } finally {
      installingId = null;
      downloadProgress = null;
    }
  }

  let commandItems = $derived.by<CommandItem[]>(() => [
    ...apps.map((card) => ({
      id: `launch-${card.entry.id}`,
      label: `Launch ${card.entry.name}`,
      description: card.entry.tagline,
      group: "Apps",
      onSelect: () => void handleLaunch(card.entry.id),
    })),
    {
      id: "add-app",
      label: "Add Application (Local or GitHub)",
      group: "Actions",
      onSelect: () => {
        addOpen = true;
      },
    },
    {
      id: "nav-storage",
      label: "Open Storage & Portability Settings",
      group: "System",
      onSelect: () => {
        nav = "storage";
      },
    },
    {
      id: "nav-settings",
      label: "Open Suite Theme & Tray Settings",
      group: "System",
      onSelect: () => {
        nav = "settings";
      },
    },
  ]);
</script>

<div class="flex h-screen flex-col overflow-hidden bg-sc-bg text-sc-fg">
  <Titlebar
    onopencommand={() => {
      commandOpen = true;
    }}
    onminimize={() => void api.windowMinimize()}
    ontogglemaximize={() => void api.windowToggleMaximize()}
    oncloseortray={() => void api.windowCloseOrTray()}
  />

  <div class="flex min-h-0 flex-1">
    <Sidebar
      active={nav}
      onselect={(section) => {
        nav = section;
      }}
      totalCount={apps.length}
      runningCount={runningApps.length}
      updatesCount={updatableApps.length}
      storageMode={snapshot?.paths.storage_mode ?? "portable"}
    />

    <main class="flex min-w-0 flex-1 flex-col overflow-hidden">
      {#if downloadProgress}
        <div class="border-b border-sc-border bg-sc-surface px-5 py-2 font-mono text-2xs text-sc-fg-secondary">
          Downloading {downloadProgress.app_id}: {formatBytes(downloadProgress.downloaded_bytes)}
          {downloadProgress.total_bytes ? ` / ${formatBytes(downloadProgress.total_bytes)}` : ""}
        </div>
      {/if}

      {#if statusBanner}
        <div class="flex items-center justify-between border-b border-sc-border bg-sc-surface px-5 py-1.5 font-mono text-2xs text-sc-fg-secondary">
          <span class="truncate">{statusBanner}</span>
          <button
            type="button"
            class="ml-3 text-sc-fg-muted hover:text-sc-fg"
            onclick={() => {
              statusBanner = null;
            }}
          >
            Dismiss
          </button>
        </div>
      {/if}

      <div class="flex-1 overflow-y-auto p-5">
        {#if nav === "storage" && snapshot}
          <StoragePanel
            paths={snapshot.paths}
            beyondcraftRunning={snapshot.beyondcraft_running}
            onopendatafolder={() => void api.openDataFolder()}
            onswitchstorage={async (target, copyData, stopRunning) => {
              await api.switchSuiteStorage(target, copyData, stopRunning);
              await refreshSnapshot();
            }}
          />
        {:else if nav === "settings" && snapshot}
          <SettingsPanel
            config={snapshot.config}
            onupdateconfig={async (next) => {
              await api.updateSuiteConfig(next);
              await refreshSnapshot();
            }}
          />
        {:else}
          <div>
            <div class="mb-4 flex items-center justify-between">
              <div>
                <h1 class="text-sm font-semibold text-sc-fg">
                  {nav === "running"
                    ? "Running Processes"
                    : nav === "updates"
                      ? "Available Updates"
                      : "Installed & Suite Applications"}
                </h1>
                <p class="mt-0.5 text-xs text-sc-fg-muted">
                  Open-source workspace managed from {snapshot?.paths.suite_root ?? "..."}
                </p>
              </div>

              <div class="flex items-center gap-2">
                <Button variant="secondary" size="sm" onclick={() => void refreshSnapshot()}>
                  <RefreshCw class="h-3 w-3" />
                  <span>Refresh</span>
                </Button>
                <Button
                  variant="primary"
                  size="sm"
                  onclick={() => {
                    addOpen = true;
                  }}
                >
                  <Plus class="h-3.5 w-3.5" />
                  <span>Add App</span>
                </Button>
              </div>
            </div>

            {#if visibleApps.length === 0}
              <div class="rounded-md border border-dashed border-sc-border p-10 text-center text-xs text-sc-fg-muted">
                No applications match this view.
              </div>
            {:else}
              <div class="grid grid-cols-1 gap-3 lg:grid-cols-2">
                {#each visibleApps as card (card.entry.id)}
                  <AppCard
                    {card}
                    updateCheck={updateChecks[card.entry.id]}
                    checking={checkingId === card.entry.id}
                    installing={installingId === card.entry.id}
                    onlaunch={(id) => void handleLaunch(id)}
                    onstop={(id) => void handleStop(id)}
                    onopenfolder={(id) => void api.openAppFolder(id)}
                    oncheckupdate={(id) => void handleCheckUpdate(id)}
                    oninstallupdate={(id, repo) => void handleInstallUpdate(id, repo)}
                    onrevertoriginal={async (id) => {
                      await api.revertAppToOriginal(id);
                      statusBanner = `Reverted ${id} to original local binary.`;
                      await refreshSnapshot();
                    }}
                    ondelete={async (id) => {
                      await api.deleteApp(id);
                      statusBanner = `Removed ${id} from StanCraft catalog.`;
                      await refreshSnapshot();
                    }}
                  />
                {/each}
              </div>
            {/if}
          </div>
        {/if}
      </div>

      <footer class="flex h-7 shrink-0 items-center justify-between border-t border-sc-border bg-sc-surface px-4 font-mono text-2xs text-sc-fg-muted">
        <span>
          SUITE TELEMETRY · {runningApps.length} active · {formatBytes(totalSuiteRam)} RAM
        </span>
        <span class="truncate">
          {snapshot?.paths.storage_mode === "portable" ? "Portable" : "AppData"}:
          {snapshot?.paths.data_root ?? "..."}
        </span>
      </footer>
    </main>
  </div>

  <CommandDialog
    open={commandOpen}
    onclose={() => {
      commandOpen = false;
    }}
    items={commandItems}
  />

  <AddAppModal
    open={addOpen}
    onclose={() => {
      addOpen = false;
    }}
    onaddlocal={async (input) => {
      await api.addLocalApp(input);
      await refreshSnapshot();
    }}
    onpreviewgithub={(repo) => api.previewGitHubRepo(repo)}
    oninstallgithub={async (args) => {
      const out = await api.installGitHubApp(args);
      await refreshSnapshot();
      return out;
    }}
    onlaunchinstaller={async (installerPath) => {
      await api.launchExternalInstaller(installerPath);
    }}
  />
</div>
