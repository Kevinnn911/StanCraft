# Perbaikan & Tracking Bug — StanCraft & BeyondCraft

Catatan bug, root cause, dan resolusi teknis selama pengembangan dan verifikasi.

---


## [P0 - CRITICAL] Build & Runtime Blockers Ditemukan & Diselesaikan

### 1. Missing `dlltool.exe` & `ring` Build Friction pada Rust `x86_64-pc-windows-gnu`
- **[PRIORITY]:** P0 (Blocker)
- **Location:** `Cargo.toml`, `scripts/package-portable.ps1`
- **Severity:** Critical
- **Status:** RESOLVED
- **Root Cause:** Toolchain Rust pada host menggunakan target `x86_64-pc-windows-gnu` tanpa MSVC, sementara `windows-sys` memerlukan `dlltool.exe` dan `reqwest` dengan `rustls-tls` memicu kompilasi C/asm `ring`.
- **Solution:** Menggunakan `reqwest` fitur `native-tls` (Windows SChannel) dan otomatis menambahkan `C:\laragon\bin\mingw64\bin` (MinGW-w64 GCC 16.2 + `dlltool.exe`) ke `PATH` di `scripts/package-portable.ps1`.
- **Target Deadline:** 2026-12-23 (Selesai)

### 2. MinGW PE DLL Export Ordinal Overflow (`>65535`) pada Tauri Desktop Library
- **[PRIORITY]:** P0 (Blocker)
- **Location:** `apps/stancraft/src-tauri/Cargo.toml`, `apps/beyondcraft/src-tauri/Cargo.toml`
- **Severity:** Critical
- **Status:** RESOLVED (`7de0322`, `1b64750`)
- **Root Cause:** `crate-type = ["staticlib", "cdylib", "rlib"]` memaksa MinGW `ld` mengekspor >141.000 simbol DLL yang melebihi batas 16-bit PE ordinal.
- **Solution:** Mengubah `crate-type = ["rlib"]` untuk target desktop Windows.
- **Target Deadline:** 2026-12-23 (Selesai)

### 3. `adblock::Engine` Tidak `Send + Sync` pada Multi-Threaded Tauri State
- **[PRIORITY]:** P1 (High)
- **Location:** `Cargo.toml`, `apps/beyondcraft/src-tauri/src/adblock.rs`
- **Severity:** High
- **Status:** RESOLVED (`a080909`, `1b64750`)
- **Root Cause:** Fitur default crate `adblock 0.13` mengaktifkan `single-thread` (`Rc`), sehingga gagal disimpan di `RwLock<ShieldEngine>` milik `Arc<BrowserState>`.
- **Solution:** Menonaktifkan default features (`default-features = false, features = ["embedded-domain-resolver", "full-regex-handling"]`) agar `Engine` bersifat `Send + Sync`.
- **Target Deadline:** 2026-12-23 (Selesai)

### 4. Path Traversal, JS Injection, Unauthenticated Bridge, & Omnibox Focus Loop (Temuan Code Review Critical #1-#4)
- **[PRIORITY]:** P0 (Security & Core UX)
- **Location:** `apps/beyondcraft/src-tauri/src/{commands.rs, omnibox.rs, extensions.rs, webview_com.rs, state.rs}`, `apps/beyondcraft/ui/src/surfaces/{ChromeTop.tsx, ChromeOverlay.tsx}`
- **Severity:** Critical
- **Status:** RESOLVED (`720181a`)
- **Root Cause:**
  1. `remove_extension` memakai `Path::starts_with` leksikal tanpa canonicalization (rentan `ext_id = ".."`).
  2. `navigate_omnibox` menginterpolasi route `beyondcraft://` ke `wv.eval(...)` tanpa allowlist.
  3. `WebMessageReceived` menerima pesan `shortcut` & `userscript_kv_*` dari halaman web manapun tanpa token autentikasi dan verifikasi `e.isTrusted`/origin.
  4. `sync_window_layout` memanggil `ov_wv.set_focus()` saat `OverlayKind::Omnibox` terbuka sehingga mencuri fokus ketik dari `ChromeTop`.
- **Solution:**
  1. Menambahkan `safe_remove_extension_dir` dengan validasi single `Component::Normal` + canonicalized prefix guard.
  2. Menambahkan `validate_internal_page` (allowlist 7 route internal), menghapus `wv.eval` sepenuhnya, dan menavigasi langsung ke URL origin aplikasi dengan `?win={wid}`.
  3. Mengamankan key-bridge & userscript KV dengan per-session secret token di dalam IIFE tertutup, cek `e.isTrusted`, fungsi `validate_bridge_message`, dan verifikasi `url_matches_userscript` sebelum menulis SQLite KV.
  4. Mempertahankan fokus ketik di `ChromeTop`, menghapus `<input autoFocus>` duplikat di `ChromeOverlay`, dan menambahkan handler `Escape`.
- **Target Deadline:** 2026-12-23 (Selesai)

