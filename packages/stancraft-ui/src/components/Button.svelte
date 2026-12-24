<!-- File: packages/stancraft-ui/src/components/Button.svelte -->
<script lang="ts">
  import type { Snippet } from "svelte";
  import type { HTMLButtonAttributes } from "svelte/elements";

  export interface Props extends HTMLButtonAttributes {
    variant?: "primary" | "secondary" | "ghost" | "danger";
    size?: "xs" | "sm" | "md";
    class?: string;
    children?: Snippet;
  }

  const VARIANT_CLASSES: Record<NonNullable<Props["variant"]>, string> = {
    primary:
      "bg-sc-accent-bg text-sc-accent-fg border border-sc-accent-bg hover:opacity-90 font-medium",
    secondary:
      "bg-sc-surface text-sc-fg border border-sc-border hover:bg-sc-hover hover:border-sc-border-strong",
    ghost:
      "bg-transparent text-sc-fg-secondary border border-transparent hover:bg-sc-hover hover:text-sc-fg",
    danger:
      "bg-transparent text-sc-err border border-sc-border hover:bg-sc-hover hover:border-sc-err",
  };

  const SIZE_CLASSES: Record<NonNullable<Props["size"]>, string> = {
    xs: "h-6 px-2 text-2xs gap-1",
    sm: "h-7 px-2.5 text-xs gap-1.5",
    md: "h-8 px-3 text-xs gap-1.5",
  };

  let {
    variant = "secondary",
    size = "sm",
    class: className = "",
    type = "button",
    disabled = false,
    onclick,
    children,
    ...rest
  }: Props = $props();
</script>

<button
  {type}
  {disabled}
  onclick={(e) => {
    if (disabled) {
      e.preventDefault();
      return;
    }
    onclick?.(e);
  }}
  class={`inline-flex items-center justify-center rounded transition-colors focus:outline-none focus:ring-1 focus:ring-sc-border-strong disabled:pointer-events-none disabled:opacity-40 ${VARIANT_CLASSES[variant]} ${SIZE_CLASSES[size]} ${className}`}
  {...rest}
>
  {@render children?.()}
</button>
