# engine — State

What is true now, for the next build. History is in git.

## Now
- `cmverse-core`: `model.rs` (song, service, look, layout), `scene.rs` (`scene()`, the live state), `show.rs` (`Show`: the
  running service, its commands). No I/O, no clock: time comes in as milliseconds.
- `Air` (`show.rs`) is that copy: `Show::air()` is what is on, `Show::ahead()` what the next Go will make of it.
- `Show` computes scenes from a copy taken at the last live command (`DECISIONS.md`, 2026-12-16). Only live commands write it.
- Every kind of SVC-01 is in `Content`: a blank has one empty slide and an empty scene; media and countdown have no slides yet,
  so Go passes them by. `AddItem`, `MoveItem` and `RemoveItem` build a new service and go through `set_service`, which keeps the
  live item; the daemon takes them as `Asked::Edit`, so they do not count as live commands.
- `find_songs` (SVC-02) is `Show::search` by the 50, answered to the app that asks and no state; `search` and `found` of the state are the
  *Songs* page's (SNG-04), one for all apps. 10 000 songs: 3 ms over the socket, against 11 ms for a `search` with its state of 0.6 MB (FIX-153).
- Looks (LAY-05): a screen of a look is a `ScreenLook`, a layout per `Kind` with `layout` for the rest and the `LayerKind`s it shows; a
  plain layout id in a file stands for all kinds and layers. `Command::ChooseLook` is live: the choice is in the `Air` (`chosen`), with the
  services it belongs to (open and live), so it is saved and goes when another service goes on air; a look the library lost gives way to
  the service's. `Show::look()` is the air's look while a slide is live. It keeps the air's songs (LIV-09).
