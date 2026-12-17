#!/usr/bin/env bash
# Builds the trial window (SPK-05), makes "CMVERSE window trial.app" in dist/ and opens it.
set -euo pipefail
cd "$(dirname "$0")"
cargo build --release
app="dist/CMVERSE window trial.app"
rm -rf "$app"; mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
cp target/release/cmverse-window-trial "$app/Contents/MacOS/"
cp icons/icon.icns "$app/Contents/Resources/"
cat >"$app/Contents/Info.plist" <<'PLIST'
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
<key>CFBundleExecutable</key><string>cmverse-window-trial</string>
<key>CFBundleIdentifier</key><string>com.colourmotion.cmverse.window-trial</string>
<key>CFBundleName</key><string>CMVERSE window trial</string>
<key>CFBundleIconFile</key><string>icon</string>
<key>CFBundlePackageType</key><string>APPL</string>
<key>CFBundleShortVersionString</key><string>0</string>
<key>LSMinimumSystemVersion</key><string>14.0</string>
<key>NSHighResolutionCapable</key><true/>
</dict></plist>
PLIST
codesign --force --sign - "$app"
open "$app"
