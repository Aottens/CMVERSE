#!/usr/bin/env bash
# How long Go and a jump take to reach the screen (ENG-03, ENG-04), with its own daemon and output.
# Usage: scripts/latency.sh [--window | --display N | --memory] [--pictures] [count]
#   without a choice: the second display, full screen; --window: a small window; --memory: no display at all,
#   measures up to the hand-over only. --pictures: with a long song whose slides the output draws small all the while,
#   for the app's cells (UI-08). count: how many commands, 200 when not given.
set -euo pipefail
cd "$(dirname "$0")/.."
ROOT="$PWD"
MODE=()
COUNT=200
KIND=display
PICTURES=
while [ $# -gt 0 ]; do
  case "$1" in
    --window) MODE=(--window); KIND=window ;;
    --display) [ $# -ge 2 ] || { sed -n '3,6p' scripts/latency.sh | sed 's/^# \{0,1\}//'; exit 1; }; MODE=(--display "$2"); shift ;;
    --memory) KIND=memory ;;
    --pictures) PICTURES=1 ;;
    ''|*[!0-9]*) sed -n '3,6p' scripts/latency.sh | sed 's/^# \{0,1\}//'; exit 1 ;;
    *) COUNT="$1" ;;
  esac
  shift
done
TMP="$(mktemp -d)"
PIDS=()
# Exactly the two programs started here, by their pid.
cleanup() {
  for p in ${PIDS[@]+"${PIDS[@]}"}; do kill "$p" 2>/dev/null || true; done
  rm -rf "$TMP"
}
trap cleanup EXIT
trap 'exit 130' INT TERM
[ "$KIND" = memory ] && MODE=(--memory "$TMP/picture.ppm")

(cd subprojects/engine && cargo build --release -p cmverse-daemon)
(cd subprojects/output && cargo build --release -p cmverse-output --bin cmverse-output --example latency)
DAEMON="$ROOT/subprojects/engine/target/release/cmverse-daemon"
OUT="$ROOT/subprojects/output/target/release/cmverse-output"
EXAMPLE="$ROOT/subprojects/output/target/release/examples/latency"

cp subprojects/app/scripts/try.json "$TMP/service.json"
if [ -n "$PICTURES" ]; then
  /usr/bin/python3 - "$TMP/service.json" <<'PY'
import json, sys
with open(sys.argv[1]) as f: all = json.load(f)
parts = [{"label": f"V{n}", "text": f"Verse {n} goes over the water\nand every window of {n} is gold\nthe harbour wakes in silence\nand {n} gulls know it first"} for n in range(1, 41)]
all["library"]["songs"]["long"] = {"id": "long", "title": "Forty Verses", "parts": parts, "arrangements": {}}
all["service"]["items"].append({"id": "long", "kind": "song", "song": "long"})
with open(sys.argv[1], "w") as f: json.dump(all, f)
PY
fi
"$DAEMON" --port 0 --data "$TMP/data" --file "$TMP/service.json" >"$TMP/daemon.out" 2>&1 &
PIDS+=($!)
PORT=""
for _ in $(seq 100); do
  PORT="$(sed -n 's/.*listening on 127.0.0.1:\([0-9]*\).*/\1/p' "$TMP/daemon.out" | head -n 1)"
  [ -n "$PORT" ] && break
  sleep 0.1
done
[ -n "$PORT" ] || { echo "The daemon did not start:"; cat "$TMP/daemon.out"; exit 1; }

"$OUT" live --port "$PORT" --rows "$TMP/rows.csv" ${MODE[@]+"${MODE[@]}"} >"$TMP/output.log" 2>&1 &
PIDS+=($!)
sleep 1
if ! kill -0 "${PIDS[1]}" 2>/dev/null; then
  cat "$TMP/output.log"
  echo "The output did not start. Other ways: scripts/latency.sh --window (a small window on this display), scripts/latency.sh --display N (a display by its number), scripts/latency.sh --memory (no display)."
  exit 1
fi
cat "$TMP/output.log"
[ "$KIND" = memory ] && echo "No display: this measures up to the hand-over of the picture only, not until it is shown."
uptime
STATUS=0
TELL=()
[ "$KIND" = memory ] && TELL=(memory)
[ -n "$PICTURES" ] && TELL+=(pictures)
"$EXAMPLE" "$PORT" "$TMP/rows.csv" "$COUNT" ${TELL[@]+"${TELL[@]}"} >"$TMP/result.txt" 2>&1 || STATUS=$?
cat "$TMP/result.txt"
exit "$STATUS"
