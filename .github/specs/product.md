# Product Specification: StanCraft Suite & BeyondCraft Browser

## 1. Product Vision
`c:\CraftbyAlbert` is an open-source, portable-first application workspace hosting:
1. **StanCraft** — Native Suite Launcher (inspired by ArtCraft / `storytold/craft-launcher`) for discovering, installing, updating, monitoring, and launching open-source apps built by the author, including auto-detected `Craft Anything` (`C:\CraftbyAlbert\Craft Anything\craft-anything.exe`) and `BeyondCraft`.
2. **BeyondCraft** — Lightweight daily-driver web browser (inspired by the Pre-Retcon Beyonder) backed by Rust and Windows 11's native WebView2 Chromium runtime, combining full Google/modern web compatibility and Chrome ecosystem capabilities (MV3 extensions, CRX3 direct installer, userscripts, Chrome bookmark import) with measurably lower RAM/CPU usage via native tab hibernation and pre-network Rust ad/tracker blocking.

## 2. Core User Flows & Business Rules

### 2.1 StanCraft Launcher
- **Auto-Seeding:** On first launch, seeds `BeyondCraft` (workspace binary) and auto-detects `Craft Anything` at `C:\CraftbyAlbert\Craft Anything\craft-anything.exe` (v0.7.0) without ever modifying files inside `Craft Anything\`.
- **Portable-First Storage:** Stores config, registry, downloaded apps, adblock cache, and browser profiles inside `<suite_root>\.stancraft\` via `.stancraft-root.json`, with a safe non-destructive toggle to `%LOCALAPPDATA%\StanCraft`.
- **Running-Process Safety:** Switching storage mode while `beyondcraft.exe` is active MUST be blocked until BeyondCraft is stopped (offering a 1-click "Stop BeyondCraft & Switch" option).
- **GitHub Releases Installer & Updater:** Checks GitHub Releases API, compares SemVer, verifies SHA-256 when provided, installs portable `.zip` and standalone `.exe` safely into `.stancraft/apps/<id>/` (with zip-slip protection), and offers an explicit external installer launch for `.msi`/setup packages.
- **System Tray & Telemetry:** Minimizes cleanly to Windows System Tray, monitors live CPU/RAM per app, and syncs suite theme (`Dark` / `Light` / `System`) across StanCraft and BeyondCraft.

### 2.2 BeyondCraft Browser
- **Adaptive Dual-Layout:** Defaults to Chrome-familiar horizontal top tabs + omnibox + bookmarks bar; 1-click switch to Vertical Sidebar Tabs, Compact/Zen Mode, Workspaces, and Split View (side-by-side 2 tabs).
- **Multi-Window (`Ctrl+N`) & Single-Instance per Profile:** Supports multiple native windows per profile within one process; duplicate process launches for an active profile forward focus/URL over a Windows Named Pipe.
- **Ultra-Light Engine:** Auto/manual native tab hibernation (`ICoreWebView2_3::TrySuspend`/`Resume`), Brave `adblock` Rust network + cosmetic CSS blocker ("Beyonder Shield") with per-domain allowlist, and live RAM/Performance HUD.
- **Chrome Ecosystem:** Native WebView2 MV3 extension loading (`AddBrowserExtension`), Chrome Web Store `.crx3` direct downloader & unpacker with honest compatibility diagnostics, safe `.user.js` Userscripts (`GM_info`, `GM_addStyle`, `GM_getValue`, `GM_setValue`, `GM_deleteValue`, `GM_listValues`), multi-profile + Incognito (`--incognito` in-memory DB), Smart Omnibox (Google default + bangs `!g`/`!yt`/`!gh`/`!w`/`!ddg` + autocomplete), and 1-click Chrome/Edge/HTML bookmark importer.

## 3. UX & Aesthetic Guidelines
- **Monochrome Industrial:** Inspired by ArtCraft, Linear, and Vercel — `#09090B` / `#111113` / `#18181B` / `#27272A` / `#FAFAFA` Dark default, `#FFFFFF` / `#F4F4F5` Light Mode, System Auto, crisp 1px borders, monochrome Lucide SVG icons, zero emojis in UI or code.
