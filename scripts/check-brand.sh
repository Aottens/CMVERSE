#!/usr/bin/env bash
# BRD-01..03: the brand repo's copies (Aottens/colourmotion), the icon in the bundle and the README's lockup.
# Run it after `subprojects/app/scripts/bundle-app.sh`. With COLOURMOTION_DIR set to a checkout of the brand repo it
# also checks the copies equal its masters, byte for byte.
# Usage: scripts/check-brand.sh   (from anywhere in the repo; CI runs it in the app job)
set -uo pipefail
cd "$(git rev-parse --show-toplevel)"
B=subprojects/app/brand
APP=subprojects/app/.build/CMVERSE.app
fail=0
no() { echo "FAIL: $*"; fail=1; }

# BRD-01: the copies and where they came from.
for f in cmverse.icns lockup.svg lockup-dark.svg README.md; do
  [ -s "$B/$f" ] || no "BRD-01: $B/$f missing"
done
[ "$(head -c 4 "$B/cmverse.icns" 2>/dev/null)" = icns ] || no "BRD-01: $B/cmverse.icns is not an .icns"
grep -qF 'Aottens/colourmotion' "$B/README.md" 2>/dev/null || no "BRD-01: $B/README.md does not name the brand repo"
grep -qE '\b[0-9a-f]{7,40}\b' "$B/README.md" 2>/dev/null || no "BRD-01: $B/README.md names no brand repo commit"
for m in cmverse.icns lockup-cmverse.svg lockup-cmverse-paper.svg; do
  grep -qF "$m" "$B/README.md" 2>/dev/null || no "BRD-01: $B/README.md does not say where $m went"
done
if [ -n "${COLOURMOTION_DIR:-}" ]; then
  M="$COLOURMOTION_DIR/masters"
  for pair in cmverse.icns:cmverse.icns lockup.svg:lockup-cmverse.svg lockup-dark.svg:lockup-cmverse-paper.svg; do
    cmp -s "$B/${pair%%:*}" "$M/${pair#*:}" || no "BRD-01: $B/${pair%%:*} is not the master ${pair#*:}"
  done
fi

# BRD-02: the bundle carries the icon and its Info.plist names it.
if [ -d "$APP" ]; then
  cmp -s "$APP/Contents/Resources/AppIcon.icns" "$B/cmverse.icns" \
    || no "BRD-02: $APP/Contents/Resources/AppIcon.icns is missing or not $B/cmverse.icns"
  [ "$(/usr/libexec/PlistBuddy -c 'Print :CFBundleIconFile' "$APP/Contents/Info.plist" 2>/dev/null)" = AppIcon ] \
    || no "BRD-02: $APP/Contents/Info.plist does not set CFBundleIconFile AppIcon"
else
  no "BRD-02: no $APP; run subprojects/app/scripts/bundle-app.sh first"
fi

# BRD-03: the README opens with the lockup, dark and light.
head -8 README.md | grep -qF '<picture>' || no "BRD-03: README.md does not open with a <picture>"
head -8 README.md | grep -qE 'media="\(prefers-color-scheme: dark\)" srcset="subprojects/app/brand/lockup-dark\.svg"' \
  || no "BRD-03: README.md has no dark lockup source"
head -8 README.md | grep -qE '<img src="subprojects/app/brand/lockup\.svg" alt="CMVERSE by Colourmotion"' \
  || no "BRD-03: README.md has no lockup image"

# BRD-02's stop: without the icon the bundle script refuses, in plain words, before it builds anything.
# Last, so the bundle checked above is still the one it built.
if [ -s "$B/cmverse.icns" ]; then
  T="$(mktemp -d)"
  mv "$B/cmverse.icns" "$T/"
  trap 'mv "$T/cmverse.icns" "$B/" && rmdir "$T"' EXIT
  out="$(subprojects/app/scripts/bundle-app.sh debug 2>&1)" && no "BRD-02: bundle-app.sh built without the icon"
  echo "$out" | grep -qF 'brand/cmverse.icns' || no "BRD-02: bundle-app.sh does not name the missing brand/cmverse.icns"
fi

[ $fail = 0 ] && echo "check-brand: ok"
exit $fail
