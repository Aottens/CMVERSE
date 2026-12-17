# output — State

What is true now, for the next build. History is in git.

## Now
- `cmverse-draw`: `Painter::draw(scene, width, height)` gives a picture in memory (premultiplied RGBA, sRGB) and a list of `Problem`s in
  words for the operator. No window, no GPU, no thread, no contract yet. `lib.rs` draws the boxes, `text.rs` lays out, fits and draws text.
- Text is laid out in canvas units and drawn with one scale, so a line breaks at the same word at every resolution (LAY-10).
- A text fits when its line boxes, the ink of every letter, outline, shadow and plate are inside the box and the safe area. The size is found by
  halving, and the answer was always itself laid out and measured. It breaks lines at the width of the box before it gets smaller.
- Outline, shadow, plate margin and spacing are parts of the size (`DECISIONS.md`, 2026-12-17). The types are in `cmverse-core/src/model.rs`.
- The app's own font is Inter (`fonts/`, OFL 1.1), from Google Fonts at commit `dbfdcd6`, `ofl/inter/Inter[opsz,wght].ttf`, unchanged. It is in the program under a name
  of its own, so that an installed Inter changes nothing.
- CI draws and measures on the Mac and on Windows; `lay_03_a_line_breaks_at_the_same_word_on_every_system` holds the numbers.
- Try it: `cargo run --release --example draw -- scene.json out.png`. A scene as the daemon sends it.

- `cmverse-output` is the program, and a library for its tests. It has no contract with the daemon yet. `displays` lists them, `numbers` puts a number on each, and
  `show` puts slides, and a looping video when asked, full screen on one display and judges the run. A second display by itself; the main one only with `--display 1`.
  - No system in it: `display.rs` (who is who, `known_again`, `choose`), `gpu.rs` (wgpu, `Route`, pictures to a texture), `pace.rs` (when to wake, which
    frame is due), `feed.rs` (one thread per display; on an error the display keeps its last picture), `paint.rs` (`cmverse-draw` on a thread of its own),
    `measure.rs` (the judge). `system/` has what only the Mac has, with the same names on every system; on Windows each says in words that it cannot yet.
  - The window lies over the whole display at the level of macOS's shield, in every Space, and lets clicks through. The pointer is sent back. Once a second it looks
    what lies above it. A display that goes takes its window off the screen, and gets it back when it returns (the rest of OUT-04 is VSA-05).
- wgpu is pinned to 31.0.1 (ADR-004). The calls into its open side are in `system/mac/glass.rs` and `video.rs`.
- Try it: `scripts/try.sh`, and `scripts/try.sh stop`. What was measured: `tests/manual/runs/2026-12-17-VSA-02b.md`.

## For the next builds
- VSA-02c: `feed::Order::Show` is Go: a picture that `paint::keep_drawing` made ahead, with the moment of the command on the clock of `system::now`. `Row` has *handed*
  and *shown*, which is what `scripts/latency.sh` has to print. Two or three pictures wait for the display, so Go is seen 45 to 70 ms later (`DECISIONS.md`, 2026-12-17).
- VSA-02c: no picture over 16384 wide is asked for yet; the GPU refuses one in words, `draw` does not.
- VSA-05: `Gpu::fault` is kept per thread, so whoever uses the GPU needs a thread of its own.
- VSA-05: one feed per display; `Route` takes a part of a screen to a place, and a display with several routes needs one `draw` that takes them all.
- VSA-07: `system/mac/video.rs` is only for the run: whole frame rates, 8 bits, no sound, and each hold of the display leaves it a refresh later for good (MED-05).
- VSA-02c: `Problem`'s lines are for `failed` in the contract. The keys of a scene are in `../engine/INTERFACE.md`, *A layer*. With one size for an item all its slides are fitted at every draw: 60 ms for twenty full
  slides on the owner's Mac. It is drawn ahead, so that is enough; keep the size per item if a jump (ENG-04) gets slow.
- VSA-04: `Problem::TooSmall` says a slide has to break (SNG-06).
- VSA-05: text from right to left is laid out, but not measured by any test; a line of it may stand half a space off.
- Fonts are read when a `Painter` is made: a font installed later needs a new one.

## Known limits
- Text in a box that lies wholly outside the safe area is shown there and named (`DECISIONS.md`, 2026-12-17).
- A line breaks at the same word on every system only in Inter, or in a font both have: letters that Inter lacks come from the system.
- A font without the weight asked for gets its nearest; no false bold is drawn.
- The outline shows through letters that are not opaque.
- An emoji gets a cell that is a little too large, so *Fill the box* leaves some room around it.

## Licences
Parley, vello_cpu, vello_common, skrifa, wgpu and pollster: Apache-2.0 or MIT. objc2 and its frameworks: MIT, Zlib or Apache-2.0. Inter: SIL Open Font License 1.1, `fonts/OFL.txt` goes with it.

## Checks
`cargo test`, `cargo clippy --all-targets -- -D warnings`, `cargo fmt --check`.
