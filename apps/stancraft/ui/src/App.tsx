// File: apps/stancraft/ui/src/App.tsx

import { useCallback, useEffect, useMemo, useState } from "react";
import { Plus, RefreshCw } from "lucide-react";
import { Button, CommandDialog, type CommandItem, useTheme } from "@stancraft/ui";
import {
  formatBytes,
  tauriApi,
  type DownloadProgressPayload,
  type ReleaseCheckResult,
  type StanCraftApi,
  type SuiteSnapshot,
} from "./lib/tauri";
import { Titlebar } from "./components/Titlebar";
import { Sidebar, type NavSection } from "./components/Sidebar";
import { AppCard } from "./components/AppCard";
import { AddAppModal } from "./components/AddAppModal";
import { StoragePanel } from "./components/StoragePanel";
import { SettingsPanel } from "./components/SettingsPanel";

export function App({ api = tauriApi }: { api?: StanCraftApi }): JSX.Element {
  const [snapshot, setSnapshot] = useState<SuiteSnapshot | null>(null);
  const [nav, setNav] = useState<NavSection>("all");
  const [commandOpen, setCommandOpen] = useState(false);
  const [addOpen, setAddOpen] = useState(false);
  const [updateChecks, setUpdateChecks] = useState<Record<string, ReleaseCheckResult>>({});
  const [checkingId, setCheckingId] = useState<string | null>(null);
  const [installingId, setInstallingId] = useState<string | null>(null);
  const [downloadProgress, setDownloadProgress] = useState<DownloadProgressPayload | null>(null);
  const [statusBanner, setStatusBanner] = useState<string | null>(null);

  useTheme(snapshot?.config.theme ?? "dark");

  const refreshSnapshot = useCallback(async () => {
    try {
      const next = await api.getSuiteSnapshot();
      setSnapshot(next);
    } catch (err) {
      setStatusBanner(`Failed to load suite state: ${String(err)}`);
    }
  }, [api]);

  useEffect(() => {
    void refreshSnapshot();
    const timer = window.setInterval(() => {
      void refreshSnapshot();
    }, 3000);
    return () => window.clearInterval(timer);
  }, [refreshSnapshot]);

  useEffect(() => {
    let active = true;
    let unlisten: (() => void) | null = null;
    void api
      .onDownloadProgress((payload) => {
        if (active) {
          setDownloadProgress(payload);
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
  }, [api]);

  useEffect(() => {
    const onKeyDown = (e: KeyboardEvent): void => {
      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "k") {
        e.preventDefault();
        setCommandOpen((prev) => !prev);
      }
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, []);

  const apps = useMemo(() => snapshot?.apps ?? [], [snapshot]);
  const runningApps = useMemo(() => apps.filter((a) => a.process.is_running), [apps]);
  const updatableApps = useMemo(
    () => apps.filter((a) => Boolean(updateChecks[a.entry.id]?.update_available)),
    [apps, updateChecks],
  );

  const visibleApps = useMemo(() => {
    if (nav === "running") {
      return runningApps;
    }
    if (nav === "updates") {
      return updatableApps;
    }
    return apps;
  }, [nav, apps, runningApps, updatableApps]);

  const handleLaunch = useCallback(
    async (appId: string) => {
      try {
        await api.launchApp(appId);
        setStatusBanner(`Launched ${appId}`);
        window.setTimeout(() => void refreshSnapshot(), 600);
      } catch (err) {
        setStatusBanner(String(err));
      }
    },
    [api, refreshSnapshot],
  );

  const handleStop = useCallback(
    async (appId: string) => {
      try {
        await api.stopApp(appId);
        setStatusBanner(`Stopped ${appId}`);
        window.setTimeout(() => void refreshSnapshot(), 400);
      } catch (err) {
        setStatusBanner(String(err));
      }
    },
    [api, refreshSnapshot],
  );

  const handleCheckUpdate = useCallback(
    async (appId: string) => {
      setCheckingId(appId);
      setStatusBanner(null);
      try {
        const res = await api.checkAppUpdate(appId);
        setUpdateChecks((prev) => ({ ...prev, [appId]: res }));
        setStatusBanner(
          res.update_available
            ? `Update v${res.latest_version} available for ${appId}`
            : `${appId} is up to date (v${res.latest_version})`,
        );
      } catch (err) {
        setStatusBanner(`Update check failed: ${String(err)}`);
      } finally {
        setCheckingId(null);
      }
    },
    [api],
  );

  const handleInstallUpdate = useCallback(
    async (appId: string, repo: string) => {
      setInstallingId(appId);
      setDownloadProgress(null);
      try {
        const out = await api.installGitHubApp({ repo, appId });
        setStatusBanner(
          `Installed ${appId} v${out.installed_version} (SHA-256 ${out.checksum_verified ? "verified" : out.sha256_hex.slice(0, 12)})`,
        );
        await refreshSnapshot();
      } catch (err) {
        setStatusBanner(`Install failed: ${String(err)}`);
      } finally {
        setInstallingId(null);
        setDownloadProgress(null);
      }
    },
    [api, refreshSnapshot],
  );

  const commandItems = useMemo<CommandItem[]>(() => {
    const items: CommandItem[] = apps.map((card) => ({
      id: `launch-${card.entry.id}`,
      label: `Launch ${card.entry.name}`,
      description: card.entry.tagline,
      group: "Apps",
      onSelect: () => void handleLaunch(card.entry.id),
    }));
    items.push(
      {
        id: "add-app",
        label: "Add Application (Local or GitHub)",
        group: "Actions",
        onSelect: () => setAddOpen(true),
      },
      {
        id: "nav-storage",
        label: "Open Storage & Portability Settings",
        group: "System",
        onSelect: () => setNav("storage"),
      },
      {
        id: "nav-settings",
        label: "Open Suite Theme & Tray Settings",
        group: "System",
        onSelect: () => setNav("settings"),
      },
    );
    return items;
  }, [apps, handleLaunch]);

  const totalSuiteRam = runningApps.reduce((acc, a) => acc + a.process.memory_bytes, 0);

  return (
    <div className="flex h-screen flex-col overflow-hidden bg-sc-bg text-sc-fg">
      <Titlebar
        onOpenCommand={() => setCommandOpen(true)}
        onMinimize={() => void api.windowMinimize()}
        onToggleMaximize={() => void api.windowToggleMaximize()}
        onCloseOrTray={() => void api.windowCloseOrTray()}
      />

      <div className="flex min-h-0 flex-1">
        <Sidebar
          active={nav}
          onSelect={setNav}
          totalCount={apps.length}
          runningCount={runningApps.length}
          updatesCount={updatableApps.length}
          storageMode={snapshot?.paths.storage_mode ?? "portable"}
        />

        <main className="flex min-w-0 flex-1 flex-col overflow-hidden">
          {downloadProgress ? (
            <div className="border-b border-sc-border bg-sc-surface px-5 py-2 text-2xs font-mono text-sc-fg-secondary">
              Downloading {downloadProgress.app_id}: {formatBytes(downloadProgress.downloaded_bytes)}
              {downloadProgress.total_bytes
                ? ` / ${formatBytes(downloadProgress.total_bytes)}`
                : ""}
            </div>
          ) : null}

          {statusBanner ? (
            <div className="flex items-center justify-between border-b border-sc-border bg-sc-surface px-5 py-1.5 text-2xs font-mono text-sc-fg-secondary">
              <span className="truncate">{statusBanner}</span>
              <button
                type="button"
                className="ml-3 text-sc-fg-muted hover:text-sc-fg"
                onClick={() => setStatusBanner(null)}
              >
                Dismiss
              </button>
            </div>
          ) : null}

          <div className="flex-1 overflow-y-auto p-5">
            {nav === "storage" && snapshot ? (
              <StoragePanel
                paths={snapshot.paths}
                beyondcraftRunning={snapshot.beyondcraft_running}
                onOpenDataFolder={() => void api.openDataFolder()}
                onSwitchStorage={async (target, copyData, stopRunning) => {
                  await api.switchSuiteStorage(target, copyData, stopRunning);
                  await refreshSnapshot();
                }}
              />
            ) : nav === "settings" && snapshot ? (
              <SettingsPanel
                config={snapshot.config}
                onUpdateConfig={async (next) => {
                  await api.updateSuiteConfig(next);
                  await refreshSnapshot();
                }}
              />
            ) : (
              <div>
                <div className="mb-4 flex items-center justify-between">
                  <div>
                    <h1 className="text-sm font-semibold text-sc-fg">
                      {nav === "running"
                        ? "Running Processes"
                        : nav === "updates"
                          ? "Available Updates"
                          : "Installed & Suite Applications"}
                    </h1>
                    <p className="mt-0.5 text-xs text-sc-fg-muted">
                      Open-source workspace managed from {snapshot?.paths.suite_root ?? "..."}
                    </p>
                  </div>

                  <div className="flex items-center gap-2">
                    <Button variant="secondary" size="sm" onClick={() => void refreshSnapshot()}>
                      <RefreshCw className="h-3 w-3" />
                      <span>Refresh</span>
                    </Button>
                    <Button variant="primary" size="sm" onClick={() => setAddOpen(true)}>
                      <Plus className="h-3.5 w-3.5" />
                      <span>Add App</span>
                    </Button>
                  </div>
                </div>

                {visibleApps.length === 0 ? (
                  <div className="rounded-md border border-dashed border-sc-border p-10 text-center text-xs text-sc-fg-muted">
                    No applications match this view.
                  </div>
                ) : (
                  <div className="grid grid-cols-1 gap-3 lg:grid-cols-2">
                    {visibleApps.map((card) => (
                      <AppCard
                        key={card.entry.id}
                        card={card}
                        updateCheck={updateChecks[card.entry.id]}
                        checking={checkingId === card.entry.id}
                        installing={installingId === card.entry.id}
                        onLaunch={(id) => void handleLaunch(id)}
                        onStop={(id) => void handleStop(id)}
                        onOpenFolder={(id) => void api.openAppFolder(id)}
                        onCheckUpdate={(id) => void handleCheckUpdate(id)}
                        onInstallUpdate={(id, repo) => void handleInstallUpdate(id, repo)}
                        onRevertOriginal={async (id) => {
                          await api.revertAppToOriginal(id);
                          setStatusBanner(`Reverted ${id} to original local binary.`);
                          await refreshSnapshot();
                        }}
                        onDelete={async (id) => {
                          await api.deleteApp(id);
                          setStatusBanner(`Removed ${id} from StanCraft catalog.`);
                          await refreshSnapshot();
                        }}
                      />
                    ))}
                  </div>
                )}
              </div>
            )}
          </div>

          <footer className="flex h-7 shrink-0 items-center justify-between border-t border-sc-border bg-sc-surface px-4 font-mono text-2xs text-sc-fg-muted">
            <span>
              SUITE TELEMETRY · {runningApps.length} active · {formatBytes(totalSuiteRam)} RAM
            </span>
            <span className="truncate">
              {snapshot?.paths.storage_mode === "portable" ? "Portable" : "AppData"}:{" "}
              {snapshot?.paths.data_root ?? "..."}
            </span>
          </footer>
        </main>
      </div>

      <CommandDialog open={commandOpen} onClose={() => setCommandOpen(false)} items={commandItems} />

      <AddAppModal
        open={addOpen}
        onClose={() => setAddOpen(false)}
        onAddLocal={async (input) => {
          await api.addLocalApp(input);
          await refreshSnapshot();
        }}
        onPreviewGitHub={(repo) => api.previewGitHubRepo(repo)}
        onInstallGitHub={async (args) => {
          const out = await api.installGitHubApp(args);
          await refreshSnapshot();
          return out;
        }}
        onLaunchInstaller={async (installerPath) => {
          await api.launchExternalInstaller(installerPath);
        }}
      />
    </div>
  );
}
