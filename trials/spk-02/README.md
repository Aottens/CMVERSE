# Trial SPK-02: the output in Rust with wgpu

**A trial, not the output.** It answers whether Rust and wgpu can draw text over a looping video on a Mac (ADR-004). It is
no part of the engine or the output, no CI job builds it, its code may panic, and it goes when VSA-02 has taken over what
it needs. The answer is in `docs/research/rust-output.md`, the numbers in `tests/manual/runs/2026-12-17-SPK-02.md`.

| File | What |
| --- | --- |
| `src/text.rs` | Parley breaks and places the lines, vello_cpu draws them with outline and shadow |
| `src/video.rs` | AVFoundation decodes the clip over and over; each picture becomes a wgpu texture without a copy |
| `src/show.rs` | Draws both in a window, changes the slide on command, times every refresh |
| `control.swift` | The same window in bare Swift and Metal, to tell macOS's own slips from the trial's |
| `src/report.rs` | Judges the loop from frame numbers read out of the drawn pixels; `cargo test` tries it on faults |

Run on a Mac; a small window appears in the corner, in front, without taking the keyboard:

```bash
cargo build --release
B=target/release/spk-02
$B text .                                  # pictures and measured edges of the text
$B gen 1920 1080 120 | ffmpeg -f rawvideo -pix_fmt rgba -s 1920x1080 -r 30 -i - \
  -vf scale=out_color_matrix=bt709:out_range=tv -c:v libx264 -b:v 12M -pix_fmt yuv420p clip.mp4
$B show clip.mp4 secs=60 screens=3 ndi=1 lead=8
```

`show` takes `secs`, `screens` (pictures drawn per refresh), `ndi=1` (reads one back whole, as NDI would need), `lead` (ms
before a refresh to draw; 0 uses the system's display link), `jump=1` (nothing is drawn ahead), `commands=0`, `ten=1`
(10 bits), `ahead=0` (opens the next time round only when the last is over), `drain=0`
(lets the queue stay behind after a slip), `depth`, `drawables` and `csv=FILE`. It expects 60 Hz.
