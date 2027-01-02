#!/usr/bin/env bash
# A test copy for the owner's own Mac (specs/modules/operator-run.md, OPR-21): one DMG with "CMVERSE Test.app", which has the engine, the output
# and the prepared service inside, beside a CMVERSE that is installed there. Not a release: no notarisation, and only for this Mac's kind of chip.
# Usage: scripts/test-copy.sh     builds it from the commit that is checked out and says where it is
set -euo pipefail
cd "$(dirname "$0")/.."
ROOT="$PWD"
[ $# -eq 0 ] || { sed -n '4p' "$0" | sed 's/^# //'; exit 1; }
[ -z "$(git status --porcelain -- subprojects .claude/skills/operator/service.json)" ] \
  || { echo "There are changes that are not committed: a test copy is named after its commit."; exit 1; }
COMMIT="$(git rev-parse --short HEAD)"
ID=nl.colourmotion.verse.test
DMG="$ROOT/subprojects/app/.build/CMVERSE-Test-$COMMIT.dmg"
export CARGO_INCREMENTAL=0
# Side by side: they share nothing.
(cd subprojects/output && cargo build --release -p cmverse-output --bin cmverse-output) & OUTPUT=$!
subprojects/app/scripts/bundle-app.sh release
wait "$OUTPUT"

W="$(mktemp -d)"
trap 'rm -rf "$W"' EXIT
mkdir "$W/dmg"
A="$W/dmg/CMVERSE Test.app"
ditto subprojects/app/.build/CMVERSE.app "$A"
B="$A/Contents/MacOS"
mv "$B/CMVERSE" "$B/CMVERSE-Test"
cp subprojects/output/target/release/cmverse-output "$B/"
cp .claude/skills/operator/service.json "$A/Contents/Resources/"
cc -Wall -Wextra -Werror -O2 -mmacosx-version-min=14.0 -DCOMMIT="\"$COMMIT\"" subprojects/app/scripts/test-copy.c -o "$B/CMVERSE"
P="$A/Contents/Info.plist"
plist() { /usr/libexec/PlistBuddy -c "$1" "$P"; }
plist "Set :CFBundleIdentifier $ID"
plist "Set :CFBundleName CMVERSE Test"
plist "Set :CFBundleDisplayName CMVERSE Test"
plist "Set :CFBundleVersion $COMMIT"
for p in cmverse-daemon cmverse-output CMVERSE-Test; do codesign --force --sign - "$B/$p" 2>/dev/null; done
codesign --force --sign - "$A" 2>/dev/null
codesign --verify --deep --strict "$A"
ln -s /Applications "$W/dmg/Applications"
rm -f "$DMG"
hdiutil create -quiet -volname "CMVERSE Test $COMMIT" -srcfolder "$W/dmg" -format UDZO "$DMG"
echo "Built $DMG ($(lipo -archs "$B/CMVERSE-Test"), $(du -h "$DMG" | cut -f1 | tr -d ' '))"
