#!/usr/bin/env bash
# Try the app with a service of made-up songs. Stops an earlier try of THIS bundle only.
# Usage: scripts/try.sh [stop] [app arguments...]   (e.g. scripts/try.sh --port 7331)
set -euo pipefail
cd "$(dirname "$0")/.."
APP="$PWD/.build/CMVERSE.app"
# Only programs that run from this bundle's own path: never another program of the same name.
stop() {
  pkill -f "$APP/Contents/MacOS/CMVERSE" 2>/dev/null || true
  pkill -f "$APP/Contents/MacOS/cmverse-daemon" 2>/dev/null || true
}
stop
if [ "${1:-}" = stop ]; then echo "Stopped the app and the engine of $APP"; exit 0; fi
scripts/bundle-app.sh debug
# A program opened from Finder may not read ~/Documents without asking.
FILE="${TMPDIR:-/tmp}/cmverse-try.json"
cp scripts/try.json "$FILE"
# A folder of its own, empty at every try: the real one is where CMVERSE goes on after a power cut (ENG-08).
# CMVERSE_KEEP=1 keeps what the try before left, its routes too, to try a restart (OUT-10).
DATA="${TMPDIR:-/tmp}/cmverse-try"
[ -n "${CMVERSE_KEEP:-}" ] || rm -rf "$DATA"
# Routes of this computer for the try (OUT-01): CMVERSE_ROUTES=<a routes.json> scripts/try.sh
if [ -n "${CMVERSE_ROUTES:-}" ]; then mkdir -p "$DATA" && cp "$CMVERSE_ROUTES" "$DATA/routes.json"; fi
open -n "$APP" --args --file "$FILE" --data "$DATA" "$@"
echo "Open: $APP with the example service $FILE; the engine goes on running when the app is closed."
echo "Stop: scripts/try.sh stop"
