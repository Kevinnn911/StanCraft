// File: apps/beyondcraft/ui/src/surfaces/ChromeTop.tsx

import { useEffect, useMemo, useState } from "react";
import {
  ArrowLeft,
  ArrowRight,
  Columns2,
  Cpu,
  Globe,
  Lock,
  Maximize2,
  Minus,
  Moon,
  PanelLeft,
  Pin,
  Plus,
  Puzzle,
  RotateCw,
  Search,
  Settings,
  Shield,
  ShieldOff,
  Square,
  Star,
  User,
  Volume2,
  VolumeX,
  X,
} from "lucide-react";
import { extractDomain, formatRam, type BeyondCraftApi } from "../lib/tauri";
import type { Bookmark, BrowserWindowSnapshot, LayoutMode } from "../types/browser";
import beyondcraftIcon from "../assets/beyondcraft-icon.png";

export interface ChromeTopProps {
  snapshot: BrowserWindowSnapshot;
  bookmarks: Bookmark[];
  api: BeyondCraftApi;
}

function TabFavicon({
  faviconUrl,
  isLoading,
}: {
  faviconUrl: string | null;
  isLoading: boolean;
}): JSX.Element {
  const [failed, setFailed] = useState(false);

  useEffect(() => {
    setFailed(false);
  }, [faviconUrl]);

  if (faviconUrl && !failed) {
    return (
      <img
        src={faviconUrl}
        alt=""
        loading="lazy"
        onError={() => setFailed(true)}
        className={`h-3.5 w-3.5 shrink-0 rounded-sm object-contain ${isLoading ? "opacity-60" : ""}`}
      />
    );
  }
  return <Globe className={`h-3 w-3 shrink-0 ${isLoading ? "animate-pulse" : ""}`} />;
}

