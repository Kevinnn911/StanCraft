# StanCraft Suite Launcher & BeyondCraft Browser Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use `superpowers:subagent-driven-development` (recommended) or `superpowers:executing-plans` to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Build `StanCraft` (a portable-first ArtCraft-inspired Rust Suite Launcher) and `BeyondCraft` (a lightweight daily-driver Rust + WebView2 browser with native tab hibernation, Rust network+cosmetic adblock, CRX3/MV3 extension loader, userscripts, adaptive Top/Vertical/Zen layout, Split View, and multi-window support) in one cohesive monorepo at `c:\CraftbyAlbert` while integrating the existing `Craft Anything` binary untouched.

**Architecture:** One Cargo workspace (`crates/stancraft-core`, `apps/stancraft`, `apps/beyondcraft`) paired with one npm workspace (`packages/stancraft-ui`, `apps/stancraft/ui`, `apps/beyondcraft/ui`). Both desktop apps use Tauri v2 with Monochrome Industrial React/TypeScript/Tailwind UIs and share portable configuration/registry storage in `c:\CraftbyAlbert\.stancraft\` via `.stancraft-root.json`. BeyondCraft uses a `WindowId`-scoped multi-webview `LayoutManager` over Windows 11's native WebView2 Runtime v159 with direct COM hooks (`webview2-com`) for `TrySuspend`/`Resume`, `AddWebResourceRequestedFilter` (Brave `adblock` crate), `AddBrowserExtension`, and per-profile Named Pipe single-instance IPC.

**Tech Stack:** Rust `1.100.1-x86_64-pc-windows-gnu`, Tauri v2 (`unstable` multi-webview + `tray-icon`), `webview2-com` + `windows` (pinned to match `wry` in `Cargo.lock`), `adblock`, `rusqlite` (bundled), `reqwest`, `tokio`, `sysinfo`, `zip`, `sha2`, `semver`, Node v20, React 18.3, TypeScript 5 (strict), Vite, Tailwind CSS 3, Lucide React, Vitest, ESLint, Prettier.

**Spec:** [design_spec.md](file:///C:/Users/MyBook%20Hype%20AMD/.gemini/antigravity/brain/27d6104b-1f43-4c6d-976c-d48ab2edc617/design_spec.md) (mirrored into `docs/superpowers/specs/2026-12-23-stancraft-beyondcraft-design.md` and `.github/specs/{product,tech}.md` in Task 1).

---

## Global Constraints

- Host OS: Windows 11 Pro 64-bit with WebView2 Runtime v159.0.4402.78 installed.
- Rust toolchain: `1.100.1-x86_64-pc-windows-gnu` (no MSVC `cl.exe`); both Tauri crates MUST auto-copy `x64/WebView2Loader.dll` beside the built `.exe` in `build.rs` and release scripts.
- `webview2-com` and `windows` versions in `apps/beyondcraft/src-tauri/Cargo.toml` MUST exactly match the versions resolved by `wry` in `Cargo.lock` to prevent COM trait type mismatches.
- Every WebView2 child created within the same BeyondCraft profile MUST pass identical `data_directory`, `browser_extensions_enabled(true)`, and `additional_browser_args` via one shared `configure_webview_builder` function to prevent `ERROR_INVALID_STATE` (`0x8007139F`).
- Existing folder `C:\CraftbyAlbert\Craft Anything\` (`craft-anything.exe` v0.7.0, `craft-anything-cli.exe`) MUST remain 100% unmodified in place.
- Portable-first data root at `c:\CraftbyAlbert\.stancraft\` controlled by `.stancraft-root.json` (toggleable non-destructively to `%LOCALAPPDATA%\StanCraft`).
- TypeScript Strict Mode (`strict: true`, zero `any`), zero ESLint/Clippy warnings, **Zero Emoji Policy** in all code/config/comments (Monochrome Industrial Lucide SVG icons only).
- Visual palette: Monochrome Industrial (`#09090B` / `#111113` / `#18181B` / `#27272A` / `#FAFAFA` Dark default + `#FFFFFF` / `#F4F4F5` Light Mode + System Auto).
- License: `MIT OR Apache-2.0`. Formal Bahasa Indonesia + English technical updates appended to `Analysis_Report.md` and `Perbaikan.md`.

---

## User Review Required

> [!IMPORTANT]
> **WebView2 GNU Target Note:** Because this machine runs `x86_64-pc-windows-gnu` without MSVC, Tauri v2 apps require `WebView2Loader.dll` next to each executable. This plan automates copying `WebView2Loader.dll` in both `build.rs` (for `cargo run`/`cargo build`) and `scripts/package-portable.ps1` (for portable distribution in `dist/`).

> [!NOTE]
> **Workspace Git Status:** `c:\CraftbyAlbert` is not yet a git repository. Task 1 initializes `git init` cleanly with `.gitignore` excluding `target/`, `node_modules/`, `dist/`, `.stancraft/`, and `Craft Anything/*.exe` (keeping `Craft Anything/` untouched on disk) so every task can be committed cleanly.

---

## Review Focus

1. **Malicious or malformed `.zip` / `.crx3` archives** (path traversal `../../evil.dll`, bad `Cr24` magic, truncated header length, or MV2 manifest): must be rejected cleanly with typed errors and zero files written outside the target directory — pinned by unit tests in Task 3 and Task 8.
2. **Mismatched WebView2 environment options across multi-webview children (`0x8007139F`)**: all webviews in a profile (top, sidebar, overlay, tabs, `Ctrl+N` windows) must derive from one canonical `WebViewEnvSpec` — pinned by unit tests in Task 9.
3. **Concurrent profile access & Windows file locks**: launching `beyondcraft.exe` twice on the same profile must forward focus/URL via Named Pipe rather than racing on SQLite/WebView2, and switching `Portable <-> AppData` while BeyondCraft is running must be refused until stopped — pinned by unit tests in Task 2 and Task 9.
4. **Edge-case Omnibox / Profile / Extension inputs** (`localhost:3000`, `[::1]:8080`, `javascript:alert(1)`, `beyondcraft://extensions`, profile slug `../admin`, Chrome Web Store URL with query params vs raw invalid ID): must sanitize/classify safely without panics or path escapes — pinned by unit tests in Task 7, Task 8, and Task 9.
5. **Missing `WebView2Loader.dll` on `windows-gnu`**: build output verification must fail fast if `WebView2Loader.dll` is not copied alongside `stancraft.exe` and `beyondcraft.exe` — pinned by build verification assertions in Task 5, Task 9, and Task 12.