- Two languages (LAY-04, SNG-02): `Part.translations` (language to text), `Look.second_language` (empty: a part's first by
  name), `LayoutBox.languages` and `second` (the second's type). `scene()` puts the translation in a slide box's `second`
  (`Second`), or in its text for a box of the second only; a part without it shows the first. One size counts both.
- The stage (LAY-06): `BoxContent` has `NextSlide`, `NextTitle`, `Part`, `Arrangement` and `Note`; `Item.note` (left out when empty).
  `scene()` reads a slide box through a `Target` (the live slide or `next_target`, what Go brings on the air); an arrangement box gets a
  `Mark` (bytes of its text and the type: the box's `second`, else its style in yellow). `air_with` keeps the next item's song too.
- Chords (SNG-13): `chords.rs` is the one parser (`chords`, `without_chords`, `Chord`). `LayoutBox.chords` is a box's chord type;
  `Target::asks` gives it to a slide or next slide box of a song, whose `TextBox.text` and `same_size_as` then keep `[G]`; every other
  box of a song gets them taken out, a translation always. Slide items, titles, free text and notes are as typed.
  `Show::shown` gives the state's slide and part texts as the operator sees them: a song's without chords (FIX-44).
  `chords::moved` puts them in the key of the item (`Target` has it), from the song's key; what is no chord stays as typed.
- Slide breaks (SNG-06): `breaks.rs`, pure. `Show::broken(&song, fits)` gives any song's slides per part (for the editor too);
  `Show::break_songs(fits)` measures the songs of the open and the live service that have none yet, all anew when the leading screen's
  layout or the second language is another. The main loop calls it once after every event, before the saver, outputs and apps. The
  result is `Library.breaks`, never stored with the library; the `Air` keeps and saves its own. `Item::slides(&library)` gives a
  `Slide` per piece (`piece`, `part`: the piece with its share of the translations). `fits(&Layer, size)` is `Painter::fits` of
  `../output/cmverse-draw`, the daemon's only use of it; after a panic there a new painter, and the slide counts as fitting.
- The live place (LIV-09): `Show::place()` for the state, from `here()`. A song's is found by `found()`: all sung words of the item
  as it was on and as it is now are aligned (edit distance, only within parts of one label); the live slide ends where that costs
  least, of equal places where it still stands whole, else the first: rather a word twice than one skipped. `gone` when it was
  taken out or its slide also holds words not sung yet, and Go brings that slide. A slides item's place is its index. A part that got
  another label and kept all its words is the same part (`renamed()`); with a word changed in the same edit it is not, and Go brings it
  from its start. `part()` counts the part of a gone slide as live while it is there, found by its other slides (LIV-02). Time: old
  words times new words, only for a song that changed.
- Before the first live command the state's `screens` and `leading` are those of `show.ahead()`, each screen `null`, as
  `output.rs` gives the output (FIX-37); the screen errors in `messages` stay those of the air.
- Wide pictures (LAY-07): `Layout.zones` (`Zone`, named rectangles) and `LayoutBox.zone`; `scene()` counts a zone box from its zone's
  corner. A `ScreenLook` may have `zone` (`ZoneOf`: another screen and a zone name) in place of layouts: `scene()` gives it that
  screen's scene with `Layer.view`, the zone of its layout of the moment, or none. `Look::check_zones` refuses a zone of a missing
  screen or of a zone screen at `ChooseLook`; in `scene()` only that screen fails. Zone names are not checked for being unique (the
  editor's, VSA-05f); a box against a name the layout lacks counts from the canvas.
- The editor's rules (LAY-08): `Layout.stage`, and `Layout::check` (a size of 16 to 16384, zone names not empty and unique, zones inside
  the canvas, no two boxes of a stage layout over each other, counted on the canvas with their zones). `Show::save_layout` checks and puts
  a layout in the library, `Show::delete_layout` refuses one a look uses; neither touches the air, so the screens follow at the next live
  command. `Command::SetLayout` and `RemoveLayout` stay unchecked: they are the library as it comes (a file, later a sync).
- The editor's picture (LAY-08): `Show::fullest` (the open service's slide with the most characters, a song's chords not counted) and
  `Show::edited` (a layout drawn with a chosen slide, the fullest or a made-up text; changes nothing). The daemon's `draw_layout` sends
  it to the outputs as `draw_layout`, also while locked, and passes their `layout_picture` to every app, not kept.
- Pictures of slides that are not on (UI-08, SNG-05, LAY-10): `Show::item_scenes` and `Show::typed_scenes` give the leading screen's scene
  of each slide as a click on it would; they change nothing. The daemon's `slides.rs` keeps per app what it has in sight (`watch_slides`),
  the song it is typing with its breaks, what it was told (`slide_ids`) and what it waits for (`draw_slides`, 16 at most). It is worked
  out again after an app's command, behind the `state`, never for Go, Back or a jump (ENG-03) and not at all when nobody watches. The
  outputs get what all apps together wait for; `slide_picture` is passed on unread. What will change a slide's look later (a background,
  VSA-06; a slide of a media item) needs nothing here as long as it is in the scene.
- The library (ENG-09): `library.rs` keeps `library.sqlite` in the data folder (rusqlite, SQLite built in): a table per kind with
  each thing whole as JSON, `gone` and `meta.open`. `load()` reads it, fills an empty one from `--file`, takes `layouts.json` in once,
  runs `begin()` and writes the difference in one transaction; the thread `library` writes each later edit's difference in one
  (`hand()` after `Asked::Edit`, `Layout`, `RemoveLayout`). The thread `copies` (`library::copies`, a connection of its own,
  FIX-62) makes a copy a day in `Backups` with `VACUUM INTO`, 30 kept; the writer waits up to 1 s for it. A damaged library is
  set aside as `library damaged <date> <time>.sqlite` and the newest good copy opened (`library::open`).
- Edits as files (LIB-03, LIB-04): `edits.rs` is the file (`Edit`, `who()`, `lacking`, `write_bytes`); `library.rs`'s `attempt`
  makes a snapshot's edits (`make`: changed, removed, or without a head), writes them into `Outbox`, then commits them with the
  rows (`edits`, `heads` tables; `Stored.known`, `Stored.heads`); `Round` keeps them while a transaction fails. `folder.rs` is the
  thread `folder`, which copies committed ones to `Library/Edits` and says when it cannot (`Event::Folder`). `main.rs`'s
  `lacking()` reads `Outbox` and the folder (a thread, 500 ms) at the start; `take_in_edits` uses the newest of a thing.
  Measured (release, the owner's Mac): a start taking in 10 000 songs 0.2 s, one with 10 000 known edits 36 ms.
- Import (SNG-10, SNG-16 to 18): `cmverse-import` is pure: `read(name, bytes)` gives the songs of a file, `Known::judge` says whether one is
  new, the same or changed. The daemon's `import.rs` has a thread per import (walk, read, judge, make every song and its search entry
  ready) and `Imports`, what the main loop holds of it, one per app; `Show::add_songs` takes them in and never replaces one.
  A row has `says` (told) and `look` (asks to be looked at). `imported` is said when the writer has committed the snapshot that has them (`HANDED`, `Event::LibraryWritten`).
  A round's edit files are written from 16 threads and `Outbox` is synced once after them, before the transaction (`write_all`, FIX-67).
  Measured (test build, the Mac mini): 1 000 files against 10 000 songs listed in 0.6 s, saved in 2.9 s, the slowest Go 104 ms.
- Search (SNG-04): `search.rs` folds a song once into an `Entry` (lowercase, Latin accents by a table, punctuation a break, an
  apostrophe word whole and in pieces, chords out, translations in); `Show` keeps them in `index` (`Arc`, by id), built in
  `Show::new` and changed by `SetSong` and `RemoveSong`. `Show::search` ranks title starts, title holds, first line, the rest,
  then folded title and id; no words give every song. The core is built with `opt-level = 2` in tests too (`Cargo.toml`), as
  it ships: 10 000 songs, the slowest search 5 ms. The daemon keeps one search text for all apps, not saved (`search` in the
  main loop); the state's `found` are the ids it finds, `search` its text, and `songs` stays every song for the `+` (SVC-13,
  FIX-64). Release, 10 000 songs: `search` to state 11.4 ms at most.
