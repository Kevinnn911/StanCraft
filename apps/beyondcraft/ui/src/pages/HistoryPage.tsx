// File: apps/beyondcraft/ui/src/pages/HistoryPage.tsx

import { useCallback, useEffect, useState } from "react";
import { Clock, Trash2 } from "lucide-react";
import { Badge, Button, Card, Input } from "@stancraft/ui";
import type { BeyondCraftApi } from "../lib/tauri";
import type { BrowserWindowSnapshot, HistoryEntry } from "../types/browser";

export function HistoryPage({
  snapshot,
  api,
}: {
  snapshot: BrowserWindowSnapshot;
  api: BeyondCraftApi;
}): JSX.Element {
  const [query, setQuery] = useState("");
  const [entries, setEntries] = useState<HistoryEntry[]>([]);

  const load = useCallback(async () => {
    const rows = await api.listHistory(query.trim() || undefined, 250);
    setEntries(rows);
  }, [api, query]);

  useEffect(() => {
    void load();
  }, [load]);

  return (
    <div className="min-h-screen bg-sc-bg px-6 py-8 text-sc-fg">
      <div className="mx-auto max-w-4xl space-y-5">
        <div className="flex items-center justify-between">
          <div>
            <h1 className="text-base font-semibold">Browsing History</h1>
            <p className="mt-0.5 text-xs text-sc-fg-muted">
              Stored locally in SQLite WAL (or strictly in-memory during Incognito).
            </p>
          </div>
          <Button
            variant="danger"
            size="sm"
            onClick={async () => {
              await api.clearHistory();
              await load();
            }}
          >
            <Trash2 className="h-3.5 w-3.5" /> Clear History
          </Button>
        </div>

        <Input
          placeholder="Filter history by title or URL..."
          value={query}
          onChange={(e) => setQuery(e.target.value)}
        />

        <Card className="divide-y divide-sc-border overflow-hidden">
          {entries.length === 0 ? (
            <div className="p-8 text-center text-xs text-sc-fg-muted">No history entries.</div>
          ) : (
            entries.map((h) => (
              <button
                key={h.id}
                type="button"
                onClick={() =>
                  void api.navigateOmnibox({
                    windowId: snapshot.window_id,
                    tabId: snapshot.active_tab_id ?? undefined,
                    input: h.url,
                  })
                }
                className="flex w-full items-center justify-between px-4 py-2.5 text-left text-xs hover:bg-sc-hover"
              >
                <div className="flex min-w-0 items-center gap-2.5 pr-4">
                  <Clock className="h-3.5 w-3.5 shrink-0 text-sc-fg-muted" />
                  <div className="min-w-0">
                    <div className="truncate font-medium text-sc-fg">{h.title || h.url}</div>
                    <div className="truncate font-mono text-2xs text-sc-fg-muted">{h.url}</div>
                  </div>
                </div>
                <Badge tone="neutral">{h.visit_count}x</Badge>
              </button>
            ))
          )}
        </Card>
      </div>
    </div>
  );
}
