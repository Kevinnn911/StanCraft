// File: apps/stancraft/ui/src/components/AppCard.tsx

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
} from "lucide-react";
import { Badge, Button, Card } from "@stancraft/ui";
import { formatBytes, type AppRuntimeCard, type ReleaseCheckResult } from "../lib/tauri";
import beyondcraftIcon from "../assets/beyondcraft-icon.png";

export interface AppCardProps {
  card: AppRuntimeCard;
  updateCheck?: ReleaseCheckResult;
  checking: boolean;
  installing: boolean;
  onLaunch: (appId: string) => void;
  onStop: (appId: string) => void;
  onOpenFolder: (appId: string) => void;
  onCheckUpdate: (appId: string) => void;
  onInstallUpdate: (appId: string, repo: string) => void;
  onRevertOriginal: (appId: string) => void;
  onDelete: (appId: string) => void;
}

function renderAppIcon(appId: string, iconKey: string): JSX.Element {
  if (appId === "beyondcraft") {
    return (
      <img
        src={beyondcraftIcon}
        alt="BeyondCraft"
        className="h-7 w-7 rounded object-contain"
      />
    );
  }
  switch (iconKey) {
    case "globe":
      return <Globe className="h-4 w-4" />;
    case "wrench":
      return <Wrench className="h-4 w-4" />;
    case "terminal":
      return <Terminal className="h-4 w-4" />;
    default:
      return <Box className="h-4 w-4" />;
  }
}

export function AppCard({
  card,
  updateCheck,
  checking,
  installing,
  onLaunch,
  onStop,
  onOpenFolder,
  onCheckUpdate,
  onInstallUpdate,
  onRevertOriginal,
  onDelete,
}: AppCardProps): JSX.Element {
  const { entry, exists_on_disk, disk_bytes, process } = card;
  const hasUpdate = Boolean(updateCheck?.update_available);
  const canRevert =
    entry.original_executable_path !== null &&
    entry.original_executable_path !== entry.executable_path;

  return (
    <Card className="flex flex-col justify-between p-4 hover:border-sc-border-strong">
      <div>
        <div className="flex items-start justify-between gap-3">
          <div className="flex items-center gap-2.5">
            <div className="flex h-8 w-8 shrink-0 items-center justify-center overflow-hidden rounded border border-sc-border-strong bg-sc-bg text-sc-fg">
              {renderAppIcon(entry.id, entry.icon_key)}
            </div>
            <div className="min-w-0">
              <div className="flex items-center gap-2">
                <h3 className="truncate text-sm font-semibold text-sc-fg">{entry.name}</h3>
                <Badge tone="neutral">v{entry.installed_version}</Badge>
              </div>
              <div className="mt-0.5 flex flex-wrap items-center gap-2 text-2xs text-sc-fg-muted">
                {process.is_running ? (
                  <span className="inline-flex items-center gap-1 font-mono text-sc-ok">
                    <span className="h-1.5 w-1.5 rounded-full bg-sc-ok" />
                    Running · {formatBytes(process.memory_bytes)} RAM
                  </span>
                ) : exists_on_disk ? (
                  <span className="font-mono">Ready · {formatBytes(disk_bytes)}</span>
                ) : (
                  <span className="font-mono text-sc-warn">Binary not built yet</span>
                )}
                {entry.cli_path ? <Badge tone="neutral">CLI</Badge> : null}
              </div>
            </div>
          </div>

          <Badge tone={hasUpdate ? "warn" : "neutral"}>
            {hasUpdate && updateCheck ? `v${updateCheck.latest_version} available` : entry.category}
          </Badge>
        </div>

        <p className="mt-3 text-xs leading-relaxed text-sc-fg-secondary">{entry.tagline}</p>

        <div
          data-selectable="true"
          className="mt-2 truncate font-mono text-2xs text-sc-fg-muted"
          title={entry.executable_path}
        >
          {entry.executable_path}
        </div>
      </div>

      <div className="mt-4 flex flex-wrap items-center justify-between gap-2 border-t border-sc-border pt-3">
        <div className="flex items-center gap-1.5">
          <Button
            variant="primary"
            size="sm"
            disabled={!exists_on_disk}
            onClick={() => onLaunch(entry.id)}
          >
            <Play className="h-3 w-3" />
            <span>{process.is_running ? "Focus / New" : "Launch"}</span>
          </Button>
          {process.is_running ? (
            <Button variant="danger" size="sm" onClick={() => onStop(entry.id)}>
              <Square className="h-3 w-3" />
              <span>Stop</span>
            </Button>
          ) : null}
        </div>

        <div className="flex items-center gap-1">
          {entry.github_repo && hasUpdate ? (
            <Button
              variant="secondary"
              size="xs"
              disabled={installing}
              onClick={() => onInstallUpdate(entry.id, entry.github_repo!)}
            >
              <Download className="h-3 w-3" />
              <span>{installing ? "Installing..." : "Update"}</span>
            </Button>
          ) : entry.github_repo ? (
            <Button
              variant="ghost"
              size="xs"
              disabled={checking}
              onClick={() => onCheckUpdate(entry.id)}
            >
              <RefreshCw className={`h-3 w-3 ${checking ? "animate-spin" : ""}`} />
              <span>Check Upd</span>
            </Button>
          ) : null}

          {canRevert ? (
            <Button
              variant="ghost"
              size="xs"
              title="Revert to original local executable"
              onClick={() => onRevertOriginal(entry.id)}
            >
              <RotateCcw className="h-3 w-3" />
            </Button>
          ) : null}

          <Button
            variant="ghost"
            size="xs"
            title="Open containing folder"
            onClick={() => onOpenFolder(entry.id)}
          >
            <FolderOpen className="h-3 w-3" />
          </Button>

          {entry.id !== "beyondcraft" ? (
            <Button
              variant="ghost"
              size="xs"
              title="Remove from launcher"
              onClick={() => onDelete(entry.id)}
            >
              <Trash2 className="h-3 w-3" />
            </Button>
          ) : null}
        </div>
      </div>
    </Card>
  );
}