### 5. Integrity, Concurrency, Incognito Isolation & Persistence Fixes (Temuan Code Review Important #5-#13)
- **[PRIORITY]:** P1 (Important)
- **Location:** `crates/stancraft-core/src/updater.rs`, `apps/stancraft/src-tauri/{build.rs, src/commands.rs}`, `apps/beyondcraft/src-tauri/{build.rs, src/{profiles.rs, state.rs, commands.rs, lib.rs, extensions.rs, webview_com.rs}}`, `apps/beyondcraft/ui/src/{surfaces/ChromeOverlay.tsx, pages/ExtensionsPage.tsx}`
- **Severity:** High
- **Status:** RESOLVED (`720181a`)
- **Root Cause:** Penghapusan direktori app sebelum ekstraksi ZIP berhasil + `asset_name` belum disanitasi; `launch_external_installer` & `reveal_download_path` belum dibatasi; race Named Pipe sebelum `BrowserState::new()`; Incognito berbagi UDF `default`; `build.rs` diam saat `WebView2Loader.dll` gagal disalin; status enable/disable ekstensi tidak persisten; internal page kehilangan `?win=`; dan `switch_suite_storage` tidak menunggu proses keluar.
- **Solution:** Staging swap atomik + `sanitize_asset_filename`; validasi canonical path `validate_installer_path` & `validate_download_reveal_path`; `bind_primary_instance_pipe` sebelum `BrowserState::new()` + dispatch `run_on_main_thread` + validasi URL pipe; direktori temp terisolasi + `Drop` cleanup & proteksi mutasi ekstensi untuk Incognito; fail-fast atomic staging di `build.rs`; persistensi `disabled_extensions` di SQLite + reload UI; `?win={window_id}` pada internal routes; serta exit-wait polling loop di `switch_suite_storage`.
- **Target Deadline:** 2026-12-23 (Selesai)

### 6. Production Tauri v2 WebView2 IPC Blocked by CSP & Missing `custom-protocol` Embedded UI (Ditemukan via Live Windows 11 Smoke Test)
- **[PRIORITY]:** P0 (Production Release Blocker)
- **Location:** `apps/stancraft/src-tauri/{tauri.conf.json, Cargo.toml}`, `apps/beyondcraft/src-tauri/{tauri.conf.json, Cargo.toml, src/commands.rs}`, `scripts/package-portable.ps1`
- **Severity:** Critical
- **Status:** RESOLVED (`34db89b`, `2bae42c`)
- **Root Cause:**
  1. Kebijakan CSP `default-src 'self'` di kedua `tauri.conf.json` belum mencantumkan `connect-src 'self' ipc: http://ipc.localhost https://ipc.localhost`, sehingga panggilan `invoke()` produksi pada `http://tauri.localhost` berpotensi diblokir WebView2.
  2. `cargo build --release` tanpa fitur `tauri/custom-protocol` menyebabkan Tauri mengompilasi biner rilis dengan `cfg(dev)` aktif sehingga mencoba memuat `http://localhost:1420` / `http://localhost:1421` alih-alih aset UI tersemat (`http://tauri.localhost`).
- **Solution:** Menambahkan `connect-src 'self' ipc: http://ipc.localhost https://ipc.localhost` pada kedua `tauri.conf.json`, mendeklarasikan `[features] custom-protocol = ["tauri/custom-protocol"]` di kedua `Cargo.toml`, menyelaraskan `cfg!(dev)` di `navigate_omnibox`, dan menjalankan `cargo build --release --features custom-protocol` di `scripts/package-portable.ps1`. Terverifikasi live via CDP (`http://tauri.localhost/`) dan pembuatan otomatis `.stancraft\registry.json`.
- **Target Deadline:** 2026-12-23 (Selesai)


### 7. Lonjakan RAM BeyondCraft (~880-900 MB) akibat Eager Chrome WebViews, GPU Tile Bloat, & WorkingSet Double-Counting
- **[PRIORITY]:** P1 (Performance)
- **Location:** `apps/beyondcraft/src-tauri/src/{hibernation.rs, webview_com.rs, state.rs}`, `apps/beyondcraft/src-tauri/Cargo.toml`, `apps/beyondcraft/ui/src/{App.tsx, pages/PerformancePage.tsx}`
- **Severity:** High
- **Status:** RESOLVED
- **Root Cause:**
  1. `hibernation.rs` memakai `sysinfo::Process::memory()` (Total Working Set), sehingga mengalkulasi ulang shared read-only DLL (`msedge.dll`) untuk setiap 11 proses anak (~880 MB inflasi).
  2. Flag `--enable-gpu-rasterization --enable-zero-copy` mendorong `gpu-process` hingga 250.4 MB Private.
  3. `{wid}-sidebar` dan `{wid}-overlay` dibuat secara eager saat startup meski tersembunyi (+2 proses renderer ~110-150 MB).
  4. Ketiadaan `--process-per-site` & `--renderer-process-limit=4` memicu proses renderer terpisah untuk setiap surface internal.
  5. Tab latar belakang tidak langsung diturunkan ke `COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW` saat berpindah tab dan timeout default hibernasi terlalu lama (600s).
