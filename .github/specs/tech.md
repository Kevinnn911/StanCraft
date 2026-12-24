# Technical Specification: StanCraft & BeyondCraft Architecture

## 1. Environment & Toolchain
- **OS:** Windows 11 Pro 64-bit, WebView2 Runtime v159+
- **Rust:** `1.100.1-x86_64-pc-windows-gnu` (self-contained `rust-lld` + `mingw`, no MSVC)
- **Frontend:** Node.js v20, npm workspaces, Svelte 5 (Runes), TypeScript 5 (`strict: true`, zero `any`), Vite 6, `@sveltejs/vite-plugin-svelte`, `svelte-check`, Tailwind CSS 3, `@lucide/svelte`, Vitest + `@testing-library/svelte`, ESLint (`eslint-plugin-svelte`), Prettier.
- **License:** Dual `MIT OR Apache-2.0`.

## 2. Critical Invariants
1. **GNU `WebView2Loader.dll` Deployment:** Every Tauri v2 crate (`apps/stancraft/src-tauri`, `apps/beyondcraft/src-tauri`) MUST run a `build.rs` helper locating `x64/WebView2Loader.dll` from Cargo build artifacts and copying it beside the output `.exe`, verified in CI/packaging.
2. **Exact `wry` COM Dependency Pinning:** `webview2-com` and `windows` in `apps/beyondcraft/src-tauri/Cargo.toml` MUST exactly match the versions resolved by `wry` in `Cargo.lock`.
3. **Uniform WebView2 Environment Options:** Every child WebView2 inside a BeyondCraft profile MUST be constructed through one shared `configure_webview_builder` passing identical `data_directory`, `browser_extensions_enabled(true)`, and `additional_browser_args` to avoid `ERROR_INVALID_STATE` (`0x8007139F`).
4. **Zero HWND Airspace Clipping:** `LayoutManager` computes non-overlapping rects for `top`, `sidebar`, active `tab` / `split-left` + `split-right`, and explicitly raises/manages `overlay` HWND z-order when transient popovers (Omnibox suggestions, Command Palette, Shield/RAM HUD, Find bar) open.
5. **Security Boundaries:**
   - All ZIP/CRX3 extractions canonicalize target paths and reject zip-slip traversal.
   - All SQLite queries are parameterized (`rusqlite` bundled + WAL; in-memory DB for Incognito).
   - Profile slugs validate against `^[a-z0-9][a-z0-9-]{0,31}$`.
   - Chrome Web Store extension IDs validate strictly against `^[a-p]{32}$`.
   - Omnibox blocks dangerous navigation schemes (`javascript:`, `vbscript:`).
   - Userscripts expose only scoped safe `GM_*` APIs (no CORS-bypassing `GM_xmlhttpRequest` or remote `@require`).
   - Zero telemetry; external requests occur only on explicit user actions.
   - `C:\CraftbyAlbert\Craft Anything\` is strictly read-only/untouched.

## 3. Coding & Quality Standards
- Zero Emoji Policy in all source, config, CSS, and comment files.
- Zero TypeScript errors, zero ESLint warnings, zero `cargo clippy -- -D warnings` warnings.
- Strict TDD workflow (RED -> GREEN -> REFACTOR) for every crate and frontend package.
- Formal Bahasa Indonesia + English technical updates logged in `Analysis_Report.md` and `Perbaikan.md`.