---

## File Structure Map

```text
c:\CraftbyAlbert\
├── .github/specs/{product.md, tech.md}
├── docs/superpowers/specs/2026-12-23-stancraft-beyondcraft-design.md
├── docs/superpowers/plans/2026-12-23-stancraft-beyondcraft.md
├── Cargo.toml                         # Workspace: stancraft-core, stancraft, beyondcraft
├── package.json                       # npm workspaces: packages/stancraft-ui, apps/*/ui
├── crates/stancraft-core/
│   ├── Cargo.toml
│   └── src/{lib.rs, error.rs, paths.rs, config.rs, registry.rs, monitor.rs, updater.rs, webview_dll.rs}
├── packages/stancraft-ui/
│   ├── package.json, tsconfig.json, tailwind.preset.cjs
│   └── src/{index.ts, styles/theme.css, hooks/useTheme.ts, components/{Button,Badge,Card,Input,Modal,Toggle,Kbd,CommandDialog}.tsx}
├── apps/stancraft/
│   ├── src-tauri/{Cargo.toml, build.rs, tauri.conf.json, capabilities/default.json, icons/, src/{main.rs, lib.rs, commands.rs, tray.rs}}
│   └── ui/{package.json, vite.config.ts, index.html, src/{main.tsx, App.tsx, lib/tauri.ts, components/{Titlebar,Sidebar,AppCard,AddAppModal,StoragePanel,SettingsPanel,CommandPalette}.tsx}}
├── apps/beyondcraft/
│   ├── src-tauri/{Cargo.toml, build.rs, tauri.conf.json, capabilities/default.json, icons/, src/{main.rs, lib.rs, state.rs, profiles.rs, storage.rs, omnibox.rs, importer.rs, adblock.rs, extensions.rs, layout.rs, webview_com.rs, hibernation.rs, commands.rs}}
│   └── ui/{package.json, vite.config.ts, index.html, src/{main.tsx, App.tsx, lib/tauri.ts, types/browser.ts, surfaces/{ChromeTop,ChromeSidebar,ChromeOverlay}.tsx, pages/{NewTabPage,SettingsPage,ExtensionsPage,HistoryPage,BookmarksPage,DownloadsPage,PerformancePage}.tsx}}
├── scripts/package-portable.ps1
├── Analysis_Report.md
└── Perbaikan.md
```

---

## Proposed Changes (Bite-Sized Tasks)

---

### Task 1: Monorepo Scaffold, SDD Specs & GNU Build Foundation

**Files:**
- Create: `.gitignore`, `LICENSE-MIT`, `LICENSE-APACHE`, `Cargo.toml`, `package.json`, `tsconfig.base.json`, `.prettierrc`, `eslint.config.mjs`
- Create: `.github/specs/product.md`, `.github/specs/tech.md`, `docs/superpowers/specs/2026-12-23-stancraft-beyondcraft-design.md`, `Analysis_Report.md`, `Perbaikan.md`
- Create: `crates/stancraft-core/Cargo.toml`, `crates/stancraft-core/src/lib.rs`, `crates/stancraft-core/src/error.rs`, `crates/stancraft-core/src/webview_dll.rs`

**Interfaces:**
- Produces:
  - `stancraft_core::error::{CoreError, CoreResult<T>}`
  - `stancraft_core::webview_dll::find_webview2_loader_dll(search_roots: &[PathBuf]) -> Option<PathBuf>`
  - `stancraft_core::webview_dll::copy_webview2_loader_to(search_roots: &[PathBuf], dest_dir: &Path) -> CoreResult<PathBuf>`

- [ ] **Step 1: Initialize git repo & SDD documentation files**
  Initialize `git init` in `c:\CraftbyAlbert` (ignoring `target/`, `node_modules/`, `dist/`, `.stancraft/`, `Craft Anything/`). Copy finalized design spec to `docs/superpowers/specs/2026-12-23-stancraft-beyondcraft-design.md`, write `.github/specs/product.md` and `.github/specs/tech.md`, initialize `Analysis_Report.md` and `Perbaikan.md`, and add MIT + Apache-2.0 licenses.

- [ ] **Step 2: Create root `Cargo.toml`, root `package.json`, TypeScript/ESLint/Prettier base configs**
  Configure Rust workspace members (`crates/stancraft-core` initially, adding `apps/stancraft/src-tauri` and `apps/beyondcraft/src-tauri` in Tasks 5 and 9) and npm workspaces (`packages/stancraft-ui`, `apps/stancraft/ui`, `apps/beyondcraft/ui`).

- [ ] **Step 3: Write failing unit tests for `webview_dll.rs`**
  In `crates/stancraft-core/src/webview_dll.rs`:
  ```rust
  #[test]
  fn finds_and_copies_x64_webview2_loader_dll() {
      // Creates temp dir containing build/webview2-com-sys-abc/out/x64/WebView2Loader.dll
      // Asserts find_webview2_loader_dll returns the x64 path and copy_webview2_loader_to writes dest/WebView2Loader.dll
  }
  #[test]
  fn returns_error_when_dll_missing() {
      // Asserts copy_webview2_loader_to on empty dir returns Err(CoreError::NotFound(_))
  }
  ```

- [ ] **Step 4: Run test to verify failure**
  Run: `cargo test -p stancraft-core webview_dll`
  Expected: FAIL (unimplemented functions).

- [ ] **Step 5: Implement `error.rs` (`thiserror` enum) and `webview_dll.rs`**
  Implement recursive search prioritizing `x64/WebView2Loader.dll` (ignoring `x86`/`arm64`) and atomic copy to target output directory.