- **Solution:**
  1. Menggunakan Win32 `GetProcessMemoryInfo` (`PROCESS_MEMORY_COUNTERS_EX2::PrivateWorkingSetSize`) yang cocok 1-ke-1 dengan Windows Task Manager, ditambah cache 2 detik dan polling hanya pada route `chrome-top`/`performance`.
  2. Lazy-mount `{wid}-sidebar` dan `{wid}-overlay` hanya saat dibuka, serta langsung memanggil `TrySuspend` + `SetMemoryUsageTargetLevel(LOW)` ketika ditutup.
  3. Menerapkan `CANONICAL_ADDITIONAL_ARGS` ultra-hemat (`--process-per-site --renderer-process-limit=4 --gpu-program-cache-size-kb=1024 --disable-gpu-shader-disk-cache` + menonaktifkan fitur bloat Chromium/Edge, menghapus `--enable-gpu-rasterization --enable-zero-copy`).
  4. Menerapkan `ICoreWebView2_19::SetMemoryUsageTargetLevel(LOW)` segera pada setiap tab latar belakang & `{wid}-top`, men-hibernate tab non-aktif saat session restore, serta menurunkan default auto-hibernation timeout ke 120 detik (2 menit).
- **Verified Benchmark (Windows 11 Live):** Idle/NewTab turun menjadi **95.9 MB** total Private Working Set (7 proses, Rust Host **6.8 MB**, GPU **35.8 MB**); 3 tab aktif (NewTab + Google background + GitHub homepage) hanya **366.9 MB** total dengan tab Google di latar belakang menyusut ke **3.1 MB**.
- **Target Deadline:** 2026-12-23 (Selesai)


### 8. Window BeyondCraft Membeku & Tidak Bisa Ditutup Akibat Deadlock COM STA WebView2 pada Synchronous Tauri Commands
- **[PRIORITY]:** P0 (Critical UX Blocker)
- **Location:** `apps/beyondcraft/src-tauri/src/{commands.rs, state.rs, webview_com.rs, lib.rs}`
- **Severity:** Critical
- **Status:** RESOLVED
- **Root Cause:**
  1. Command Tauri sinkron (`pub fn`) di Windows berjalan langsung pada thread UI utama di dalam callback IPC WebView2. Ketika command seperti `set_overlay`, `set_layout_mode`, `open_tab`, atau `activate_tab` memanggil `window.add_child(...)` (`CreateCoreWebView2Controller`), `tauri-runtime-wry` melihat `current_thread().id() == main_thread_id` dan mengeksekusinya secara re-entrant di dalam callback WebView2 — memicu deadlock COM STA permanen yang membekukan jendela sehingga tidak dapat ditutup.
  2. Child WebView2 `overlay`/`sidebar` yang dibiarkan dalam keadaan `TrySuspend` saat tersembunyi juga dapat menahan penutupan jendela.
- **Solution:**
  1. Mengubah seluruh 17 command Tauri yang membuat/memodifikasi WebView2 atau jendela (`open_tab`, `activate_tab`, `close_tab`, `reopen_closed_tab`, `navigate_omnibox`, `hibernate_tab`, `hibernate_all_idle_tabs`, `purge_browser_ram`, `set_layout_mode`, `toggle_bookmarks_bar`, `set_sidebar_drawer`, `set_overlay`, `toggle_split_view`, `switch_workspace`, `new_browser_window`, `browser_window_minimize`, `browser_window_toggle_maximize`, `browser_window_close`) menjadi `pub async fn` agar berjalan di worker pool Tokio sehingga `tauri-runtime-wry` mem-post pesan ke outer event loop via `proxy.send_event` tanpa re-entrancy.
  2. Mem-spawn aksi `NewWindowRequested`, keyboard shortcuts di `webview_com.rs`, serta `open_tab` di `serve_primary_instance_pipe` di luar thread UI WebView2.
  3. Membongkar child WebView `overlay`/`sidebar` dengan `wv.close()` saat ditutup (0 MB RAM, bebas ghost controller) dan memanggil `close_browser_window` (`persist_session` + tutup semua child webviews + `win.destroy()` + `app.exit(0)` bila jendela terakhir).
- **Verified Live (Windows 11 CDP):** Buka RAM HUD (`ok`) -> Tutup RAM HUD (`ok`) -> Vertical Sidebar ON (`ok`) -> Buka Tab Baru (`tab-...`) -> Klik tombol **X** (`exited=True`, `ExitCode=0`).
- **Target Deadline:** 2026-12-23 (Selesai)


