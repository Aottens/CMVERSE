#!/usr/bin/env bash
# Try the app with the engine's example service. Stops an earlier try of THIS bundle only.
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
cp ../engine/cmverse-daemon/tests/service.json "$FILE"
# A folder of its own, empty at every try: the real one is where CMVERSE goes on after a power cut (ENG-08).
DATA="${TMPDIR:-/tmp}/cmverse-try"
rm -rf "$DATA"
open -n "$APP" --args --file "$FILE" --data "$DATA" "$@"
echo "Open: $APP with the example service $FILE; the engine goes on running when the app is closed."
echo "Stop: scripts/try.sh stop"