export function ChromeTop({ snapshot, bookmarks, api }: ChromeTopProps): JSX.Element {
  const activeTab = useMemo(
    () => snapshot.tabs.find((t) => t.id === snapshot.active_tab_id) ?? null,
    [snapshot.tabs, snapshot.active_tab_id],
  );
  const workspaceTabs = useMemo(
    () => snapshot.tabs.filter((t) => t.workspace_id === snapshot.active_workspace_id),
    [snapshot.tabs, snapshot.active_workspace_id],
  );
  const toolbarBookmarks = useMemo(
    () => bookmarks.filter((b) => !b.is_folder && b.on_toolbar && b.url).slice(0, 12),
    [bookmarks],
  );

  const [omniboxText, setOmniboxText] = useState(activeTab?.url ?? "");
  const [editing, setEditing] = useState(false);

  useEffect(() => {
    if (!editing) {
      setOmniboxText(
        activeTab?.url === "beyondcraft://newtab" ? "" : (activeTab?.url ?? ""),
      );
    }
  }, [activeTab?.id, activeTab?.url, editing]);

  const isBookmarked = Boolean(
    activeTab?.url && bookmarks.some((b) => !b.is_folder && b.url === activeTab.url),
  );
  const isHttps = Boolean(activeTab?.url.startsWith("https://"));
  const totalRamMb = snapshot.memory.total_memory_bytes / (1024 * 1024);
  const ramBudgetMb = snapshot.max_ram_budget_mb;
  const ramPct = ramBudgetMb > 0 ? Math.min(100, (totalRamMb / ramBudgetMb) * 100) : 0;
  const ramDotClass =
    ramBudgetMb === 0
      ? "bg-sc-fg-muted"
      : ramPct >= 92
        ? "bg-sc-warn"
        : ramPct >= 75
          ? "bg-sc-warn"
          : "bg-sc-ok";
  const maxTabs = snapshot.max_tabs_per_window;
  const tabCount = snapshot.tabs.length;
  const tabNearLimit = maxTabs > 0 && tabCount >= maxTabs - 1;
  const nextLayoutMode: LayoutMode =
    snapshot.layout_mode === "horizontal"
      ? "vertical"
      : snapshot.layout_mode === "vertical"
        ? "zen"
        : "horizontal";
  const layoutTooltip =
    snapshot.layout_mode === "horizontal"
      ? "Switch to Vertical Sidebar Tabs"
      : snapshot.layout_mode === "vertical"
        ? "Switch to Zen Compact Mode"
        : "Switch to Classic Horizontal Tabs";

  const handleNavigateSubmit = (e: React.FormEvent): void => {
    e.preventDefault();
    setEditing(false);
    void api.navigateOmnibox({
      windowId: snapshot.window_id,
      tabId: activeTab?.id,
      input: omniboxText,
    });
  };

  const handleToggleBookmark = (): void => {
    if (!activeTab || activeTab.url.startsWith("beyondcraft://")) {
      return;
    }
    const existing = bookmarks.find((b) => !b.is_folder && b.url === activeTab.url);
    if (existing) {
      void api.deleteBookmark(snapshot.window_id, existing.id);
    } else {
      void api.addBookmark({
        window_id: snapshot.window_id,
        title: activeTab.title || extractDomain(activeTab.url) || activeTab.url,
        url: activeTab.url,
        is_folder: false,
        on_toolbar: true,
      });
    }
  };

  const windowControls = (
    <div className="flex shrink-0 items-center gap-0.5 pl-1">
      <button
        type="button"
        aria-label="Minimize window"
        onClick={() => void api.windowMinimize(snapshot.window_id)}
        className="flex h-7 w-8 items-center justify-center rounded text-sc-fg-secondary hover:bg-sc-hover hover:text-sc-fg"
      >
        <Minus className="h-3.5 w-3.5" />
      </button>
      <button
        type="button"
        aria-label="Maximize window"
        onClick={() => void api.windowToggleMaximize(snapshot.window_id)}
        className="flex h-7 w-8 items-center justify-center rounded text-sc-fg-secondary hover:bg-sc-hover hover:text-sc-fg"
      >
        <Square className="h-3 w-3" />
      </button>
      <button
        type="button"
        aria-label="Close window"
        onClick={() => void api.windowClose(snapshot.window_id)}
        className="flex h-7 w-8 items-center justify-center rounded text-sc-fg-secondary hover:bg-sc-hover hover:text-sc-err"
      >
        <X className="h-3.5 w-3.5" />
      </button>
    </div>
  );

  return (
    <div className="flex h-full flex-col justify-between border-b border-sc-border bg-sc-bg text-sc-fg select-none">
      {/* Row 1: Horizontal Tab Strip (Classic Chrome Default) */}
      {snapshot.layout_mode === "horizontal" ? (
        <div
          onMouseDown={(e) => {
            if (e.target === e.currentTarget) {
              void api.windowStartDragging(snapshot.window_id);
            }
          }}
          className="flex h-9 items-center gap-1 border-b border-sc-border bg-sc-bg px-2"
        >
          <div className="mr-1 flex shrink-0 items-center gap-1.5">
            <img
              src={beyondcraftIcon}
              alt="BeyondCraft"
              className="h-5 w-5 shrink-0 rounded object-contain"
            />
            {snapshot.is_incognito ? (
              <span className="rounded border border-sc-border-strong bg-sc-surface px-1.5 py-0.5 font-mono text-2xs text-sc-fg">
                INCOGNITO
              </span>
            ) : null}
          </div>

          <div className="flex min-w-0 flex-1 items-center gap-1 overflow-x-auto">
            {workspaceTabs.map((tab) => {
              const isActive = tab.id === snapshot.active_tab_id;
              const isSplit = tab.id === snapshot.split_tab_id;
              return (
                <div
                  key={tab.id}
                  onClick={() => void api.activateTab(snapshot.window_id, tab.id)}
                  onAuxClick={(e) => {
                    if (e.button === 1) {
                      e.preventDefault();
                      void api.closeTab(snapshot.window_id, tab.id);
                    }
                  }}
                  className={`group relative flex h-7 max-w-[215px] shrink-0 cursor-pointer items-center gap-1.5 rounded-md border px-2 text-xs transition-all duration-150 ${
                    tab.is_pinned ? "w-9 justify-center px-0" : "min-w-[112px]"
                  } ${
                    isActive
                      ? "border-sc-border-strong bg-sc-surface text-sc-fg shadow-sm"
                      : isSplit
                        ? "border-sc-border-strong/60 bg-sc-hover text-sc-fg"
                        : "border-transparent bg-transparent text-sc-fg-secondary hover:bg-sc-hover/80 hover:text-sc-fg"
                  } ${tab.is_hibernated ? "opacity-65" : ""}`}
                >
                  {isActive ? (
                    <span className="pointer-events-none absolute inset-x-2.5 top-0 h-[1.5px] rounded-full bg-sc-fg/80" />
                  ) : null}
                  {tab.is_pinned ? <Pin className="h-3 w-3 shrink-0" /> : null}
                  {!tab.is_pinned ? (
                    <TabFavicon faviconUrl={tab.favicon_url} isLoading={tab.is_loading} />
                  ) : null}
                  {!tab.is_pinned ? (
                    <span className="min-w-0 flex-1 truncate">{tab.title || "New Tab"}</span>
                  ) : null}
                  {tab.is_hibernated ? (
                    <span
                      title="Tab hibernated (saving RAM)"
                      className="shrink-0 font-mono text-2xs text-sc-warn"
                    >
                      zZ
                    </span>
                  ) : null}
                  {tab.is_audible ? (
                    <button
                      type="button"
                      title={tab.is_muted ? "Unmute tab" : "Mute tab"}
                      onClick={(e) => {
                        e.stopPropagation();
                        void api.tabToggleMute(snapshot.window_id, tab.id);
                      }}
                      className="rounded p-0.5 hover:bg-sc-active"
                    >
                      {tab.is_muted ? (
                        <VolumeX className="h-3 w-3 text-sc-fg-muted" />
                      ) : (
                        <Volume2 className="h-3 w-3 text-sc-fg" />
                      )}
                    </button>
                  ) : null}
                  {!isActive && !tab.is_hibernated && !tab.is_pinned ? (
                    <button
                      type="button"
                      title="Hibernate tab to save RAM"
                      onClick={(e) => {
                        e.stopPropagation();
                        void api.hibernateTab(tab.id);
                      }}
                      className="hidden rounded p-0.5 text-sc-fg-muted hover:bg-sc-active hover:text-sc-fg group-hover:inline-flex"
                    >
                      <Moon className="h-2.5 w-2.5" />
                    </button>
                  ) : null}
                  {!tab.is_pinned ? (
                    <button
                      type="button"
                      aria-label={`Close ${tab.title}`}
                      onClick={(e) => {
                        e.stopPropagation();
                        void api.closeTab(snapshot.window_id, tab.id);
                      }}
                      className="rounded p-0.5 text-sc-fg-muted hover:bg-sc-active hover:text-sc-fg"
                    >
                      <X className="h-3 w-3" />
                    </button>
                  ) : null}
                </div>
              );
            })}

            <button
              type="button"
              title={maxTabs > 0 ? `New Tab (${tabCount}/${maxTabs}, Ctrl+T)` : "New Tab (Ctrl+T)"}
              onClick={() => void api.openTab({ windowId: snapshot.window_id })}
              className="flex h-7 w-7 shrink-0 items-center justify-center rounded-md text-sc-fg-secondary transition-colors hover:bg-sc-hover hover:text-sc-fg"
            >
              <Plus className="h-3.5 w-3.5" />
            </button>

            {maxTabs > 0 ? (
              <span
                title={`Tab budget: ${tabCount} of ${maxTabs} tabs`}
                className={`ml-0.5 shrink-0 rounded border px-1.5 py-0.5 font-mono text-2xs ${
                  tabNearLimit
                    ? "border-sc-warn/50 bg-sc-surface text-sc-warn"
                    : "border-sc-border bg-sc-bg text-sc-fg-muted"
                }`}
              >
                {tabCount}/{maxTabs}
              </span>
            ) : null}
          </div>

          {windowControls}
        </div>
      ) : null}

      {/* Row 2: Navigation Bar + Smart Omnibox + Beyonder Controls */}
      <div
        onMouseDown={(e) => {
          if (e.target === e.currentTarget && snapshot.layout_mode !== "horizontal") {
            void api.windowStartDragging(snapshot.window_id);
          }
        }}
        className="relative flex h-10 items-center gap-1.5 bg-sc-surface px-2"
      >
        {activeTab?.is_loading ? (
          <div className="pointer-events-none absolute inset-x-0 bottom-0 h-[2px] overflow-hidden bg-sc-border/40">
            <div className="sc-loading-bar h-full w-1/3 bg-sc-fg/80" />
          </div>
        ) : null}
        <div className="flex shrink-0 items-center gap-0.5">
          <button
            type="button"
            title={layoutTooltip}
            onClick={() => void api.setLayoutMode(snapshot.window_id, nextLayoutMode)}
            className="flex h-7 w-7 items-center justify-center rounded text-sc-fg-secondary hover:bg-sc-hover hover:text-sc-fg"
          >
            {snapshot.layout_mode === "zen" ? (
              <Maximize2 className="h-3.5 w-3.5" />
            ) : (
              <PanelLeft className="h-3.5 w-3.5" />
            )}
          </button>
          <button
            type="button"
            title="Back (Alt+Left)"
            disabled={!activeTab?.can_go_back}
            onClick={() => activeTab && void api.tabGoBack(activeTab.id)}
            className="flex h-7 w-7 items-center justify-center rounded text-sc-fg-secondary hover:bg-sc-hover hover:text-sc-fg disabled:opacity-30"
          >
            <ArrowLeft className="h-3.5 w-3.5" />
          </button>
          <button
            type="button"
            title="Forward (Alt+Right)"
            disabled={!activeTab?.can_go_forward}
            onClick={() => activeTab && void api.tabGoForward(activeTab.id)}
            className="flex h-7 w-7 items-center justify-center rounded text-sc-fg-secondary hover:bg-sc-hover hover:text-sc-fg disabled:opacity-30"
          >
            <ArrowRight className="h-3.5 w-3.5" />
          </button>
          <button
            type="button"
            title="Reload (Ctrl+R)"
            onClick={() => activeTab && void api.tabReload(activeTab.id)}
            className="flex h-7 w-7 items-center justify-center rounded text-sc-fg-secondary hover:bg-sc-hover hover:text-sc-fg"
          >
            <RotateCw className={`h-3.5 w-3.5 ${activeTab?.is_loading ? "animate-spin" : ""}`} />
          </button>
        </div>

        <form onSubmit={handleNavigateSubmit} className="relative flex min-w-0 flex-1 items-center">
          <div className="flex h-7 w-full items-center gap-1.5 rounded-md border border-sc-border bg-sc-bg px-2.5 transition-all duration-150 focus-within:border-sc-border-strong focus-within:ring-1 focus-within:ring-sc-fg/15">
            {isHttps ? (
              <Lock className="h-3 w-3 shrink-0 text-sc-ok" />
            ) : (
              <Search className="h-3 w-3 shrink-0 text-sc-fg-muted" />
            )}
            <input
              type="text"
              aria-label="Address bar"
              value={omniboxText}
              placeholder="Search Google or enter URL (!yt, !gh, beyondcraft://...)"
              onFocus={(e) => {
                setEditing(true);
                e.currentTarget.select();
              }}
              onBlur={() => setEditing(false)}
              onKeyDown={(e) => {
                if (e.key === "Escape") {
                  e.preventDefault();
                  setEditing(false);
                  setOmniboxText(
                    activeTab?.url === "beyondcraft://newtab" ? "" : (activeTab?.url ?? ""),
                  );
                  void api.setOverlay(snapshot.window_id, "none", "");
                  e.currentTarget.blur();
                }
              }}
              onChange={(e) => {
                const val = e.target.value;
                setOmniboxText(val);
                if (val.trim().length > 0) {
                  void api.setOverlay(snapshot.window_id, "omnibox", val);
                } else if (snapshot.overlay === "omnibox") {
                  void api.setOverlay(snapshot.window_id, "none", "");
                }
              }}
              className="min-w-0 flex-1 bg-transparent font-mono text-xs text-sc-fg placeholder:font-sans placeholder:text-sc-fg-muted focus:outline-none"
            />
            <button
              type="button"
              title={isBookmarked ? "Remove bookmark" : "Bookmark this page (Ctrl+D)"}
              onClick={handleToggleBookmark}
              className="rounded p-0.5 text-sc-fg-muted hover:text-sc-fg"
            >
              <Star className={`h-3.5 w-3.5 ${isBookmarked ? "fill-current text-sc-fg" : ""}`} />
            </button>
          </div>
        </form>

        <div className="flex shrink-0 items-center gap-1">
          <button
            type="button"
            title="Beyonder Shield (Ad & Tracker Blocker)"
            onClick={() =>
              void api.setOverlay(
                snapshot.window_id,
                snapshot.overlay === "shield" ? "none" : "shield",
              )
            }
            className="flex h-7 items-center gap-1 rounded border border-sc-border bg-sc-bg px-2 font-mono text-2xs text-sc-fg-secondary hover:border-sc-border-strong hover:text-sc-fg"
          >
            {snapshot.shield.enabled ? (
              <Shield className="h-3 w-3 text-sc-ok" />
            ) : (
              <ShieldOff className="h-3 w-3 text-sc-fg-muted" />
            )}
            <span>{activeTab?.blocked_count ?? 0}</span>
          </button>

          <button
            type="button"
            title="MV3 Extensions & Userscripts"
            onClick={() =>
              void api.setOverlay(
                snapshot.window_id,
                snapshot.overlay === "extensions" ? "none" : "extensions",
              )
            }
            className="flex h-7 w-7 items-center justify-center rounded text-sc-fg-secondary hover:bg-sc-hover hover:text-sc-fg"
          >
            <Puzzle className="h-3.5 w-3.5" />
          </button>

          <button
            type="button"
            title="Toggle Split View"
            onClick={() => void api.toggleSplitView(snapshot.window_id)}
            className={`flex h-7 w-7 items-center justify-center rounded transition-colors ${
              snapshot.split_tab_id
                ? "bg-sc-active text-sc-fg"
                : "text-sc-fg-secondary hover:bg-sc-hover hover:text-sc-fg"
            }`}
          >
            <Columns2 className="h-3.5 w-3.5" />
          </button>

          <button
            type="button"
            title={
              ramBudgetMb > 0
                ? `Live RAM Governor: ${formatRam(snapshot.memory.total_memory_bytes)} / ${ramBudgetMb} MB hard cap`
                : "Live RAM & Tab Hibernation HUD"
            }
            onClick={() =>
              void api.setOverlay(
                snapshot.window_id,
                snapshot.overlay === "performance" ? "none" : "performance",
              )
            }
            className="flex h-7 items-center gap-1.5 rounded-md border border-sc-border bg-sc-bg px-2 font-mono text-2xs text-sc-fg-secondary transition-colors hover:border-sc-border-strong hover:text-sc-fg"
          >
            <span className={`h-1.5 w-1.5 shrink-0 rounded-full ${ramDotClass}`} />
            <Cpu className="h-3 w-3 shrink-0" />
            <span>
              {ramBudgetMb > 0
                ? `${formatRam(snapshot.memory.total_memory_bytes)} / ${ramBudgetMb} MB`
                : formatRam(snapshot.memory.total_memory_bytes)}
            </span>
          </button>

          <button
            type="button"
            title="Profiles & Incognito"
            onClick={() =>
              void api.setOverlay(
                snapshot.window_id,
                snapshot.overlay === "profiles" ? "none" : "profiles",
              )
            }
            className="flex h-7 items-center gap-1 rounded px-2 text-2xs text-sc-fg-secondary hover:bg-sc-hover hover:text-sc-fg"
          >
            <User className="h-3.5 w-3.5" />
            <span className="hidden font-mono sm:inline">{snapshot.profile_slug}</span>
          </button>

          <button
            type="button"
            title="Settings (beyondcraft://settings)"
            onClick={() =>
              void api.openTab({
                windowId: snapshot.window_id,
                url: "beyondcraft://settings",
              })
            }
            className="flex h-7 w-7 items-center justify-center rounded text-sc-fg-secondary hover:bg-sc-hover hover:text-sc-fg"
          >
            <Settings className="h-3.5 w-3.5" />
          </button>
        </div>

        {snapshot.layout_mode !== "horizontal" ? windowControls : null}
      </div>

      {/* Row 3: Bookmarks Bar */}
      {snapshot.show_bookmarks_bar && snapshot.layout_mode !== "zen" ? (
        <div className="flex h-7 items-center justify-between border-t border-sc-border bg-sc-bg px-2.5 text-2xs">
          <div className="flex min-w-0 items-center gap-1 overflow-x-auto">
            {snapshot.notice ? (
              <div className="flex items-center gap-2 rounded border border-sc-border-strong bg-sc-surface px-2 py-0.5 font-mono text-2xs text-sc-fg">
                <span className="truncate">{snapshot.notice}</span>
                <button
                  type="button"
                  onClick={() => void api.reopenClosedTab(snapshot.window_id)}
                  className="shrink-0 underline hover:text-sc-ok"
                >
                  Undo
                </button>
                <button
                  type="button"
                  aria-label="Dismiss notice"
                  onClick={() => void api.dismissWindowNotice(snapshot.window_id)}
                  className="shrink-0 text-sc-fg-muted hover:text-sc-fg"
                >
                  <X className="h-2.5 w-2.5" />
                </button>
              </div>
            ) : toolbarBookmarks.length === 0 ? (
              <span className="text-sc-fg-muted">
                Star a site or import Chrome bookmarks in Settings
              </span>
            ) : (
              toolbarBookmarks.map((bm) => (
                <button
                  key={bm.id}
                  type="button"
                  onClick={() =>
                    bm.url &&
                    void api.navigateOmnibox({
                      windowId: snapshot.window_id,
                      tabId: activeTab?.id,
                      input: bm.url,
                    })
                  }
                  className="max-w-[140px] truncate rounded px-2 py-0.5 text-sc-fg-secondary transition-colors hover:bg-sc-hover hover:text-sc-fg"
                >
                  {bm.title}
                </button>
              ))
            )}
          </div>
          <div className="flex shrink-0 items-center gap-1 pl-2 font-mono text-2xs text-sc-fg-muted">
            <button
              type="button"
              onClick={() =>
                void api.openTab({
                  windowId: snapshot.window_id,
                  url: "beyondcraft://extensions",
                })
              }
              className="rounded px-1.5 py-0.5 hover:bg-sc-hover hover:text-sc-fg"
            >
              Extensions
            </button>
            <button
              type="button"
              onClick={() =>
                void api.openTab({
                  windowId: snapshot.window_id,
                  url: "beyondcraft://performance",
                })
              }
              className="rounded px-1.5 py-0.5 hover:bg-sc-hover hover:text-sc-fg"
            >
              RAM HUD
            </button>
          </div>
        </div>
      ) : null}
    </div>
  );
}
