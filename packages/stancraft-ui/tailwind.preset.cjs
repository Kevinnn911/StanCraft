// File: packages/stancraft-ui/tailwind.preset.cjs

/** @type {import('tailwindcss').Config} */
module.exports = {
  theme: {
    extend: {
      colors: {
        sc: {
          bg: "var(--sc-bg)",
          surface: "var(--sc-surface)",
          hover: "var(--sc-hover)",
          active: "var(--sc-active)",
          border: "var(--sc-border)",
          "border-strong": "var(--sc-border-strong)",
          fg: "var(--sc-fg)",
          "fg-secondary": "var(--sc-fg-secondary)",
          "fg-muted": "var(--sc-fg-muted)",
          "accent-bg": "var(--sc-accent-bg)",
          "accent-fg": "var(--sc-accent-fg)",
          ok: "var(--sc-ok)",
          warn: "var(--sc-warn)",
          err: "var(--sc-err)",
        },
      },
      fontFamily: {
        sans: [
          "Segoe UI Variable",
          "Segoe UI",
          "Inter",
          "system-ui",
          "-apple-system",
          "sans-serif",
        ],
        mono: [
          "JetBrains Mono",
          "Cascadia Mono",
          "Consolas",
          "ui-monospace",
          "monospace",
        ],
      },
      fontSize: {
        "2xs": ["0.6875rem", { lineHeight: "1rem" }],
      },
    },
  },
};
