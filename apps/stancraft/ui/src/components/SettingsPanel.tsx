// File: apps/stancraft/ui/src/components/SettingsPanel.tsx

import { Card, Toggle, type ThemeMode } from "@stancraft/ui";
import type { SuiteConfig } from "../lib/tauri";

export interface SettingsPanelProps {
  config: SuiteConfig;
  onUpdateConfig: (next: SuiteConfig) => Promise<void>;
}

const THEMES: { id: ThemeMode; label: string }[] = [
  { id: "dark", label: "Dark (Obsidian)" },
  { id: "light", label: "Light (Daylight)" },
  { id: "system", label: "System Auto" },
];

export function SettingsPanel({ config, onUpdateConfig }: SettingsPanelProps): JSX.Element {
  return (
    <div className="space-y-4">
      <div>
        <h2 className="text-sm font-semibold text-sc-fg">Suite Settings</h2>
        <p className="mt-0.5 text-xs text-sc-fg-muted">
          Shared preferences synced automatically across StanCraft and BeyondCraft.
        </p>
      </div>

      <Card className="space-y-4 p-4">
        <div>
          <div className="text-xs font-semibold text-sc-fg">Appearance (Monochrome Industrial)</div>
          <p className="mt-0.5 text-2xs text-sc-fg-muted">
            Select global monochrome theme applied to both launcher and browser surfaces.
          </p>
          <div className="mt-2.5 flex gap-2">
            {THEMES.map((t) => (
              <button
                key={t.id}
                type="button"
                onClick={() => void onUpdateConfig({ ...config, theme: t.id })}
                className={`rounded border px-3 py-1.5 text-xs transition-colors ${
                  config.theme === t.id
                    ? "border-sc-accent-bg bg-sc-accent-bg font-medium text-sc-accent-fg"
                    : "border-sc-border bg-sc-bg text-sc-fg-secondary hover:border-sc-border-strong hover:text-sc-fg"
                }`}
              >
                {t.label}
              </button>
            ))}
          </div>
        </div>

        <div className="flex items-center justify-between border-t border-sc-border pt-3">
          <div>
            <div className="text-xs font-medium text-sc-fg">Minimize to Windows System Tray</div>
            <div className="text-2xs text-sc-fg-muted">
              Closing the launcher window keeps StanCraft quietly available in the taskbar tray.
            </div>
          </div>
          <Toggle
            checked={config.minimize_to_tray}
            onChange={(val) => void onUpdateConfig({ ...config, minimize_to_tray: val })}
            label="Minimize to system tray"
          />
        </div>

        <div className="flex items-center justify-between border-t border-sc-border pt-3">
          <div>
            <div className="text-xs font-medium text-sc-fg">Launch on Startup</div>
            <div className="text-2xs text-sc-fg-muted">
              Preference flag persisted in shared suite config.
            </div>
          </div>
          <Toggle
            checked={config.launch_on_startup}
            onChange={(val) => void onUpdateConfig({ ...config, launch_on_startup: val })}
            label="Launch on startup"
          />
        </div>
      </Card>
    </div>
  );
}
