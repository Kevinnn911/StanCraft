// File: apps/beyondcraft/ui/src/pages/DownloadsPage.tsx

import { useEffect, useState } from "react";
import { Download, FolderOpen } from "lucide-react";
import { Badge, Button, Card } from "@stancraft/ui";
import { formatRam, type BeyondCraftApi } from "../lib/tauri";
import type { DownloadRecord } from "../types/browser";

export function DownloadsPage({ api }: { api: BeyondCraftApi }): JSX.Element {
  const [items, setItems] = useState<DownloadRecord[]>([]);

  useEffect(() => {
    let active = true;
    const load = (): void => {
      void api
        .listDownloads()
        .then((rows) => {
          if (active) {
            setItems(rows);
          }
        })
        .catch(() => {});
    };
    load();
    let unlisten: (() => void) | null = null;
    void api
      .onDownloadsUpdated(() => {
        if (active) {
          load();
        }
      })
      .then((fn) => {
        unlisten = fn;
      })
      .catch(() => {});
    return () => {
      active = false;
      unlisten?.();
    };
  }, [api]);

  return (
    <div className="min-h-screen bg-sc-bg px-6 py-8 text-sc-fg">
      <div className="mx-auto max-w-4xl space-y-5">
        <div>
          <h1 className="text-base font-semibold">Downloads</h1>
          <p className="mt-0.5 text-xs text-sc-fg-muted">
            Files downloaded through BeyondCraft WebView2 sessions.
          </p>
        </div>

        <Card className="divide-y divide-sc-border overflow-hidden">
          {items.length === 0 ? (
            <div className="p-8 text-center text-xs text-sc-fg-muted">No downloads recorded yet.</div>
          ) : (
            items.map((dl) => (
              <div key={dl.id} className="flex items-center justify-between px-4 py-3 text-xs">
                <div className="flex min-w-0 items-center gap-2.5 pr-4">
                  <Download className="h-4 w-4 shrink-0 text-sc-fg-muted" />
                  <div className="min-w-0">
                    <div className="flex items-center gap-2">
                      <span className="truncate font-medium">{dl.filename}</span>
                      <Badge
                        tone={
                          dl.state === "completed"
                            ? "ok"
                            : dl.state === "interrupted"
                              ? "err"
                              : "warn"
                        }
                      >
                        {dl.state}
                      </Badge>
                    </div>
                    <div className="mt-0.5 truncate font-mono text-2xs text-sc-fg-muted">
                      {formatRam(dl.received_bytes)} / {formatRam(dl.total_bytes)} · {dl.save_path}
                    </div>
                  </div>
                </div>
                <Button
                  variant="secondary"
                  size="xs"
                  onClick={() => void api.revealDownloadPath(dl.save_path)}
                >
                  <FolderOpen className="h-3 w-3" /> Show in Folder
                </Button>
              </div>
            ))
          )}
        </Card>
      </div>
    </div>
  );
}
