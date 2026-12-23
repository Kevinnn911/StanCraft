// File: packages/stancraft-ui/src/components/Kbd.tsx

import type { ReactNode } from "react";

export function Kbd({ children }: { children?: ReactNode }): JSX.Element {
  return (
    <kbd className="inline-flex items-center rounded border border-sc-border bg-sc-bg px-1.5 py-0.5 font-mono text-2xs text-sc-fg-muted">
      {children}
    </kbd>
  );
}
