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
- Two languages (LAY-04): `text.rs` `compose` makes one text of both, line by line or a block under the first, and lays it out in one
  layout, the second's pieces with their own type at `size × second.size / first.size`, so one bisection shrinks both. The brush of a
  run (0, 1) picks its colour. With two types the default style is a strut of size 1, or a line of the second gets the first's height.
  Outline, shadow, plate and alignment are the first's. Measured in `tests/languages.rs`; the layouts to begin with in `tests/begin.rs`.
- The arrangement's mark (LAY-06) is drawn as a second language: `text.rs` `marked` makes one body with the marked piece in the
  mark's type; a mark off the text is left out, a second wins over it. Measured in `tests/stage.rs` and the begun stage in `tests/begin.rs`.
- Chords (LAY-06) are drawn by `text.rs` from `TextBox.chords` and `cmverse_core::chords`: over the letter after each, on a row above
  its line, the text pushed apart where two would touch. Measured in `tests/chords.rs`.
- LAY-11 is measured in `cmverse-draw/tests/screens.rs`: the core's scenes of one Go, drawn for a room and a lower third.
- CI draws and measures on the Mac and on Windows; `lay_03_a_line_breaks_at_the_same_word_on_every_system` holds the numbers.
- Try it: `cargo run --release --example draw -- scene.json out.png`. A scene as the daemon sends it.

- `cmverse-output live` is the output on the daemon's contract: the outputs the scenes ask for (OUT-01), each with its routes, or, until routes are set, the leading
  screen (or the one of `--screen`) whole on the second display. `follow.rs` decides and knows no socket, GPU or clock: one drawing at a time, first what is on, then
  what Go will bring. `live.rs` has the threads: the link (connects for ever), the painter and a loop that owns the decisions, makes and ends an outlet (a feed and
  its window) for each output named, and writes the answers. A feed never waits for any of them.
  - An output is made when the first `scenes` that names it comes, never before; a display that is not there, or a mirror, is a line in `failed` until it works (tried each second).
  - A picture of several routes is one `Gpu::draw_routes` pass (`Order::Routes`): black once, each route in its own viewport and scissor, placed on the glass's own size.
  - What is `on` is what the display was given, told by the feed's rows. `asked` in a row is when the scenes message came in.
  - `--window` is the trial window, a panel that never takes the keyboard; `--memory FILE` is no display at all: the default output (name empty) writes `FILE`, every other `<folder of FILE>/<name>.ppm`, at its declared size (480 × 270 when 0).
    `--screen`, `--display` and `--window` concern the default output only, and the engine counts the leading screen (OUT-12): with `--screen` naming another screen `output.on` stays false, so it is a flag for trying.
    `--rows FILE` writes the times of every output.
  - `tests/live.rs` runs the real program with the real daemon, which it builds in `../engine/target`.
- The other commands: `displays` lists them, `numbers` puts a number on each, and `show` puts slides, and a looping video when asked, full screen on one display and judges the run. A second display by itself; the main one only with `--display 1`.
  - No system in it: `display.rs` (who is who, `known_again`, `choose`), `gpu.rs` (wgpu, `Route`, pictures to a texture), `pace.rs` (when to wake, which
    frame is due), `feed.rs` (one thread per display; on an error the display keeps its last picture), `paint.rs` (`cmverse-draw` on a thread of its own),
    `measure.rs` (the judge). `system/` has what only the Mac has, with the same names on every system; on Windows each says in words that it cannot yet.
  - The window lies over the whole display at the level of macOS's shield, in every Space, and lets clicks through. The pointer is sent back. Once a second it looks
    what lies above it. A display that goes takes its window off the screen, and gets it back when it returns.
- wgpu is pinned to 31.0.1 (ADR-004). The calls into its open side are in `system/mac/glass.rs` and `video.rs`.
- Try it: `../../scripts/try.sh [window | stop]` for the whole, `scripts/try.sh` here for the ten minutes of video. Measured: `tests/manual/runs/`, VSA-02b and VSA-02c.

