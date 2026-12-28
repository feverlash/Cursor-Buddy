# Cursor-Buddy

Pure-Rust, zero-asset desktop pet targeting Windows and macOS (inspired by CursorBuddy by `@benzl_ee`).

## Highlights
- **Zero asset files**: no `.png`, `.svg`, `.ico`, `.ttf`, `.wav`, or webview assets - all 38 characters, animations, stroke text, synthesized voices (22,050 Hz PCM), and app icon are computed mathematically at runtime using `tiny-skia`.
- **Standalone & lightweight**: single ~4.5 MB release executable on Windows (~17 MB RAM).
- **Safer by design**:
  - No network/internet access
  - No keyboard hooks (`WM_INPUT` raw mouse only on Windows; `CGEventSourceButtonState` mouse buttons on macOS)
  - No clipboard, screen capture, or microphone access
  - Does not overwrite global OS system cursors (`SetSystemCursor`)
  - Optional start-at-login entry only when toggled on by the user

## Features
- 38 characters with real-time 2D/3D-projected vector animations (and 2D metaball SDF renderer for the two cats)
- Full animation state machine: idle/walk/run (calm walk for 3s, then accelerates into run animation), sit/lie/sleep (`Zzz`), stretch on wake, left/right/middle click paw reactions, double-click combo jump (`WolfArt`/`BuddyArt`), scroll-wheel roll, gentle wiggle purr + nuzzle, hard shake dizzy, drag-push (`Play`), loading cursor mimic, volume-change meow/shout bubble (Windows), and `Show all tricks`
- Synthesized character voices (`rodio`)
- Native Settings window (`winit` + `softbuffer` + `tiny-skia`) with character picker, rotation schedule (`Off`, `Minutes`, `Hours`, `Each PC start`), size (`Small`, `Medium`, `Large`), and toggles
- System tray / menu bar icon with quick menu

## Build

### Windows
```powershell
cargo test --lib
cargo build --release
```
Output: `target/release/buddy-pet-rs.exe` (icon embedded automatically via `build.rs` + `rc.exe`).

### macOS
See [MACOS.md](MACOS.md) for local build instructions (`./bundle-mac.sh`) or run the GitHub Actions workflow **Build macOS (.app)** (`.github/workflows/build-macos.yml`) to download `CursorBuddy-macos-arm64.zip` / `CursorBuddy-macos-x86_64.zip`.

## Credits
Original character designs & fan-made CursorBuddy concept by `@benzl_ee` (GMMTV characters). For personal use.
