#!/usr/bin/env bash
# The owner's run (tests/hardware/displays.md): a picture with a video on the second display.
# Usage: scripts/try.sh [minutes]   10 by itself; stops by itself
#        scripts/try.sh stop        stops it at once
#        scripts/try.sh displays    names the displays
# More words go to the program, e.g.: scripts/try.sh 2 --display 1
set -euo pipefail
cd "$(dirname "$0")/.."
OUTPUT="$PWD/target/release/cmverse-output"
# Only the program of this folder, never another of the same name.
if [ "${1:-}" = stop ]; then
  pkill -f "^$OUTPUT" && echo "Stopped." || echo "Nothing was running."
  exit 0
fi
cargo build --release --quiet --package cmverse-output
if [ "${1:-}" = displays ]; then exec "$OUTPUT" displays; fi
case "${1:-}" in
  '' | --*) MINUTES=10 ;;
  *[!0-9]*) sed -n '3,6p' "$0"; exit 1 ;;
  *) MINUTES=$1; shift ;;
esac

# Four seconds of a moving pattern with a counter, 60 pictures a second, made once.
CLIP="$PWD/target/clip-60.mp4"
if [ ! -f "$CLIP" ]; then
  command -v ffmpeg >/dev/null || { echo "ffmpeg is needed once, to make the video: brew install ffmpeg"; exit 1; }
  ffmpeg -loglevel error -y -f lavfi -i testsrc2=size=1920x1080:rate=60:duration=4 -vf scale=out_color_matrix=bt709:out_range=tv \
    -c:v libx264 -b:v 12M -pix_fmt yuv420p -colorspace bt709 -color_range tv "$CLIP.part.mp4"
  mv "$CLIP.part.mp4" "$CLIP"
fi
if pgrep -f "^$OUTPUT" >/dev/null; then echo "It is running already. Stop it with: scripts/try.sh stop"; exit 1; fi
REPORT="$PWD/target/run-$(date +%Y-%m-%d-%H%M).txt"
echo "To stop: press Control and C here, or type in another window: scripts/try.sh stop"
"$OUTPUT" numbers
# Three pictures are drawn at every refresh, as MED-06 asks: this display's and two in memory.
"$OUTPUT" show --screens 3 --video "$CLIP" --minutes "$MINUTES" --report "$REPORT" "$@"