## For the next builds
- The watch (ENG-05, ENG-06, VSA-01h): `live` with `--daemon <program>` and `--daemon-arg <word>…` starts the daemon again when it has had none
  for a second, on the link thread, in a process group of its own (`system::own_group`), then after 1, 2, 4 … 30 s while none answers. The daemon
  gives these words to every output it starts: its own program and command line. On `quit` the output ends at once with code 0.
  - Two outputs on one display are still possible when an old one connects more than a second after a daemon's start; a lock in the output
    would end that (later).
- The pictures for the apps (UI-11, `live.rs`): a thread of its own with its own painter draws each screen's `now` at 960 × 540, as an
  RGB PNG; the loop sends it after the answer, for the screen it shows once the display has it, for the others when drawn.
  VSA-07: a video or a countdown changes the picture between scenes; this draws a scene once, so it needs a picture several
  times a second from what the display shows. A picture over 768 KiB of base64 is not sent (`DECISIONS.md`).
- Wide pictures (LAY-07): the painter draws each scene at `paint::screen_size`, its layer's size (or its `view`'s), one unit a pixel,
  smaller in its shape over 7680 × 4320 pixels or the card's `Gpu::limit()`, with one line for the operator. `Picture.size` is that size,
  and every route (`feed.rs`, the test picture) cuts its part from it. `draw` shows only a layer's `view`, at the view's size; fitting
  and the safe area stay the whole canvas's. Measured in `cmverse-draw/tests/wide.rs`, `cmverse-output/tests/wide.rs` and the `lay_07_…`
  tests of `tests/live.rs`. A 5760 × 1080 room is three times the pixels to draw: ENG-03 again with it in VSA-05g.
- The pictures drawn apart (LAY-08, UI-08, LAY-10): `draw_layout` and `draw_slides` from the daemon go to a thread of its own with its own
  painter (`Apart` in `live.rs`). It draws the newest layout first (`layout_picture`, its proportion inside 1920 × 1080), then the slides
  one by one in their order (`slide_picture`, inside 480 × 270; `null` when it fails), as RGB PNGs (`preview`, `paint::size_within`); a
  newer row of slides takes the place of the rest. No feed, follower or answer sees it. Measured in the `lay_08_…`, `lay_10_…` and
  `ui_08_…` tests of `tests/live.rs`. A slide takes about half a millisecond on the owner's Mac; `scripts/latency.sh --pictures` measures
  Go while they are drawn without end. A picture or video in a slide (VSA-06, VSA-07) will make them slower: measure again.
- The answer tells every display (`displays`, OUT-02) and each output's state (`outputs`, OUT-09): `Loop::answer()`. *Gone* comes from the
  stage's `Seen` (`display.rs`), which the main thread fills where it follows the displays; the line of a gone display is in `failed` while
  it lasts (OUT-04). `tests/live.rs` compares answers without those two keys; the unit tests in `live.rs` hold them.
- `tests/live.rs`: `Watched` ends all that ran for its test when it is dropped; ids come from whole lines of `output.log`.
- `tests/live.rs` (FIX-117): every test holds a turn through its folder: `folder()` together, `alone()` for one with a time limit, so nothing
  runs beside it. Draw what is compared before the clock runs. `note` writes a line that CI's log has also when the test passes.
- `tests/live.rs` (FIX-26, FIX-51): a test that needs a port free for a while holds it (`eng_05_…daemon`: its listener closes each
  connection until a daemon is to answer). An app may get a picture before the state that has the output on and ready, when the
  next slide is made ready after the live one is on: `lay_10_…200_ms` keeps what came first, and forces that order with a long slide.
- What is `on` while a display is away (OUT-12): `Loop::look` tells the follower each round which outputs are away (`gone()`, mirrors
  too), as the feed of a window that is off goes on handing pictures over. Such an output is not `on`, and once back is given its
  picture again; the row of that ends it (`Held.off`). `Follow::kept` is the same without that look: what the displays took last. It is
  for the first answer on a connection, until its `scenes` come (ENG-06), and for the pictures for the apps (UI-11). There an output that
  never took a picture says nothing of its screens; in `on` it keeps them off. In `tests/live.rs` an output with a `/` in its name waits.
- Which display a window is on, for what is said (OUT-09, OUT-08): `Seen.on`, by the window's id, which the stage fills from the spots of
  its windows (`Spot.on`), beside `displays` and `gone`. A mirror is still that display. `Here` keeps no identity of its own.