### 9. 12 Bug Tersembunyi & Lonjakan 1-Tab (~100+ MB) pada BeyondCraft & StanCraft (Audit Menyeluruh)
- **[PRIORITY]:** P1 (Stability, Correctness & Performance)
- **Location:** `apps/beyondcraft/src-tauri/src/{adblock.rs, omnibox.rs, importer.rs, storage.rs, webview_com.rs, state.rs, commands.rs, lib.rs}`, `apps/beyondcraft/ui/src/{App.tsx, lib/tauri.ts, surfaces/ChromeOverlay.tsx, pages/DownloadsPage.tsx}`, `apps/stancraft/src-tauri/src/lib.rs`, `scripts/package-portable.ps1`
- **Severity:** High
- **Status:** RESOLVED
- **Root Cause:**
  1. `dist\beyondcraft.exe` belum diperbarui dari build sebelumnya (12.44 MB) karena proses lama mengunci file saat packaging.
  2. `AddWebResourceRequestedFilter("*")` mencegat `data:`/`blob:`/`about:` di COM IPC; `NavigationCompleted` memanggil SQLite sinkron di COM UI thread; `build_window_snapshot` melakukan query SQLite `list_workspaces` pada setiap event tanpa coalescing; dan cooldown drop 15s pada `schedule_debounced_ram_trim` membuang trim navigasi kedua.
  3. 12 bug fungsional: `NewWindowRequested` mematikan popup OAuth `window.open("")`/`about:blank`; Omnibox salah mengarahkan IPv4 privat ke Google, gagal memisahkan `localhost.company.com`, dan mengizinkan `data:image/svg+xml`; restore sesi membuang `title`/`workspace_id`/`is_pinned`; `close_tab` & `switch_workspace` bisa melompat workspace atau memfokuskan tab hibernated tanpa membangunkan WebView2; `blocked_count` tidak di-reset saat pindah host; `delete_bookmark` hanya menghapus 1 level; importer Netscape tidak men-decode entitas HTML dan menulis 1 transaksi per baris; `BytesReceivedChanged` menulis SQLite tanpa throttle dan UI `DownloadsPage` tidak me-refresh live; `ChromeOverlay` `useEffect` tanpa dependency array; `StanCraft` `Alt+F4` tidak mematuhi `minimize_to_tray`.
- **Solution:** Menerapkan filter `http://*`+`https://*`, `AtomicBool` shield, 3-tier `MemoryProfile` (`--js-flags="--lite-mode --max-old-space-size=96"` + `--num-raster-threads=1`), async SQLite offload, cache `workspaces`/`enabled_userscripts`, 50 ms coalescing, generation-counter 2s RAM trim, perbaikan penuh seluruh 12 bug di atas beserta 6 regression tests baru (5 Rust + 1 Vitest), dan flag `-StopRunning` di `scripts/package-portable.ps1`.
- **Verified Live (Windows 11):** 67/67 tests lulus, `dist\beyondcraft.exe` (11.18 MB) Idle **23.9–24.5 MB**, 1 tab Google peak **91.7 MB** -> settled **17.0–33.1 MB**, 10 tab **13.6–33.0 MB**, `WM_CLOSE` exit=0, dan `dist\stancraft.exe` (6.29 MB) `CloseMainWindow` -> `stayedAlive=True, mainHidden=True`.
- **Target Deadline:** 2026-12-23 (Selesai)


### 10. Search Engine Tetap Mengarah ke Google Setelah Diganti ke DuckDuckGo & 9 Bug UI/UX
- **[PRIORITY]:** P1 (Core UX & Correctness)
- **Location:** `apps/beyondcraft/src-tauri/src/{omnibox.rs, commands.rs, state.rs, webview_com.rs, layout.rs}`, `packages/stancraft-ui/src/styles/theme.css`, `apps/beyondcraft/ui/src/{App.tsx, lib/tauri.ts, surfaces/{ChromeTop.tsx, ChromeOverlay.tsx, ChromeSidebar.tsx}, pages/{NewTabPage.tsx, PerformancePage.tsx, SettingsPage.tsx}}`
- **Severity:** High
- **Status:** RESOLVED
- **Root Cause:**
  1. `get_omnibox_suggestions` men-hardcode URL `https://www.google.com/search?q=` dan label `"Google Search"` untuk seluruh saran autocomplete meski `default_search_engine` diubah ke `duckduckgo`/`bing`/`brave`.
  2. Placeholder & teks bantuan di `ChromeTop`, `ChromeOverlay`, `NewTabPage`, dan `SettingsPage` men-hardcode `"Google"`, dan mode Incognito mengabaikan preferensi `default_search_engine` profil utama.
  3. 9 bug UI: `App.tsx` tidak me-refresh bookmarks live saat Star/import/hapus; `Ctrl+L` tidak memfokuskan `<input>` address bar; `set_overlay` menjalankan `sync_window_layout` tiap ketikan; Command Palette tanpa navigasi `ArrowUp`/`ArrowDown`/`Enter`; `TOP_BAR_ZEN = 38px` memotong 2px bawah Row 2 (`40px`); scrollbar horizontal memeras tinggi tab bar; judul tab internal memakai format mentah `BeyondCraft · settings`; tidak ada akses cepat drawer History/Bookmarks/Downloads; dan clutter mode Eco/Cap/Sleep.
- **Solution:** Memakai `fetch_search_suggestions(&engine, ...)` + `build_search_url(&engine, ...)` + `search_engine_display_name(&engine)` + pewarisan read-only di Incognito + broadcast settings ke semua jendela; menambahkan event `beyondcraft://bookmarks-updated` & `beyondcraft://focus-omnibox`, guard `overlay_changed` di `set_overlay`, navigasi keyboard Command Palette, `TOP_BAR_ZEN = 42.0`, `.sc-no-scrollbar`, `internal_page_title`, tombol Library Drawer, serta menyederhanakan UI ke 1 mode default optimal tanpa clutter.
- **Verified Live (Windows 11 + CDP):** 72/72 test lulus, `[CDP-DDG]` memverifikasi `navUrl="https://duckduckgo.com/?q=rust+browser"` & placeholder `"Search DuckDuckGo..."`, `[CDP-BOOKMARK+LAYOUT]` memverifikasi `bmVisible=true` & `layoutsOk=true`, Idle **19.8 MB**, Google **27.1 MB**, GitHub **67.0 MB**, 10 Tab Live **126.2 MB**, `ExitCode=0`.
- **Target Deadline:** 2026-12-24 (Selesai)


