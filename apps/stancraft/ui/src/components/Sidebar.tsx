// File: apps/stancraft/ui/src/components/Sidebar.tsx

import { Activity, ArrowDownCircle, HardDrive, Layers, Settings } from "lucide-react";
import type { StorageMode } from "../lib/tauri";

export type NavSection = "all" | "running" | "updates" | "storage" | "settings";

export interface SidebarProps {
  active: NavSection;
  onSelect: (section: NavSection) => void;
  totalCount: number;
  runningCount: number;
  updatesCount: number;
  storageMode: StorageMode;
}

export function Sidebar({
  active,
  onSelect,
  totalCount,
  runningCount,
  updatesCount,
  storageMode,
}: SidebarProps): JSX.Element {
  const navBtn = (
    id: NavSection,
    label: string,
    icon: JSX.Element,
    count?: number,
  ): JSX.Element => (
    <button
      key={id}
      type="button"
      onClick={() => onSelect(id)}
      className={`flex w-full items-center justify-between rounded px-2.5 py-1.5 text-xs transition-colors ${
        active === id
          ? "bg-sc-active font-medium text-sc-fg"
          : "text-sc-fg-secondary hover:bg-sc-hover hover:text-sc-fg"
      }`}
    >
      <span className="flex items-center gap-2">
        {icon}
        <span>{label}</span>
      </span>
      {count !== undefined ? (
        <span className="font-mono text-2xs text-sc-fg-muted">{count}</span>
      ) : null}
    </button>
  );

  return (
    <aside className="flex w-52 shrink-0 flex-col justify-between border-r border-sc-border bg-sc-bg p-3">
      <div className="space-y-5">
        <div>
          <div className="mb-1.5 px-2 font-mono text-2xs uppercase tracking-wider text-sc-fg-muted">
            Suite
          </div>
          <nav className="space-y-0.5">
            {navBtn("all", "All Apps", <Layers className="h-3.5 w-3.5" />, totalCount)}
            {navBtn("running", "Running", <Activity className="h-3.5 w-3.5" />, runningCount)}
            {navBtn(
              "updates",
              "Updates",
              <ArrowDownCircle className="h-3.5 w-3.5" />,
              updatesCount,
            )}
          </nav>
        </div>

        <div>
          <div className="mb-1.5 px-2 font-mono text-2xs uppercase tracking-wider text-sc-fg-muted">
            System
          </div>
          <nav className="space-y-0.5">
            {navBtn("storage", "Storage", <HardDrive className="h-3.5 w-3.5" />)}
            {navBtn("settings", "Settings", <Settings className="h-3.5 w-3.5" />)}
          </nav>
        </div>
      </div>

      <div className="rounded border border-sc-border bg-sc-surface px-2.5 py-2">
        <div className="font-mono text-2xs uppercase tracking-wider text-sc-fg-muted">
          Data Root
        </div>
        <div className="mt-0.5 text-xs font-medium text-sc-fg">
          {storageMode === "portable" ? "Portable Mode" : "Windows AppData"}
        </div>
      </div>
    </aside>
  );
}
