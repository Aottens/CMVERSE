#!/usr/bin/env bash
# Wrap the SwiftPM binary and the daemon into a minimal .app bundle. No Xcode needed. After CMDMX's `bundle-app.sh`,
# without UNIVERSAL, VIZ and media.
# Usage: scripts/bundle-app.sh [debug|release]   (default: release; the daemon is built the same way)
set -euo pipefail
cd "$(dirname "$0")/.."
if [ ! -s brand/cmverse.icns ]; then
  echo "The app icon brand/cmverse.icns is missing: copy it from the brand repo (brand/README.md). No bundle is built without its icon." >&2
  exit 1
fi
CONFIG="${1:-release}"
swift build -c "$CONFIG"
BIN="$(swift build -c "$CONFIG" --show-bin-path)/CMVERSE"
ENGINE=../engine
if [ "$CONFIG" = release ]; then
  (cd "$ENGINE" && cargo build --release -p cmverse-daemon)
  DAEMON="$ENGINE/target/release/cmverse-daemon"
else
  (cd "$ENGINE" && cargo build -p cmverse-daemon)
  DAEMON="$ENGINE/target/debug/cmverse-daemon"
fi
APP=".build/CMVERSE.app"
rm -rf "$APP"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"
cp "$BIN" "$APP/Contents/MacOS/CMVERSE"
cp brand/cmverse.icns "$APP/Contents/Resources/AppIcon.icns"
cp "$DAEMON" "$APP/Contents/MacOS/cmverse-daemon"
cat > "$APP/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
  <key>CFBundleName</key><string>CMVERSE</string>
  <key>CFBundleDisplayName</key><string>CMVERSE</string>
  <key>CFBundleIdentifier</key><string>nl.colourmotion.verse</string>
  <key>CFBundleExecutable</key><string>CMVERSE</string>
  <key>CFBundleIconFile</key><string>AppIcon</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleShortVersionString</key><string>0.0.0</string>
  <key>CFBundleVersion</key><string>dev</string>
  <key>LSMinimumSystemVersion</key><string>14.0</string>
  <key>NSAppTransportSecurity</key><dict><key>NSAllowsLocalNetworking</key><true/></dict>
  <key>NSHighResolutionCapable</key><true/>
  <key>NSPrincipalClass</key><string>NSApplication</string>
</dict></plist>
PLIST
# Ad-hoc signature so Gatekeeper lets it run locally.
codesign --force --sign - "$APP/Contents/MacOS/cmverse-daemon" >/dev/null 2>&1 || true
codesign --force --sign - "$APP" >/dev/null 2>&1 || true
echo "Built $APP"
