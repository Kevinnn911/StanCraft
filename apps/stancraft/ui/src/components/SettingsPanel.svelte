<!-- File: apps/stancraft/ui/src/components/SettingsPanel.svelte -->
<script lang="ts">
  import { Card, Toggle, type ThemeMode } from "@stancraft/ui";
  import type { SuiteConfig } from "../lib/tauri";

  export interface Props {
    config: SuiteConfig;
    onupdateconfig: (next: SuiteConfig) => Promise<void>;
  }

  let { config, onupdateconfig }: Props = $props();

  const THEMES: { id: ThemeMode; label: string }[] = [
    { id: "dark", label: "Dark (Obsidian)" },
    { id: "light", label: "Light (Daylight)" },
    { id: "system", label: "System Auto" },
  ];
</script>

<div class="space-y-4">
  <div>
    <h2 class="text-sm font-semibold text-sc-fg">Suite Settings</h2>
    <p class="mt-0.5 text-xs text-sc-fg-muted">
      Shared preferences synced automatically across StanCraft and BeyondCraft.
    </p>
  </div>

  <Card class="space-y-4 p-4">
    <div>
      <div class="text-xs font-semibold text-sc-fg">Appearance (Monochrome Industrial)</div>
      <p class="mt-0.5 text-2xs text-sc-fg-muted">
        Select global monochrome theme applied to both launcher and browser surfaces.
      </p>
      <div class="mt-2.5 flex gap-2">
        {#each THEMES as t (t.id)}
          <button
            type="button"
            onclick={() => void onupdateconfig({ ...config, theme: t.id })}
            class={`rounded border px-3 py-1.5 text-xs transition-colors ${
              config.theme === t.id
                ? "border-sc-accent-bg bg-sc-accent-bg font-medium text-sc-accent-fg"
                : "border-sc-border bg-sc-bg text-sc-fg-secondary hover:border-sc-border-strong hover:text-sc-fg"
            }`}
          >
            {t.label}
          </button>
        {/each}
      </div>
    </div>

    <div class="flex items-center justify-between border-t border-sc-border pt-3">
      <div>
        <div class="text-xs font-medium text-sc-fg">Minimize to Windows System Tray</div>
        <div class="text-2xs text-sc-fg-muted">
          Closing the launcher window keeps StanCraft quietly available in the taskbar tray.
        </div>
      </div>
      <Toggle
        checked={config.minimize_to_tray}
        onchange={(val) => void onupdateconfig({ ...config, minimize_to_tray: val })}
        label="Minimize to system tray"
      />
    </div>

    <div class="flex items-center justify-between border-t border-sc-border pt-3">
      <div>
        <div class="text-xs font-medium text-sc-fg">Launch on Startup</div>
        <div class="text-2xs text-sc-fg-muted">
          Preference flag persisted in shared suite config.
        </div>
      </div>
      <Toggle
        checked={config.launch_on_startup}
        onchange={(val) => void onupdateconfig({ ...config, launch_on_startup: val })}
        label="Launch on startup"
      />
    </div>
  </Card>
</div>
