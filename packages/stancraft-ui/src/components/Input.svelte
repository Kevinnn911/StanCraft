<!-- File: packages/stancraft-ui/src/components/Input.svelte -->
<script lang="ts">
  import type { HTMLInputAttributes } from "svelte/elements";

  export interface Props extends HTMLInputAttributes {
    value?: string;
    el?: HTMLInputElement | null;
    class?: string;
  }

  let {
    value = $bindable(""),
    el = $bindable<HTMLInputElement | null>(null),
    class: className = "",
    ...rest
  }: Props = $props();
</script>

<input
  bind:this={el}
  bind:value
  class={`h-8 w-full rounded border border-sc-border bg-sc-bg px-2.5 text-xs text-sc-fg placeholder:text-sc-fg-muted transition-colors focus:border-sc-border-strong focus:outline-none focus:ring-1 focus:ring-sc-fg/15 ${className}`}
  {...rest}
/>