- [ ] **Step 6: Verify tests pass & `Craft Anything\` is untouched**
  Run: `cargo test -p stancraft-core; Test-Path "C:\CraftbyAlbert\Craft Anything\craft-anything.exe"`
  Expected: `test result: ok` and `True`.

- [ ] **Step 7: Commit**
  Commit workspace scaffold, SDD specs, and `stancraft-core` foundation.

---

### Task 2: `stancraft-core` — Portable Paths, Config, App Registry & Process Monitor

**Files:**
- Create: `crates/stancraft-core/src/paths.rs`
- Create: `crates/stancraft-core/src/config.rs`
- Create: `crates/stancraft-core/src/registry.rs`
- Create: `crates/stancraft-core/src/monitor.rs`
- Modify: `crates/stancraft-core/src/lib.rs`, `crates/stancraft-core/Cargo.toml`

**Interfaces:**
- Consumes: `CoreError`, `CoreResult` from Task 1.
- Produces:
  - `SuitePaths { suite_root, data_root, config_path, registry_path, apps_dir, profiles_dir, adblock_dir, downloads_dir, storage_mode }`
  - `paths::resolve_suite_paths(suite_root: &Path, appdata_root: &Path) -> CoreResult<SuitePaths>`
  - `paths::switch_storage_mode(suite_root: &Path, appdata_root: &Path, target: StorageMode, copy_data: bool, blocked_if_running: bool) -> CoreResult<SuitePaths>`
  - `SuiteConfig { theme: ThemeMode, storage_mode: StorageMode, launch_on_startup: bool, minimize_to_tray: bool }`
  - `config::{load_config, save_config}`
  - `AppEntry`, `AppSource`, `AppRegistry`, `registry::{load_or_seed_registry, save_registry, detect_pe_file_version, upsert_app, remove_app}`
  - `ProcessStats { is_running: bool, pids: Vec<u32>, memory_bytes: u64, cpu_percent: f32 }`
  - `monitor::{inspect_app_process, inspect_process_tree_by_name, launch_executable, stop_pids}`

- [ ] **Step 1: Write failing unit tests for `paths.rs`, `config.rs`, `registry.rs`, `monitor.rs`**
  Tests to include:
  - `resolves_portable_by_default_and_respects_root_pointer_file`
  - `switch_storage_mode_refuses_when_beyondcraft_running` *(Review Focus #3)*
  - `switch_storage_mode_preserves_old_data_and_copies_when_requested`
  - `config_atomic_save_and_reload_roundtrip`
  - `seed_registry_detects_craft_anything_without_modifying_original_folder`
  - `registry_upsert_and_revert_original_executable_path`
  - `monitor_reports_not_running_for_nonexistent_exe`

- [ ] **Step 2: Run tests to verify failure**
  Run: `cargo test -p stancraft-core`
  Expected: FAIL.

- [ ] **Step 3: Implement `paths.rs`, `config.rs`, `registry.rs`, and `monitor.rs`**
  - `paths.rs`: reads/writes `<suite_root>\.stancraft-root.json`; recursive non-destructive copy helper skipping lock files.
  - `config.rs`: atomic write (`config.json.tmp` -> rename).
  - `registry.rs`: seeds `beyondcraft` (`WorkspaceBinary`) and detects `Craft Anything\craft-anything.exe` (`LocalPath`, reads Windows PE FileVersion via `GetFileVersionInfoW` or PowerShell-free Win32 API fallback, sets `github_repo: Some("storytold/craft-anything")`).
  - `monitor.rs`: `sysinfo::System` matching normalized exe path / process name, detached `Command::new` spawn (`CREATE_NO_WINDOW` only for CLI, normal for GUI), safe PID termination.

- [ ] **Step 4: Run tests to verify pass**
  Run: `cargo test -p stancraft-core; cargo clippy -p stancraft-core -- -D warnings`
  Expected: all tests PASS, zero Clippy warnings.

- [ ] **Step 5: Commit**
  Commit `stancraft-core` paths, config, registry, and monitor.

---

### Task 3: `stancraft-core` — GitHub Releases Updater, SHA-256 Verifier & Safe Zip Extractor

**Files:**
- Create: `crates/stancraft-core/src/updater.rs`
- Modify: `crates/stancraft-core/src/lib.rs`, `crates/stancraft-core/Cargo.toml`

**Interfaces:**
- Consumes: `CoreError`, `CoreResult`, `AppEntry`, `SuitePaths` from Tasks 1-2.
- Produces:
  - `AssetKind { PortableZip, StandaloneExe, ExternalInstaller }`
  - `ReleaseCheckResult { repo: String, latest_version: String, update_available: bool, release_url: String, asset_name: Option<String>, asset_url: Option<String>, asset_kind: Option<AssetKind>, checksum_url: Option<String>, published_at: Option<String> }`
  - `InstallOutcome { installed_version: String, install_dir: PathBuf, executable_path: PathBuf, sha256_hex: String, checksum_verified: bool, asset_kind: AssetKind }`
  - `updater::{classify_windows_asset, parse_checksum_file, verify_sha256, extract_zip_safely, check_github_release, download_and_install_release}`

- [ ] **Step 1: Write failing unit tests for `updater.rs`**
  Tests to include:
  - `classify_windows_asset_distinguishes_zip_standalone_and_msi_setup`
  - `parse_checksum_file_extracts_matching_sha256_hash`
  - `verify_sha256_accepts_valid_and_rejects_tampered_file`
  - `extract_zip_safely_rejects_path_traversal_entries` *(Review Focus #1 — crafts in-memory ZIP with `../../evil.dll`, asserts `Err(CoreError::SecurityViolation(_))` and zero files written outside target)*
  - `semver_comparison_detects_newer_release_with_v_prefix`

- [ ] **Step 2: Run tests to verify failure**
  Run: `cargo test -p stancraft-core updater`
  Expected: FAIL.

- [ ] **Step 3: Implement `updater.rs`**
  Use `reqwest` (`rustls-tls` for clean GNU compilation without OpenSSL!), `sha2`, `zip`, `semver`. Canonicalize every zip entry target and assert `dest.starts_with(canonical_root)`. Never write into `Craft Anything\`; managed installs always target `.stancraft/apps/<app_id>/`.

- [ ] **Step 4: Run tests and clippy**
  Run: `cargo test -p stancraft-core; cargo clippy -p stancraft-core -- -D warnings`
  Expected: PASS, zero warnings.

- [ ] **Step 5: Commit**
  Commit GitHub updater & security-hardened zip/SHA-256 verification.

---

### Task 4: `@stancraft/ui` — Monochrome Industrial Design System Package

**Files:**
- Create: `packages/stancraft-ui/package.json`, `packages/stancraft-ui/tsconfig.json`, `packages/stancraft-ui/tailwind.preset.cjs`, `packages/stancraft-ui/vitest.config.ts`
- Create: `packages/stancraft-ui/src/styles/theme.css`, `packages/stancraft-ui/src/hooks/useTheme.ts`, `packages/stancraft-ui/src/index.ts`
- Create: `packages/stancraft-ui/src/components/{Button,Badge,Card,Input,Modal,Toggle,Kbd,CommandDialog}.tsx`
- Create: `packages/stancraft-ui/src/__tests__/components.test.tsx`

**Interfaces:**
- Produces:
  - Tailwind preset (`stancraftPreset`) with Monochrome Industrial semantic CSS vars (`--sc-bg`, `--sc-surface`, `--sc-hover`, `--sc-active`, `--sc-border`, `--sc-fg`, `--sc-fg-muted`, `--sc-accent-fg`, `--sc-accent-bg`).
  - React exports: `ThemeMode`, `useTheme`, `Button`, `Badge`, `Card`, `Input`, `Modal`, `Toggle`, `Kbd`, `CommandDialog`.

- [ ] **Step 1: Install npm workspace dependencies & scaffold `@stancraft/ui`**
  Configure React 18.3, TypeScript 5 strict, Tailwind 3, Lucide React, Vitest + Testing Library.

- [ ] **Step 2: Write failing Vitest tests in `packages/stancraft-ui/src/__tests__/components.test.tsx`**
  Test `ThemeMode` attribute toggling (`data-theme="dark" | "light"`), `Button` disabled/variant rendering, `CommandDialog` keyboard filter & Escape close, and `Toggle` state change.

- [ ] **Step 3: Run tests to verify failure**
  Run: `npm test --workspace=@stancraft/ui`
  Expected: FAIL.

- [ ] **Step 4: Implement Monochrome Industrial CSS tokens & components**
  Strict TypeScript, zero `any`, zero emojis, Lucide monochrome icons only.

- [ ] **Step 5: Run tests, typecheck, and lint**
  Run: `npm test --workspace=@stancraft/ui; npm run typecheck --workspace=@stancraft/ui`
  Expected: PASS with zero errors/warnings.

- [ ] **Step 6: Commit**
  Commit `@stancraft/ui` shared design system.

---

### Task 5: `apps/stancraft` Rust Backend — Tauri v2 Commands, System Tray & GNU `build.rs`

**Files:**
- Create: `apps/stancraft/src-tauri/Cargo.toml`, `apps/stancraft/src-tauri/build.rs`, `apps/stancraft/src-tauri/tauri.conf.json`, `apps/stancraft/src-tauri/capabilities/default.json`
- Create: `apps/stancraft/src-tauri/icons/` (generated monochrome geometric StanCraft PNG + ICO icons via clean Rust/Node script — zero external downloads)
- Create: `apps/stancraft/src-tauri/src/{main.rs, lib.rs, commands.rs, tray.rs}`
- Modify: root `Cargo.toml` (add `apps/stancraft/src-tauri` to workspace members)

**Interfaces:**
- Consumes: `stancraft-core` (`paths`, `config`, `registry`, `monitor`, `updater`, `webview_dll`).
- Produces Tauri IPC Commands:
  - `get_suite_snapshot() -> SuiteSnapshot` (config, paths, apps with live `ProcessStats`, disk sizes)
  - `launch_app(app_id: String)`, `stop_app(app_id: String)`, `open_app_folder(app_id: String)`
  - `add_local_app(input: AddLocalAppInput) -> AppEntry`
  - `remove_app(app_id: String)`
  - `check_app_update(app_id: String) -> ReleaseCheckResult`
  - `install_github_app(repo: String, app_id: Option<String>, name: Option<String>) -> InstallOutcome` (emits `stancraft://download-progress`)
  - `revert_app_to_original(app_id: String) -> AppEntry`
  - `update_suite_config(config: SuiteConfig) -> SuiteConfig`
  - `switch_storage_mode(target: StorageMode, copy_data: bool, stop_running: bool) -> SuitePaths`
  - `window_minimize`, `window_toggle_maximize`, `window_close_or_tray`

