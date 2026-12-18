#!/bin/bash
# Builds a double-clickable Snake.app (macOS) with the icon from icon.png.
# Usage, from the project folder:   bash make_app.sh
set -euo pipefail
cd "$(dirname "$0")"

APP_NAME="Snake"
BUNDLE_ID="com.local.snake"
# Binary name = the package name in Cargo.toml
BIN_NAME="$(grep -m1 '^name' Cargo.toml | sed 's/.*"\(.*\)".*/\1/')"

if [ ! -f icon.png ]; then
  echo "icon.png not found next to Cargo.toml" >&2
  exit 1
fi

echo "==> Building the game (release mode)..."
cargo build --release

APP="$APP_NAME.app"
rm -rf "$APP"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"
cp "target/release/$BIN_NAME" "$APP/Contents/MacOS/$BIN_NAME"

echo "==> Making the icon..."
ICONSET="$(mktemp -d)/AppIcon.iconset"
mkdir -p "$ICONSET"
for size in 16 32 128 256 512; do
  double=$((size * 2))
  sips -z "$size" "$size" icon.png --out "$ICONSET/icon_${size}x${size}.png" >/dev/null
  sips -z "$double" "$double" icon.png --out "$ICONSET/icon_${size}x${size}@2x.png" >/dev/null
done
iconutil -c icns "$ICONSET" -o "$APP/Contents/Resources/AppIcon.icns"

cat > "$APP/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleName</key><string>${APP_NAME}</string>
  <key>CFBundleDisplayName</key><string>${APP_NAME}</string>
  <key>CFBundleIdentifier</key><string>${BUNDLE_ID}</string>
  <key>CFBundleExecutable</key><string>${BIN_NAME}</string>
  <key>CFBundleIconFile</key><string>AppIcon</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleVersion</key><string>1.0</string>
  <key>CFBundleShortVersionString</key><string>1.0</string>
  <key>NSHighResolutionCapable</key><true/>
  <key>LSMinimumSystemVersion</key><string>10.13</string>
</dict>
</plist>
PLIST

# Ad-hoc sign so macOS is happy launching it (harmless if it fails)
codesign --force --deep --sign - "$APP" >/dev/null 2>&1 || true

# Install a copy in ~/Applications so it shows up in Launchpad / Spotlight
mkdir -p "$HOME/Applications"
rm -rf "$HOME/Applications/$APP"
cp -R "$APP" "$HOME/Applications/$APP"

echo
echo "Done! Snake.app is in:"
echo "  - $(pwd)/$APP"
echo "  - $HOME/Applications/$APP"
echo "Double-click it, or drag it to your Dock or Desktop."
