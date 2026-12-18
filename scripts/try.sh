#!/usr/bin/env bash
# Try CMVERSE as a whole: the app, the engine and the output together, on the made-up service.
# Usage: scripts/try.sh          the picture full screen on the second display
#        scripts/try.sh window   the picture in a small window on this display, for trying only
#        scripts/try.sh stop     stop the three
set -euo pipefail
cd "$(dirname "$0")/.."
ROOT="$PWD"
PORT=7461
OUT="$ROOT/subprojects/output/target/release/cmverse-output"
APP_TRY="$ROOT/subprojects/app/scripts/try.sh"
case "${1:-}" in
  ""|window|stop) ;;
  *) sed -n '3,5p' scripts/try.sh | sed 's/^# \{0,1\}//'; exit 1 ;;
esac
# Only programs that run from this checkout's own path: never another program of the same name.
# The engine first: it starts an output that stops again at once (ENG-07), and that output outlives it.
stop() {
  "$APP_TRY" stop >/dev/null
  for _ in 1 2 3 4 5 6 7 8 9 10; do
    pkill -f "^$OUT" 2>/dev/null || break
    sleep 0.2
  done
}
stop
if [ "${1:-}" = stop ]; then echo "Stopped the app, the engine and the output of $ROOT"; exit 0; fi
if lsof -nP -iTCP:$PORT -sTCP:LISTEN >/dev/null 2>&1; then
  echo "Port $PORT is used by a program that is not from this try. Close it first, or the try cannot start."
  exit 1
fi
(cd subprojects/output && cargo build --release -p cmverse-output)
# The daemon starts the output, and again when it stops (ENG-07); the app hands it these words.
EXTRA=()
[ "${1:-}" = window ] && EXTRA=(--output-arg --window)
"$APP_TRY" --port $PORT --output "$OUT" ${EXTRA[@]+"${EXTRA[@]}"}
echo "The output is started by the engine; its words are in ${TMPDIR:-/tmp}/cmverse-try/output.log."
echo "Stop all three: scripts/try.sh stop"