- `resolve` names a display that is not there by the name the stage knew it by since the start (`Places.seen`), else not at all.
- What the stage remembers of the displays is `display::Places`, without a window in it, so the tests in `live.rs` run the loop on it with
  displays that are made up (`Hall`), random rows of changes too. `seen` has one entry per display, whose identity goes along with the
  cable; every window has a `Spot`: the display it is `on` and the one its output asks for (`home`). `look` is called at every look at
  the displays and is the only one that moves a window (OUT-02, OUT-04):
  - A window whose display is connected stays there, also when `home` comes. Only one that is behind another output's goes to `home`, by the same rule.
  - A window whose display is gone goes to `home` when that comes, else to the only one of its kind that can be meant. Not to a display
    that once stood beside its own: that is another, also when it wakes first. On `home` the window remembers it (`Spot.twin`, until
    that display is known on another cable), on other cables `stood` does. A display put into the very port where such a twin once was
    cannot be told from it, and its output waits.
  - Of two that may both be meant neither is taken: the operator chooses. *Identify* changes nothing in `Places`.
  - `look` says when a window has to be shown elsewhere; the stage then does so within a second (`Inner.again`).
- `Places.asked` are the displays of all outputs (`Outlets::asked`, told before any is opened). `left` is where the window of an output was
  when an edit closed it: the output that asks for the same display opens there again, or waits for it.
- `resolve` looks for a display with those of all other outputs beside it: a twin is not taken. Of a pair with one out and the other on another cable at the start, both outputs wait and the operator chooses.
- AppKit answers `screensHaveSeparateSpaces` right only once there is an application object (`system/mac.rs`).
- A display that turns into a mirror makes its output *Waiting* with `mirror_line` (`Loop::answer`), though the stage still counts it as away and
  its log says *gone*. macOS has no name for a mirror: `Places::look` gives it the one it had since the program started.
- An output's declared size lies as a whole in the middle of its display, in its shape (`Route::of`, `gpu.rs`); the test picture does the same.
- A test picture is made only while its display is there, at its size and rate: `retry` asks again each second (`Loop::test_pictures`).
- *Identify* (OUT-02): the message `identify` opens a window with `Cover::Middle` on that display (`Requests::identify`, the main one
  allowed, a mirror refused) with `number_scene`, its own feed, and `Loop::expire` closes it after 5 s. Seen on the HP.
- The test picture (OUT-08): `pattern::test_scene`, drawn on a thread of its own at the output's size (`Event::Tested`), goes to the feed
  as `Order::Test`; the feed lays a 1 × 1 white picture over it as the line (`SWEEP`, 4 s). Under it routes and slides go on and their
  rows still say their key, so `on` counts them. In `--memory` the moving line has the file written at every refresh.
- `Gpu::fault` is kept per thread, so whoever uses the GPU needs a thread of its own.
- The windows of `Stage` are made and closed on request (`Requests`, every 100 ms, main thread), which also finds the display
  there (`display::resolve`): AppKit lists displays on the main thread only. A display that goes and comes back is followed by `screens_changed`; it was
  seen to come back by itself on the HP (`tests/hardware/runs/2026-12-22-VSA-05b.md`).
  `Stage` keeps the identity of every window it was asked for, and `system/none.rs` has the names but cannot make a window; neither was run on Windows.
- VSA-07: `system/mac/video.rs` is only for the run: whole frame rates, 8 bits, no sound, and each hold of the display leaves it a refresh later for good (MED-05).
- With one size for an item all its slides are fitted at every draw: 60 ms for twenty full slides on the owner's Mac. A jump that comes while another slide is being
  drawn waits for that one too; keep the size per item if it gets slow (ENG-04).
- `Painter::fits(&Layer, size)` lays every text of a layer out at a size and says whether all fit, with the same areas and layout as
  the drawing (SNG-06). The engine's daemon breaks songs with it, so a change here can move slide breaks: its tests are
  `../engine/cmverse-daemon/tests/breaks.rs`. `Problem::TooSmall` is left for what was not broken: slides items, and one long word.
- Text from right to left is laid out, but not measured by any test; a line of it may stand half a space off.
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
