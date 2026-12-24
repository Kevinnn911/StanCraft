// File: packages/stancraft-ui/src/theme.svelte.ts

export type ThemeMode = "dark" | "light" | "system";

export function resolveEffectiveTheme(mode: ThemeMode): "dark" | "light" {
  if (mode === "dark" || mode === "light") {
    return mode;
  }
  if (typeof window !== "undefined" && typeof window.matchMedia === "function") {
    return window.matchMedia("(prefers-color-scheme: light)").matches ? "light" : "dark";
  }
  return "dark";
}

export function applyThemeToDocument(mode: ThemeMode): void {
  if (typeof document === "undefined") {
    return;
  }
  const resolved = resolveEffectiveTheme(mode);
  document.documentElement.setAttribute("data-theme", resolved);
}

export function prefersReducedMotion(): boolean {
  if (typeof window === "undefined" || typeof window.matchMedia !== "function") {
    return false;
  }
  return window.matchMedia("(prefers-reduced-motion: reduce)").matches;
}

export function bindThemeEffect(getMode: () => ThemeMode): void {
  $effect(() => {
    const mode = getMode();
    applyThemeToDocument(mode);
    if (mode !== "system" || typeof window === "undefined" || !window.matchMedia) {
      return;
    }
    const mq = window.matchMedia("(prefers-color-scheme: light)");
    const listener = (): void => applyThemeToDocument("system");
    mq.addEventListener("change", listener);
    return () => mq.removeEventListener("change", listener);
  });
}