## 11. [HIGH] Tab 1 Tidak Bisa Di-Scroll Setelah Pindah Tab (`Tab 1 -> Tab 2 -> Tab 1`) — RESOLVED

- **Location:** `apps/beyondcraft/src-tauri/src/webview_com.rs` (`set_webview_visible`, `suspend_tab_webview`, `resume_tab_webview`), `apps/beyondcraft/src-tauri/src/state.rs` (`sync_window_layout`, `activate_tab`, `open_tab_with_meta`, `close_tab`), `apps/beyondcraft/src-tauri/src/commands.rs` (`set_overlay`, `navigate_omnibox`, `toggle_split_view`, `switch_workspace`)
- **Severity:** High (Regresi UX inti browsing multi-tab)
- **Status:** RESOLVED & VERIFIED LIVE (Win32 `MOUSEEVENTF_WHEEL` + `PageDown` + Overlay dismiss -> `scrollY: 0 -> 266.4 -> 909.6 -> 1109.6 px`, semua `ok=True`)
- **Root Cause:**
  1. `set_webview_visible(webview, false)` sebelumnya hanya memanggil COM `ICoreWebView2Controller::SetIsVisible(false)` tanpa memanggil Tauri/WRY `webview.hide()` (`ShowWindow(child_hwnd, SW_HIDE)`). Akibatnya, saat Tab 2 dibuat setelah Tab 1 lalu pengguna kembali ke Tab 1, Win32 wrapper child HWND milik Tab 2 tetap berstatus `WS_VISIBLE` tepat di atas area viewport Tab 1 dan "mencuri" seluruh event `WM_MOUSEWHEEL` dan pointer hit-test.
  2. Mengklik Tab 1 pada permukaan `{wid}-top` membiarkan fokus keyboard/wheel tertahan di top bar karena `activate_tab()` dan penutupan overlay tidak pernah memanggil `webview.set_focus()` (`ICoreWebView2Controller::MoveFocus(PROGRAMMATIC)`).
- **Solution:**
  1. Mengalihkan `set_webview_visible`, `suspend_tab_webview`, dan `resume_tab_webview` ke `webview.show()` / `webview.hide()` (yang mengeksekusi atomik `ShowWindow(SW_SHOW/SW_HIDE)` dan `SetIsVisible`).
  2. Menerapkan layout tab dua-fase strict (Pass 1 menyembunyikan seluruh tab tidak aktif terlebih dahulu; Pass 2 memosisikan, mengubah ukuran, dan menampilkan tab aktif/split).
  3. Menambahkan `focus_active_tab()` pada `activate_tab`, `open_tab`, `close_tab`, `navigate_omnibox`, `toggle_split_view`, `switch_workspace`, serta `set_overlay` ketika menutup Command Palette / Find / Shield / Performance / Profiles / Extensions (sambil mengecualikan Omnibox agar pengetikan/Backspace di address bar tidak pernah kehilangan fokus).
- **Target Deadline:** 2026-12-24 (Selesai)


## 12. [HIGH] Mengetik di Address Bar Mencuri Fokus, Menghapus Teks, Layar Hitam Penuh & Memicu reCAPTCHA Google — RESOLVED

- **Location:** `apps/beyondcraft/ui/src/surfaces/ChromeTop.svelte`, `apps/beyondcraft/src-tauri/src/layout.rs`, `apps/beyondcraft/src-tauri/src/state.rs`, `apps/beyondcraft/src-tauri/src/webview_com.rs`, `apps/beyondcraft/src-tauri/src/omnibox.rs`
- **Severity:** High (Mengganggu langsung alur pencarian utama di address bar)
- **Status:** RESOLVED & VERIFIED LIVE (`OMNIBOX_LIVE_VERIFIED=True`: `overlayCount=0`, `activeAria=Address bar`, `val=bagaimana`, `inlineListbox=True`, `nativeUa159=True`, `Esc -> topHeight=107`)
- **Root Cause:**
  1. Saat mengetik huruf pertama di address bar, `set_overlay("omnibox")` membuat WebView2 baru `{wid}-overlay` melalui `window.add_child(...)` yang di `wry-0.58.2` secara default `focused = true` (`MoveFocus`), langsung mencuri fokus dari `{wid}-top`, memicu `onblur` -> `editing = false` -> `$effect` menimpa `omniboxText` menjadi kosong, sekaligus menyembunyikan seluruh halaman aktif di bawah overlay layar hitam.
  2. `webview_com.rs` mengirim User-Agent statis lama `Chrome/134.0.0.0` padahal engine WebView2 + `Sec-CH-UA` + TLS JA4 adalah Chromium `159`, ditambah `getOmniboxSuggestions` menembak endpoint suggest tanpa debounce tiap 1 ketikan huruf.
