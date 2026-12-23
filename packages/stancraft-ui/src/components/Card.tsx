// File: packages/stancraft-ui/src/components/Card.tsx

import type { HTMLAttributes, ReactNode } from "react";

export interface CardProps extends HTMLAttributes<HTMLDivElement> {
  children?: ReactNode;
}

export function Card({ className = "", children, ...rest }: CardProps): JSX.Element {
  return (
    <div
      className={`rounded-md border border-sc-border bg-sc-surface transition-colors ${className}`}
      {...rest}
    >
      {children}
    </div>
  );
}
