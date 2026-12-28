# Menjalankan & Build `CursorBuddy.app` di macOS

> **Catatan jujur**: kode backend macOS di `src/platform/macos.rs` ditulis dari mesin Windows (tanpa SDK Apple), jadi **belum pernah dikompilasi/dites langsung di macOS**. Kalau ada 1-2 error kecil saat compile di Mac, kirim pesan error-nya dan langsung bisa dibereskan.

## Cara 1: Build langsung di Mac kamu (paling cepat)
1. Copy folder `buddy-pet-rs` ke Mac.
2. Pastikan Rust & Xcode Command Line Tools terpasang:
   ```bash
   xcode-select --install
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   ```
3. Build dan bungkus jadi `CursorBuddy.app` (icon `.icns` otomatis dibuat dari `src/icon.rs`):
   ```bash
   cd buddy-pet-rs
   chmod +x bundle-mac.sh
   ./bundle-mac.sh
   ```
4. Buka aplikasi:
   ```bash
   open CursorBuddy.app
   ```
   (Atau drag `CursorBuddy.app` ke folder `Applications`.)

## Cara 2: Build lewat GitHub Actions (tanpa compile lokal)
1. Push folder `buddy-pet-rs` ke repo GitHub kamu.
2. Buka tab **Actions** -> **Build macOS (.app)** -> **Run workflow**.
3. Download artifact `CursorBuddy-macos-arm64.zip` (Apple Silicon M1/M2/M3/M4) atau `CursorBuddy-macos-x86_64.zip` (Intel).
4. Setelah unzip, jika macOS Gatekeeper memblokir app ad-hoc signed, klik kanan -> **Open**, atau jalankan:
   ```bash
   xattr -dr com.apple.quarantine CursorBuddy.app
   ```

## Fitur & batasan macOS saat ini
- **Aktif**: seluruh 38 karakter vektor + animasi + suara sintesis, jendela Settings native (`winit`+`softbuffer`+`tiny-skia`), menu bar icon (`NSStatusItem` + `LSUIElement=true`), `NSWindow` transparan `ignoresMouseEvents` always-on-top, multi-monitor `CGGetDisplaysWithPoint`, polling klik kiri/kanan/tengah (`CGEventSourceButtonState`), `Start at login` via `~/Library/LaunchAgents/com.cursorbuddy.rs.plist`.
- **Izin macOS**: jika klik global tidak terbaca, aktifkan **Cursor Buddy** di *System Settings -> Privacy & Security -> Accessibility / Input Monitoring*.
- **Belum diport di macOS** (khusus Windows saat ini): deteksi scroll wheel global (`Roll`), deteksi kursor loading sistem (`Loading`), deteksi fullscreen app, dan volume watcher (`Meow` saat volume berubah).
