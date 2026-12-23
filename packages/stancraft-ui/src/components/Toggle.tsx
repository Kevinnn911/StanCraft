// File: packages/stancraft-ui/src/components/Toggle.tsx

export interface ToggleProps {
  checked: boolean;
  onChange: (next: boolean) => void;
  label: string;
  disabled?: boolean;
}

export function Toggle({
  checked,
  onChange,
  label,
  disabled = false,
}: ToggleProps): JSX.Element {
  return (
    <button
      type="button"
      role="switch"
      aria-checked={checked}
      aria-label={label}
      disabled={disabled}
      onClick={() => onChange(!checked)}
      className={`relative inline-flex h-5 w-9 shrink-0 items-center rounded-full border transition-colors focus:outline-none focus:ring-1 focus:ring-sc-border-strong disabled:opacity-40 ${
        checked
          ? "border-sc-accent-bg bg-sc-accent-bg"
          : "border-sc-border-strong bg-sc-hover"
      }`}
    >
      <span
        className={`inline-block h-3.5 w-3.5 rounded-full transition-transform ${
          checked
            ? "translate-x-4 bg-sc-accent-fg"
            : "translate-x-0.5 bg-sc-fg-secondary"
        }`}
      />
    </button>
  );
}
