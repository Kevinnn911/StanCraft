// File: packages/stancraft-ui/src/components/Input.tsx

import { forwardRef, type InputHTMLAttributes } from "react";

export type InputProps = InputHTMLAttributes<HTMLInputElement>;

export const Input = forwardRef<HTMLInputElement, InputProps>(function Input(
  { className = "", ...rest },
  ref,
) {
  return (
    <input
      ref={ref}
      className={`h-8 w-full rounded border border-sc-border bg-sc-bg px-2.5 text-xs text-sc-fg placeholder:text-sc-fg-muted focus:border-sc-border-strong focus:outline-none ${className}`}
      {...rest}
    />
  );
});
