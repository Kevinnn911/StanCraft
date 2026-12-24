<!-- File: packages/stancraft-ui/src/components/Kbd.svelte -->
<script lang="ts">
  import type { Snippet } from "svelte";

  let { children }: { children?: Snippet } = $props();
</script>

<kbd
  class="inline-flex items-center rounded border border-sc-border bg-sc-bg px-1.5 py-0.5 font-mono text-2xs text-sc-fg-muted"
>
  {@render children?.()}
</kbd>
