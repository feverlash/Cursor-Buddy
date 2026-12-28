#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$0")"

TARGET="${1:-}"
APP_NAME="CursorBuddy"
BUNDLE="${APP_NAME}.app"
CONTENTS="${BUNDLE}/Contents"
MACOS_DIR="${CONTENTS}/MacOS"
RES_DIR="${CONTENTS}/Resources"

if [[ -n "$TARGET" ]]; then
  echo "Building buddy-pet-rs for ${TARGET}..."
  cargo build --release --target "$TARGET"
  BIN="target/${TARGET}/release/buddy-pet-rs"
else
  echo "Building buddy-pet-rs (host macOS arch)..."
  cargo build --release
  BIN="target/release/buddy-pet-rs"
fi

rm -rf "$BUNDLE" "$PWD/.icon_tmp"
mkdir -p "$MACOS_DIR" "$RES_DIR" "$PWD/.icon_tmp/AppIcon.iconset"

cp "$BIN" "${MACOS_DIR}/buddy-pet-rs"
chmod +x "${MACOS_DIR}/buddy-pet-rs"

# Generate multi-res AppIcon.icns straight from pure-Rust vector math (no committed image assets).
BASE_PNG="$PWD/.icon_tmp/icon_1024.png"
if [[ -n "$TARGET" && "$TARGET" != "$(rustc -vV | awk '/host:/ {print $2}')" ]]; then
  cargo build --release
  ./target/release/buddy-pet-rs --export-icon "$BASE_PNG"
else
  "$BIN" --export-icon "$BASE_PNG"
fi

for sz in 16 32 128 256 512; do
  sips -z "$sz" "$sz" "$BASE_PNG" --out "$PWD/.icon_tmp/AppIcon.iconset/icon_${sz}x${sz}.png" >/dev/null
  sz2=$((sz * 2))
  sips -z "$sz2" "$sz2" "$BASE_PNG" --out "$PWD/.icon_tmp/AppIcon.iconset/icon_${sz}x${sz}@2x.png" >/dev/null
done
iconutil -c icns "$PWD/.icon_tmp/AppIcon.iconset" -o "${RES_DIR}/AppIcon.icns"
rm -rf "$PWD/.icon_tmp"

cat > "${CONTENTS}/Info.plist" << 'EOF'
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleName</key><string>Cursor Buddy</string>
  <key>CFBundleDisplayName</key><string>Cursor Buddy</string>
  <key>CFBundleIdentifier</key><string>com.cursorbuddy.rs</string>
  <key>CFBundleVersion</key><string>1.0.0</string>
  <key>CFBundleShortVersionString</key><string>1.0.0</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleExecutable</key><string>buddy-pet-rs</string>
  <key>CFBundleIconFile</key><string>AppIcon</string>
  <key>LSMinimumSystemVersion</key><string>11.0</string>
  <key>LSUIElement</key><true/>
  <key>NSHighResolutionCapable</key><true/>
</dict>
</plist>
EOF

# Ad-hoc sign so Apple Silicon lets the local bundle launch smoothly.
if command -v codesign >/dev/null 2>&1; then
  codesign --force --deep --sign - "$BUNDLE"
fi

echo "Done! Created ${PWD}/${BUNDLE}"
