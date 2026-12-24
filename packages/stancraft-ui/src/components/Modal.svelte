<!-- File: packages/stancraft-ui/src/components/Modal.svelte -->
<script lang="ts">
  import type { Snippet } from "svelte";
  import { fade, fly } from "svelte/transition";
  import { X } from "@lucide/svelte";
  import { prefersReducedMotion } from "../theme.svelte";

  export interface Props {
    open: boolean;
    title: string;
    subtitle?: string;
    onclose: () => void;
    children?: Snippet;
  }

  let { open, title, subtitle, onclose, children }: Props = $props();
  let dur = $derived(prefersReducedMotion() ? 0 : 120);

  $effect(() => {
    if (!open) {
      return;
    }
    const handleKey = (e: KeyboardEvent): void => {
      if (e.key === "Escape") {
        onclose();
      }
    };
    window.addEventListener("keydown", handleKey);
    return () => window.removeEventListener("keydown", handleKey);
  });
</script>

{#if open}
  <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
  <div
    transition:fade={{ duration: dur }}
    class="fixed inset-0 z-50 flex items-center justify-center bg-black/70 p-4"
    role="dialog"
    aria-modal="true"
    aria-label={title}
    tabindex="-1"
    onclick={onclose}
    onkeydown={(e) => {
      if (e.key === "Escape") {
        onclose();
      }
    }}
  >
    <!-- svelte-ignore a11y_click_events_have_key_events -->
    <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
    <div
      role="document"
      transition:fly={{ y: 8, duration: dur }}
      class="w-full max-w-lg rounded-md border border-sc-border-strong bg-sc-surface shadow-2xl"
      onclick={(e) => e.stopPropagation()}
    >
      <div class="flex items-start justify-between border-b border-sc-border px-4 py-3">
        <div>
          <h2 class="text-sm font-medium text-sc-fg">{title}</h2>
          {#if subtitle}
            <p class="mt-0.5 text-xs text-sc-fg-muted">{subtitle}</p>
          {/if}
        </div>
        <button
          type="button"
          aria-label="Close modal"
          onclick={onclose}
          class="rounded p-1 text-sc-fg-muted transition-colors hover:bg-sc-hover hover:text-sc-fg"
        >
          <X class="h-4 w-4" />
        </button>
      </div>
      <div class="p-4">
        {@render children?.()}
      </div>
    </div>
  </div>
{/if}