- **Solution:**
  1. Memindahkan dropdown saran omnibox langsung ke dalam `ChromeTop.svelte` (ekspansi kompak `top_bar` `+244px` via `layout.rs` dengan `overlay = None` sehingga halaman web tetap terlihat dan fokus input tidak pernah berpindah), menambahkan penjaga `lastSyncedTabKey` + `prevSnapshotOverlay` agar teks tidak pernah terhapus, serta navigasi keyboard `ArrowUp`/`ArrowDown`/`Enter`/`Escape` langsung dari input.
  2. Memakai User-Agent native Chromium 159 (`user_agent: None`) dan debounce 160ms + minimal 2 karakter untuk remote suggest.
- **Target Deadline:** 2026-12-24 (Selesai)


## 13. [MEDIUM] Inline Omnibox Mendorong Halaman Turun, Ruang Gelap Kiri/Kanan, Baris Terpotong & Garis Spellcheck — RESOLVED

- **Location:** `apps/beyondcraft/src-tauri/src/webview_com.rs`, `layout.rs`, `state.rs`, `commands.rs`, `storage.rs`, `apps/beyondcraft/ui/src/surfaces/ChromeTop.svelte`, `ChromeOverlay.svelte`
- **Severity:** Medium (Cacat visual layout saat mengetik di address bar)
- **Status:** RESOLVED & VERIFIED VISUALLY (`PrintWindow` screenshot + CDP: `topH=107`, `activeAria=Address bar`, `ovW=756, ovH=316, rows=7`, `spellcheck=false`)
- **Root Cause:** Memperluas tinggi `top_bar` secara penuh untuk menampilkan saran omnibox menyebabkan `primary_content` terdorong turun 244px, menyisakan strip gelap penuh di kiri/kanan kotak saran, memotong separuh baris ke-5 pada tinggi statis `244px`, dan atribut `spellcheck` default menampilkan garis merah di bawah kata pendek pada address bar.
- **Solution:** Mengalihkan dropdown omnibox menjadi child WebView2 floating presisi menggunakan `WebviewBuilder::focused(false)` + Win32 `WS_CLIPSIBLINGS` + `SetWindowPos(HWND_TOP, SWP_NOACTIVATE)` yang diposisikan persis mengikuti `getBoundingClientRect()` address bar dengan tinggi dinamis pas sesuai jumlah baris (`42 + min(N,6)*44 + 10 px`), tanpa menggeser atau menyembunyikan tab aktif di bawahnya, serta menambahkan `spellcheck={false}` + `autocomplete="off"`.
- **Target Deadline:** 2026-12-24 (Selesai)


## 14. [HIGH] Lonjakan RAM hingga 370–700 MB pada Situs Streaming Berat & Portal Beriklan Pop-Under (Netflix, YouTube 4K, Twitch, IDLIX) — RESOLVED

- **Location:** `apps/beyondcraft/src-tauri/src/webview_com.rs` (`TURBO_LITE_ADDITIONAL_ARGS`, `NewWindowRequested`), `apps/beyondcraft/src-tauri/src/hibernation.rs`, `apps/beyondcraft/src-tauri/src/state.rs` (`run_high_water_memory_relief`), `apps/beyondcraft/src-tauri/src/lib.rs`, `apps/beyondcraft/src-tauri/resources/baseline_filters.txt`
- **Severity:** High (Konsumsi memori membengkak saat menonton video atau menjelajah katalog film beriklan)
- **Status:** RESOLVED & VERIFIED LIVE (YouTube 4K turun **370.5 MB -> 92.7–97.7 MB** pasca-pulse / 265.5 MB peak, 7.0x lebih ringan dari Chrome 159; Twitch Live turun **282.8 MB -> 83.2–115.1 MB**, 5.9x lebih ringan dari Chrome 159; Netflix Home **101.7–116.4 MB**, 3.8x lebih ringan dari Chrome 159; simulasi IDLIX 4 pop-under + 6 ad iframe + 50 poster hanya **45.4 MB**)
- **Root Cause:**
  1. `schedule_post_load_release()` hanya berjalan satu kali pada 2.5 detik pasca-`NavigationCompleted`; saat pemutaran video MSE/HLS berlangsung atau pengguna menggulir puluhan poster film di SPA, loop `lib.rs` hanya men-trim proses infrastruktur sehingga `Renderer(1)` terus menumpuk 228–300+ MB objek V8/DOM/bitmap poster tanpa pernah menerima sinyal `MEMORY_PRESSURE_LEVEL_MODERATE`.
  2. `TURBO_LITE_ADDITIONAL_ARGS` tidak membatasi pool raster/tile GPU (`--force-gpu-mem-available-mb`) maupun batas GC V8 old-space (`--max-old-space-size`), sehingga proses GPU meng-commit 183–225 MB dan V8 menunda Major GC pada single shared renderer.
  3. `NewWindowRequested` belum memeriksa `args.IsUserInitiated()` maupun Beyonder Shield, sehingga situs streaming gratis seperti IDLIX dapat memicu tab pop-under iklan/judi baru ke dalam renderer (+100–250 MB per pop-under).
  4. `baseline_filters.txt` belum mencakup puluhan jaringan pop-under, click-hijacker, dan video VAST/VPAID yang umum dipakai portal streaming gratis.
