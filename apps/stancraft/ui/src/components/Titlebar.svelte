<!-- File: apps/stancraft/ui/src/components/Titlebar.svelte -->
<script lang="ts">
  import { Minus, Search, Square, X } from "@lucide/svelte";
  import { Kbd } from "@stancraft/ui";
  import stancraftIcon from "../assets/stancraft-icon.png";

  export interface Props {
    onopencommand: () => void;
    onminimize: () => void;
    ontogglemaximize: () => void;
    oncloseortray: () => void;
  }

  let { onopencommand, onminimize, ontogglemaximize, oncloseortray }: Props = $props();
</script>

<header
  data-tauri-drag-region
  class="flex h-10 shrink-0 items-center justify-between border-b border-sc-border bg-sc-bg px-3"
>
  <div data-tauri-drag-region class="flex items-center gap-2">
    <img
      src={stancraftIcon}
      alt="StanCraft"
      class="h-5 w-5 shrink-0 rounded object-contain ring-1 ring-sc-border-strong"
    />
    <span data-tauri-drag-region class="text-xs font-semibold tracking-tight text-sc-fg">
      StanCraft
    </span>
    <span class="font-mono text-2xs text-sc-fg-muted">SUITE HUB</span>
  </div>

  <button
    type="button"
    onclick={onopencommand}
    class="flex h-7 w-72 items-center justify-between rounded border border-sc-border bg-sc-surface px-2.5 text-xs text-sc-fg-muted transition-colors hover:border-sc-border-strong hover:text-sc-fg"
  >
    <span class="flex items-center gap-1.5">
      <Search class="h-3.5 w-3.5" />
      <span>Search apps or commands...</span>
    </span>
    <Kbd>Ctrl+K</Kbd>
  </button>

  <div class="flex items-center gap-0.5">
    <button
      type="button"
      aria-label="Minimize window"
      onclick={onminimize}
      class="flex h-7 w-8 items-center justify-center rounded text-sc-fg-secondary transition-colors hover:bg-sc-hover hover:text-sc-fg"
    >
      <Minus class="h-3.5 w-3.5" />
    </button>
    <button
      type="button"
      aria-label="Maximize window"
      onclick={ontogglemaximize}
      class="flex h-7 w-8 items-center justify-center rounded text-sc-fg-secondary transition-colors hover:bg-sc-hover hover:text-sc-fg"
    >
      <Square class="h-3 w-3" />
    </button>
    <button
      type="button"
      aria-label="Close to tray"
      onclick={oncloseortray}
      class="flex h-7 w-8 items-center justify-center rounded text-sc-fg-secondary transition-colors hover:bg-sc-hover hover:text-sc-err"
    >
      <X class="h-3.5 w-3.5" />
    </button>
  </div>
</header>
