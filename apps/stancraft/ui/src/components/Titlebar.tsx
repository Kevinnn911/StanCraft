// File: apps/stancraft/ui/src/components/Titlebar.tsx

import { Minus, Search, Square, X } from "lucide-react";
import { Kbd } from "@stancraft/ui";
import stancraftIcon from "../assets/stancraft-icon.png";

export interface TitlebarProps {
  onOpenCommand: () => void;
  onMinimize: () => void;
  onToggleMaximize: () => void;
  onCloseOrTray: () => void;
}

export function Titlebar({
  onOpenCommand,
  onMinimize,
  onToggleMaximize,
  onCloseOrTray,
}: TitlebarProps): JSX.Element {
  return (
    <header
      data-tauri-drag-region
      className="flex h-10 shrink-0 items-center justify-between border-b border-sc-border bg-sc-bg px-3"
    >
      <div data-tauri-drag-region className="flex items-center gap-2">
        <img
          src={stancraftIcon}
          alt="StanCraft"
          className="h-5 w-5 shrink-0 rounded object-contain ring-1 ring-sc-border-strong"
        />
        <span data-tauri-drag-region className="text-xs font-semibold tracking-tight text-sc-fg">
          StanCraft
        </span>
        <span className="font-mono text-2xs text-sc-fg-muted">SUITE HUB</span>
      </div>

      <button
        type="button"
        onClick={onOpenCommand}
        className="flex h-7 w-72 items-center justify-between rounded border border-sc-border bg-sc-surface px-2.5 text-xs text-sc-fg-muted transition-colors hover:border-sc-border-strong hover:text-sc-fg"
      >
        <span className="flex items-center gap-1.5">
          <Search className="h-3.5 w-3.5" />
          <span>Search apps or commands...</span>
        </span>
        <Kbd>Ctrl+K</Kbd>
      </button>

      <div className="flex items-center gap-0.5">
        <button
          type="button"
          aria-label="Minimize window"
          onClick={onMinimize}
          className="flex h-7 w-8 items-center justify-center rounded text-sc-fg-secondary hover:bg-sc-hover hover:text-sc-fg"
        >
          <Minus className="h-3.5 w-3.5" />
        </button>
        <button
          type="button"
          aria-label="Maximize window"
          onClick={onToggleMaximize}
          className="flex h-7 w-8 items-center justify-center rounded text-sc-fg-secondary hover:bg-sc-hover hover:text-sc-fg"
        >
          <Square className="h-3 w-3" />
        </button>
        <button
          type="button"
          aria-label="Close to tray"
          onClick={onCloseOrTray}
          className="flex h-7 w-8 items-center justify-center rounded text-sc-fg-secondary hover:bg-sc-hover hover:text-sc-err"
        >
          <X className="h-3.5 w-3.5" />
        </button>
      </div>
    </header>
  );
}
