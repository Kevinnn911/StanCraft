// File: packages/stancraft-ui/src/components/CommandDialog.tsx

import { useEffect, useMemo, useRef, useState } from "react";
import { Search } from "lucide-react";
import { Kbd } from "./Kbd";

export interface CommandItem {
  id: string;
  label: string;
  description?: string;
  shortcut?: string;
  group?: string;
  onSelect: () => void;
}

export interface CommandDialogProps {
  open: boolean;
  onClose: () => void;
  items: CommandItem[];
  placeholder?: string;
}

export function CommandDialog({
  open,
  onClose,
  items,
  placeholder = "Type a command or search...",
}: CommandDialogProps): JSX.Element | null {
  const [query, setQuery] = useState("");
  const [activeIndex, setActiveIndex] = useState(0);
  const inputRef = useRef<HTMLInputElement>(null);

  const filtered = useMemo(() => {
    const q = query.trim().toLowerCase();
    if (!q) {
      return items;
    }
    return items.filter(
      (item) =>
        item.label.toLowerCase().includes(q) ||
        (item.description?.toLowerCase().includes(q) ?? false) ||
        (item.group?.toLowerCase().includes(q) ?? false),
    );
  }, [items, query]);

  useEffect(() => {
    if (open) {
      setQuery("");
      setActiveIndex(0);
      setTimeout(() => inputRef.current?.focus(), 0);
    }
  }, [open]);

  useEffect(() => {
    setActiveIndex(0);
  }, [query]);

  useEffect(() => {
    if (!open) {
      return;
    }
    const handleKey = (e: KeyboardEvent): void => {
      if (e.key === "Escape") {
        e.preventDefault();
        onClose();
      } else if (e.key === "ArrowDown") {
        e.preventDefault();
        setActiveIndex((prev) => (filtered.length === 0 ? 0 : (prev + 1) % filtered.length));
      } else if (e.key === "ArrowUp") {
        e.preventDefault();
        setActiveIndex((prev) =>
          filtered.length === 0 ? 0 : (prev - 1 + filtered.length) % filtered.length,
        );
      } else if (e.key === "Enter") {
        const selected = filtered[activeIndex];
        if (selected) {
          e.preventDefault();
          selected.onSelect();
          onClose();
        }
      }
    };
    window.addEventListener("keydown", handleKey);
    return () => window.removeEventListener("keydown", handleKey);
  }, [open, filtered, activeIndex, onClose]);

  if (!open) {
    return null;
  }

  return (
    <div
      className="fixed inset-0 z-50 flex items-start justify-center bg-black/65 pt-20 p-4"
      role="dialog"
      aria-modal="true"
      aria-label="Command palette"
      onClick={onClose}
    >
      <div
        className="w-full max-w-xl overflow-hidden rounded-md border border-sc-border-strong bg-sc-surface shadow-2xl"
        onClick={(e) => e.stopPropagation()}
      >
        <div className="flex items-center gap-2 border-b border-sc-border px-3 py-2.5">
          <Search className="h-4 w-4 text-sc-fg-muted" />
          <input
            ref={inputRef}
            type="text"
            value={query}
            onChange={(e) => setQuery(e.target.value)}
            placeholder={placeholder}
            className="w-full bg-transparent text-xs text-sc-fg placeholder:text-sc-fg-muted focus:outline-none"
          />
          <Kbd>Esc</Kbd>
        </div>
        <div className="max-h-72 overflow-y-auto py-1">
          {filtered.length === 0 ? (
            <div className="px-4 py-6 text-center text-xs text-sc-fg-muted">
              No matching commands
            </div>
          ) : (
            filtered.map((item, idx) => (
              <button
                key={item.id}
                type="button"
                onMouseEnter={() => setActiveIndex(idx)}
                onClick={() => {
                  item.onSelect();
                  onClose();
                }}
                className={`flex w-full items-center justify-between px-3 py-2 text-left text-xs transition-colors ${
                  idx === activeIndex
                    ? "bg-sc-active text-sc-fg"
                    : "text-sc-fg-secondary hover:bg-sc-hover"
                }`}
              >
                <div className="min-w-0 pr-3">
                  <div className="truncate font-medium text-sc-fg">{item.label}</div>
                  {item.description ? (
                    <div className="truncate text-2xs text-sc-fg-muted">{item.description}</div>
                  ) : null}
                </div>
                {item.shortcut ? <Kbd>{item.shortcut}</Kbd> : null}
              </button>
            ))
          )}
        </div>
      </div>
    </div>
  );
}
