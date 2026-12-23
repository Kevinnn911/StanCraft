// File: apps/stancraft/ui/src/components/StoragePanel.tsx

import { useState } from "react";
import { AlertTriangle, FolderOpen, HardDrive } from "lucide-react";
import { Badge, Button, Card, Toggle } from "@stancraft/ui";
import type { StorageMode, SuitePaths } from "../lib/tauri";

export interface StoragePanelProps {
  paths: SuitePaths;
  beyondcraftRunning: boolean;
  onOpenDataFolder: () => void;
  onSwitchStorage: (target: StorageMode, copyData: boolean, stopRunning: boolean) => Promise<void>;
}

export function StoragePanel({
  paths,
  beyondcraftRunning,
  onOpenDataFolder,
  onSwitchStorage,
}: StoragePanelProps): JSX.Element {
  const [copyExisting, setCopyExisting] = useState(true);
  const [busy, setBusy] = useState(false);
  const [message, setMessage] = useState<string | null>(null);

  const targetMode: StorageMode = paths.storage_mode === "portable" ? "appdata" : "portable";

  const handleSwitch = async (stopRunning: boolean): Promise<void> => {
    setBusy(true);
    setMessage(null);
    try {
      await onSwitchStorage(targetMode, copyExisting, stopRunning);
      setMessage(`Switched active storage root to ${targetMode.toUpperCase()} mode.`);
    } catch (err) {
      setMessage(String(err));
    } finally {
      setBusy(false);
    }
  };

  return (
    <div className="space-y-4">
      <div className="flex items-center justify-between">
        <div>
          <h2 className="text-sm font-semibold text-sc-fg">Suite Storage & Portability</h2>
          <p className="mt-0.5 text-xs text-sc-fg-muted">
            Controls where StanCraft config, registry, downloaded apps, and BeyondCraft profiles live.
          </p>
        </div>
        <Button variant="secondary" onClick={onOpenDataFolder}>
          <FolderOpen className="h-3.5 w-3.5" />
          <span>Open Data Folder</span>
        </Button>
      </div>

      <Card className="p-4">
        <div className="flex items-center justify-between">
          <div className="flex items-center gap-2">
            <HardDrive className="h-4 w-4 text-sc-fg" />
            <span className="text-xs font-semibold text-sc-fg">Active Data Root</span>
          </div>
          <Badge tone="ok">{paths.storage_mode.toUpperCase()}</Badge>
        </div>

        <div className="mt-3 space-y-1.5 font-mono text-2xs text-sc-fg-secondary">
          <div data-selectable="true">Suite Root: {paths.suite_root}</div>
          <div data-selectable="true">Data Root: {paths.data_root}</div>
          <div data-selectable="true">Profiles: {paths.profiles_dir}</div>
          <div data-selectable="true">Managed Apps: {paths.apps_dir}</div>
        </div>
      </Card>

      <Card className="space-y-3 p-4">
        <div className="flex items-center justify-between">
          <div>
            <div className="text-xs font-semibold text-sc-fg">
              Switch to {targetMode === "appdata" ? "Windows AppData" : "Portable Workspace"}
            </div>
            <p className="mt-0.5 text-2xs text-sc-fg-muted">
              Non-destructive switch via .stancraft-root.json. Old data is never deleted.
            </p>
          </div>
          <div className="flex items-center gap-2">
            <span className="text-2xs text-sc-fg-secondary">Copy existing data</span>
            <Toggle
              checked={copyExisting}
              onChange={setCopyExisting}
              label="Copy existing profiles and config"
            />
          </div>
        </div>

        {beyondcraftRunning ? (
          <div className="flex items-center justify-between rounded border border-sc-warn/50 bg-sc-bg p-3">
            <div className="flex items-center gap-2 text-xs text-sc-warn">
              <AlertTriangle className="h-4 w-4 shrink-0" />
              <span>
                BeyondCraft is currently running and holds SQLite/WebView2 locks. Stop it before switching.
              </span>
            </div>
            <Button
              variant="primary"
              size="sm"
              disabled={busy}
              onClick={() => void handleSwitch(true)}
            >
              Stop BeyondCraft & Switch
            </Button>
          </div>
        ) : (
          <div>
            <Button variant="primary" size="sm" disabled={busy} onClick={() => void handleSwitch(false)}>
              {busy
                ? "Switching..."
                : `Switch to ${targetMode === "appdata" ? "AppData" : "Portable"} Mode`}
            </Button>
          </div>
        )}

        {message ? <div className="font-mono text-2xs text-sc-fg-secondary">{message}</div> : null}
      </Card>
    </div>
  );
}
