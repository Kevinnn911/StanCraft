# Panduan Build & Install BeyondCraft iOS di iPhone (100% Gratis, Tanpa Mac & Tanpa Xcode)

Panduan ini menjelaskan cara menghasilkan file **`BeyondCraft-iOS.ipa`** secara otomatis di cloud lewat **GitHub Actions (`macos-latest`)** dan menginstalnya langsung ke iPhone Anda dari Windows.

---

## Ringkasan Fitur BeyondCraft iOS
- **Native SwiftUI + `WKWebView` (iOS 16+):** Ultra-ringan di RAM & baterai, scroll 60/120Hz native, swipe back/forward, pull-to-refresh, Picture-in-Picture, dan Find in Page bawaan iOS.
- **Beyonder Shield Native (`WKContentRuleList`):** 272 aturan blokir iklan, tracker, dan kosmetik CSS yang dikompilasi langsung di mesin C++ WebKit (0 ms JS overhead) + proteksi pop-under streaming, tanpa mengganggu Cloudflare Turnstile / reCAPTCHA.
- **Multi-Tab + Private Mode:** Manajemen tab Standar & Private (`WKWebsiteDataStore.nonPersistent()`), pelepasan otomatis tab latar belakang saat iOS memberi peringatan memori, serta Request Desktop Site per tab.
- **Monochrome Industrial UI:** Address bar bawah untuk 1 tangan (bisa dipindah ke atas di Settings), Dark/Light/System theme, Search Engine switcher (Google, DuckDuckGo, Brave, Bing) + bangs (`!g`, `!yt`, `!gh`, `!w`, `!ddg`), Bookmarks, dan History lokal.

---

## Tahap 1 — Build `.ipa` Gratis di GitHub Actions (Sekali Setup)

1. Buat repository baru di [GitHub](https://github.com/new) dan pilih **Public** (agar build `macos-latest` 100% gratis dan unlimited; sesuai lisensi `MIT OR Apache-2.0`).
2. Hubungkan folder lokal `c:\CraftbyAlbert` ke repo GitHub Anda lalu push:
   ```powershell
   cd c:\CraftbyAlbert
   git remote add origin https://github.com/<USERNAME>/<NAMA-REPO>.git
   git push -u origin feat/stancraft-beyondcraft-v1
   ```
3. Buka repo Anda di browser -> tab **Actions** -> workflow **`Build BeyondCraft iOS (.ipa)`** akan berjalan otomatis (~2–3 menit).
   - Anda juga bisa menjalankannya kapan saja secara manual lewat tombol **Run workflow** di tab **Actions**.
4. Setelah centang hijau selesai, buka halaman **Releases** di repo GitHub Anda -> klik **`BeyondCraft iOS (Latest Build)`** -> unduh file **`BeyondCraft-iOS.ipa`** langsung!
   *(Atau unduh dari bagian Artifacts di halaman run Actions).*

---

## Tahap 2 — Install `BeyondCraft-iOS.ipa` ke iPhone

Pilih salah satu metode gratis di bawah (memakai Apple ID biasa, bukan trial — gratis selamanya):

### Cara A — SideStore (Paling Praktis, Auto-Refresh via Wi-Fi Tanpa PC)
1. Lakukan setup awal **SideStore** sekali saja lewat PC Windows + kabel USB mengikuti panduan resmi [sidestore.io](https://sidestore.io).
2. Di iPhone, aktifkan **Settings -> Privacy & Security -> Developer Mode** lalu restart iPhone bila diminta.
3. Buka halaman **Releases** GitHub repo Anda langsung di Safari iPhone -> ketuk **`BeyondCraft-iOS.ipa`** untuk mengunduh.
4. Buka aplikasi **SideStore** di iPhone -> tab **My Apps** -> ketuk tombol **`+`** di pojok kiri atas -> pilih `BeyondCraft-iOS.ipa` dari folder Downloads.
5. Selesai! Untuk menjaga aplikasi tidak pernah kedaluwarsa (aturan 7 hari Apple ID gratis), cukup ketuk **Refresh All** di SideStore lewat Wi-Fi seminggu sekali (atau pasang **Apple Shortcuts Automation** agar otomatis refresh tiap 3 hari saat di-charge).

### Cara B — Sideloadly (Tercepat Langsung dari Windows)
1. Unduh **`BeyondCraft-iOS.ipa`** ke PC Windows Anda dari GitHub Releases.
2. Instal **iTunes** dan **iCloud** versi installer web Apple (bukan versi Microsoft Store), lalu instal [Sideloadly](https://sideloadly.io).
3. Colok iPhone ke PC via USB (pilih *Trust This Computer*), tarik file **`BeyondCraft-iOS.ipa`** ke jendela Sideloadly, masukkan Apple ID Anda, lalu klik **Start**.
4. Di iPhone, buka **Settings -> General -> VPN & Device Management** -> ketuk email Apple ID Anda -> pilih **Trust**, dan pastikan **Developer Mode** aktif.
5. Ikon **BeyondCraft** langsung muncul di Home Screen iPhone Anda.

---

## Bonus: Encrypted DNS Cloudflare `1.1.1.1` Native di iPhone (Tanpa VPN)
Di iOS, DNS-over-HTTPS (DoH) dikelola langsung oleh sistem sehingga berlaku otomatis untuk BeyondCraft iOS tanpa mengurangi kecepatan jaringan:
1. Buka link profil DoH resmi repo ini di **Safari iPhone**:
   `https://github.com/Kevinnn911/StanCraft/releases/download/ios-latest/Cloudflare-DoH-iOS.mobileconfig`
   *(atau ketuk **Settings -> Encrypted DNS on iOS -> Install Cloudflare 1.1.1.1 DoH Profile** di dalam BeyondCraft iOS)*.
2. Ketuk **Allow (Izinkan)** saat Safari mengunduh profil konfigurasi.
3. Buka **Settings -> Profile Downloaded** (atau **General -> VPN & Device Management**) -> pilih **BeyondCraft Cloudflare DoH (1.1.1.1)** -> ketuk **Install**.
4. Selesai! Pastikan status **DNS** di *VPN & Device Management* aktif pada **BeyondCraft Cloudflare DoH (1.1.1.1)** — seluruh situs yang diblokir DNS ISP akan langsung terbuka seperti BeyondCraft Desktop tanpa VPN.
