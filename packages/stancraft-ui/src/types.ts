// File: packages/stancraft-ui/src/types.ts

export interface CommandItem {
  id: string;
  label: string;
  description?: string;
  shortcut?: string;
  group?: string;
  onSelect: () => void;
}
