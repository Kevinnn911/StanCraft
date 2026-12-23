// File: apps/beyondcraft/ui/src/pages/ExtensionsPage.tsx

import { useCallback, useEffect, useState } from "react";
import { AlertTriangle, Code2, Download, FolderInput, Puzzle, Trash2 } from "lucide-react";
import { Badge, Button, Card, Input, Toggle } from "@stancraft/ui";
import type { BeyondCraftApi } from "../lib/tauri";
import type {
  BrowserWindowSnapshot,
  ExtensionManifestSummary,
  UserscriptRecord,
} from "../types/browser";

const SAMPLE_USERSCRIPT = `// ==UserScript==
// @name        Clean Reading Width
// @namespace   beyondcraft.local
// @version     1.0.0
// @match       https://en.wikipedia.org/*
// @run-at      document-end
// ==/UserScript==
GM_addStyle('body { letter-spacing: 0.01em; }');
`;

export function ExtensionsPage({
  snapshot,
  api,
}: {
  snapshot: BrowserWindowSnapshot;
  api: BeyondCraftApi;
}): JSX.Element {
  const [tab, setTab] = useState<"mv3" | "userscripts">("mv3");
  const [extensions, setExtensions] = useState<ExtensionManifestSummary[]>([]);
  const [userscripts, setUserscripts] = useState<UserscriptRecord[]>([]);
  const [cwsInput, setCwsInput] = useState("");
  const [unpackedPath, setUnpackedPath] = useState("");
  const [scriptSource, setScriptSource] = useState(SAMPLE_USERSCRIPT);
  const [busy, setBusy] = useState(false);
  const [status, setStatus] = useState<string | null>(null);

  const loadAll = useCallback(async () => {
    try {
      const [exts, scripts] = await Promise.all([api.listExtensions(), api.listUserscripts()]);
      setExtensions(exts);
      setUserscripts(scripts);
    } catch (err) {
      setStatus(String(err));
    }
  }, [api]);

  useEffect(() => {
    void loadAll();
  }, [loadAll]);

  const handleInstallCws = async (e: React.FormEvent): Promise<void> => {
    e.preventDefault();
    if (!cwsInput.trim()) {
      return;
    }
    setBusy(true);
    setStatus(null);
    try {
      const ext = await api.installExtensionFromCws(cwsInput.trim());
      setStatus(`Installed MV3 extension: ${ext.name} v${ext.version}`);
      setCwsInput("");
      await loadAll();
    } catch (err) {
      setStatus(`CRX3 install failed: ${String(err)}`);
    } finally {
      setBusy(false);
    }
  };

  const handleInstallUnpacked = async (e: React.FormEvent): Promise<void> => {
    e.preventDefault();
    if (!unpackedPath.trim()) {
      return;
    }
    setBusy(true);
    setStatus(null);
    try {
      const ext = await api.installExtensionUnpacked(unpackedPath.trim());
      setStatus(`Loaded unpacked MV3 extension: ${ext.name} v${ext.version}`);
      setUnpackedPath("");
      await loadAll();
    } catch (err) {
      setStatus(`Unpacked load failed: ${String(err)}`);
    } finally {
      setBusy(false);
    }
  };

  const handleSaveUserscript = async (): Promise<void> => {
    setBusy(true);
    setStatus(null);
    try {
      const rec = await api.saveUserscript(null, scriptSource, true);
      setStatus(`Saved userscript: ${rec.name} v${rec.version}`);
      await loadAll();
    } catch (err) {
      setStatus(String(err));
    } finally {
      setBusy(false);
    }
  };

  return (
    <div className="min-h-screen bg-sc-bg px-6 py-8 text-sc-fg">
      <div className="mx-auto max-w-4xl space-y-6">
        <div className="flex items-center justify-between">
          <div>
            <h1 className="text-base font-semibold">Extensions & Userscripts</h1>
            <p className="mt-0.5 text-xs text-sc-fg-muted">
              Native WebView2 Manifest V3 runtime with direct Chrome Web Store CRX3 unpacking and safe Userscripts.
            </p>
          </div>
          <div className="flex gap-1 rounded border border-sc-border bg-sc-surface p-1">
            <button
              type="button"
              onClick={() => setTab("mv3")}
              className={`inline-flex items-center gap-1.5 rounded px-3 py-1 text-xs font-medium ${
                tab === "mv3" ? "bg-sc-active text-sc-fg" : "text-sc-fg-muted hover:text-sc-fg"
              }`}
            >
              <Puzzle className="h-3.5 w-3.5" /> MV3 Extensions ({extensions.length})
            </button>
            <button
              type="button"
              onClick={() => setTab("userscripts")}
              className={`inline-flex items-center gap-1.5 rounded px-3 py-1 text-xs font-medium ${
                tab === "userscripts"
                  ? "bg-sc-active text-sc-fg"
                  : "text-sc-fg-muted hover:text-sc-fg"
              }`}
            >
              <Code2 className="h-3.5 w-3.5" /> Userscripts ({userscripts.length})
            </button>
          </div>
        </div>

        {status ? (
          <div className="rounded border border-sc-border-strong bg-sc-surface px-3 py-2 font-mono text-2xs text-sc-fg-secondary">
            {status}
          </div>
        ) : null}

        {tab === "mv3" ? (
          <div className="space-y-4">
            <div className="grid grid-cols-1 gap-3 md:grid-cols-2">
              <Card className="p-4">
                <div className="mb-2 flex items-center gap-1.5 text-xs font-semibold">
                  <Download className="h-3.5 w-3.5" /> Install from Chrome Web Store (.crx3)
                </div>
                <form onSubmit={handleInstallCws} className="flex gap-2">
                  <Input
                    placeholder="Paste Chrome Web Store URL or 32-char ID..."
                    value={cwsInput}
                    onChange={(e) => setCwsInput(e.target.value)}
                  />
                  <Button variant="primary" size="sm" type="submit" disabled={busy}>
                    Install
                  </Button>
                </form>
              </Card>

              <Card className="p-4">
                <div className="mb-2 flex items-center gap-1.5 text-xs font-semibold">
                  <FolderInput className="h-3.5 w-3.5" /> Load Unpacked MV3 Folder
                </div>
                <form onSubmit={handleInstallUnpacked} className="flex gap-2">
                  <Input
                    placeholder="C:\Path\To\ExtensionFolder"
                    value={unpackedPath}
                    onChange={(e) => setUnpackedPath(e.target.value)}
                  />
                  <Button variant="secondary" size="sm" type="submit" disabled={busy}>
                    Load
                  </Button>
                </form>
              </Card>
            </div>

            <div className="space-y-2.5">
              {extensions.length === 0 ? (
                <Card className="p-8 text-center text-xs text-sc-fg-muted">
                  No Manifest V3 extensions installed in profile &ldquo;{snapshot.profile_slug}&rdquo;.
                </Card>
              ) : (
                extensions.map((ext) => (
                  <Card key={ext.id} className="space-y-2 p-4">
                    <div className="flex items-start justify-between gap-3">
                      <div>
                        <div className="flex items-center gap-2">
                          <span className="text-sm font-semibold">{ext.name}</span>
                          <Badge tone="neutral">v{ext.version}</Badge>
                          <Badge tone="ok">MV{ext.manifest_version}</Badge>
                        </div>
                        <p className="mt-1 text-xs text-sc-fg-secondary">
                          {ext.description || "No description provided."}
                        </p>
                        <div className="mt-1 font-mono text-2xs text-sc-fg-muted">ID: {ext.id}</div>
                      </div>

                      <div className="flex items-center gap-2">
                        {ext.default_popup ? (
                          <Button
                            variant="secondary"
                            size="xs"
                            onClick={() =>
                              void api.openTab({
                                windowId: snapshot.window_id,
                                url: `chrome-extension://${ext.id}/${ext.default_popup}`,
                              })
                            }
                          >
                            Open Popup
                          </Button>
                        ) : null}
                        {ext.options_page ? (
                          <Button
                            variant="secondary"
                            size="xs"
                            onClick={() =>
                              void api.openTab({
                                windowId: snapshot.window_id,
                                url: `chrome-extension://${ext.id}/${ext.options_page}`,
                              })
                            }
                          >
                            Options
                          </Button>
                        ) : null}
                        <Toggle
                          checked={ext.enabled}
                          onChange={async (next) => {
                            try {
                              await api.toggleExtensionEnabled(ext.id, next);
                              await loadAll();
                            } catch (err) {
                              setStatus(String(err));
                            }
                          }}
                          label={`Toggle ${ext.name}`}
                        />
                        <Button
                          variant="danger"
                          size="xs"
                          onClick={async () => {
                            await api.removeExtension(ext.id, ext.name);
                            await loadAll();
                          }}
                        >
                          <Trash2 className="h-3 w-3" />
                        </Button>
                      </div>
                    </div>

                    {ext.compatibility_warnings.length > 0 ? (
                      <div className="rounded border border-sc-warn/40 bg-sc-bg p-2.5 text-2xs text-sc-warn">
                        <div className="flex items-center gap-1.5 font-medium">
                          <AlertTriangle className="h-3.5 w-3.5" /> WebView2 Compatibility Notes
                        </div>
                        <ul className="mt-1 list-disc space-y-0.5 pl-4">
                          {ext.compatibility_warnings.map((w) => (
                            <li key={w}>{w}</li>
                          ))}
                        </ul>
                      </div>
                    ) : null}
                  </Card>
                ))
              )}
            </div>
          </div>
        ) : (
          <div className="space-y-4">
            <Card className="space-y-3 p-4">
              <div className="flex items-center justify-between">
                <div>
                  <div className="text-xs font-semibold">Add Userscript (.user.js)</div>
                  <div className="text-2xs text-sc-fg-muted">
                    Supports @match, @include, @exclude, @run-at, GM_info, GM_addStyle, and scoped SQLite GM_getValue/GM_setValue.
                  </div>
                </div>
                <Button variant="primary" size="sm" disabled={busy} onClick={handleSaveUserscript}>
                  Save Userscript
                </Button>
              </div>
              <textarea
                rows={9}
                value={scriptSource}
                onChange={(e) => setScriptSource(e.target.value)}
                className="w-full rounded border border-sc-border bg-sc-bg p-3 font-mono text-xs text-sc-fg focus:border-sc-border-strong focus:outline-none"
              />
            </Card>

            <div className="space-y-2">
              {userscripts.map((s) => (
                <Card key={s.id} className="flex items-center justify-between p-3.5">
                  <div>
                    <div className="flex items-center gap-2">
                      <span className="text-xs font-semibold">{s.name}</span>
                      <Badge tone="neutral">v{s.version}</Badge>
                    </div>
                    <div className="mt-0.5 font-mono text-2xs text-sc-fg-muted">{s.namespace}</div>
                  </div>
                  <div className="flex items-center gap-2">
                    <Toggle
                      checked={s.enabled}
                      onChange={async (next) => {
                        await api.saveUserscript(s.id, s.source_code, next);
                        await loadAll();
                      }}
                      label={`Toggle ${s.name}`}
                    />
                    <Button
                      variant="danger"
                      size="xs"
                      onClick={async () => {
                        await api.deleteUserscript(s.id);
                        await loadAll();
                      }}
                    >
                      <Trash2 className="h-3 w-3" />
                    </Button>
                  </div>
                </Card>
              ))}
            </div>
          </div>
        )}
      </div>
    </div>
  );
}
