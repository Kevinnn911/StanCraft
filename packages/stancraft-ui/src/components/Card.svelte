<!-- File: packages/stancraft-ui/src/components/Card.svelte -->
<script lang="ts">
  import type { Snippet } from "svelte";
  import type { HTMLAttributes } from "svelte/elements";

  export interface Props extends HTMLAttributes<HTMLDivElement> {
    class?: string;
    children?: Snippet;
  }

  let { class: className = "", children, ...rest }: Props = $props();
</script>

<div
  class={`rounded-md border border-sc-border bg-sc-surface transition-colors ${className}`}
  {...rest}
>
  {@render children?.()}
</div>