- A song as text (SNG-05, SNG-02, SNG-03): `text.rs`. `Song::text`/`set_text` write and read the parts as one text, a heading
  per part (`[Verse 1]`, `[Refrein]`, `V1:`; the names in `NAMES`), chords and inner blank lines kept, nothing dropped;
  `translation_text`/`set_translation_text` do one language the same way and return a label the song lacks as `NoPart`; what is under
  it goes to `Song.kept` (language to label and text, never a slide) and stands at the end of the language's text. Whose a
  translation is, is remembered, not guessed again (`retype`): `Known` has the parts (also taken out ones) and each tab's
  sections with their part (`of`). A change of the song's text only matches parts (`match_parts`, `pair_parts`), a change
  of a tab only sections (`own`); then `fill` and `relabel` give unowned ones a part where the words or the order say so.
  Where nothing tells, it is kept (SNG-02). Only sections with words remember their part: empty ones are placed by the order, each time
  anew. Without `Typed.known` it is the song as saved. The property tests in `tests/own_words.rs` run one seed; over 240 seeds
  6 of 360 000 rounds had a translation with another part, all in a tab in another order than the song (FIX-118), and none lost a text.
  `check_arrangement` returns `NotALabel`, `NoPart`, `NeverSung` and `LaterPart` (a label in the line that a later part has with other
  words, `other_words`, with a free one) as warnings. All change a `Song` only: into the library
  through `Command::SetSong`, so the search index and the breaks follow.