- **Solution:**
  1. Menambahkan `--force-gpu-mem-available-mb=64`, `--js-flags="--max-old-space-size=256"`, `--disk-cache-size=50331648`, dan `--media-cache-size=16777216` pada `TURBO_LITE_ADDITIONAL_ARGS` dengan 100% Full V8 JIT + Bytecode Cache + HW GPU decode utuh.
  2. Menerapkan `run_high_water_memory_relief()` (ambang lunak 120 MB, cooldown 18 detik) yang melakukan pulse `SetMemoryUsageTargetLevel(LOW)` selama 800 ms -> restore `NORMAL` pada tab aktif/split -> one-shot uncapped `purge_process_tree_working_set()` pada +1200 ms.
  3. Memblokir pop-under tak diminta (`!is_user_initiated`) dan click-hijack iklan yang cocok dengan Beyonder Shield (`"popup"`/`"document"`) pada `NewWindowRequested` sambil menjaga popup OAuth `about:blank` milik pengguna.
  4. Menambahkan ~70 aturan jaringan & kosmetik khusus iklan streaming/pop-under/VAST di `baseline_filters.txt` yang diverifikasi aman terhadap CDN video resmi (`nflxvideo.net`, `googlevideo.com`, `ttvnw.net`).
- **Target Deadline:** 2026-12-25 (Selesai)


## 15. [HIGH] Micro-Stutter Pasca-Muat/Resize/Klik Pertama, `Live Memory: 2 MB` Palsu, Header New Tab Terpotong & Quick Access Tanpa Logo Asli — RESOLVED

- **Location:** `apps/beyondcraft/src-tauri/src/hibernation.rs`, `state.rs`, `webview_com.rs`, `lib.rs`, `commands.rs`, `storage.rs`, `apps/beyondcraft/ui/src/pages/NewTabPage.svelte`, `apps/beyondcraft/ui/src/components/SiteLogo.svelte`, `packages/stancraft-ui/src/styles/theme.css`
- **Severity:** High (Memicu micro-lag saat interaksi awal, resize jendela, dan loading halaman berat)
- **Status:** RESOLVED & VERIFIED LIVE (76/76 tests, 0 clippy/eslint/svelte-check warnings, CDP screenshot `v24_newtab_cdp.png` & benchmark non-CDP lulus)
- **Root Cause:**
  1. `purge_process_tree_working_set()` (`K32EmptyWorkingSet`) dipanggil pada 2s pasca-boot, 2.5s pasca-`NavigationCompleted`, dan saat high-water relief sehingga mengosongkan working set proses `Renderer` dan `GPU` aktif (memicu *soft page fault storm* saat pengguna klik/scroll sekaligus menampilkan angka palsu `Live Memory: 2 MB`).
  2. `sample_process_tree_memory()` dan `WindowEvent::Resized` menjalankan `sysinfo::ProcessesToUpdate::All` secara sinkron pada jalur UI/IPC dan tiap event resize (25–60 ms blokir per panggilan), sementara `WebResourceRequested` mengunci mutex `state.tabs` global pada setiap subresource.
  3. `--renderer-process-limit=1` dan `--disable-gpu-shader-disk-cache` memaksa UI `ChromeTop` berbagi 1 thread Blink dengan situs berat dan mengompilasi ulang shader GPU secara berulang.
  4. `NewTabPage.svelte` hanya merender huruf inisial pada kartu Quick Access karena belum memiliki komponen vektor logo brand maupun penyimpanan `favicon_url` di tabel `bookmarks`, serta belum menyertakan efek spotlight kursor pada `.sc-dot-grid`.
- **Solution:**
  1. Menghentikan pemanggilan `K32EmptyWorkingSet` pada `Renderer`/`GPU` aktif (hanya untuk minimize/tombol manual/proses infrastruktur), mengganti enumerasi proses ke Win32 `CreateToolhelp32Snapshot` (`<0.6 ms`) non-blocking di `spawn_blocking`, menambahkan `sync_omnibox_overlay_only()`, per-tab `tab_source_url` mirror, serta 2-renderer UI isolation + GPU shader cache + GPU rasterization.
  2. Menambahkan spotlight dot-grid GPU-composited (`.sc-dot-grid-glow` + `.sc-dot-grid-bloom`) berbasis `requestAnimationFrame` tanpa reflow dan memperbaiki vertical centering New Tab.
  3. Membuat komponen `<SiteLogo>` dengan 21 logo brand SVG asli + migrasi `bookmarks.favicon_url` + fallback direct-origin `/favicon.ico` zero-telemetry.
- **Target Deadline:** 2026-12-28 (Selesai)


## 16. [HIGH] Pemicuan Berulang Google reCAPTCHA (`/sorry`) & Cloudflare Turnstile ("Verify you are human") pada WebView2 — RESOLVED

