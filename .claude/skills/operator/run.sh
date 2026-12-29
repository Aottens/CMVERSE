#!/usr/bin/env bash
# The safe set-up of an operator run (specs/modules/operator-run.md, OPR-09..12): an engine, an output without any window and
# a copy of the app, all of this run only.
# Usage: run.sh start <new folder>   builds, starts the three, says what they are
#        run.sh stop <that folder>   stops exactly those, takes the app copy away, checks what is left
# The folder stays after `stop`, for judging the goal and the run file; remove it by hand after that.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/../../.." && pwd)"
ID=nl.colourmotion.verse
A="$HOME/Applications/CMVERSE-OP.app" # not in a temporary folder: computer use does not find an app there
usage() { sed -n '4,6p' "$0" | sed 's/^# \{0,1\}//'; exit 1; }
[ $# -eq 2 ] || usage
R="$2"
case "$R" in *[!A-Za-z0-9/_.-]*|*..*) echo "Give a folder with plain letters: it is matched to find the run's programs."; exit 1 ;; esac
case "$R" in /tmp/?*|/private/tmp/?*) ;; *) echo "Give a folder under /tmp."; exit 1 ;; esac

# The pids of this run: programs that were started from its folder or from its app copy, no other of the same name.
pids() { pgrep -f "^($R/bin/|$A/Contents/MacOS/)" || true; }
# What must be the same after the run: the settings and the files of a CMVERSE that is used on this Mac.
owner() {
  { defaults export "$ID" - 2>/dev/null || true
    find "$HOME/Library/Application Support/CMVERSE" "$HOME/Documents/CMVERSE" "$HOME/Library/Logs/CMVERSE" -type f -exec stat -f '%N %m %z' {} + 2>/dev/null | sort || true
  } | shasum | cut -d' ' -f1
}
listens() { lsof -nP -iTCP:"$1" -sTCP:LISTEN >/dev/null 2>&1; }

start() {
  [ ! -e "$R" ] || { echo "$R is there already: a run gets a new folder."; exit 1; }
  [ ! -e "$A" ] || { echo "$A is there already: stop the run it belongs to first."; exit 1; }
  # 7330 is the port of the owner's own CMVERSE: a run does not go beside it.
  if listens 7330; then echo "Something listens on port 7330: CMVERSE itself, or the dashboard. Close it first."; exit 1; fi
  # The build below replaces the app of this checkout: not under a try that runs from it.
  if pgrep -f "^$ROOT/subprojects/" >/dev/null; then echo "CMVERSE runs from this checkout. Stop it first: scripts/try.sh stop"; exit 1; fi
  PORT=
  for p in 7470 7471 7472 7473 7474 7475; do listens $p || { PORT=$p; break; }; done
  [ -n "$PORT" ] || { echo "No free port from 7470 to 7475."; exit 1; }
  export CARGO_INCREMENTAL=0
  "$ROOT/subprojects/app/scripts/bundle-app.sh" release
  (cd "$ROOT/subprojects/output" && cargo build --release -p cmverse-output --bin cmverse-output)

  mkdir -p "$R/bin" "$R/home" "$R/desk"
  echo "$PORT" > "$R/port"
  owner > "$R/owner.before"
  cp "$ROOT/subprojects/engine/target/release/cmverse-daemon" "$ROOT/subprojects/output/target/release/cmverse-output" "$R/bin/"
  cp "$ROOT/.claude/skills/operator/service.json" "$R/service.json"
  # Without the engine inside, the copy can start none on the user's own library, whatever way it is opened.
  mkdir -p "$HOME/Applications"
  ditto "$ROOT/subprojects/app/.build/CMVERSE.app" "$A"
  rm "$A/Contents/MacOS/cmverse-daemon"
  # And with its port inside: without one it would look on 7330, where the owner's own engine can be by then.
  mv "$A/Contents/MacOS/CMVERSE" "$A/Contents/MacOS/CMVERSE-OP"
  printf '#!/bin/bash\nexec "$(dirname "$0")/CMVERSE-OP" --port %s\n' "$PORT" > "$A/Contents/MacOS/CMVERSE"
  chmod +x "$A/Contents/MacOS/CMVERSE"
  /usr/libexec/PlistBuddy -c "Set :CFBundleIdentifier $ID.op" "$A/Contents/Info.plist"
  codesign --force --sign - "$A/Contents/MacOS/CMVERSE-OP" 2>/dev/null
  codesign --force --sign - "$A" 2>/dev/null
  codesign -v "$A"

  # --memory: the output draws to files and never opens a window. --window is not enough: an output that is given a
  # display on the Screens page goes full screen all the same (display.rs, `resolve`).
  HOME="$R/home" nohup "$R/bin/cmverse-daemon" --port "$PORT" --file "$R/service.json" --data "$R/data" \
    --output "$R/bin/cmverse-output" --output-arg --memory --output-arg "$R/room.ppm" > "$R/engine.log" 2>&1 < /dev/null &
  for _ in $(seq 100); do grep -q "listening on" "$R/engine.log" && break; sleep 0.1; done
  grep -q "listening on" "$R/engine.log" || { echo "The engine did not start:"; cat "$R/engine.log"; exit 1; }
  open -g -n "$A"
  # What was live, each second it changed, to judge the goal by (OPR-13). It ends by itself with the run's programs.
  ( last=
    while [ -n "$(pids)" ]; do
      now="$(/usr/bin/python3 -c 'import json, sys; print(json.dumps((json.load(open(sys.argv[1]))["air"] or {}).get("live")))' "$R/data/live.json" 2>/dev/null || true)"
      if [ -n "$now" ] && [ "$now" != "$last" ]; then echo "$(date +%H:%M:%S) $now" >> "$R/live.log"; last="$now"; fi
      sleep 1
    done ) > /dev/null 2>&1 < /dev/null &
  sleep 3
  echo "Commit $(git -C "$ROOT" rev-parse --short HEAD), port $PORT, app $ID.op in $A. The run's programs:"
  pids | while read -r p; do ps -o pid=,command= -p "$p" | cut -c1-150; done
}

stop() {
  [ -f "$R/port" ] || { echo "$R is not the folder of a run."; exit 1; }
  # All at once and until none is left: the engine and the output start each other again (ENG-06, ENG-07).
  for _ in 1 2 3 4 5 6 7 8; do
    P="$(pids)"
    [ -n "$P" ] && kill $P 2>/dev/null
    sleep 0.5
  done || true
  sleep 3
  BAD=0
  [ -z "$(pids)" ] || { echo "Still running:"; pids; BAD=1; }
  if listens "$(cat "$R/port")"; then echo "Port $(cat "$R/port") is still in use."; BAD=1; fi
  [ "$BAD" = 0 ] || exit 1
  if [ -e "$A" ]; then
    /System/Library/Frameworks/CoreServices.framework/Frameworks/LaunchServices.framework/Support/lsregister -u "$A" || true
    rm -rf "$A"
  fi
  defaults delete "$ID.op" 2>/dev/null || true
  rm -f "$HOME/Library/Preferences/$ID.op.plist"
  rm -rf "$HOME/Library/Saved Application State/$ID.op.savedState"
  if [ "$(owner)" = "$(cat "$R/owner.before")" ]; then echo "The settings and files of CMVERSE itself are as before the run."
  else echo "The settings or files of CMVERSE itself changed during the run: look why."; BAD=1; fi
  echo "No program, app copy or setting of the run is left; its folder is: $R"
  exit "$BAD"
}

case "$1" in start) start ;; stop) stop ;; *) usage ;; esac