- The song editor (SNG-05): `Typed` (`text.rs`) is a song as the editor has it, its parts as `text` and `translations`, always with a
  *Standard*; `Typed::read` gives the song back, the labels with words that got no part, and the `Known` for the next text. `open_song`, `break_song` and `song` are answered to
  the asking app alone, `song` before the state; `break_song` puts nothing in the library (`Show::broken`, the daemon's painter).
  `Show::save_song` is *Save*: `check_song` (a title, an id not in `gone`), then `SetSong`; an id the library never had is a new
  song's (SNG-15), chosen by the app, and `Show::same_title` names the song that has its title already. `broken` sends `labels`, each part
  once, and `order`, the whole order of the text, which an empty arrangement line stands for. A save of what the state does not carry
  (notes, a translation) brings no new state. Test build: 84 lines broken in 3 ms, 1000 in 56 ms, 16 000 in 0.8 s; the main loop, so Go, waits for it.
- SNG-01: `Song` has every field, only `id` and `title` needed, empty ones left out. `Library.gone` holds removed ids: `add_song`
  refuses one, `delete_layout` adds one, `save_layout` takes it out, `begin()` skips it.
- `Library::begin()` adds the five layouts and two looks of LAY-09 where the library lacks the id and it is not gone; the daemon's
  `load()` calls it at every start. A service whose look the library lacks starts with `service` (`look_for`).
- `cmverse-daemon`: one `Show` behind the contract of `INTERFACE.md`. `main.rs` (arguments, the file, the main loop), `server.rs`
  (connections), `state.rs` (the app's JSON), `output.rs` (the output's JSON), `save.rs` (`live.json`, on a thread of its own).
- The routes of this computer (OUT-01) are `routes.json` in the data folder, read at start, and go to the output in every
  `scenes` as `outputs`. `output.on` and `output.ready` count the screens with a route, else the leading one (OUT-12).
- The command `routes` (OUT-13) replaces them all, goes out at once and is written by a second saver (`save::start` takes the file
  name); the state has `routes` and `screen_names` (every screen of the library's looks, `Show::screen_names`) for the editor.
- *Lock screens* (OUT-09) is `locked` in the main loop, not saved: on when a slide comes on while none was (one place, after every
  event), set by the command `lock`; while on, `routes`, `test` (on and off) and `identify` are refused with a line.
- The test picture (OUT-08) is a set of output names in the main loop, not saved: `test` in the scenes and on each output of the
  state; a name that is no output is taken out after every event. `identify` (OUT-02) goes once to every output and changes no state.
- The state has `displays` (OUT-02), from the first output answer that tells any, and `outputs` (OUT-09), each output of the routes (or
  `""` with the leading screen) with its screens and the state its output says: `output::outputs()`.
- Every event ends in one place of the main loop: the saver, then the outputs, then the apps each get what changed for them.
- What was taken away (LIV-06, 07, 08) is `LiveState.taken`, in order: `Start`, `Black`, `Slide` (F2), `All` (F1). `scene()` reads it,
  *Restore* takes the last off, a slide that is brought leaves only `Black`; another look and *Update live* leave it as it is. Whether *Black* covers a
  screen is `Look::covered`: `ScreenLook.black`, else not when its layout is a stage layout. A second F1 or `.` within `SECOND_PRESS` is ignored.
  The lock does not come on again when *Black* or a clear goes; *Restore* after a start closes it (`DECISIONS.md`, 2026-12-29).
- *Update live* (LIV-09): `Show::updated` is the air with the live song as it is now at `Show::place()`, in the air's own look and layouts;
  `Show::changed` compares the screens of both with `taken` empty.
- A song off the list (LIV-03): `Air.off` holds the air it came over, its place in the service; the air itself has a service of one item,
  `off-list:<song>`. Go after its end and Back before its start are those of the air under it. The daemon measures its breaks before it is shown.
- After a start `Taken::Start` is on top and every screen is empty until a live command works (ENG-08), unless the first answer of an
  output shows the saved place or the Go after it: then `Show::keep()` or that Go, and nothing changes on screen (ENG-06, `found()`).
- `watch.rs` has a thread of its own: with `--output` it starts the output, again when it stops, and stops it on `quit` (INTERFACE.md,
  *The watch*). The main loop tells it how many outputs are connected; it tells the main loop its lines and `Done`.
- `examples/fake_output.rs` is a fake output program for `tests/watch.rs`; all of `cargo test` builds it.
- The main loop owns everything and never waits: each app has a thread that reads, one that writes and a queue of 64 messages. An app
  whose queue is full is let go.
- `tests/scenarios/*.json` at the root of the repo are replayed by `cmverse-core/tests/scenarios.rs`; the daemon's tests run the
  real program on `cmverse-daemon/tests/service.json`. CI runs all of it on Linux, macOS and Windows.
- Try it: `cargo run -p cmverse-daemon -- --data target/try --file cmverse-daemon/tests/service.json`. Without `--data` it saves
  in the place of the real CMVERSE, its copies in `~/Documents/CMVERSE/Backups`.

## For the next builds
- Write log lines with `log()`: `eprintln!` panics when the process that started the daemon is gone.
- Nothing in the main loop may wait for a disk or a socket. What does, gets a thread of its own and comes back as an `Event`.
- After a start the clock begins at 0 again; the core allows that. A new failure is a line in `state()`'s `messages` for as long
  as it is true.
- The daemon gives every output it starts `--daemon <itself> --daemon-arg <word>…`, its own command line, so the output can start it again
  (ENG-06, VSA-01h). The output puts the port it uses in place of the daemon's own `--port`.
- The output's `picture` messages (UI-11) go to every app as they come and are kept per output's `Client`, for an app that
  comes later; they change no state.
- Edits from elsewhere are taken in only at the start; a service edit taken in is overruled by `live.json`'s service (ENG-08),
  whose next edit then builds on the older one. Taking in while running is LIB-11/LIB-14 (phase 2); joining is VSA-04k (LIB-05).
- An edit whose body does not parse is logged at every start and never known (LIB-15 keeps it, later).
- Only a service that `live.json` or `meta.open` names is opened; making, listing and opening services has no criterion yet.
- VSA-06e: *Logo* (LIV-08) is one more `Taken`, with a picture in place of nothing. What comes back after *Black* or a clear is not made
  ready in the output beforehand, as `next` is (ENG-04): VSA-06b's fades may need it.
- VSA-14: the bundle gets the output, and then a place the daemon knows without `--output`.
- The types of the contract with the output are in `cmverse-core/src/contract.rs`, used by both programs. The real output is tried with this daemon in
  `../output/cmverse-output/tests/live.rs`; the fake one in `cmverse-daemon/tests/common/mod.rs` is for what a real one never does.
- Every state carries every song (`songs`) and the ids found: with 10 000 songs up to 658 KiB, after every Go too. If the app
  or a Go feels it, send the songs only when they change (a message of their own); VSA-12's adding by typing may need `songs` no more.
- A song edit goes through `SetSong`, so the index and the breaks follow; any other way of changing `library.songs` must too.
- VSA-06c, VSA-07: the slides of countdown and media items (`Item::slides`) and their layers; until then Go passes them by.
- VSA-06b: the fade of a look (a time per look, LIV-11); until then `ChooseLook` cuts. VSA-12: an item's own look (SVC-04).
- VSA-11b: a `.pro` that is no ChordPro is refused in `cmverse-import/src/lib.rs`; the ProPresenter reader takes that place. VSA-11d: *Take
  theirs* needs `Imports` to replace a song, which `add_songs` refuses on purpose.
- VSA-13: messages are English sentences, and the app speaks Dutch too (UI-16). `messages` has objects so that a code can be added.

## Not in the model yet
The boxes that wait for their content (VSA-02d), what media and countdown items show (VSA-07, VSA-06c), the other layers (VSA-06c, VSA-07).

## Checks
`cargo test`, `cargo clippy --all-targets -- -D warnings`, `cargo fmt --check`.