- **Location:** `apps/beyondcraft/src-tauri/src/webview_com.rs`, `extensions.rs`, `state.rs`, `omnibox.rs`
- **Severity:** High (Mengganggu pengalaman browsing harian pada pencarian Google & situs berproteksi Cloudflare)
- **Status:** RESOLVED & VERIFIED LIVE (`V25_EXTERNAL_AUDIT`: `hasWebview=false`, `hasKeyBridge=false`, `chromeKeys=["loadTimes","csi","app"]`, `webdriver=false`; `Idle NewTab` turun ke **62.4 MB**, `1 Tab Google` **115.3 MB**)
- **Root Cause:**
  1. `IsWebMessageEnabled` aktif pada semua tab web eksternal sehingga `window.chrome.webview` serta skrip injeksi `window.__beyondcraftKeyBridgeInstalled` terlihat pada setiap dokumen & iframe Cloudflare/reCAPTCHA (ciri khas embedded automation wrapper).
  2. `open_tab_with_meta` memulai navigasi eksternal pertama sebelum `attach_tab_com_hooks` selesai memasang filter & pembersih stub, sehingga tab pertama sempat memuat sebelum hook aktif.
  3. `omnibox.rs` menembak `suggestqueries.google.com` melalui `reqwest` Rust non-browser TLS tanpa cookie tepat sebelum navigasi pencarian Google.
  4. `TURBO_LITE_ADDITIONAL_ARGS` mematikan `PrivacySandboxAdsAPIsOverride` (memengaruhi *Private State Tokens* Cloudflare) dan `WebResourceRequested` belum memberi pengecualian fast-path pada domain verifikasi resmi.
- **Solution:**
  1. Memindahkan seluruh shortcut ke native COM `ICoreWebView2Controller::add_AcceleratorKeyPressed` dan memigrasikan storage `GM_*` Userscript ke `window.localStorage` terisolasi.
  2. Mematikan `SetIsWebMessageEnabled(false)` + `SetAreHostObjectsAllowed(false)` pada tab eksternal, membersihkan properti stub mati `window.chrome.webview` sebelum skrip halaman/iframe berjalan, serta menunda navigasi eksternal awal hingga seluruh COM hook aktif.
  3. Menonaktifkan remote Rust Google Suggest secara default (`google_suggest_enabled = false`), menghapus `PrivacySandboxAdsAPIsOverride` dari `--disable-features`, dan mengecualikan domain Cloudflare/reCAPTCHA/hCaptcha/Google Accounts di `WebResourceRequested`.
- **Target Deadline:** 2026-12-29 (Selesai)


## 17. [HIGH] Halaman Web Muncul Layar Hitam Kosong di BeyondCraft iOS Padahal Terbuka di Desktop — RESOLVED

- **Location:** `apps/beyondcraft-ios/Sources/Engine/BrowserTab.swift`, `WebViewContainer.swift`, `apps/beyondcraft-ios/Sources/Views/BrowserRootView.swift`, `SettingsView.swift`, `apps/beyondcraft-ios/Resources/Cloudflare-DoH-iOS.mobileconfig`, `.github/workflows/beyondcraft-ios.yml`
- **Severity:** High (Pengguna melihat layar hitam kosong tanpa pesan saat situs diblokir DNS ISP, menolak User-Agent `WKWebView`, atau WebContent crash)
- **Status:** RESOLVED (v3.1.0 — tervalidasi lokal XML/Swift/YAML dan dibangun lewat Xcode 26.6 CI)
- **Root Cause:**
  1. `didFailProvisionalNavigation` / `didFail` pada `WebViewContainer.swift` tidak merender halaman error apa pun sehingga kegagalan DNS/TLS/server (termasuk blokir DNS ISP Indonesia yang pada Desktop otomatis teratasi lewat Cloudflare DoH) dibiarkan menampilkan background hitam kosong `#09090B`.
  2. `WKWebViewConfiguration` belum mengatur `applicationNameForUserAgent` standar Safari iOS (`Version/18.0 Mobile/15E148 Safari/604.1`) sehingga sebagian situs menolak `WKWebView` telanjang, dan `wv.backgroundColor` hitam solid membuat dokumen HTML polos tampak hitam pekat.
  3. `webViewWebContentProcessDidTerminate` belum ditangani sehingga jika iOS menghentikan proses WebContent pada situs berat, layar tetap hitam kosong.
  4. iOS memerlukan profil native `com.apple.dnsSettings.managed` (`.mobileconfig`) lewat Safari agar Cloudflare DoH `1.1.1.1` aktif sistemik untuk `WKWebView` tanpa VPN.
- **Solution:**
  1. Menambahkan `TabLoadError` + `PageLoadErrorView` informatif (kode error iOS, URL gagal, tombol **Try Again**, **Pause Shield & Retry**, dan tombol 1-tap **Install Cloudflare 1.1.1.1 DoH Profile (Safari)** untuk error DNS/TLS).
  2. Mengatur `config.applicationNameForUserAgent = "Version/18.0 Mobile/15E148 Safari/604.1"`, `wv.backgroundColor = .systemBackground`, serta pemulihan otomatis di `webViewWebContentProcessDidTerminate`.
  3. Menambahkan profil standar Apple `Cloudflare-DoH-iOS.mobileconfig` (Cloudflare `1.1.1.1` DoH native, bukan VPN), memvalidasinya dengan `plutil -lint`, dan mempublikasikannya langsung di GitHub Release `ios-latest` berdampingan dengan `BeyondCraft-iOS.ipa`.
- **Target Deadline:** 2026-12-29 (Selesai)