- [ ] **Step 1: Scaffold `apps/stancraft/src-tauri` with `build.rs` & generate monochrome icons**
  Implement `build.rs` running `tauri_build::build()` AND automatically copying `x64/WebView2Loader.dll` into the active Cargo profile output directory (`target/debug` or `target/release`). Generate crisp monochrome StanCraft geometric SVG -> PNG/ICO icons.

- [ ] **Step 2: Write failing unit tests for StanCraft command state & tray builder helpers**
  Test `SuiteSnapshot` aggregation (verifying `Craft Anything` + `BeyondCraft` seeded entries), input validation on `add_local_app` (rejecting empty name or nonexistent path), and storage switch guard.

- [ ] **Step 3: Implement `tray.rs`, `commands.rs`, `lib.rs`, `main.rs`**
  - Windows System Tray with menu items: *Show StanCraft*, *Launch BeyondCraft*, *Launch Craft Anything*, *Quit*.
  - Close button hides to tray when `minimize_to_tray` is true.
  - Emits `stancraft://config-changed` when theme/settings update.

- [ ] **Step 4: Build & verify tests + `WebView2Loader.dll` presence** *(Review Focus #5)*
  Run: `cargo test -p stancraft; cargo build -p stancraft; Test-Path "c:\CraftbyAlbert\target\debug\WebView2Loader.dll"`
  Expected: `stancraft.exe` compiles cleanly on `windows-gnu`, all tests PASS, and `WebView2Loader.dll` exists next to `stancraft.exe`.

- [ ] **Step 5: Commit**
  Commit StanCraft Rust backend.

---

### Task 6: `apps/stancraft` Frontend UI — Monochrome Industrial Suite Hub

**Files:**
- Create: `apps/stancraft/ui/{package.json, tsconfig.json, vite.config.ts, tailwind.config.cjs, postcss.config.cjs, index.html}`
- Create: `apps/stancraft/ui/src/{main.tsx, App.tsx, lib/tauri.ts}`
- Create: `apps/stancraft/ui/src/components/{Titlebar,Sidebar,AppCard,AddAppModal,StoragePanel,SettingsPanel,CommandPalette}.tsx`
- Create: `apps/stancraft/ui/src/__tests__/App.test.tsx`

**Interfaces:**
- Consumes: `@stancraft/ui` primitives + Task 5 Tauri IPC commands.
- Produces: Complete Vite production bundle (`apps/stancraft/ui/dist`) embedded by `stancraft.exe`.

- [ ] **Step 1: Scaffold `apps/stancraft/ui` & write failing UI tests**
  Test rendering of seeded `BeyondCraft` & `Craft Anything` cards (with running RAM badge vs ready state), `Ctrl+K` Command Palette filtering, Add Local/GitHub App tab toggle, and Storage Mode switch confirmation banner.

- [ ] **Step 2: Run tests to verify failure**
  Run: `npm test --workspace=@stancraft/launcher-ui`
  Expected: FAIL.

- [ ] **Step 3: Implement typed Tauri bridge (`lib/tauri.ts`) and all Monochrome Industrial hub components**
  - Frameless custom `Titlebar` with drag region, live search trigger (`Ctrl+K`), minimize/maximize/tray-close controls.
  - `Sidebar`: Suite filters (`All Apps`, `Running`, `Updates`), Portable/AppData indicator, Settings nav.
  - `AppCard`: Monochrome icon badge, version pill, live RAM/CPU telemetry when running, disk size, Launch / Focus / Stop / Check Update / Install Update / Revert / Open Folder actions.
  - `AddAppModal`: Local `.exe` registration + GitHub `owner/repo` live preview & 1-click SHA-256 verified install with progress bar.
  - `StoragePanel` & `SettingsPanel`: Theme (`Dark` / `Light` / `System`), `Portable <-> AppData` non-destructive switch with running-process guard & optional copy toggle, Minimize to Tray toggle.

- [ ] **Step 4: Build frontend, run tests/typecheck/lint, and rebuild `stancraft.exe` with embedded UI**
  Run: `npm test --workspace=@stancraft/launcher-ui; npm run typecheck --workspace=@stancraft/launcher-ui; npm run build --workspace=@stancraft/launcher-ui; cargo build -p stancraft`
  Expected: Zero TS/ESLint errors, all tests PASS, `stancraft.exe` embeds fresh `dist/`.

- [ ] **Step 5: Commit**
  Commit StanCraft Suite Launcher UI & integrated binary.

---

### Task 7: BeyondCraft Core — SQLite Storage, Smart Omnibox & Chrome/Edge/HTML Bookmark Importer

**Files:**
- Create: `apps/beyondcraft/src-tauri/Cargo.toml` (initial core lib + tests), `apps/beyondcraft/src-tauri/src/{storage.rs, omnibox.rs, importer.rs}`
- Modify: root `Cargo.toml` (add `apps/beyondcraft/src-tauri` to workspace)

**Interfaces:**
- Produces:
  - `BrowserDb::open(path: &Path) -> CoreResult<Self>` and `BrowserDb::open_in_memory() -> CoreResult<Self>` (for Incognito)
  - Models & methods: `Bookmark`, `HistoryEntry`, `DownloadRecord`, `WorkspaceRecord`, `SavedTabRecord`, `UserscriptRecord` + full CRUD & fuzzy search (`search_bookmarks_and_history(query, limit)`).
  - `OmniboxAction { Navigate(String), Search { engine: String, query: String, url: String }, InternalPage(String) }`
  - `omnibox::{classify_input, build_suggestions, fetch_google_suggestions}`
  - `importer::{detect_local_browsers, parse_chromium_bookmarks_json, parse_netscape_html_bookmarks, import_bookmarks_into_db}`

- [ ] **Step 1: Write failing unit tests for `storage.rs`, `omnibox.rs`, `importer.rs`**
  Tests to include:
  - `sqlite_wal_migrations_and_crud_for_bookmarks_history_downloads_workspaces_userscripts`
  - `incognito_in_memory_db_writes_nothing_to_disk`
  - `omnibox_classifies_urls_localhost_ipv6_internal_pages_bangs_and_blocks_unsafe_schemes` *(Review Focus #4 — checks `localhost:3000`, `[::1]:8080`, `beyondcraft://settings`, `!yt rust`, `!gh tauri`, plain query -> Google Search, rejects `javascript:` navigation from omnibox)*
  - `importer_parses_chrome_json_and_netscape_html_preserving_folders`

- [ ] **Step 2: Run tests to verify failure**
  Run: `cargo test -p beyondcraft --lib`
  Expected: FAIL.

- [ ] **Step 3: Implement `storage.rs`, `omnibox.rs`, and `importer.rs`**
  - `rusqlite` with `features = ["bundled"]` (compiles cleanly with `windows-gnu` without external `sqlite3.dll`).
  - Parameterized SQL queries only, indexed on `url`, `last_visited_at`, `parent_id`.
  - Chrome/Edge auto-detection reading `%LOCALAPPDATA%\Google\Chrome\User Data\Default\Bookmarks` and `%LOCALAPPDATA%\Microsoft\Edge\User Data\Default\Bookmarks`.

- [ ] **Step 4: Run tests & clippy**
  Run: `cargo test -p beyondcraft --lib; cargo clippy -p beyondcraft -- -D warnings`
  Expected: PASS, zero warnings.

- [ ] **Step 5: Commit**
  Commit BeyondCraft SQLite persistence, omnibox classifier, and Chrome/HTML bookmark importer.

---

### Task 8: BeyondCraft Core — Beyonder Shield (`adblock.rs`), CRX3/MV3 Extensions & Userscript Engine (`extensions.rs`)

**Files:**
- Create: `apps/beyondcraft/src-tauri/src/adblock.rs`
- Create: `apps/beyondcraft/src-tauri/src/extensions.rs`
- Create: `apps/beyondcraft/src-tauri/resources/baseline_filters.txt` (curated EasyList/EasyPrivacy baseline network + cosmetic rules)

**Interfaces:**
- Consumes: `BrowserDb` (Task 7), `CoreError`/`CoreResult` (Task 1).
- Produces:
  - `ShieldEngine`: `new_with_baseline(cache_dir: &Path)`, `should_block(url, source_url, resource_type, allowlist) -> bool`, `cosmetic_css_for_url(url, allowlist) -> Option<String>`, `add_custom_rules(&[String])`, `refresh_remote_lists() -> CoreResult<FilterStats>`
  - `ExtensionManifestSummary { id, name, version, description, manifest_version, default_popup, options_page, permissions, compatibility_warnings: Vec<String> }`
  - `extensions::{extract_extension_id, parse_crx_zip_offset, install_crx3_bytes, install_unpacked_folder, inspect_manifest, download_crx3_from_cws}`
  - `ParsedUserscript { name, namespace, version, matches, includes, excludes, run_at, code }`
  - `extensions::{parse_userscript_header, url_matches_userscript, build_injected_userscript_js}`

- [ ] **Step 1: Write failing unit tests for `adblock.rs` and `extensions.rs`**
  Tests to include:
  - `shield_blocks_ad_script_and_generates_cosmetic_hide_css_and_respects_allowlist`
  - `extract_extension_id_handles_cws_urls_with_query_params_and_rejects_invalid_ids` *(Review Focus #4)*
  - `parse_crx_zip_offset_parses_valid_crx3_and_rejects_bad_magic_or_truncated_header` *(Review Focus #1)*
  - `install_crx3_bytes_rejects_zip_slip_and_rejects_mv2_manifest` *(Review Focus #1)*
  - `inspect_manifest_flags_chrome_only_apis_as_compatibility_warnings`
  - `userscript_parser_and_matcher_supports_match_exclude_and_wraps_safe_gm_apis_without_xhr`

- [ ] **Step 2: Run tests to verify failure**
  Run: `cargo test -p beyondcraft --lib adblock; cargo test -p beyondcraft --lib extensions`
  Expected: FAIL.

- [ ] **Step 3: Implement `adblock.rs` and `extensions.rs`**
  - `adblock.rs`: Brave `adblock` crate (`Engine::from_filter_set`, `check_network_request`, `url_cosmetic_resources`), generating safe `<style id="__beyondcraft_shield_css">` stylesheet with `{ display: none !important; }` for `hide_selectors`.
  - `extensions.rs`: Strict `[a-p]{32}` validation, CRX3 `Cr24` header parser, zip-slip canonicalized extraction into `.stancraft/profiles/<slug>/extensions/<id>/`, MV3 validation + compatibility warnings for `omnibox` / `sidePanel` / `tabs` / `activeTab` APIs, and safe IIFE userscript wrapper exposing `GM_info`, `GM_addStyle`, `GM_getValue`, `GM_setValue`, `GM_deleteValue`, `GM_listValues`.

- [ ] **Step 4: Run tests & clippy**
  Run: `cargo test -p beyondcraft --lib; cargo clippy -p beyondcraft -- -D warnings`
  Expected: PASS, zero warnings.

- [ ] **Step 5: Commit**
  Commit Beyonder Shield adblock engine and CRX3/MV3 + Userscript subsystem.

---

### Task 9: BeyondCraft Engine — Multi-Window `LayoutManager`, Single-Instance Profiles, WebView2 COM & Hibernation

**Files:**
- Create: `apps/beyondcraft/src-tauri/{build.rs, tauri.conf.json, capabilities/default.json, icons/}`
- Create: `apps/beyondcraft/src-tauri/src/{main.rs, lib.rs, state.rs, profiles.rs, layout.rs, webview_com.rs, hibernation.rs, commands.rs}`
- Modify: `apps/beyondcraft/src-tauri/Cargo.toml` (pin `webview2-com` & `windows` matching `Cargo.lock`'s `wry` version!)

**Interfaces:**
- Consumes: `stancraft-core`, `storage.rs`, `omnibox.rs`, `importer.rs`, `adblock.rs`, `extensions.rs`.
- Produces:
  - `profiles::{validate_profile_slug, ProfileContext, try_acquire_single_instance_or_forward}` (Windows Named Pipe `\\.\pipe\beyondcraft-<slug>`)
  - `layout::{WindowLayoutConfig, ComputedLayout, LayoutRect, compute_window_layout}` (`WindowId`-scoped rects for Top, Sidebar, Primary Tab, Optional Split Secondary Tab, Optional Overlay)
  - `webview_com::{WebViewEnvSpec, configure_webview_builder, attach_tab_com_hooks, suspend_webview, resume_webview, add_profile_extension, list_profile_extensions, set_extension_enabled, remove_profile_extension, open_devtools, set_zoom_factor, set_muted, find_in_page}`
  - `hibernation::{start_hibernation_scheduler, hibernate_tab, wake_tab, hibernate_all_idle_tabs, collect_browser_memory_snapshot}`
  - Full Tauri IPC command surface in `commands.rs` (tabs, navigation, workspaces, split view, layout mode, overlay open/close, `new_window` `Ctrl+N`, `new_incognito_window` `Ctrl+Shift+N`, bookmarks, history, downloads, shield, extensions, userscripts, profiles, Chrome import, performance HUD).

- [ ] **Step 1: Verify exact `wry` -> `webview2-com` / `windows` versions via `Cargo.lock` & scaffold `build.rs` + icons**
  Add `tauri = { version = "2", features = ["unstable"] }`, run `cargo generate-lockfile` / `cargo metadata` to read the EXACT `webview2-com` and `windows` crate versions pulled by `wry`, and pin those exact versions under `[target.'cfg(windows)'.dependencies]`. Wire `build.rs` to auto-copy `x64/WebView2Loader.dll` beside `beyondcraft.exe`.

- [ ] **Step 2: Write failing unit tests for `profiles.rs`, `layout.rs`, `webview_com.rs` (env invariant), and `hibernation.rs`**
  Tests to include:
  - `validate_profile_slug_accepts_alphanumeric_hyphen_and_rejects_traversal` *(Review Focus #4)*
  - `single_instance_named_pipe_forwards_url_to_primary_instance` *(Review Focus #3)*
  - `layout_computes_non_overlapping_rects_for_top_vertical_zen_and_split_view`
  - `env_spec_produces_identical_args_and_data_dir_across_all_window_webviews` *(Review Focus #2)*
  - `hibernation_selects_only_idle_inactive_unpinned_non_audible_tabs`

- [ ] **Step 3: Run tests to verify failure**
  Run: `cargo test -p beyondcraft --lib`
  Expected: FAIL.

- [ ] **Step 4: Implement `profiles.rs`, `layout.rs`, `state.rs`, `webview_com.rs`, `hibernation.rs`, `commands.rs`, `lib.rs`, `main.rs`**
  - Implement real Windows COM interop in `webview_com.rs` using `webview.with_webview`:
    - `AddWebResourceRequestedFilter` + `add_WebResourceRequested` -> Rust `ShieldEngine::should_block` returning `403 Blocked` response.
    - `add_NavigationStarting` / `add_NavigationCompleted` -> record history, inject Cosmetic CSS `<style>` + matching Userscripts (`AddScriptToExecuteOnDocumentCreated` / `ExecuteScript`).
    - `add_NewWindowRequested` -> suppress external popup and spawn a new BeyondCraft tab.
    - `add_DocumentTitleChanged`, `add_SourceChanged`, `add_FaviconChanged`, `add_DownloadStarting`, `add_IsDocumentPlayingAudioChanged`, `add_IsMutedChanged`.
    - `ICoreWebView2_3::TrySuspend` / `Resume` (with `SetIsVisible(false)` prior to suspend).
    - `ICoreWebView2Profile7::AddBrowserExtension`, `GetBrowserExtensions`, `Enable`, `Remove`.
    - Clean Windows Chromium User-Agent & key-bridge script forwarding `Ctrl+T/W/Shift+T/L/K/N/Shift+N/Tab/1..9/D/H/J/F/R/+-0`, `F5`, `F12`, `Alt+Left/Right` to Rust.
    - HWND z-order handling for `win-{wid}-overlay` (`SetWindowPos(HWND_TOP)` + explicit visibility management when overlay opens/closes).

- [ ] **Step 5: Build & verify tests + `WebView2Loader.dll` presence** *(Review Focus #5)*
  Run: `cargo test -p beyondcraft; cargo build -p beyondcraft; Test-Path "c:\CraftbyAlbert\target\debug\WebView2Loader.dll"`
  Expected: Compiles cleanly on `windows-gnu`, all unit tests PASS, `WebView2Loader.dll` present.

- [ ] **Step 6: Commit**
  Commit BeyondCraft Rust multi-webview browser engine & COM subsystem.

---

### Task 10: BeyondCraft Frontend — Adaptive Chrome Top Bar, Vertical Sidebar & Zero-Clip Overlay Surfaces

**Files:**
- Create: `apps/beyondcraft/ui/{package.json, tsconfig.json, vite.config.ts, tailwind.config.cjs, postcss.config.cjs, index.html}`
- Create: `apps/beyondcraft/ui/src/{main.tsx, App.tsx, lib/tauri.ts, types/browser.ts}`
- Create: `apps/beyondcraft/ui/src/surfaces/{ChromeTop,ChromeSidebar,ChromeOverlay}.tsx`
- Create: `apps/beyondcraft/ui/src/__tests__/surfaces.test.tsx`

**Interfaces:**
- Consumes: `@stancraft/ui` + Task 9 BeyondCraft IPC commands & events (`beyondcraft://state-updated`, `beyondcraft://overlay-changed`).
- Produces: Route-switched surface entrypoints (`#/chrome-top`, `#/chrome-sidebar`, `#/chrome-overlay`) rendered inside the multi-webview child surfaces of each window.

- [ ] **Step 1: Scaffold `apps/beyondcraft/ui` & write failing Vitest tests for surfaces**
  Test `ChromeTop` horizontal tabs + hibernated `zZ` badge + layout switcher + shield counter, `ChromeSidebar` vertical tabs + workspace switcher, and `ChromeOverlay` Omnibox suggestions + Command Palette (`Ctrl+K`) + Find bar.

- [ ] **Step 2: Run tests to verify failure**
  Run: `npm test --workspace=@beyondcraft/browser-ui`
  Expected: FAIL.

- [ ] **Step 3: Implement `ChromeTop`, `ChromeSidebar`, and `ChromeOverlay`**
  - Monochrome Industrial precision styling, 1px hairline dividers, crisp hover/active states, keyboard navigation (ArrowUp/Down/Enter/Esc in Omnibox & `Ctrl+K`), right-click tab actions (Pin, Mute, Hibernate, Duplicate, Split View, Close Others), Profile & Incognito badge, Live RAM pill.

- [ ] **Step 4: Run tests, typecheck, lint & build**
  Run: `npm test --workspace=@beyondcraft/browser-ui; npm run typecheck --workspace=@beyondcraft/browser-ui; npm run build --workspace=@beyondcraft/browser-ui`
  Expected: PASS with zero TS/ESLint warnings.

- [ ] **Step 5: Commit**
  Commit BeyondCraft Chrome Top, Vertical Sidebar, and Overlay surfaces.

---

### Task 11: BeyondCraft Internal Pages (`beyondcraft://...`)

**Files:**
- Create: `apps/beyondcraft/ui/src/pages/{NewTabPage,SettingsPage,ExtensionsPage,HistoryPage,BookmarksPage,DownloadsPage,PerformancePage}.tsx`
- Create: `apps/beyondcraft/ui/src/__tests__/pages.test.tsx`
- Modify: `apps/beyondcraft/ui/src/App.tsx` (wire `#/newtab`, `#/settings`, `#/extensions`, `#/history`, `#/bookmarks`, `#/downloads`, `#/performance`)

**Interfaces:**
- Consumes: Task 9 IPC commands + `@stancraft/ui` components.
- Produces: Complete embedded internal browser pages loading instantaneously inside BeyondCraft tabs.

- [ ] **Step 1: Write failing Vitest tests for internal pages**
  Test `NewTabPage` search submission + RAM saved stats, `ExtensionsPage` CRX3 URL/ID form + compatibility badge display + Userscript tab, `PerformancePage` hibernate-all trigger, and `SettingsPage` Chrome/HTML importer & Shield rule controls.

- [ ] **Step 2: Run tests to verify failure**
  Run: `npm test --workspace=@beyondcraft/browser-ui`
  Expected: FAIL.

- [ ] **Step 3: Implement all 7 internal pages**
  - `NewTabPage`: Minimalist Monochrome Industrial dashboard — search bar, pinned speed dial, workspaces quick-jump, live total RAM & ads blocked counter.
  - `ExtensionsPage`: Two tabs — *MV3 Extensions* (install via Chrome Web Store URL/ID, Load Unpacked folder, compatibility badges, Enable/Disable/Remove/Open Popup/Options) and *Userscripts* (create/edit/toggle/delete `.user.js`).
  - `PerformancePage`: Live RAM breakdown per process/tab, active vs hibernated tabs list, idle timeout selector (`1m/5m/10m/30m/Never`), 1-click *Hibernate All Idle Tabs*.
  - `SettingsPage`: Synced Suite Theme, Default Search Engine, Layout preference, Beyonder Shield toggle + custom filter rules + EasyList/EasyPrivacy update button, Multi-Profile manager (Create / Launch Profile / Launch Incognito), and 1-click Chrome/Edge/HTML Bookmarks Importer.
  - `HistoryPage`, `BookmarksPage`, `DownloadsPage`: Fast searchable monochrome tables/trees with open/delete/reveal actions.

- [ ] **Step 4: Run tests, typecheck, lint, build UI & rebuild `beyondcraft.exe`**
  Run: `npm test --workspace=@beyondcraft/browser-ui; npm run typecheck --workspace=@beyondcraft/browser-ui; npm run build --workspace=@beyondcraft/browser-ui; cargo build -p beyondcraft`
  Expected: PASS, zero errors/warnings.

- [ ] **Step 5: Commit**
  Commit all BeyondCraft internal pages.

---

### Task 12: Portable Release Packaging, End-to-End Verification & Documentation

**Files:**
- Create: `scripts/package-portable.ps1`
- Modify: `Analysis_Report.md`, `Perbaikan.md`
- Create Artifact: `walkthrough.md`

**Interfaces:**
- Produces:
  - Self-contained portable release bundle in `c:\CraftbyAlbert\dist\` (`stancraft.exe`, `beyondcraft.exe`, `WebView2Loader.dll`, `README.txt`).
  - Full automated verification report + live launch smoke check on Windows 11.

- [ ] **Step 1: Write `scripts/package-portable.ps1`**
  Builds all frontend bundles, runs `cargo build --release --workspace`, copies `stancraft.exe`, `beyondcraft.exe`, and `WebView2Loader.dll` into `c:\CraftbyAlbert\dist\`, verifies binary sizes and SHA-256 hashes, and asserts `WebView2Loader.dll` presence.

- [ ] **Step 2: Run full automated test, lint, typecheck, and clippy suite**
  Run:
  - `cargo test --workspace`
  - `cargo clippy --workspace --all-targets -- -D warnings`
  - `npm run typecheck`
  - `npm run lint`
  - `npm test`
  Expected: 100% PASS, zero errors, zero warnings.

- [ ] **Step 3: Build portable release bundle & run live Windows smoke verification**
  Run `.\scripts\package-portable.ps1`.
  Launch `dist\stancraft.exe` and `dist\beyondcraft.exe` in controlled smoke checks verifying:
  - Processes start cleanly and stay alive without missing-DLL crashes (`WebView2Loader.dll` resolved).
  - Portable data directory `c:\CraftbyAlbert\.stancraft\` initializes with valid `config.json`, `registry.json` (listing `BeyondCraft` and `Craft Anything` v0.7.0), and default BeyondCraft SQLite DB (`beyondcraft.db`).
  - Second launch of `beyondcraft.exe` forwards via Named Pipe and exits cleanly (single-instance verified).
  - `C:\CraftbyAlbert\Craft Anything\craft-anything.exe` hash/timestamp remains 100% untouched.

- [ ] **Step 4: Update `Analysis_Report.md`, `Perbaikan.md`, create `walkthrough.md`, and final commit**
  Record all completed implementations in formal Bahasa Indonesia + English technical terms in `Analysis_Report.md`, record any discovered/resolved issues in `Perbaikan.md`, and create the `walkthrough.md` artifact summarizing architecture, verification outputs, and binary metrics.

---

## Verification Plan

### Automated Tests
1. **Rust Unit & Integration Suite:** `cargo test --workspace`
   - Covers portable paths & `.stancraft-root.json`, running-process lock guard, atomic config, PE version detection, GitHub Releases SemVer/asset classifier/SHA-256/zip-slip guard, SQLite CRUD + Incognito in-memory isolation, Omnibox URL/bang/security classification, Chrome/HTML bookmark importer, Brave `adblock` network & cosmetic CSS engine, CRX3 binary parser + MV3 validator + zip-slip guard, Userscript parser/matcher, profile slug validation, single-instance Named Pipe forwarding, multi-window `LayoutManager`, WebView2 env invariant, and hibernation candidate selector.
2. **Rust Static Analysis:** `cargo clippy --workspace --all-targets -- -D warnings`
3. **Frontend TypeScript, Lint & Component Tests:**
   - `npm run typecheck` (all workspaces, `strict: true`, zero `any`)
   - `npm run lint` (zero ESLint warnings/errors)
   - `npm test` (Vitest suites for `@stancraft/ui`, `@stancraft/launcher-ui`, `@stancraft/browser-ui`)
4. **Build & DLL Integrity Check:** `.\scripts\package-portable.ps1` verifying `dist\stancraft.exe`, `dist\beyondcraft.exe`, and `dist\WebView2Loader.dll` exist and pass non-empty/SHA-256 checks.

### Manual Verification (Post-Build Guided Checklist for User)
1. Double-click `dist\stancraft.exe` -> confirm Monochrome Industrial hub lists **BeyondCraft** and **Craft Anything v0.7.0**, test System Tray hide/restore, test `[Check Upd]` on Craft Anything, and launch **BeyondCraft** directly from StanCraft.
2. Inside **BeyondCraft**:
   - Navigate to `https://www.google.com` and `https://www.youtube.com` -> confirm fast load, Beyonder Shield counter incrementing, and clean Monochrome Industrial UI.
   - Press `Ctrl+T`, `Ctrl+K` (Command Palette), `Ctrl+N` (second window), toggle **Vertical Sidebar** and **Split View**, and click **Hibernate** on an inactive tab -> confirm `zZ` indicator & RAM drop in Performance HUD.
   - Open `beyondcraft://extensions` -> install an unpacked MV3 extension or paste a Chrome Web Store MV3 URL/ID -> verify extraction & loading.
   - Open `beyondcraft://settings` -> run 1-click Chrome/Edge Bookmark Import and switch Theme (`Dark <-> Light`) confirming live sync with StanCraft Launcher.
