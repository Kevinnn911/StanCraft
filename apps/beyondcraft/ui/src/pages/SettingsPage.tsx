// File: apps/beyondcraft/ui/src/pages/SettingsPage.tsx

import { useEffect, useState } from "react";
import { Download, RefreshCw, Shield } from "lucide-react";
import { Badge, Button, Card, Input, Toggle, type ThemeMode } from "@stancraft/ui";
import { searchEngineLabel, type BeyondCraftApi } from "../lib/tauri";
import type { BrowserWindowSnapshot, DetectedBrowserProfile } from "../types/browser";

const SEARCH_ENGINES = [
  { id: "google", label: "Google" },
  { id: "duckduckgo", label: "DuckDuckGo" },
  { id: "bing", label: "Bing" },
  { id: "brave", label: "Brave Search" },
];

const THEMES: { id: ThemeMode; label: string }[] = [
  { id: "dark", label: "Dark (Obsidian)" },
  { id: "light", label: "Light (Daylight)" },
  { id: "system", label: "System Auto" },
];

export function SettingsPage({
  snapshot,
  api,
}: {
  snapshot: BrowserWindowSnapshot;
  api: BeyondCraftApi;
}): JSX.Element {
  const [browsers, setBrowsers] = useState<DetectedBrowserProfile[]>([]);
  const [customPath, setCustomPath] = useState("");
  const [customRules, setCustomRules] = useState("");
  const [status, setStatus] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);

  useEffect(() => {
    void api.detectImportableBrowsers().then(setBrowsers).catch(() => {});
    void api
      .getShieldConfig()
      .then(([, rules]) => setCustomRules(rules))
      .catch(() => {});
  }, [api]);

  const handleImport = async (path: string): Promise<void> => {
    setBusy(true);
    setStatus(null);
    try {
      const res = await api.importBookmarks(snapshot.window_id, path);
      setStatus(
        `Imported ${res.bookmarks_imported} bookmarks across ${res.folders_imported} folders.`,
      );
    } catch (err) {
      setStatus(`Import failed: ${String(err)}`);
    } finally {
      setBusy(false);
    }
  };

  return (
    <div className="min-h-screen bg-sc-bg px-6 py-8 text-sc-fg">
      <div className="mx-auto max-w-4xl space-y-6">
        <div>
          <h1 className="text-base font-semibold">BeyondCraft Settings</h1>
          <p className="mt-0.5 text-xs text-sc-fg-muted">
            Appearance synced with StanCraft Suite, search engine, Beyonder Shield filters, and Chrome/Edge importer.
          </p>
        </div>

        {status ? (
          <div className="rounded border border-sc-border-strong bg-sc-surface px-3 py-2 font-mono text-2xs text-sc-fg-secondary">
            {status}
          </div>
        ) : null}

        {/* Appearance & Layout */}
        <Card className="space-y-4 p-4">
          <div className="text-xs font-semibold">Appearance & Adaptive Layout</div>
          <div className="flex flex-wrap gap-2">
            {THEMES.map((t) => (
              <button
                key={t.id}
                type="button"
                onClick={() =>
                  void api.updateBrowserSettings({
                    windowId: snapshot.window_id,
                    suiteConfig: { ...snapshot.suite_config, theme: t.id },
                  })
                }
                className={`rounded border px-3 py-1.5 text-xs ${
                  snapshot.suite_config.theme === t.id
                    ? "border-sc-accent-bg bg-sc-accent-bg font-medium text-sc-accent-fg"
                    : "border-sc-border bg-sc-bg text-sc-fg-secondary hover:border-sc-border-strong"
                }`}
              >
                {t.label}
              </button>
            ))}
          </div>

          <div className="flex items-center justify-between border-t border-sc-border pt-3">
            <div>
              <div className="text-xs font-medium">Show Bookmarks Bar</div>
              <div className="text-2xs text-sc-fg-muted">
                Display quick bookmarks strip below the omnibox.
              </div>
            </div>
            <Toggle
              checked={snapshot.show_bookmarks_bar}
              onChange={() => void api.toggleBookmarksBar(snapshot.window_id)}
              label="Show Bookmarks Bar"
            />
          </div>
        </Card>

        {/* Search & Omnibox */}
        <Card className="space-y-4 p-4">
          <div className="flex items-center justify-between">
            <div className="text-xs font-semibold">Search Engine & Omnibox</div>
            <Badge tone="ok">Active: {searchEngineLabel(snapshot.default_search_engine)}</Badge>
          </div>
          <div className="flex flex-wrap gap-2">
            {SEARCH_ENGINES.map((eng) => (
              <button
                key={eng.id}
                type="button"
                onClick={async () => {
                  await api.updateBrowserSettings({
                    windowId: snapshot.window_id,
                    defaultSearchEngine: eng.id,
                  });
                  setStatus(`Default search engine set to ${eng.label}.`);
                }}
                className={`rounded border px-3 py-1.5 text-xs transition-colors ${
                  snapshot.default_search_engine === eng.id
                    ? "border-sc-accent-bg bg-sc-accent-bg font-medium text-sc-accent-fg"
                    : "border-sc-border bg-sc-bg text-sc-fg-secondary hover:border-sc-border-strong"
                }`}
              >
                {eng.label}
              </button>
            ))}
          </div>

          <div className="flex items-center justify-between border-t border-sc-border pt-3">
            <div>
              <div className="text-xs font-medium">
                Live {searchEngineLabel(snapshot.default_search_engine)} Autocomplete Suggestions
              </div>
              <div className="text-2xs text-sc-fg-muted">
                Fetches search suggestions from your selected search engine. Disable for local-only omnibox privacy.
              </div>
            </div>
            <Toggle
              checked={snapshot.google_suggest_enabled}
              onChange={(val) =>
                void api.updateBrowserSettings({
                  windowId: snapshot.window_id,
                  googleSuggestEnabled: val,
                })
              }
              label="Live Search Autocomplete Suggestions"
            />
          </div>
        </Card>

        {/* Beyonder Shield */}
        <Card className="space-y-3 p-4">
          <div className="flex items-center justify-between">
            <div className="flex items-center gap-2">
              <Shield className="h-4 w-4 text-sc-ok" />
              <div>
                <div className="text-xs font-semibold">Beyonder Shield (Network + Cosmetic CSS)</div>
                <div className="font-mono text-2xs text-sc-fg-muted">
                  {snapshot.shield.filter_rules_count} active filter rules · {snapshot.shield.total_blocked} blocked this session
                </div>
              </div>
            </div>
            <Button
              variant="secondary"
              size="sm"
              disabled={busy}
              onClick={async () => {
                setBusy(true);
                try {
                  const res = await api.refreshShieldFilterLists();
                  setStatus(`Updated EasyList + EasyPrivacy (${res.filter_rules_count} active rules).`);
                } catch (err) {
                  setStatus(`Filter update failed: ${String(err)}`);
                } finally {
                  setBusy(false);
                }
              }}
            >
              <RefreshCw className={`h-3.5 w-3.5 ${busy ? "animate-spin" : ""}`} />
              <span>Update EasyList</span>
            </Button>
          </div>

          <div>
            <label className="mb-1 block text-2xs text-sc-fg-secondary">
              Custom Adblock Plus Filter Rules (one per line)
            </label>
            <textarea
              rows={4}
              value={customRules}
              onChange={(e) => setCustomRules(e.target.value)}
              placeholder="||ads.example.com^&#10;example.com##.promo-banner"
              className="w-full rounded border border-sc-border bg-sc-bg p-2.5 font-mono text-xs text-sc-fg focus:border-sc-border-strong focus:outline-none"
            />
            <div className="mt-2">
              <Button
                variant="primary"
                size="xs"
                onClick={async () => {
                  const res = await api.saveShieldCustomRules(customRules);
                  setStatus(`Saved ${res.custom_rules_count} custom Shield rules.`);
                }}
              >
                Save Filter Rules
              </Button>
            </div>
          </div>
        </Card>

        {/* Chrome / Edge / HTML Bookmark Importer */}
        <Card className="space-y-3 p-4">
          <div className="flex items-center gap-2">
            <Download className="h-4 w-4" />
            <div className="text-xs font-semibold">Import Bookmarks (Chrome / Edge / HTML)</div>
          </div>

          {browsers.length > 0 ? (
            <div className="space-y-1.5">
              {browsers.map((b) => (
                <div
                  key={b.bookmarks_path}
                  className="flex items-center justify-between rounded border border-sc-border bg-sc-bg px-3 py-2 text-xs"
                >
                  <div>
                    <span className="font-medium">{b.browser_name}</span>
                    <div className="font-mono text-2xs text-sc-fg-muted">{b.bookmarks_path}</div>
                  </div>
                  <Button
                    variant="primary"
                    size="xs"
                    disabled={busy}
                    onClick={() => void handleImport(b.bookmarks_path)}
                  >
                    1-Click Import
                  </Button>
                </div>
              ))}
            </div>
          ) : (
            <Badge tone="neutral">No default local Chrome/Edge profile detected</Badge>
          )}

          <div className="flex gap-2 pt-1">
            <Input
              placeholder="C:\Path\To\bookmarks.html or Bookmarks JSON"
              value={customPath}
              onChange={(e) => setCustomPath(e.target.value)}
            />
            <Button
              variant="secondary"
              size="sm"
              disabled={busy || !customPath.trim()}
              onClick={() => void handleImport(customPath.trim())}
            >
              Import File
            </Button>
          </div>
        </Card>
      </div>
    </div>
  );
}
