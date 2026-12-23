// File: apps/beyondcraft/ui/src/pages/BookmarksPage.tsx

import { useCallback, useEffect, useState } from "react";
import { Bookmark as BookmarkIcon, Folder, Plus, Trash2 } from "lucide-react";
import { Button, Card, Input } from "@stancraft/ui";
import type { BeyondCraftApi } from "../lib/tauri";
import type { Bookmark, BrowserWindowSnapshot } from "../types/browser";

export function BookmarksPage({
  snapshot,
  api,
}: {
  snapshot: BrowserWindowSnapshot;
  api: BeyondCraftApi;
}): JSX.Element {
  const [items, setItems] = useState<Bookmark[]>([]);
  const [title, setTitle] = useState("");
  const [url, setUrl] = useState("");

  const load = useCallback(async () => {
    const rows = await api.listBookmarks();
    setItems(rows);
  }, [api]);

  useEffect(() => {
    void load();
  }, [load]);

  const handleAdd = async (e: React.FormEvent): Promise<void> => {
    e.preventDefault();
    if (!title.trim() || !url.trim()) {
      return;
    }
    await api.addBookmark({
      window_id: snapshot.window_id,
      title: title.trim(),
      url: url.trim(),
      is_folder: false,
      on_toolbar: true,
    });
    setTitle("");
    setUrl("");
    await load();
  };

  return (
    <div className="min-h-screen bg-sc-bg px-6 py-8 text-sc-fg">
      <div className="mx-auto max-w-4xl space-y-5">
        <div>
          <h1 className="text-base font-semibold">Bookmarks Manager</h1>
          <p className="mt-0.5 text-xs text-sc-fg-muted">
            Organize toolbar pins and imported Chrome/Edge bookmarks.
          </p>
        </div>

        <Card className="p-4">
          <form onSubmit={handleAdd} className="grid grid-cols-1 gap-2 sm:grid-cols-3">
            <Input
              placeholder="Title"
              value={title}
              onChange={(e) => setTitle(e.target.value)}
            />
            <Input
              placeholder="https://example.com"
              value={url}
              onChange={(e) => setUrl(e.target.value)}
            />
            <Button variant="primary" size="md" type="submit">
              <Plus className="h-3.5 w-3.5" /> Add Bookmark
            </Button>
          </form>
        </Card>

        <Card className="divide-y divide-sc-border overflow-hidden">
          {items.length === 0 ? (
            <div className="p-8 text-center text-xs text-sc-fg-muted">No bookmarks saved yet.</div>
          ) : (
            items.map((bm) => (
              <div key={bm.id} className="flex items-center justify-between px-4 py-2.5 text-xs">
                <button
                  type="button"
                  disabled={bm.is_folder || !bm.url}
                  onClick={() =>
                    bm.url &&
                    void api.navigateOmnibox({
                      windowId: snapshot.window_id,
                      tabId: snapshot.active_tab_id ?? undefined,
                      input: bm.url,
                    })
                  }
                  className="flex min-w-0 flex-1 items-center gap-2.5 pr-4 text-left hover:text-sc-fg disabled:cursor-default"
                >
                  {bm.is_folder ? (
                    <Folder className="h-3.5 w-3.5 shrink-0 text-sc-fg-muted" />
                  ) : (
                    <BookmarkIcon className="h-3.5 w-3.5 shrink-0 text-sc-fg-muted" />
                  )}
                  <div className="min-w-0">
                    <div className="truncate font-medium">{bm.title}</div>
                    {bm.url ? (
                      <div className="truncate font-mono text-2xs text-sc-fg-muted">{bm.url}</div>
                    ) : null}
                  </div>
                </button>
                <Button
                  variant="ghost"
                  size="xs"
                  onClick={async () => {
                    await api.deleteBookmark(snapshot.window_id, bm.id);
                    await load();
                  }}
                >
                  <Trash2 className="h-3.5 w-3.5" />
                </Button>
              </div>
            ))
          )}
        </Card>
      </div>
    </div>
  );
}
