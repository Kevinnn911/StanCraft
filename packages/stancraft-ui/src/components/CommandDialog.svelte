<!-- File: packages/stancraft-ui/src/components/CommandDialog.svelte -->
<script lang="ts">
  import { fade, fly } from "svelte/transition";
  import { Search } from "@lucide/svelte";
  import Kbd from "./Kbd.svelte";
  import { prefersReducedMotion } from "../theme.svelte";
  import type { CommandItem } from "../types";

  export interface Props {
    open: boolean;
    onclose: () => void;
    items: CommandItem[];
    placeholder?: string;
  }

  let {
    open,
    onclose,
    items,
    placeholder = "Type a command or search...",
  }: Props = $props();

  let query = $state("");
  let activeIndex = $state(0);
  let inputEl = $state<HTMLInputElement | null>(null);
  let dur = $derived(prefersReducedMotion() ? 0 : 120);

  let filtered = $derived.by(() => {
    const q = query.trim().toLowerCase();
    if (!q) {
      return items;
    }
    return items.filter(
      (item) =>
        item.label.toLowerCase().includes(q) ||
        (item.description?.toLowerCase().includes(q) ?? false) ||
        (item.group?.toLowerCase().includes(q) ?? false),
    );
  });

  $effect(() => {
    if (open) {
      query = "";
      activeIndex = 0;
      window.setTimeout(() => inputEl?.focus(), 0);
    }
  });

  $effect(() => {
    void query;
    activeIndex = 0;
  });

  $effect(() => {
    if (!open) {
      return;
    }
    const handleKey = (e: KeyboardEvent): void => {
      if (e.key === "Escape") {
        e.preventDefault();
        onclose();
      } else if (e.key === "ArrowDown") {
        e.preventDefault();
        activeIndex = filtered.length === 0 ? 0 : (activeIndex + 1) % filtered.length;
      } else if (e.key === "ArrowUp") {
        e.preventDefault();
        activeIndex =
          filtered.length === 0 ? 0 : (activeIndex - 1 + filtered.length) % filtered.length;
      } else if (e.key === "Enter") {
        const selected = filtered[activeIndex];
        if (selected) {
          e.preventDefault();
          selected.onSelect();
          onclose();
        }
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
    class="fixed inset-0 z-50 flex items-start justify-center bg-black/65 p-4 pt-20"
    role="dialog"
    aria-modal="true"
    aria-label="Command palette"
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
      transition:fly={{ y: -8, duration: dur }}
      class="w-full max-w-xl overflow-hidden rounded-md border border-sc-border-strong bg-sc-surface shadow-2xl"
      onclick={(e) => e.stopPropagation()}
    >
      <div class="flex items-center gap-2 border-b border-sc-border px-3 py-2.5">
        <Search class="h-4 w-4 text-sc-fg-muted" />
        <input
          bind:this={inputEl}
          type="text"
          bind:value={query}
          {placeholder}
          class="w-full bg-transparent text-xs text-sc-fg placeholder:text-sc-fg-muted focus:outline-none"
        />
        <Kbd>Esc</Kbd>
      </div>
      <div class="max-h-72 overflow-y-auto py-1">
        {#if filtered.length === 0}
          <div class="px-4 py-6 text-center text-xs text-sc-fg-muted">
            No matching commands
          </div>
        {:else}
          {#each filtered as item, idx (item.id)}
            <button
              type="button"
              onmouseenter={() => (activeIndex = idx)}
              onclick={() => {
                item.onSelect();
                onclose();
              }}
              class={`flex w-full items-center justify-between px-3 py-2 text-left text-xs transition-colors ${
                idx === activeIndex
                  ? "bg-sc-active text-sc-fg"
                  : "text-sc-fg-secondary hover:bg-sc-hover"
              }`}
            >
              <div class="min-w-0 pr-3">
                <div class="truncate font-medium text-sc-fg">{item.label}</div>
                {#if item.description}
                  <div class="truncate text-2xs text-sc-fg-muted">{item.description}</div>
                {/if}
              </div>
              {#if item.shortcut}
                <Kbd>{item.shortcut}</Kbd>
              {/if}
            </button>
          {/each}
        {/if}
      </div>
    </div>
  </div>
{/if}
