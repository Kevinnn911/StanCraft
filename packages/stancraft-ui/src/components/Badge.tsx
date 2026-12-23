// File: packages/stancraft-ui/src/components/Badge.tsx

import type { ReactNode } from "react";

export interface BadgeProps {
  tone?: "neutral" | "ok" | "warn" | "err";
  className?: string;
  children?: ReactNode;
}

const TONE_CLASSES: Record<NonNullable<BadgeProps["tone"]>, string> = {
  neutral: "bg-sc-hover text-sc-fg-secondary border-sc-border",
  ok: "bg-sc-hover text-sc-ok border-sc-border",
  warn: "bg-sc-hover text-sc-warn border-sc-border",
  err: "bg-sc-hover text-sc-err border-sc-border",
};

export function Badge({ tone = "neutral", className = "", children }: BadgeProps): JSX.Element {
  return (
    <span
      className={`inline-flex items-center gap-1 rounded border px-1.5 py-0.5 font-mono text-2xs leading-none ${TONE_CLASSES[tone]} ${className}`}
    >
      {children}
    </span>
  );
}
