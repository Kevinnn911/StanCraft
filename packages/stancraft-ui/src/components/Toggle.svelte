<!-- File: packages/stancraft-ui/src/components/Toggle.svelte -->
<script lang="ts">
  export interface Props {
    checked: boolean;
    onchange: (next: boolean) => void;
    label: string;
    disabled?: boolean;
  }

  let { checked, onchange, label, disabled = false }: Props = $props();
</script>

<button
  type="button"
  role="switch"
  aria-checked={checked}
  aria-label={label}
  {disabled}
  onclick={() => onchange(!checked)}
  class={`relative inline-flex h-5 w-9 shrink-0 items-center rounded-full border transition-colors focus:outline-none focus:ring-1 focus:ring-sc-border-strong disabled:opacity-40 ${
    checked
      ? "border-sc-accent-bg bg-sc-accent-bg"
      : "border-sc-border-strong bg-sc-hover"
  }`}
>
  <span
    class={`inline-block h-3.5 w-3.5 rounded-full transition-transform ${
      checked
        ? "translate-x-4 bg-sc-accent-fg"
        : "translate-x-0.5 bg-sc-fg-secondary"
    }`}
  ></span>
</button>
