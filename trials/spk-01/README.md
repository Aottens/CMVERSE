# Trial SPK-01: do two displays of one Mac show a Go in the same refresh?

**A trial, not the output.** It answers what PRJ-08 may promise for edge blending on several outputs. It uses the output
(`subprojects/output/cmverse-output`) as a library: its windows, its feeds, its pace and the times the displays say they
showed each picture. It adds nothing to the output, no CI job builds it, its code may panic, and it goes after VSA-05. The
answer is in `docs/research/display-sync.md`, the run in `tests/hardware/runs/2026-12-22-SPK-01.md`.

| File | What |
| --- | --- |
| `src/main.rs` | `run`: a window on every display, one Go to all of them every 1.5 s (and a few ms more each time, so it lands everywhere in a refresh), rows to a CSV |
| `src/judge.rs` | Each display's own rate, how far its refreshes lie from the first display's and how that moves, how far apart one Go reached them; `cargo test` tries it on made-up displays |

```bash
cargo build --release
B=target/release/spk-01
$B run secs=600 csv=each.csv                # one feed per display, each on its own display's pace (as VSA-05 will be)
$B run secs=600 feeds=one csv=one.csv       # one thread feeds both, on the first display's pace (one wide picture)
$B judge each.csv "Mac" "HP"                # the numbers again, from the rows
```

The Mac's own display gets a small window at the right (it is the owner's) and every other display is covered whole;
`cover=all,all` covers all. A camera can read the number of the Go on each display. The CSV says which display was a window, and the judge takes one
refresh off for it before it compares one Go on two displays. **That is wrong:** in the run of 2026-12-22 a window cost anything
from nothing to about two refreshes, changing during a run. Compare one Go only between displays that are both full screen.
