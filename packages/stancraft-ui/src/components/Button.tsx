// File: packages/stancraft-ui/src/components/Button.tsx

import type { ButtonHTMLAttributes, ReactNode } from "react";

export interface ButtonProps extends ButtonHTMLAttributes<HTMLButtonElement> {
  variant?: "primary" | "secondary" | "ghost" | "danger";
  size?: "xs" | "sm" | "md";
  children?: ReactNode;
}

const VARIANT_CLASSES: Record<NonNullable<ButtonProps["variant"]>, string> = {
  primary:
    "bg-sc-accent-bg text-sc-accent-fg border border-sc-accent-bg hover:opacity-90 font-medium",
  secondary:
    "bg-sc-surface text-sc-fg border border-sc-border hover:bg-sc-hover hover:border-sc-border-strong",
  ghost:
    "bg-transparent text-sc-fg-secondary border border-transparent hover:bg-sc-hover hover:text-sc-fg",
  danger:
    "bg-transparent text-sc-err border border-sc-border hover:bg-sc-hover hover:border-sc-err",
};

const SIZE_CLASSES: Record<NonNullable<ButtonProps["size"]>, string> = {
  xs: "h-6 px-2 text-2xs gap-1",
  sm: "h-7 px-2.5 text-xs gap-1.5",
  md: "h-8 px-3 text-xs gap-1.5",
};

export function Button({
  variant = "secondary",
  size = "sm",
  className = "",
  type = "button",
  children,
  ...rest
}: ButtonProps): JSX.Element {
  return (
    <button
      type={type}
      className={`inline-flex items-center justify-center rounded transition-colors focus:outline-none focus:ring-1 focus:ring-sc-border-strong disabled:opacity-40 disabled:pointer-events-none ${VARIANT_CLASSES[variant]} ${SIZE_CLASSES[size]} ${className}`}
      {...rest}
    >
      {children}
    </button>
  );
}
