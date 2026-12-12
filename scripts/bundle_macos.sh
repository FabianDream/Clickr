#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT_DIR"

VERSION="$(grep -m1 '^version' Cargo.toml | sed -E 's/version\s*=\s*"([^"]+)"/\1/')"
APP_DIR="Clickr.app"
ZIP_NAME="Clickr.macos.zip"
DMG_NAME="Clickr.macos.dmg"

rm -rf "$APP_DIR" "$ZIP_NAME" "$DMG_NAME"

if [[ "${1:-}" == "--universal" ]]; then
  echo "Building universal macOS binary (aarch64 + x86_64)..."
  cargo build --release --target aarch64-apple-darwin
  cargo build --release --target x86_64-apple-darwin
  mkdir -p "$APP_DIR/Contents/MacOS"
  lipo -create \
    "target/aarch64-apple-darwin/release/clickr" \
    "target/x86_64-apple-darwin/release/clickr" \
    -output "$APP_DIR/Contents/MacOS/Clickr"
else
  echo "Building host macOS binary..."
  cargo build --release
  mkdir -p "$APP_DIR/Contents/MacOS"
  cp "target/release/clickr" "$APP_DIR/Contents/MacOS/Clickr"
fi

chmod +x "$APP_DIR/Contents/MacOS/Clickr"
mkdir -p "$APP_DIR/Contents/Resources"

if [[ -f "target/Clickr.icns" ]]; then
  cp "target/Clickr.icns" "$APP_DIR/Contents/Resources/Clickr.icns"
else
  echo "Warning: target/Clickr.icns not found"
fi

cat > "$APP_DIR/Contents/Info.plist" <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleDevelopmentRegion</key>
  <string>en</string>
  <key>CFBundleDisplayName</key>
  <string>Clickr</string>
  <key>CFBundleExecutable</key>
  <string>Clickr</string>
  <key>CFBundleIconFile</key>
  <string>Clickr</string>
  <key>CFBundleIdentifier</key>
  <string>com.fabiandream.clickr</string>
  <key>CFBundleInfoDictionaryVersion</key>
  <string>6.0</string>
  <key>CFBundleName</key>
  <string>Clickr</string>
  <key>CFBundlePackageType</key>
  <string>APPL</string>
  <key>CFBundleShortVersionString</key>
  <string>${VERSION}</string>
  <key>CFBundleVersion</key>
  <string>${VERSION}</string>
  <key>LSMinimumSystemVersion</key>
  <string>11.0</string>
  <key>NSHighResolutionCapable</key>
  <true/>
  <key>NSPrincipalClass</key>
  <string>NSApplication</string>
</dict>
</plist>
EOF

SIGN_IDENTITY="${MACOS_SIGN_IDENTITY:--}"
if [[ "$SIGN_IDENTITY" == "-" ]]; then
  echo "Ad-hoc signing ${APP_DIR} (macOS permissions will need re-granting after each update)..."
else
  echo "Signing ${APP_DIR} with identity: ${SIGN_IDENTITY}"
fi
codesign --force --deep --sign "$SIGN_IDENTITY" --identifier com.fabiandream.clickr "$APP_DIR"
codesign -dv "$APP_DIR" 2>&1 | grep -E 'Identifier|Signature|Authority' || true

echo "Packaging ${ZIP_NAME}..."
ditto -c -k --sequesterRsrc --keepParent "$APP_DIR" "$ZIP_NAME"

echo "Packaging ${DMG_NAME}..."
DMG_STAGE="$(mktemp -d)"
cp -R "$APP_DIR" "$DMG_STAGE/"
ln -s /Applications "$DMG_STAGE/Applications"
hdiutil create -volname "Clickr" -srcfolder "$DMG_STAGE" -ov -format UDZO "$DMG_NAME"
rm -rf "$DMG_STAGE"

echo "Done: ${APP_DIR}, ${ZIP_NAME}, ${DMG_NAME}"
