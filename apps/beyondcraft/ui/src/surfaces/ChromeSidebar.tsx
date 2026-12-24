// File: apps/beyondcraft/ui/src/surfaces/ChromeSidebar.tsx

import { useState } from "react";
import {
  Bookmark as BookmarkIcon,
  Clock,
  Columns2,
  Download,
  Globe,
  Layers,
  Pin,
  Plus,
  X,
} from "lucide-react";
import { Button, Input } from "@stancraft/ui";
import { formatRam, type BeyondCraftApi } from "../lib/tauri";
import type {
  Bookmark,
  BrowserWindowSnapshot,
  DownloadRecord,
  HistoryEntry,
} from "../types/browser";

export interface ChromeSidebarProps {
  snapshot: BrowserWindowSnapshot;
  bookmarks: Bookmark[];
  history: HistoryEntry[];
  downloads: DownloadRecord[];
  api: BeyondCraftApi;
}

export function ChromeSidebar({
  snapshot,
  bookmarks,
  history,
  downloads,
  api,
}: ChromeSidebarProps): JSX.Element {
  const [newWsName, setNewWsName] = useState("");
  const [creatingWs, setCreatingWs] = useState(false);

  const workspaceTabs = snapshot.tabs.filter(
    (t) => t.workspace_id === snapshot.active_workspace_id,
  );
  const pinnedTabs = workspaceTabs.filter((t) => t.is_pinned);
  const regularTabs = workspaceTabs.filter((t) => !t.is_pinned);

  if (snapshot.drawer !== "none") {
    const drawerTabs: { id: "bookmarks" | "history" | "downloads"; label: string }[] = [
      { id: "bookmarks", label: "Bookmarks" },
      { id: "history", label: "History" },
      { id: "downloads", label: "Downloads" },
    ];
    return (
      <div className="flex h-full flex-col border-r border-sc-border bg-sc-surface text-sc-fg">
        <div className="flex h-9 items-center justify-between border-b border-sc-border px-2">
          <div className="flex items-center gap-0.5">
            {drawerTabs.map((dt) => (
              <button
                key={dt.id}
                type="button"
                onClick={() => void api.setSidebarDrawer(snapshot.window_id, dt.id)}
                className={`rounded px-2 py-1 font-mono text-2xs transition-colors ${
                  snapshot.drawer === dt.id
                    ? "bg-sc-active font-medium text-sc-fg"
                    : "text-sc-fg-muted hover:text-sc-fg"
                }`}
              >
                {dt.label}
              </button>
            ))}
          </div>
          <button
            type="button"
            aria-label="Close library drawer"
            onClick={() => void api.setSidebarDrawer(snapshot.window_id, "none")}
            className="rounded p-1 text-sc-fg-muted hover:bg-sc-hover hover:text-sc-fg"
          >
            <X className="h-3.5 w-3.5" />
          </button>
        </div>

        <div className="flex-1 space-y-1 overflow-y-auto p-2">
          {snapshot.drawer === "bookmarks"
            ? bookmarks
                .filter((b) => !b.is_folder && b.url)
                .map((bm) => (
                  <button
                    key={bm.id}
                    type="button"
                    onClick={() =>
                      bm.url && void api.openTab({ windowId: snapshot.window_id, url: bm.url })
                    }
                    className="flex w-full items-center gap-2 rounded px-2 py-1.5 text-left text-xs text-sc-fg-secondary hover:bg-sc-hover hover:text-sc-fg"
                  >
                    <BookmarkIcon className="h-3 w-3 shrink-0" />
                    <span className="truncate">{bm.title}</span>
                  </button>
                ))
            : null}

          {snapshot.drawer === "history"
            ? history.map((h) => (
                <button
                  key={h.id}
                  type="button"
                  onClick={() => void api.openTab({ windowId: snapshot.window_id, url: h.url })}
                  className="flex w-full items-center gap-2 rounded px-2 py-1.5 text-left text-xs text-sc-fg-secondary hover:bg-sc-hover hover:text-sc-fg"
                >
                  <Clock className="h-3 w-3 shrink-0" />
                  <span className="truncate">{h.title || h.url}</span>
                </button>
              ))
            : null}

          {snapshot.drawer === "downloads"
            ? downloads.map((d) => (
                <div
                  key={d.id}
                  className="flex items-center justify-between rounded border border-sc-border bg-sc-bg px-2.5 py-2 text-xs"
                >
                  <div className="min-w-0 pr-2">
                    <div className="truncate font-medium text-sc-fg">{d.filename}</div>
                    <div className="font-mono text-2xs text-sc-fg-muted">{d.state}</div>
                  </div>
                  <button
                    type="button"
                    onClick={() => void api.revealDownloadPath(d.save_path)}
                    className="rounded p-1 text-sc-fg-muted hover:bg-sc-hover hover:text-sc-fg"
                  >
                    <Download className="h-3.5 w-3.5" />
                  </button>
                </div>
              ))
            : null}
        </div>
      </div>
    );
  }

  return (
    <div className="flex h-full flex-col justify-between border-r border-sc-border bg-sc-bg text-sc-fg">
      <div className="flex min-h-0 flex-1 flex-col p-2">
        {/* Workspaces Strip */}
        <div className="mb-3">
          <div className="mb-1.5 flex items-center justify-between px-1">
            <span className="font-mono text-2xs uppercase tracking-wider text-sc-fg-muted">
              Workspaces
            </span>
            <button
              type="button"
              title="Create workspace"
              onClick={() => setCreatingWs((p) => !p)}
              className="rounded p-0.5 text-sc-fg-muted hover:bg-sc-hover hover:text-sc-fg"
            >
              <Plus className="h-3 w-3" />
            </button>
          </div>

          {creatingWs ? (
            <form
              className="mb-2 flex gap-1"
              onSubmit={(e) => {
                e.preventDefault();
                if (newWsName.trim()) {
                  void api.createWorkspace(snapshot.window_id, newWsName.trim());
                  setNewWsName("");
                  setCreatingWs(false);
                }
              }}
            >
              <Input
                placeholder="Space name..."
                value={newWsName}
                onChange={(e) => setNewWsName(e.target.value)}
                className="h-7 text-2xs"
              />
              <Button variant="primary" size="xs" type="submit">
                Add
              </Button>
            </form>
          ) : null}

          <div className="flex flex-wrap gap-1">
            {snapshot.workspaces.map((ws) => (
              <button
                key={ws.id}
                type="button"
                onClick={() => void api.switchWorkspace(snapshot.window_id, ws.id)}
                className={`inline-flex items-center gap-1 rounded border px-2 py-1 text-2xs transition-colors ${
                  ws.id === snapshot.active_workspace_id
                    ? "border-sc-border-strong bg-sc-active font-medium text-sc-fg"
                    : "border-sc-border bg-sc-surface text-sc-fg-secondary hover:text-sc-fg"
                }`}
              >
                <Layers className="h-2.5 w-2.5" />
                <span>{ws.name}</span>
              </button>
            ))}
          </div>
        </div>

        {/* Pinned Tabs */}
        {pinnedTabs.length > 0 ? (
          <div className="mb-3">
            <div className="mb-1 px-1 font-mono text-2xs uppercase tracking-wider text-sc-fg-muted">
              Pinned
            </div>
            <div className="grid grid-cols-4 gap-1">
              {pinnedTabs.map((tab) => (
                <button
                  key={tab.id}
                  type="button"
                  title={tab.title}
                  onClick={() => void api.activateTab(snapshot.window_id, tab.id)}
                  className={`flex h-8 items-center justify-center rounded border text-xs ${
                    tab.id === snapshot.active_tab_id
                      ? "border-sc-border-strong bg-sc-active text-sc-fg"
                      : "border-sc-border bg-sc-surface text-sc-fg-secondary hover:bg-sc-hover"
                  }`}
                >
                  <Pin className="h-3 w-3" />
                </button>
              ))}
            </div>
          </div>
        ) : null}

        {/* Vertical Tabs */}
        <div className="mb-1 flex items-center justify-between px-1">
          <span className="font-mono text-2xs uppercase tracking-wider text-sc-fg-muted">
            Tabs ({regularTabs.length})
          </span>
          <button
            type="button"
            title="New Tab"
            onClick={() => void api.openTab({ windowId: snapshot.window_id })}
            className="rounded p-0.5 text-sc-fg-muted hover:bg-sc-hover hover:text-sc-fg"
          >
            <Plus className="h-3 w-3" />
          </button>
        </div>

        <div className="min-h-0 flex-1 space-y-0.5 overflow-y-auto">
          {regularTabs.map((tab) => {
            const isActive = tab.id === snapshot.active_tab_id;
            return (
              <div
                key={tab.id}
                onClick={() => void api.activateTab(snapshot.window_id, tab.id)}
                className={`group flex cursor-pointer items-center gap-1.5 rounded-md px-2 py-1.5 text-xs transition-all duration-150 ${
                  isActive
                    ? "bg-sc-active font-medium text-sc-fg"
                    : "text-sc-fg-secondary hover:bg-sc-hover hover:text-sc-fg"
                }`}
              >
                {tab.favicon_url ? (
                  <img
                    src={tab.favicon_url}
                    alt=""
                    loading="lazy"
                    className="h-3.5 w-3.5 shrink-0 rounded-sm object-contain"
                  />
                ) : (
                  <Globe className="h-3 w-3 shrink-0" />
                )}
                <span className="min-w-0 flex-1 truncate">{tab.title || "New Tab"}</span>
                <button
                  type="button"
                  title="Open in Split View"
                  onClick={(e) => {
                    e.stopPropagation();
                    void api.toggleSplitView(snapshot.window_id, tab.id);
                  }}
                  className="hidden rounded p-0.5 text-sc-fg-muted hover:bg-sc-surface hover:text-sc-fg group-hover:inline-flex"
                >
                  <Columns2 className="h-3 w-3" />
                </button>
                <button
                  type="button"
                  title="Close tab"
                  onClick={(e) => {
                    e.stopPropagation();
                    void api.closeTab(snapshot.window_id, tab.id);
                  }}
                  className="rounded p-0.5 text-sc-fg-muted hover:bg-sc-surface hover:text-sc-fg"
                >
                  <X className="h-3 w-3" />
                </button>
              </div>
            );
          })}
        </div>
      </div>

      {/* Sidebar Library & Memory Footer */}
      <div className="border-t border-sc-border bg-sc-surface p-2.5">
        <div className="mb-2 flex items-center justify-between gap-1">
          <button
            type="button"
            title="Bookmarks"
            onClick={() => void api.setSidebarDrawer(snapshot.window_id, "bookmarks")}
            className="flex flex-1 items-center justify-center gap-1 rounded border border-sc-border bg-sc-bg py-1 text-2xs text-sc-fg-secondary hover:border-sc-border-strong hover:text-sc-fg"
          >
            <BookmarkIcon className="h-3 w-3" />
          </button>
          <button
            type="button"
            title="History"
            onClick={() => void api.setSidebarDrawer(snapshot.window_id, "history")}
            className="flex flex-1 items-center justify-center gap-1 rounded border border-sc-border bg-sc-bg py-1 text-2xs text-sc-fg-secondary hover:border-sc-border-strong hover:text-sc-fg"
          >
            <Clock className="h-3 w-3" />
          </button>
          <button
            type="button"
            title="Downloads"
            onClick={() => void api.setSidebarDrawer(snapshot.window_id, "downloads")}
            className="flex flex-1 items-center justify-center gap-1 rounded border border-sc-border bg-sc-bg py-1 text-2xs text-sc-fg-secondary hover:border-sc-border-strong hover:text-sc-fg"
          >
            <Download className="h-3 w-3" />
          </button>
        </div>
        <div className="flex items-center justify-between font-mono text-2xs text-sc-fg-secondary">
          <span>Memory: {formatRam(snapshot.memory.total_memory_bytes)}</span>
          <span>{snapshot.tabs.length} tabs</span>
        </div>
      </div>
    </div>
  );
}
