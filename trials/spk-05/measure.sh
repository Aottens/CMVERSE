#!/usr/bin/env bash
# SPK-05's numbers for one program on this Mac: start, memory, processor use. Opens its window for half a minute.
# Usage: measure.sh <label> <seconds to wait before measuring> <program> [arguments]
# Counts the program and every WebKit process that came up with it (macOS starts those apart from the program).
set -euo pipefail
label=$1; settle=$2; shift 2
tmp=$(mktemp -d); trap 'kill ${pid:-} 2>/dev/null || true; rm -rf "$tmp"' EXIT

# Prints the milliseconds until the program <pid> has an ordinary window on the screen.
cat >"$tmp/up.swift" <<'SWIFT'
import CoreGraphics
import Foundation
let pid = Int(CommandLine.arguments[1]) ?? 0, began = Double(CommandLine.arguments[2]) ?? 0
for _ in 0..<5000 {
    let list = CGWindowListCopyWindowInfo([.optionOnScreenOnly], kCGNullWindowID) as? [[String: Any]] ?? []
    if list.contains(where: { $0["kCGWindowOwnerPID"] as? Int == pid && $0["kCGWindowLayer"] as? Int == 0 }) {
        print(Int(Date().timeIntervalSince1970 * 1000 - began)); exit(0)
    }
    usleep(2000)
}
print("no window")
SWIFT
swiftc -O "$tmp/up.swift" -o "$tmp/up"
now() { python3 -c 'import time; print(int(time.time() * 1000))'; }
webkit() { pgrep -f 'com.apple.WebKit.(WebContent|GPU|Networking)' | sort || true; }
seconds() { ps -o time= -p "$1" | awk -F'[:]' '{s=0; for (i=1;i<=NF;i++) s=s*60+$i; print s}'; }
total() { for p in $pids; do seconds "$p"; done | awk '{s+=$1} END {print s}'; }

webkit >"$tmp/before"
began=$(now)
"$@" >/dev/null 2>&1 & pid=$!
up=$("$tmp/up" "$pid" "$began")
sleep "$settle"
kill -0 "$pid"
pids="$pid $(webkit | comm -13 "$tmp/before" - | tr '\n' ' ')"
from=$(total); sleep 20; to=$(total)
mem=$(for p in $pids; do footprint -p "$p" 2>/dev/null | sed -nE 's/.*Footprint: ([0-9.]+) ([KMG]B).*/\1 \2/p'; done |
  awk '{s += $2=="GB" ? $1*1024 : $2=="KB" ? $1/1024 : $1} END {printf "%.0f", s}')
echo "$label: window after $up ms, memory $mem MB in $(wc -w <<<"$pids" | tr -d ' ') processes, cpu $(awk -v a="$from" -v b="$to" 'BEGIN {printf "%.1f", (b-a)/20*100}') % of one core (load $(uptime | sed 's/.*averages*: //'))"
