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
LOG="${TMPDIR:-/tmp}/cmverse-try-output.log"
case "${1:-}" in
  ""|window|stop) ;;
  *) sed -n '3,5p' scripts/try.sh | sed 's/^# \{0,1\}//'; exit 1 ;;
esac
# Only programs that run from this checkout's own path: never another program of the same name.
stop() {
  pkill -f "^$OUT" 2>/dev/null || true
  "$APP_TRY" stop >/dev/null
}
stop
if [ "${1:-}" = stop ]; then echo "Stopped the app, the engine and the output of $ROOT"; exit 0; fi
if lsof -nP -iTCP:$PORT -sTCP:LISTEN >/dev/null 2>&1; then
  echo "Port $PORT is used by a program that is not from this try. Close it first, or the try cannot start."
  exit 1
fi
(cd subprojects/output && cargo build --release -p cmverse-output)
EXTRA=()
[ "${1:-}" = window ] && EXTRA=(--window)
nohup "$OUT" live --port $PORT ${EXTRA[@]+"${EXTRA[@]}"} >"$LOG" 2>&1 &
PID=$!
sleep 1
if ! kill -0 "$PID" 2>/dev/null; then
  cat "$LOG"
  stop
  [ "${1:-}" = window ] || echo "To see it on this display, in a window: scripts/try.sh window"
  exit 1
fi
"$APP_TRY" --port $PORT
echo "The output runs as process $PID; its words are in $LOG."
echo "Stop all three: scripts/try.sh stop"
