<!-- File: packages/stancraft-ui/src/components/Badge.svelte -->
<script lang="ts">
  import type { Snippet } from "svelte";

  export interface Props {
    tone?: "neutral" | "ok" | "warn" | "err";
    class?: string;
    children?: Snippet;
  }

  const TONE_CLASSES: Record<NonNullable<Props["tone"]>, string> = {
    neutral: "bg-sc-hover text-sc-fg-secondary border-sc-border",
    ok: "bg-sc-hover text-sc-ok border-sc-border",
    warn: "bg-sc-hover text-sc-warn border-sc-border",
    err: "bg-sc-hover text-sc-err border-sc-border",
  };

  let { tone = "neutral", class: className = "", children }: Props = $props();
</script>

<span
  class={`inline-flex items-center gap-1 rounded border px-1.5 py-0.5 font-mono text-2xs leading-none ${TONE_CLASSES[tone]} ${className}`}
>
  {@render children?.()}
</span>
