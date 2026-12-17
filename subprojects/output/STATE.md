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

## For the next builds
- VSA-02b: the GPU starts here; until now nothing needed it. `draw` is for a thread of its own, never the one that feeds the display: 2 to 42 ms in
  the trial. Catch a panic there and keep the last picture: Parley and vello_cpu are young. No picture over 16384 wide is asked for yet, and
  `draw` does not refuse one.
- VSA-02c: `Problem`'s lines are for `failed` in the contract. The examples in `../engine/INTERFACE.md` do not show the new keys of a scene yet: `safe`, and per box
  `opacity`, `radius`, `style`, `fill` and `same_size_as`; add them there. With one size for an item all its slides are fitted at every draw: 60 ms for twenty full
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
Parley, vello_cpu, vello_common and skrifa: Apache-2.0 or MIT. Inter: SIL Open Font License 1.1, `fonts/OFL.txt` goes with it.

## Checks
`cargo test`, `cargo clippy --all-targets -- -D warnings`, `cargo fmt --check`.
