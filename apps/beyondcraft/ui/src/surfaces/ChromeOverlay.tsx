// File: apps/beyondcraft/ui/src/surfaces/ChromeOverlay.tsx

import { useCallback, useEffect, useMemo, useState } from "react";
import {
  ChevronDown,
  ChevronUp,
  Cpu,
  Globe,
  Plus,
  Puzzle,
  Search,
  Shield,
  User,
  X,
} from "lucide-react";
import { Badge, Button, Input, Kbd, Toggle } from "@stancraft/ui";
import { extractDomain, formatRam, searchEngineLabel, type BeyondCraftApi } from "../lib/tauri";
import type {
  BrowserWindowSnapshot,
  ExtensionManifestSummary,
  OmniboxSuggestion,
  ProfileInfo,
} from "../types/browser";

export interface ChromeOverlayProps {
  snapshot: BrowserWindowSnapshot;
  api: BeyondCraftApi;
}

export function ChromeOverlay({ snapshot, api }: ChromeOverlayProps): JSX.Element | null {
  const [query, setQuery] = useState(snapshot.omnibox_query);
  const [suggestions, setSuggestions] = useState<OmniboxSuggestion[]>([]);
  const [activeIndex, setActiveIndex] = useState(0);
  const [profiles, setProfiles] = useState<ProfileInfo[]>([]);
  const [newProfileSlug, setNewProfileSlug] = useState("");
  const [extensions, setExtensions] = useState<ExtensionManifestSummary[]>([]);
  const [allowlist, setAllowlist] = useState<string[]>([]);

  const closeOverlay = useCallback((): void => {
    void api.setOverlay(snapshot.window_id, "none");
  }, [api, snapshot.window_id]);

  useEffect(() => {
    setQuery(snapshot.omnibox_query);
  }, [snapshot.omnibox_query, snapshot.overlay]);

  useEffect(() => {
    const onKey = (e: KeyboardEvent): void => {
      if (e.key === "Escape") {
        e.preventDefault();
        closeOverlay();
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [closeOverlay]);

  useEffect(() => {
    if (snapshot.overlay === "omnibox") {
      void api
        .getOmniboxSuggestions(snapshot.window_id, query)
        .then((res) => {
          setSuggestions(res);
          setActiveIndex(0);
        })
        .catch(() => {});
    } else if (snapshot.overlay === "profiles") {
      void api.listBrowserProfiles().then(setProfiles).catch(() => {});
    } else if (snapshot.overlay === "extensions") {
      void api.listExtensions().then(setExtensions).catch(() => {});
    } else if (snapshot.overlay === "shield") {
      void api
        .getShieldConfig()
        .then(([domains]) => setAllowlist(domains))
        .catch(() => {});
    }
  }, [snapshot.overlay, snapshot.window_id, query, api]);

  const activeTab = useMemo(
    () => snapshot.tabs.find((t) => t.id === snapshot.active_tab_id) ?? null,
    [snapshot.tabs, snapshot.active_tab_id],
  );
  const currentDomain = activeTab ? extractDomain(activeTab.url) : "";
  const domainAllowed = Boolean(currentDomain && allowlist.includes(currentDomain));
  const engineName = searchEngineLabel(snapshot.default_search_engine);

  const paletteCommands = useMemo(() => {
    const base: { id: string; label: string; shortcut?: string; run: () => void }[] = [
      {
        id: "cmd-new-tab",
        label: "New Tab",
        shortcut: "Ctrl+T",
        run: () => void api.openTab({ windowId: snapshot.window_id }),
      },
      {
        id: "cmd-new-win",
        label: "New Window",
        shortcut: "Ctrl+N",
        run: () => void api.newBrowserWindow(),
      },
      {
        id: "cmd-incognito",
        label: "New Incognito Window",
        shortcut: "Ctrl+Shift+N",
        run: () => void api.launchProfileWindow(null, true),
      },
      {
        id: "cmd-vertical",
        label: "Toggle Vertical Sidebar Tabs",
        run: () =>
          void api.setLayoutMode(
            snapshot.window_id,
            snapshot.layout_mode === "vertical" ? "horizontal" : "vertical",
          ),
      },
      {
        id: "cmd-zen",
        label: "Toggle Zen Compact Mode",
        run: () =>
          void api.setLayoutMode(
            snapshot.window_id,
            snapshot.layout_mode === "zen" ? "horizontal" : "zen",
          ),
      },
      {
        id: "cmd-split",
        label: "Toggle Split View",
        run: () => void api.toggleSplitView(snapshot.window_id),
      },
      {
        id: "cmd-bookmarks",
        label: "Open Bookmarks (beyondcraft://bookmarks)",
        run: () =>
          void api.openTab({ windowId: snapshot.window_id, url: "beyondcraft://bookmarks" }),
      },
      {
        id: "cmd-history",
        label: "Open History (beyondcraft://history)",
        shortcut: "Ctrl+H",
        run: () =>
          void api.openTab({ windowId: snapshot.window_id, url: "beyondcraft://history" }),
      },
      {
        id: "cmd-downloads",
        label: "Open Downloads (beyondcraft://downloads)",
        shortcut: "Ctrl+J",
        run: () =>
          void api.openTab({ windowId: snapshot.window_id, url: "beyondcraft://downloads" }),
      },
      {
        id: "cmd-ext",
        label: "Open Extensions & Userscripts (beyondcraft://extensions)",
        run: () =>
          void api.openTab({ windowId: snapshot.window_id, url: "beyondcraft://extensions" }),
      },
      {
        id: "cmd-perf",
        label: "Open Task Manager & Memory (beyondcraft://performance)",
        run: () =>
          void api.openTab({ windowId: snapshot.window_id, url: "beyondcraft://performance" }),
      },
      {
        id: "cmd-settings",
        label: "Open Browser Settings (beyondcraft://settings)",
        run: () =>
          void api.openTab({ windowId: snapshot.window_id, url: "beyondcraft://settings" }),
      },
      ...snapshot.tabs.map((t) => ({
        id: `tab-${t.id}`,
        label: `Switch Tab: ${t.title}`,
        run: () => void api.activateTab(snapshot.window_id, t.id),
      })),
    ];
    const q = query.trim().toLowerCase();
    return q ? base.filter((item) => item.label.toLowerCase().includes(q)) : base;
  }, [api, snapshot, query]);

  useEffect(() => {
    setActiveIndex(0);
  }, [query, snapshot.overlay]);

  if (snapshot.overlay === "none") {
    return null;
  }

  return (
    <div
      onClick={closeOverlay}
      className="sc-dot-grid flex h-full w-full items-start justify-center bg-sc-bg p-4 text-sc-fg"
    >
      {/* 1. OMNIBOX SUGGESTIONS DROPDOWN (typing focus stays in ChromeTop) */}
      {snapshot.overlay === "omnibox" ? (
        <div
          onClick={(e) => e.stopPropagation()}
          className="w-full max-w-2xl overflow-hidden rounded-lg border border-sc-border-strong bg-sc-surface shadow-2xl"
        >
          <div className="flex items-center justify-between gap-2 border-b border-sc-border px-3 py-2">
            <div className="flex min-w-0 items-center gap-2">
              <Search className="h-3.5 w-3.5 shrink-0 text-sc-fg-muted" />
              <span className="truncate font-mono text-xs text-sc-fg">
                {query.trim()
                  ? query
                  : `Type in the address bar to search ${engineName} or enter a URL...`}
              </span>
            </div>
            <div className="flex shrink-0 items-center gap-1.5">
              <Kbd>Esc</Kbd>
              <button
                type="button"
                aria-label="Close omnibox suggestions"
                onClick={closeOverlay}
                className="rounded p-0.5 text-sc-fg-muted hover:bg-sc-hover hover:text-sc-fg"
              >
                <X className="h-3.5 w-3.5" />
              </button>
            </div>
          </div>
          <div className="max-h-80 overflow-y-auto py-1">
            {suggestions.length === 0 ? (
              <div className="px-4 py-3 text-xs text-sc-fg-muted">
                Press Enter in the address bar to search {engineName} for &ldquo;{query}&rdquo;
              </div>
            ) : (
              suggestions.map((s, idx) => (
                <button
                  key={`${s.kind}-${s.url}-${idx}`}
                  type="button"
                  onMouseEnter={() => setActiveIndex(idx)}
                  onClick={() =>
                    void api.navigateOmnibox({
                      windowId: snapshot.window_id,
                      tabId: activeTab?.id,
                      input: s.url,
                    })
                  }
                  className={`flex w-full items-center justify-between px-3 py-2 text-left text-xs transition-colors ${
                    idx === activeIndex
                      ? "bg-sc-active text-sc-fg"
                      : "text-sc-fg-secondary hover:bg-sc-hover"
                  }`}
                >
                  <div className="flex min-w-0 items-center gap-2 pr-3">
                    <Globe className="h-3.5 w-3.5 shrink-0 text-sc-fg-muted" />
                    <div className="min-w-0">
                      <div className="truncate font-medium text-sc-fg">{s.label}</div>
                      <div className="truncate font-mono text-2xs text-sc-fg-muted">{s.detail}</div>
                    </div>
                  </div>
                  <Badge tone="neutral">{s.kind}</Badge>
                </button>
              ))
            )}
          </div>
        </div>
      ) : null}

      {/* 2. COMMAND PALETTE (Ctrl+K) */}
      {snapshot.overlay === "command_palette" ? (
        <div
          onClick={(e) => e.stopPropagation()}
          className="mt-8 w-full max-w-xl overflow-hidden rounded-lg border border-sc-border-strong bg-sc-surface shadow-2xl"
        >
          <div className="flex items-center gap-2 border-b border-sc-border px-3 py-2.5">
            <Search className="h-4 w-4 text-sc-fg-muted" />
            <input
              autoFocus
              type="text"
              value={query}
              onChange={(e) => setQuery(e.target.value)}
              onKeyDown={(e) => {
                if (e.key === "ArrowDown" && paletteCommands.length > 0) {
                  e.preventDefault();
                  setActiveIndex((prev) => (prev + 1) % paletteCommands.length);
                } else if (e.key === "ArrowUp" && paletteCommands.length > 0) {
                  e.preventDefault();
                  setActiveIndex((prev) => (prev - 1 + paletteCommands.length) % paletteCommands.length);
                } else if (e.key === "Enter" && paletteCommands.length > 0) {
                  e.preventDefault();
                  const chosen = paletteCommands[activeIndex] ?? paletteCommands[0];
                  chosen?.run();
                  closeOverlay();
                }
              }}
              placeholder="Search tabs, commands, or navigate..."
              className="w-full bg-transparent text-xs text-sc-fg placeholder:text-sc-fg-muted focus:outline-none"
            />
            <Kbd>Esc</Kbd>
          </div>
          <div className="max-h-80 overflow-y-auto py-1">
            {paletteCommands.map((cmd, idx) => (
              <button
                key={cmd.id}
                type="button"
                onMouseEnter={() => setActiveIndex(idx)}
                onClick={() => {
                  cmd.run();
                  closeOverlay();
                }}
                className={`flex w-full items-center justify-between px-3 py-2 text-left text-xs transition-colors ${
                  idx === activeIndex
                    ? "bg-sc-active text-sc-fg"
                    : "text-sc-fg-secondary hover:bg-sc-hover hover:text-sc-fg"
                }`}
              >
                <span className="truncate">{cmd.label}</span>
                {cmd.shortcut ? <Kbd>{cmd.shortcut}</Kbd> : null}
              </button>
            ))}
          </div>
        </div>
      ) : null}

      {/* 3. FIND IN PAGE */}
      {snapshot.overlay === "find" ? (
        <div
          onClick={(e) => e.stopPropagation()}
          className="ml-auto flex items-center gap-1.5 rounded-md border border-sc-border-strong bg-sc-surface px-3 py-2 shadow-xl"
        >
          <Input
            autoFocus
            placeholder="Find in page..."
            value={query}
            onChange={(e) => {
              setQuery(e.target.value);
              void api.tabFindInPage(snapshot.window_id, e.target.value, false);
            }}
            onKeyDown={(e) => {
              if (e.key === "Enter") {
                void api.tabFindInPage(snapshot.window_id, query, e.shiftKey);
              }
            }}
            className="w-56"
          />
          <Button
            variant="ghost"
            size="xs"
            onClick={() => void api.tabFindInPage(snapshot.window_id, query, true)}
          >
            <ChevronUp className="h-3.5 w-3.5" />
          </Button>
          <Button
            variant="ghost"
            size="xs"
            onClick={() => void api.tabFindInPage(snapshot.window_id, query, false)}
          >
            <ChevronDown className="h-3.5 w-3.5" />
          </Button>
          <Button variant="ghost" size="xs" onClick={closeOverlay}>
            <X className="h-3.5 w-3.5" />
          </Button>
        </div>
      ) : null}

      {/* 4. BEYONDER SHIELD POPOVER */}
      {snapshot.overlay === "shield" ? (
        <div
          onClick={(e) => e.stopPropagation()}
          className="ml-auto w-80 space-y-3 rounded-md border border-sc-border-strong bg-sc-surface p-4 shadow-2xl"
        >
          <div className="flex items-center justify-between">
            <div className="flex items-center gap-2">
              <Shield className="h-4 w-4 text-sc-ok" />
              <span className="text-xs font-semibold">Beyonder Shield</span>
            </div>
            <Toggle
              checked={snapshot.shield.enabled}
              onChange={(val) => void api.toggleShield(snapshot.window_id, val)}
              label="Enable Beyonder Shield"
            />
          </div>

          <div className="grid grid-cols-2 gap-2 font-mono">
            <div className="rounded border border-sc-border bg-sc-bg p-2.5">
              <div className="text-2xs text-sc-fg-muted">This Tab</div>
              <div className="mt-0.5 text-sm font-semibold">{activeTab?.blocked_count ?? 0}</div>
            </div>
            <div className="rounded border border-sc-border bg-sc-bg p-2.5">
              <div className="text-2xs text-sc-fg-muted">Session Total</div>
              <div className="mt-0.5 text-sm font-semibold">{snapshot.shield.total_blocked}</div>
            </div>
          </div>

          {currentDomain ? (
            <div className="flex items-center justify-between rounded border border-sc-border bg-sc-bg px-3 py-2 text-xs">
              <span className="truncate font-mono text-2xs">{currentDomain}</span>
              <Button
                variant="secondary"
                size="xs"
                onClick={() =>
                  void api.toggleShieldDomainAllowlist(
                    snapshot.window_id,
                    currentDomain,
                    !domainAllowed,
                  )
                }
              >
                {domainAllowed ? "Resume Shield" : "Allow Site"}
              </Button>
            </div>
          ) : null}

          <div className="flex justify-between pt-1">
            <Button
              variant="ghost"
              size="xs"
              onClick={() => {
                void api.openTab({ windowId: snapshot.window_id, url: "beyondcraft://settings" });
                closeOverlay();
              }}
            >
              Filter Rules ({snapshot.shield.filter_rules_count})
            </Button>
            <Button variant="ghost" size="xs" onClick={closeOverlay}>
              Close
            </Button>
          </div>
        </div>
      ) : null}

      {/* 5. TASK MANAGER / LIVE MEMORY HUD */}
      {snapshot.overlay === "performance" ? (
        <div
          onClick={(e) => e.stopPropagation()}
          className="ml-auto w-80 space-y-3 rounded-lg border border-sc-border-strong bg-sc-surface p-4 shadow-2xl"
        >
          <div className="flex items-center justify-between">
            <div className="flex items-center gap-2">
              <Cpu className="h-4 w-4 text-sc-fg" />
              <span className="text-xs font-semibold">Live Memory</span>
            </div>
            <div className="flex items-center gap-1.5">
              <Badge tone="ok">{formatRam(snapshot.memory.total_memory_bytes)}</Badge>
              <button
                type="button"
                aria-label="Close memory panel"
                onClick={closeOverlay}
                className="rounded p-0.5 text-sc-fg-muted hover:bg-sc-hover hover:text-sc-fg"
              >
                <X className="h-3.5 w-3.5" />
              </button>
            </div>
          </div>

          <div className="grid grid-cols-2 gap-2 font-mono text-2xs">
            <div className="rounded border border-sc-border bg-sc-bg p-2">
              <div className="text-sc-fg-muted">Open Tabs</div>
              <div className="mt-0.5 text-xs font-semibold text-sc-fg">
                {snapshot.memory.total_tabs}
              </div>
            </div>
            <div className="rounded border border-sc-border bg-sc-bg p-2">
              <div className="text-sc-fg-muted">Host / WebView2</div>
              <div className="mt-0.5 text-xs font-semibold text-sc-fg">
                {formatRam(snapshot.memory.host_memory_bytes)} /{" "}
                {formatRam(snapshot.memory.webview_memory_bytes)}
              </div>
            </div>
          </div>

          <div className="flex gap-2">
            <Button
              variant="secondary"
              size="sm"
              className="flex-1"
              onClick={() => void api.purgeBrowserRam(snapshot.window_id)}
            >
              <Cpu className="h-3.5 w-3.5" />
              <span>Optimize Memory</span>
            </Button>
            <Button
              variant="primary"
              size="sm"
              className="flex-1"
              onClick={() => {
                void api.openTab({
                  windowId: snapshot.window_id,
                  url: "beyondcraft://performance",
                });
                closeOverlay();
              }}
            >
              Task Manager
            </Button>
          </div>
        </div>
      ) : null}

      {/* 6. PROFILES & INCOGNITO */}
      {snapshot.overlay === "profiles" ? (
        <div
          onClick={(e) => e.stopPropagation()}
          className="ml-auto w-80 space-y-3 rounded-md border border-sc-border-strong bg-sc-surface p-4 shadow-2xl"
        >
          <div className="flex items-center justify-between">
            <div className="flex items-center gap-2">
              <User className="h-4 w-4" />
              <span className="text-xs font-semibold">Profiles ({snapshot.profile_slug})</span>
            </div>
            <Button
              variant="secondary"
              size="xs"
              onClick={() => {
                void api.launchProfileWindow(null, true);
                closeOverlay();
              }}
            >
              Incognito
            </Button>
          </div>

          <div className="space-y-1">
            {profiles.map((p) => (
              <button
                key={p.slug}
                type="button"
                onClick={() => {
                  void api.launchProfileWindow(p.slug, false);
                  closeOverlay();
                }}
                className="flex w-full items-center justify-between rounded border border-sc-border bg-sc-bg px-3 py-1.5 text-xs hover:border-sc-border-strong"
              >
                <span>{p.display_name}</span>
                {p.slug === snapshot.profile_slug ? <Badge tone="ok">Current</Badge> : null}
              </button>
            ))}
          </div>

          <form
            className="flex gap-1.5"
            onSubmit={async (e) => {
              e.preventDefault();
              if (!newProfileSlug.trim()) {
                return;
              }
              await api.createBrowserProfile(newProfileSlug.trim());
              setNewProfileSlug("");
              const updated = await api.listBrowserProfiles();
              setProfiles(updated);
            }}
          >
            <Input
              placeholder="new-profile-slug"
              value={newProfileSlug}
              onChange={(e) => setNewProfileSlug(e.target.value)}
            />
            <Button variant="primary" size="sm" type="submit">
              <Plus className="h-3.5 w-3.5" />
            </Button>
          </form>
        </div>
      ) : null}

      {/* 7. EXTENSIONS QUICK MENU */}
      {snapshot.overlay === "extensions" ? (
        <div
          onClick={(e) => e.stopPropagation()}
          className="ml-auto w-80 space-y-3 rounded-md border border-sc-border-strong bg-sc-surface p-4 shadow-2xl"
        >
          <div className="flex items-center justify-between">
            <div className="flex items-center gap-2">
              <Puzzle className="h-4 w-4" />
              <span className="text-xs font-semibold">MV3 Extensions ({extensions.length})</span>
            </div>
            <Button
              variant="secondary"
              size="xs"
              onClick={() => {
                void api.openTab({
                  windowId: snapshot.window_id,
                  url: "beyondcraft://extensions",
                });
                closeOverlay();
              }}
            >
              Manage
            </Button>
          </div>

          {extensions.length === 0 ? (
            <div className="rounded border border-dashed border-sc-border p-3 text-center text-2xs text-sc-fg-muted">
              No MV3 extensions installed yet. Click Manage to install via Chrome Web Store URL/ID or unpacked folder.
            </div>
          ) : (
            <div className="max-h-56 space-y-1.5 overflow-y-auto">
              {extensions.map((ext) => (
                <div
                  key={ext.id}
                  className="flex items-center justify-between rounded border border-sc-border bg-sc-bg px-2.5 py-1.5 text-xs"
                >
                  <div className="min-w-0 pr-2">
                    <div className="truncate font-medium">{ext.name}</div>
                    <div className="font-mono text-2xs text-sc-fg-muted">v{ext.version}</div>
                  </div>
                  {ext.default_popup ? (
                    <Button
                      variant="ghost"
                      size="xs"
                      onClick={() => {
                        void api.openTab({
                          windowId: snapshot.window_id,
                          url: `chrome-extension://${ext.id}/${ext.default_popup}`,
                        });
                        closeOverlay();
                      }}
                    >
                      Popup
                    </Button>
                  ) : null}
                </div>
              ))}
            </div>
          )}
        </div>
      ) : null}
    </div>
  );
}
