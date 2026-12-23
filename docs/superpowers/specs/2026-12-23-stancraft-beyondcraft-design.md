# Design Specification: StanCraft Suite Launcher & BeyondCraft Browser

**Date:** 2026-12-23
**Workspace Root:** `c:\CraftbyAlbert`
**License:** MIT OR Apache-2.0
**Status:** Ready for Approval (Builder-Check Passed & All Resolutions Applied)

---

## 1. Intent & Why

`c:\CraftbyAlbert` is a self-contained, portable open-source software workspace housing a personal application suite built in Rust. It consists of two tightly integrated native Windows desktop applications plus seamless integration with existing tools in the folder:

1. **`StanCraft` (Suite Launcher):** Inspired by ArtCraft Launcher (`storytold/craft-launcher`), StanCraft is the unified hub for discovering, installing, updating, monitoring, and launching all open-source applications created by the author (starting with **BeyondCraft**, auto-detecting the existing **Craft Anything v0.7.0** binary at `C:\CraftbyAlbert\Craft Anything\`, and supporting arbitrary local or GitHub Releases apps).
2. **`BeyondCraft` (Lightweight Rust Browser):** Named after the Pre-Retcon Beyonder (unbounded speed and reach within the `-Craft` naming family), BeyondCraft is a daily-driver web browser that preserves full Google & modern web compatibility and brings Chrome-class ecosystem capabilities (Manifest V3 extensions, CRX3 installer, userscripts, bookmarks/history/downloads, multi-profile, DevTools) while running dramatically leaner and faster than Chrome, Edge, or Firefox through a Rust backend, zero telemetry/bloatware, native Chromium tab hibernation (`TrySuspend`), and a built-in Rust ad/tracker blocker.

---

## 2. Goals, Non-Goals & Anti-Goals

### Goals
- **Portable-First Suite Root:** All StanCraft and BeyondCraft settings, SQLite databases, WebView2 profiles, extensions, and downloaded apps live under `c:\CraftbyAlbert\.stancraft\` by default (with an optional toggle to use `%LOCALAPPDATA%\StanCraft`).
- **Tiny Binaries & Low Footprint:** Both `stancraft.exe` and `beyondcraft.exe` target ~10-20 MB binary size each (leveraging Windows 11's built-in Chromium/WebView2 Runtime v159 rather than shipping a 300 MB Chromium bundle).
- **Measurably Lighter Browsing:** Active memory savings via automatic/manual native tab hibernation (`ICoreWebView2_3::TrySuspend`), pre-network Rust ad/tracker blocking (`adblock` crate), zero Google/Microsoft background bloatware, and a live Performance/RAM HUD to verify savings in real time.
- **Chrome Ecosystem Compatibility:** Support Manifest V3 unpacked extensions and direct Chrome Web Store installation (URL or 32-char ID -> fetch `.crx3` -> verify & unpack -> load via `ICoreWebView2Profile7::AddBrowserExtension`), plus a built-in `.user.js` Userscript engine and 1-click Chrome/Edge/HTML bookmark import.
- **Adaptive Daily-Driver UX:** Default Chrome-familiar horizontal top tabs + omnibox + bookmarks bar, with 1-click toggle to Arc/Zen-style vertical sidebar tabs, Compact/Zen mode, Workspaces, Split View (side-by-side 2 tabs), and Command Palette (`Ctrl+K`).
- **ArtCraft-Class Suite Hub:** StanCraft auto-discovers `BeyondCraft` and `Craft Anything`, monitors running processes (CPU/RAM), minimizes to System Tray, syncs shared theme/preferences across the suite, and supports GitHub Releases version checking + download + SHA-256 verification.
- **Monochrome Industrial Aesthetic:** Razor-sharp black/zinc/white UI inspired by ArtCraft, Linear, and Vercel (Dark default, crisp Light Mode, and System Auto).

### Non-Goals
- Building a custom HTML/CSS/JS rendering engine from scratch (Blink/V8 is provided by WebView2 v159).
- Supporting legacy Manifest V2 Chrome extensions (deprecated across Chromium/WebView2).
- Supporting macOS/Linux builds in v1 (architecture keeps platform-specific WebView2 COM isolated behind a trait/module so cross-platform support can be added later, but v1 targets Windows 11 64-bit).
- Rewriting or reverse-engineering `Craft Anything` (`craft-anything.exe` stays untouched in `C:\CraftbyAlbert\Craft Anything\` and is registered as a managed local app in StanCraft).
- Cloud sync server / Google Account Chrome Sync protocol (local portable SQLite + export/import in v1).

### Anti-Goals (What Would Count as Failure Even If It Technically Works)
- **WebView2 HWND Airspace Clipping:** Omnibox autocomplete dropdowns, command palette, or popups getting clipped behind the active tab webview.
- **`ERROR_INVALID_STATE` (`0x8007139F`) Crashes:** Creating child WebView2 instances with mismatched environment options on the same `data_directory`.
- **Broken GNU Build:** Requiring Visual Studio C++ / MSVC or failing at runtime due to missing `WebView2Loader.dll` on the user's `x86_64-pc-windows-gnu` toolchain.
- **Fake "Shell" Browser:** Opening `target="_blank"` links in external OS windows, lacking real back/forward/reload/devtools/zoom/downloads/shortcuts, or failing to actually block ads or suspend tabs.
- **Visual Bloat / Sluggish UI:** Neon gradients, cluttered toolbars, emoji icons in UI/code, or sluggish frame drops during tab switching or window resizing.

---

## 3. Environment & Global Constraints

| Constraint | Value / Rule |
|---|---|
| Host OS | Windows 11 Pro 64-bit (Build 26300) |
| WebView2 Runtime | Installed system-wide: v159.0.4402.78 (supports `AddBrowserExtension`, `TrySuspend`, `incognito`, `FaviconChanged`, `DownloadStarting`) |
| Rust Toolchain | `1.100.1-x86_64-pc-windows-gnu` (default, self-contained `rust-lld` + `x86_64-w64-mingw32-gcc`; **no MSVC `cl.exe` installed**) |
| `WebView2Loader.dll` Rule | Both Tauri apps MUST include a `build.rs` step (plus release packaging script) that locates `x64/WebView2Loader.dll` from the compiled `webview2-com-sys` build output/cargo cache and copies it alongside the `.exe` so running on `windows-gnu` never fails with missing DLL errors |
| Node.js / npm | Node v20.20.2, npm 11.18.0 (npm workspaces for frontend packages) |
| Frontend Standards | React 19 (or 18.3 LTS), TypeScript Strict Mode (`strict: true`, zero `any`), Tailwind CSS, Vite, ESLint + Prettier (zero errors/warnings) |
| Code Hygiene | **Zero Emoji Policy** in all `.rs`, `.ts`, `.tsx`, `.css`, `.json`, `.toml`, and comments; crisp monochrome SVG icons (Lucide) only |
| Spec-Driven Docs | Maintain `.github/specs/product.md`, `.github/specs/tech.md`, `Analysis_Report.md`, and `Perbaikan.md` per workspace standards |
| Existing Files | `C:\CraftbyAlbert\Craft Anything\craft-anything.exe` and `craft-anything-cli.exe` MUST remain untouched in place |

---

## 4. Approaches Considered & Selected

### 4.1 Browser Engine
| Approach | Trade-offs | Decision |
|---|---|---|
| **A. Rust + WebView2 (OS Chromium v159) + Rust CRX3/MV3 Bridge + Rust Adblock + `TrySuspend`** | Tiny binary (~10-20 MB), compiles directly on `windows-gnu`, 100% Google/modern web compatibility, native tab hibernation & pre-network adblock. Honest limit: MV3 extensions only; Chrome-chrome-specific APIs (custom omnibox/sidepanel) have WebView2 limits. | **Selected** |
| B. Rust + CEF (Chromium Embedded Framework) | ~95% Chrome extension parity, but +250-350 MB distribution, heavy baseline Chromium RAM, and requires installing MSVC/Visual Studio Build Tools. | Rejected |
| C. Pure Rust Engine (Servo / Blitz) | 100% non-Chromium Rust, but breaks daily-driver Google apps and has 0% Chrome extension compatibility. | Rejected |

### 4.2 Frontend / UI Stack
| Approach | Trade-offs | Decision |
|---|---|---|
| **A. Tauri v2 (Rust Backend + React / TypeScript / Tailwind CSS) for Both** | Unified Monochrome Industrial design system shared across StanCraft and BeyondCraft (`@stancraft/ui`), native multi-webview (`Window::add_child`), full COM access (`with_webview`), ~10-15 MB binaries, ~25-40 MB idle RAM for launcher (~10 MB in tray). | **Selected** |
| B. Hybrid (`egui` Launcher + Tauri v2 Browser) | <15 MB launcher RAM matching `storytold/craft-launcher`, but splits UI across two stacks (`egui` vs React) duplicating design tokens and polish effort. | Rejected |
| C. Raw `tao` + `wry` + Vanilla TS | Minimal abstraction, but forces rebuilding IPC, asset bundling, tray management, and rich UI primitives from scratch. | Rejected |

### 4.3 BeyondCraft Layout & Launcher Storage
- **Browser Layout:** **Adaptive Dual-Layout** (Chrome-familiar Top Horizontal Tabs + Omnibox + Bookmarks Bar by default; 1-click toggle to Vertical Sidebar Tabs, Compact/Zen Mode, and Workspaces).
- **Storage Mode:** **Portable-First** inside `c:\CraftbyAlbert\.stancraft\` (configurable switch to `%LOCALAPPDATA%\StanCraft`).
- **Visual Direction:** **Monochrome Industrial** (ArtCraft / Linear / Vercel palette: deep charcoal/black `#09090B` / `#111113` / `#18181B`, crisp `#27272A` 1px borders, `#FAFAFA` / `#A1A1AA` text hierarchy, functional status colors only for security/errors/shield badges, plus clean `#FFFFFF` / `#F4F4F5` Light Mode and System Auto).

---

## 5. System Architecture & Monorepo Structure

```mermaid
flowchart TB
    subgraph Root["c:\CraftbyAlbert (Monorepo Workspace)"]
        SC["apps/stancraft<br/>StanCraft Suite Launcher<br/>(Tauri v2 + React/TS/Tailwind)"]
        BC["apps/beyondcraft<br/>BeyondCraft Browser<br/>(Tauri v2 Multi-WebView + Rust Core)"]
        CA["Craft Anything/<br/>craft-anything.exe (v0.7.0)<br/>(Existing Local Binary)"]
        Core["crates/stancraft-core<br/>Shared Paths, Config, Theme,<br/>Registry, GitHub Updater, SHA-256"]
        UI["packages/stancraft-ui<br/>Shared Monochrome Industrial<br/>Tokens, Tailwind Preset & Primitives"]
        Data[".stancraft/<br/>Portable Suite Data<br/>config.json | registry.json | profiles/ | apps/"]
    end

    SC --> Core
    BC --> Core
    SC --> UI
    BC --> UI
    SC -->|Launch / Monitor / Update| BC
    SC -->|Launch / Monitor / Check GH Releases| CA
    SC <-->|Read/Write Shared Theme & Registry| Data
    BC <-->|Profiles, SQLite DBs, Adblock, Extensions| Data
```

### Directory Layout
```text
c:\CraftbyAlbert\
├── .github/specs/
│   ├── product.md                     # Product & business logic spec (SDD)
│   └── tech.md                        # Technical architecture & standards spec (SDD)
├── .stancraft/                        # Portable runtime data (gitignored except defaults)
│   ├── config.json                    # Shared theme, language, storage mode, suite prefs
│   ├── registry.json                  # Registered apps (BeyondCraft, Craft Anything, custom)
│   ├── apps/                          # Downloaded GitHub Releases apps
│   ├── adblock/                       # Cached EasyList / EasyPrivacy filter lists
│   └── profiles/
│       └── default/                   # Default BeyondCraft profile
│           ├── webview2/              # WebView2 User Data Folder (cookies, cache, IndexedDB)
│           ├── beyondcraft.db         # SQLite: bookmarks, history, downloads, sessions, workspaces, userscripts
│           └── extensions/            # Unpacked MV3 & CRX3 extensions
├── Cargo.toml                         # Rust workspace root (stancraft-core, stancraft, beyondcraft)
├── package.json                       # npm workspace root (packages/stancraft-ui, apps/*/ui)
├── scripts/
│   └── package-portable.ps1           # Builds release exes + WebView2Loader.dll into dist/
├── crates/
│   └── stancraft-core/                # Shared Rust library (paths, config, registry, updater, process monitor)
├── packages/
│   └── stancraft-ui/                  # Shared Monochrome Industrial Tailwind theme & React components
├── apps/
│   ├── stancraft/                     # StanCraft Suite Launcher (Tauri v2)
│   │   ├── src-tauri/                 # Rust backend, tray, commands, build.rs
│   │   └── ui/                        # React + TS + Tailwind frontend
│   └── beyondcraft/                   # BeyondCraft Browser (Tauri v2 Multi-WebView)
│       ├── src-tauri/                 # Rust browser engine, LayoutManager, WebView2 COM, Adblock, CRX3, SQLite
│       └── ui/                        # Chrome Shell, Sidebar, Overlay (Omnibox/CmdK/Popups), Internal Pages
├── Craft Anything/                    # Untouched existing binary folder
├── Analysis_Report.md                 # Formal progress log
└── Perbaikan.md                       # Bug & fix tracker
```

---

## 6. Subsystem A: Shared Core (`stancraft-core` & `@stancraft/ui`)

### 6.1 `stancraft-core` (Rust Crate)
1. **Portable Path Resolution & Safe Storage Switching (`paths.rs`) — *[Builder Call]*:**
   - Uses a tiny canonical bootstrap file at `<suite_root>\.stancraft-root.json` (defaults to `{"storage_mode": "portable"}` if absent).
   - Resolution priority: `STANCRAFT_HOME` env var -> `.stancraft-root.json`:
     - `"portable"` -> `<suite_root>\.stancraft\`
     - `"appdata"` -> `%LOCALAPPDATA%\StanCraft\`
   - Switching `storage_mode` in StanCraft Settings checks if `beyondcraft.exe` is running; if active, blocks the switch and shows a 1-click *"Stop BeyondCraft & Switch"* prompt to avoid Windows file locks on SQLite/WebView2. Switching updates `.stancraft-root.json` non-destructively (never deletes old data) and offers an optional *"Copy existing profiles & config to new root"* toggle.
   - Creates required subdirectories atomically on boot.
2. **Shared Suite Config (`config.rs`):**
   - Atomic JSON persistence (`write temp + rename`) for `SuiteConfig`:
     - `theme`: `"dark" | "light" | "system"` (default `"dark"`)
     - `storage_mode`: `"portable" | "appdata"` (default `"portable"`)
     - `accent_style`: `"monochrome"`
     - `launch_on_startup`: `bool`
     - `minimize_to_tray`: `bool`
   - File-watcher / reload command so changing theme in StanCraft immediately reflects in BeyondCraft (and vice versa).
3. **App Registry (`registry.rs`) — *[Builder Call on Updater Policy]*:**
   - Schema `AppEntry`: `id`, `name`, `tagline`, `description`, `category`, `source` (`WorkspaceBinary | LocalPath | GitHubRelease`), `executable_path`, `original_executable_path` (optional fallback), `cli_path` (optional), `github_repo` (optional, e.g. `"storytold/craft-anything"`), `installed_version`, `latest_version`, `icon_key`, `launch_args`, `pinned`.
   - Built-in auto-seeding on first launch:
     - **`beyondcraft`**: managed as a local workspace binary in v1 (`github_repo` field ready once published), version from workspace Cargo metadata.
     - **`stancraft`**: local workspace binary in v1 (self-update deferred until GitHub repo is published).
     - **`craft-anything`**: auto-detects `C:\CraftbyAlbert\Craft Anything\craft-anything.exe` (and `craft-anything-cli.exe`), reads Windows PE FileVersion (`0.7.0`), links `github_repo: "storytold/craft-anything"`. The original `C:\CraftbyAlbert\Craft Anything\` folder is **never modified or overwritten**; if the user installs a newer GitHub Release, StanCraft extracts it into `.stancraft/apps/craft-anything/` and repoints `executable_path` while preserving `original_executable_path` so the user can always revert.
4. **GitHub Releases Installer & Updater (`updater.rs`) — *[Builder Call on Installer Assets]*:**
   - Queries `https://api.github.com/repos/{owner}/{repo}/releases/latest` (with proper `User-Agent: StanCraft-Launcher` header and graceful rate-limit handling).
   - Compares SemVer (`semver` crate) against `installed_version`.
   - Asset installation policy:
     - Portable `.zip` or standalone `.exe`: streams download with progress events, verifies **SHA-256** (`sha2` crate) against release checksum asset (when present) and displays computed SHA-256, safely extracts `.zip` (zip-slip guarded) into `.stancraft/apps/<id>/`, and updates `registry.json`.
     - Installer packages (`.msi`, `*setup*.exe`, `*installer*.exe`): downloads into `.stancraft/downloads/`, verifies SHA-256, and surfaces an explicit *"Launch External Installer"* action (preserving portable suite containment).
5. **Process & Resource Telemetry (`monitor.rs`):**
   - Uses `sysinfo` crate to match running processes for registered apps (and BeyondCraft's WebView2 process tree), reporting `is_running`, `pid`, `memory_mb`, and `cpu_percent`, plus `launch_app` and `stop_app`.

### 6.2 `@stancraft/ui` (Monochrome Industrial Design System)
- **Color Palette (Dark Default — Monochrome Industrial):**
  - Canvas / Background: `#09090B` (zinc-950)
  - Elevated Surface (Toolbar / Cards): `#111113`
  - Interactive / Hover Surface: `#18181B` (zinc-900)
  - Active / Selected Surface: `#27272A` (zinc-800)
  - Borders: `#27272A` (1px hairline) / `#3F3F46` (focused)
  - Primary Text: `#FAFAFA` | Secondary: `#A1A1AA` | Muted: `#71717A`
  - Primary Action Button: `#FAFAFA` bg with `#09090B` text (inverted crisp industrial contrast)
  - Semantic Micro-Badges Only: Emerald `#22C55E` (running/HTTPS/shield on), Amber `#F59E0B` (update/hibernated), Red `#EF4444` (error/stop).
- **Light Mode:** `#FFFFFF` canvas, `#F4F4F5` elevated surface, `#E4E4E7` hairline borders, `#09090B` primary text & inverted primary buttons.
- **Typography:** System UI (`Segoe UI Variable`, `Inter`, sans-serif) for chrome + `JetBrains Mono` / `Cascadia Mono` for versions, RAM stats, URLs, SHA-256 hashes, and keyboard shortcut keycaps (`Ctrl+K`).

---

## 7. Subsystem B: StanCraft Suite Launcher (`apps/stancraft`)

### Visual Layout Sketch (Monochrome Industrial Hub)
```text
+------------------------------------------------------------------------------+
| [SC] StanCraft    [ Search apps or press Ctrl+K ... ]      [Tray] [-][[]][x] |
+------------------+-----------------------------------------------------------+
| SUITE            |  INSTALLED & SUITE APPS             [+ Add App] [Refresh] |
|  > All Apps  (2) |                                                           |
|  > Running   (1) |  +-------------------------+  +-------------------------+ |
|  > Updates   (0) |  | [BC] BeyondCraft  v0.1  |  | [CA] Craft Anything 0.7 | |
|                  |  | ● Running · 68 MB RAM   |  | ○ Ready · 106 MB disk   | |
| SYSTEM           |  | Lightweight Rust web    |  | Inspect & rebuild any   | |
|  > Storage       |  | browser with MV3 &      |  | software with AI tools. | |
|    Portable      |  | native tab hibernation. |  |                         | |
|  > Settings      |  | [ Focus ] [ Stop ] [...] |  | [ Launch ] [Check Upd]  | |
|                  |  +-------------------------+  +-------------------------+ |
|                  |                                                           |
|                  |  SUITE TELEMETRY · Portable: c:\CraftbyAlbert\.stancraft  |
+------------------+-----------------------------------------------------------+
```

### Core Capabilities
- **Frameless Industrial Window:** Custom minimal titlebar with window controls, drag region, and quick search trigger (`Ctrl+K`).
- **System Tray Integration:** Closing or minimizing can dock StanCraft quietly into Windows System Tray with native context menu: *Show StanCraft*, *Launch BeyondCraft*, *Launch Craft Anything*, *Quit*.
- **App Lifecycle Management:** Launch (detached process), Focus existing window, Stop process, Open Containing Folder, Inspect Metadata (binary path, size, SHA-256, CLI path if present).
- **Add App Modal:**
  - *Local App:* Pick `.exe` path, name, tagline, category, optional args.
  - *GitHub Open-Source App:* Enter `owner/repo` -> fetches latest release metadata -> previews assets -> 1-click Download + SHA-256 verify + Install into `.stancraft/apps/`.
- **Suite Settings:** Theme (`Dark / Light / System`), Storage Mode (`Portable / AppData` with live path display), Minimize to Tray toggle.

---

## 8. Subsystem C: BeyondCraft Browser (`apps/beyondcraft`)

### 8.1 Multi-Window & Multi-WebView Architecture (Zero HWND Airspace Clipping)

BeyondCraft supports **multiple native OS windows per profile (`Ctrl+N`)** within a single per-profile Rust/Tauri v2 process — *[Builder Call]*:
- **Per-Profile Single-Instance Enforcement:** Each profile acquires a deterministic Windows Named Mutex / Local IPC pipe (`\\.\pipe\beyondcraft-<profile-slug>`). Launching `beyondcraft.exe [--profile <slug>] [url]` when that profile is already running forwards the focus/open-URL request to the active process and exits cleanly — preventing SQLite/WebView2 UDF corruption while supporting seamless launch from StanCraft or external links.
- **`WindowId`-Scoped Multi-WebView LayoutManager:** Every native frameless window (`win-{wid}`) manages its own child webviews (`win-{wid}-top`, `win-{wid}-sidebar`, `win-{wid}-overlay`, and `tab-{tid}` views attached to that window). All webviews inside the profile share **one single WebView2 Environment** (enforced via one shared `configure_webview_builder` helper passing identical `data_directory`, `browser_extensions_enabled(true)`, and `additional_browser_args` to guarantee zero `0x8007139F` conflicts).

```mermaid
flowchart LR
    subgraph NativeWindow["BeyondCraft Native OS Window win-{wid} (Supports Ctrl+N Multi-Window)"]
        Top["win-{wid}-top WebView<br/>(Titlebar, Tabs, Omnibox, Bookmarks Bar)"]
        Side["win-{wid}-sidebar WebView (optional)<br/>(Vertical Tabs / Workspaces / Extensions / History / Downloads)"]
        Tab1["tab-{id} WebView2<br/>(Active Web Page or Split Left)"]
        Tab2["tab-{id2} WebView2 (optional)<br/>(Split View Right)"]
        Overlay["win-{wid}-overlay WebView (shown on demand)<br/>(Omnibox Dropdown, Command Palette Ctrl+K,<br/>Extension Popup, Profile Switcher, RAM HUD)"]
    end
    IPC["Per-Profile Single-Instance Named Pipe"] --> Rust
    Rust["Rust BrowserState & LayoutManager<br/>(WindowId-keyed Bounds Sync + COM Control)"] --> NativeWindow
```

**Exact Airspace Rules:**
1. When **no overlay is open**:
   - `chrome-top` occupies `(0, 0, W, top_h)` (`top_h = 84px` in horizontal mode + bookmarks bar, `44px` in vertical/compact mode, `36px` in Zen mode).
   - `chrome-sidebar` (when visible) occupies `(0, top_h, side_w, H - top_h)` (`side_w = 240px` for vertical tabs or `340px` for tool drawer).
   - Active tab webview(s) occupy the exact remaining `content_rect` (or split 50/50 with a 4px divider in Split View!).
   - Hidden/background tabs are moved off-rect / `set_visible(false)` (`controller.SetIsVisible(false)`) so they never bleed through and are eligible for `TrySuspend()`.
2. When an **overlay is open** (Omnibox autocomplete, Command Palette `Ctrl+K`, Extension menu, Profile menu, Find bar):
   - Either `chrome-overlay` is raised and positioned over the content area (`Show` + `SetBounds`), **OR** for guaranteed z-order safety on all Windows DPI scales, the Rust `LayoutManager` temporarily hides or clips the overlapping region / raises the overlay child HWND (`SetWindowPos(HWND_TOP)`) and restores instantly on blur/`Escape`! We will explicitly verify z-order rendering on live Windows 11 during verification.
3. **Internal Browser Pages (`beyondcraft://...`):**
   - `beyondcraft://newtab` (Speed Dial + Search + Live RAM Saved counter + Quick Workspaces)
   - `beyondcraft://settings` (Performance/Hibernation, Shield/Adblock, Search Engine, Appearance, Profiles, Chrome Importer)
   - `beyondcraft://extensions` (MV3 Installed Extensions, Chrome Web Store URL/ID CRX3 Installer, Load Unpacked, Userscript Editor)
   - `beyondcraft://history`, `beyondcraft://bookmarks`, `beyondcraft://downloads`, `beyondcraft://performance` (Live per-tab RAM & hibernation manager)
   - Served natively as embedded React views via Tauri's app URL (`index.html#/newtab`, etc.) — instant `<20 ms` load, zero external server needed!

### Visual Layout Sketch (Default Top-Tab Mode + Vertical Mode Toggle)
```text
[Top-Tab Default Mode]
+----------------------------------------------------------------------------------+
| [BC] [Google          x] [GitHub (zzZ) x] [+]        [Work v] [Shield:14] [-][][x]|
| [<][>][R] [ https://www.google.com                  ☆ ] [Ext] [Split] [68MB] [≡] |
| [Bookmarks: GitHub  YouTube  Docs  Localhost:3000 ...]                           |
+----------------------------------------------------------------------------------+
|                                                                                  |
|                        Native WebView2 Content Viewport                          |
|                    (Chromium Blink/V8 v159 · Hardware Accel)                     |
|                                                                                  |
+----------------------------------------------------------------------------------+

[Vertical Sidebar Mode (1-Click Toggle) + Split View]
+----------------+-----------------------------------------------------------------+
| [BC] BeyondCr  | [<][>][R] [ https://github.com            ☆ ] [Shld:14] [-][][x]|
+----------------+-------------------------------+---------------------------------+
| WORKSPACES     |                               |                                 |
| [Main] [Work]  |                               |                                 |
|                |      Left Tab WebView2        |       Right Tab WebView2        |
| PINNED         |      (Split View Pane A)      |       (Split View Pane B)       |
| [G] [YT] [GH]  |                               |                                 |
|                |                               |                                 |
| TABS (3)       |                               |                                 |
| > GitHub       |                               |                                 |
|   Rust Docs zZ |                               |                                 |
|   Localhost    |                               |                                 |
| [+ New Tab]    |                               |                                 |
| [RAM: 94 MB]   |                               |                                 |
+----------------+-------------------------------+---------------------------------+
```

### 8.2 Rust Core Browser Subsystems

1. **Tab & Workspace Manager (`tabs.rs`):**
   - Tracks `TabState`: `id`, `workspace_id`, `group_id`, `title`, `url`, `favicon_url`, `is_loading`, `can_go_back`, `can_go_forward`, `is_pinned`, `is_muted`, `is_audible`, `is_hibernated`, `last_active_at`, `zoom_factor`, `blocked_count`.
   - Closed-tab stack for `Ctrl+Shift+T` restore.
   - Auto-saves open tabs/workspaces periodically to SQLite for instant Session Restore on restart.
   - Intercepts `NewWindowRequested` on every tab COM instance to spawn a new foreground/background tab inside BeyondCraft instead of popping stray WebView2 windows.

2. **Native Tab Hibernation & RAM Engine (`hibernation.rs`):**
   - Background Tokio ticker checks inactive non-pinned, non-audible tabs exceeding configured idle timeout (default: `10 minutes`; options: `1m / 5m / 10m / 30m / Never`).
   - Ensures tab controller `SetIsVisible(false)`, then calls `ICoreWebView2_3::TrySuspend`. On completion, marks `is_hibernated = true` (shown with a crisp dimmed `zZ` indicator in tab strip).
   - Switching back to a hibernated tab calls `ICoreWebView2_3::Resume`, restores visibility, and brings the page back seamlessly with full scroll & DOM state intact.
   - Manual actions: Right-click tab -> *Hibernate Tab*, or HUD -> *Hibernate All Inactive Tabs*.
   - Performance HUD queries `sysinfo` for BeyondCraft's own process + all child `msedgewebview2.exe` processes matching its profile data directory so users see real total RAM & per-process breakdown!

3. **Native Rust Ad & Tracker Blocker — "Beyonder Shield" (`adblock.rs`) — *[Network + Cosmetic CSS Hiding]*:**
   - Powered by Brave's Rust **`adblock`** crate (`Engine::check_network_request` + `Engine::url_cosmetic_resources`).
   - Ships with a curated built-in baseline filter list (blocking major ad networks, telemetry trackers, crypto miners, popunder scripts + common cosmetic hide selectors) **plus** 1-click/auto-fetch update of full **EasyList + EasyPrivacy** cached locally in `.stancraft/adblock/`.
   - **Network Blocking:** Hooks `ICoreWebView2::AddWebResourceRequestedFilter("*", COREWEBVIEW2_WEB_RESOURCE_CONTEXT_ALL)` + `add_WebResourceRequested` on every web tab:
     - Checks global Shield toggle and per-domain allowlist.
     - Evaluates `(url, source_url, resource_type)` via `adblock::Engine` in microseconds.
     - If blocked, responds immediately with a lightweight empty `403 Blocked` `CoreWebView2WebResourceResponse` (preventing network transfer & script parsing) and increments the tab's `blocked_count` + lifetime session stats.
   - **Cosmetic CSS Element Hiding:** On navigation commit (`NavigationStarting` / `DOMContentLoaded`), queries `engine.url_cosmetic_resources(url)` in Rust, builds a scoped `<style id="__beyondcraft_shield_css">` stylesheet collapsing empty ad containers (`hide_selectors` + custom CSS rules), and injects it safely into the tab (skipped when domain is allowlisted or Shield is off).
   - Supports custom user filter rules in `beyondcraft://settings`.

4. **Chrome Ecosystem: Native WebView2 MV3 Extensions, CRX3 Installer & Safe Userscripts (`extensions.rs`):**
   - **Native WebView2 MV3 Scope (Honest Diagnostics, Zero Fragile Shimming):** Uses WebView2's official `ICoreWebView2Profile7::AddBrowserExtension` runtime directly. Content-script, styling/dark-mode, and `declarativeNetRequest` MV3 extensions run natively and stably. During manifest inspection, BeyondCraft reads `permissions` / `action` and surfaces clear compatibility diagnostics in `beyondcraft://extensions` (flagging when an extension requests Chrome-chrome-only APIs such as `omnibox`, `sidePanel`, or `tabs`-heavy toolbar workflows that WebView2 partially restricts).
   - **Unpacked MV3 Loader:** User selects a folder containing `manifest.json` (`manifest_version: 3`) -> copied into `.stancraft/profiles/<id>/extensions/<ext_id>/` -> loaded into active WebView2 profile via `ICoreWebView2Profile7::AddBrowserExtension`.
   - **Chrome Web Store CRX3 Direct Installer:** User pastes either a Chrome Web Store URL (`https://chromewebstore.google.com/detail/.../<32-char-id>`) or the 32-character Extension ID -> Rust downloads the `.crx3` binary from `clients2.google.com/service/update2/crx` (matching WebView2 Chromium version) -> validates `Cr24` magic header + version `3` -> computes ZIP offset (`12 + header_len`) -> safely extracts ZIP (zip-slip guarded) -> validates `manifest.json` (`manifest_version == 3`) -> loads via `AddBrowserExtension`.
   - **Extension Management:** Lists all extensions from `GetBrowserExtensions` merged with local metadata (name, version, icon, permissions/compatibility badge, enabled toggle via `ICoreWebView2BrowserExtension::Enable`, uninstall via `Remove`, and buttons to open extension `action.default_popup` or `options_page` via `chrome-extension://<id>/...` in a BeyondCraft tab/overlay).
   - **Standard Userscripts Engine + Safe `GM_*` APIs (`.user.js`):** Parses standard `==UserScript==` headers (`@name`, `@namespace`, `@version`, `@match`, `@include`, `@exclude`, `@run-at`), stores scripts and per-script KV storage in SQLite, and injects matching scripts via `AddScriptToExecuteOnDocumentCreated` wrapped in an isolated IIFE providing safe APIs: `GM_info`, `GM_addStyle`, `GM_getValue`, `GM_setValue`, `GM_deleteValue`, `GM_listValues` (backed by a scoped per-script storage bridge — intentionally omitting CORS-bypassing `GM_xmlhttpRequest` and remote `@require` in v1 to maintain a strict security boundary).

5. **Smart Omnibox & Search (`omnibox.rs`):**
   - Classifies input intelligently: valid URL / `localhost:port` / IP / `beyondcraft://` -> direct navigation; otherwise queries default search engine (**Google** default, configurable: DuckDuckGo, Bing, Brave Search, Kagi, custom URL).
   - Supports instant bangs: `!g` (Google), `!yt` (YouTube), `!gh` (GitHub), `!w` (Wikipedia), `!ddg` (DuckDuckGo).
   - Combines local SQLite fuzzy search (open tabs, bookmarks, top history) with live asynchronous Google Suggest (`suggestqueries.google.com/complete/search?client=chrome&q=...`, toggleable for privacy).

6. **SQLite Persistence & Chrome Importer (`storage.rs` & `importer.rs`):**
   - `rusqlite` (bundled feature — compiles cleanly on `x86_64-pc-windows-gnu` with zero external DLLs!) with WAL mode and schema migrations for:
     - `bookmarks` (hierarchical folders + toolbar flag)
     - `history` (URL, title, visit_count, last_visited_at)
     - `downloads` (filename, url, save_path, total_bytes, received_bytes, state)
     - `workspaces` & `saved_tabs` (session restore)
     - `userscripts` & `shield_allowlist`
   - **Chrome / Edge / HTML Importer:** Auto-detects local Chrome (`%LOCALAPPDATA%\Google\Chrome\User Data\Default\Bookmarks`) and Edge (`%LOCALAPPDATA%\Microsoft\Edge\User Data\Default\Bookmarks`) JSON bookmark files AND accepts Netscape `.html` bookmark exports for 1-click import into BeyondCraft!

7. **Multi-Profile & Incognito (`profiles.rs`):**
   - Profile manager creates isolated profile folders under `.stancraft/profiles/<slug>/` (separate `webview2/` UDF, separate `beyondcraft.db`, separate `extensions/`).
   - Launching a new profile or **Incognito Window** spawns a separate BeyondCraft instance (`--profile <slug>` or `--incognito` which sets `WebviewBuilder::incognito(true)` and uses in-memory SQLite so zero history/cookies touch disk).

8. **Keyboard Shortcuts & WebView Key Bridge:**
   - Injects a tiny lightweight init script into web tabs so core browser shortcuts (`Ctrl+T`, `Ctrl+W`, `Ctrl+Shift+T`, `Ctrl+L`, `Ctrl+K`, `Ctrl+Tab`, `Ctrl+Shift+Tab`, `Ctrl+1..9`, `Ctrl+D`, `Ctrl+H`, `Ctrl+J`, `Ctrl+F`, `Ctrl++/-/0`, `Ctrl+R`, `F5`, `F12`, `Alt+Left/Right`) are forwarded cleanly via WebView2 postMessage (`window.chrome.webview.postMessage`) to the Rust browser controller even when web page content has focus!
   - Uses a clean user-agent policy (matching modern standard Chromium on Windows, avoiding non-standard WebView tokens that trigger Google OAuth sign-in blocks).

---

## 9. Security, Privacy & Build Integrity

- **Zero Telemetry:** Neither StanCraft nor BeyondCraft phones home. External network requests happen strictly on explicit user actions (web browsing, optional Google autocomplete, optional EasyList update, explicit GitHub Release check, explicit CRX3 extension download).
- **Zip-Slip Protection:** All ZIP extractions (GitHub Release archives in StanCraft & CRX3 payloads in BeyondCraft) canonicalize every archive entry path and reject any path escaping the target extraction directory.
- **IPC Input Validation:** Every Tauri command validates URLs, file paths, profile slugs (alphanumeric/hyphen only), and extension IDs (strict 32-char `[a-p]{32}` for Chrome Web Store IDs).
- **Automated `WebView2Loader.dll` Deployment (`build.rs`):** Because the workspace compiles on `x86_64-pc-windows-gnu`, both `apps/stancraft/src-tauri/build.rs` and `apps/beyondcraft/src-tauri/build.rs` locate `WebView2Loader.dll` (`x64`) from the Cargo build artifacts / `OUT_DIR` dependency tree and copy it cleanly next to the output binary, verified by automated build checks.
- **Google OAuth Compatibility:** BeyondCraft configures WebView2's `UserAgent` cleanly to match standard Windows Chromium (`Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/<ver> Safari/537.36`) and strips `msSmartScreenProtection` bloat arguments consistently across the profile environment.

---

## 10. What Is Left to the Builder

- Exact Rust crate minor versions (pinned to latest compatible stable versions on crates.io during Cargo workspace initialization).
- Exact Tailwind CSS utility classes and micro-animation timings within the Monochrome Industrial palette.
- Specific SQLite indexing strategies and migration numbering.
- Internal helper decomposition and unit/integration test fixtures.
