# app — State

What is true now, for the next build. History is in git.

## Now
- The app runs a service: GO, Back, a click on a slide, the keys (LIV-01, 02, 04) and *Prepare* (UI-09). What is not built is there, off, with
  *Not built yet* in its help tag.
- `Theme.swift` (colours, type, `off()`, `FlatButton`), `Words.swift` (every word on screen), `EngineState.swift` (the contract, and what the
  window shows of it as pure functions), `EngineClient.swift` (the connection, `Command`, `send`), `UIState.swift` (what is looked at and chosen
  in this window), `LiveKeys.swift` (the keys), `DaemonLauncher.swift`, `MainScreen.swift` (`Zones`, status bar, rail), then a file per zone:
  `ServiceZone`, `SlidesZone`, `ScreensZone`, `BottomBar` (with the GO block). `Controls.swift`: the small parts.
- Adding (SVC-02, 13, 15 to 17): `Adding.swift` is pure but for its `UIState` extension: `Adding` is the open list (its text, the songs the
  engine gave so far, what Enter waits for), `AddPlace` where the next one lands: the clicked item, the row added below it, and ids no state has shown
  yet (`unseen`), so that two quick adds keep their order. `AddList.swift` draws it over the slides, beside the service and never over it, at the
  height of the + or the right-clicked row as it was when it opened (`AddAnchors`); for ⌘F its field lies apart, on the bottom bar's. Everything that adds goes through `UIState.add`. Songs are asked with `find_songs`, never from
  `songs`. While the list is open `LiveKeys.adding` has all keys: only the clicker's, F1 and F2 are live commands. A local monitor closes it on a
  click elsewhere, before that click does its own.
- A song is dragged as `SongDrag` and an item as `ItemDrag`, types that are no text; `UIState.dropGap` is the line for both. One `onDrop` per row
  takes both: two drop places on each other are unreliable. `UIState.dragged` is the item, so that its own place has no line.
- On the *Songs* page with words typed and no song chosen *Add to service* adds the first one found; `UIState.pageWaits` waits for its results.
- An item is moved and removed from its row's right-click menu, and moved by dragging (SVC-14). Where it lands is worked out by pure functions in
  `EngineState` (`adding`, `moving`, `moved`, `dropped`, `removeOff`); the app chooses a new item's id. An edit of another item keeps *Prepare*'s choice.
- A click on an item only looks at it; from then on the middle stays there until *Go to live*, or until that item is live.
- The screens zone shows each screen's picture as the output drew it (UI-11): `picture` messages, kept in `EngineClient.pictures`,
  shown while the state has an output. A click opens `ScreenWindow` in a window of its own.
- The pictures of slides (UI-08, SNG-05): `SlidePictures`, an object of its own in `EngineClient.slidePictures`, so that a picture redraws the
  cells and not the window. The cells of `SlidesZone` and `SongEditor` say when they are in sight (`see`); it sends `watch_slides`, gets
  `slide_ids`, asks what it lacks by the 16 (`draw_slides`; for a song when the keys rest 0.3 s) and keeps 100 by scene id. `picture(of,
  index, text)` gives one only while the slide has that text; else the cell shows its words. A cell is 24 + 16:9 + 4 high (`Desk.cellSize`).
  In the tests `FakeEngine.asked` has what the pages ask for pictures; `heard` leaves it out.
- The rail's *Screens* (⌘5) puts `ScreensPage` in the middle, *Service* (⌘1) the slides (`UIState.page`): every display and each output
  with its state (OUT-02, OUT-09). Each preview says the worst state of the outputs that carry it (`outputSays`, UI-11).
- The routes are edited there (OUT-13): *Make output* on a free display (`freeDisplays`: not the main one, not a mirror), then per
  output its name, *Remove*, a row per route (screen, *Whole screen*/*Part*, *Whole output*/*Place*, numbers on a row below) and
  *Add route*. Pure functions in `EngineState` (`making`, `renaming`, `changing`, …) make the whole new list; `Command.routes` sends it.
- *Looks* in the status bar (LAY-05): a `BarToggle` per look of the state's `looks`, the live one (`look`) on; a click sends `choosing`.
  Many looks would crowd the bar: a menu then, which `Desk` cannot click. Not seen by a person yet.
- *Lock* in the status bar is the engine's `locked` (OUT-09); the editor is off with `routesOff` while it is on.
- *Quit* (`Quit.swift`, UI-14, UI-18): ⌘Q, the menu and closing the main window go through `Quitting.begin`: it asks while an output is
  there and when `UIState.unsaved` says that a song or a layout would be lost, also without an engine. *Save* there waits for the engine's
  word (`Quitting.save`: the `song` answer, or the state with the layout), 3 s at most; refused, the app stays. Then `quit` is sent and
  `DaemonLauncher.quit()` keeps the launcher from starting the daemon again. A new thing that can be typed and not saved goes in `unsaved`.
- The state's `layouts` (LAY-08) are `EngineState.Layout`: what the editor reads (size, `stage`, zones, each box's place, kind and zone)
  and `whole`, the object as it came (`JSON`), which `Command.layout` sends back so that what the app does not model survives.
  `Command.removeLayout`; `layoutsOff` is the lock's (`Words.lockedLayouts`). `Layout.editing` changes the whole JSON and decodes it again.
- The rail's *Layouts* (⌘4) puts `LayoutsPage` in the middle (LAY-08). The open layout is a `LayoutDraft` in `UIState.draft`: pure, with
  undo (100), `place` (canvas units, whole), `nudge`, `snapped`, `stopped` (stage), `add`, `removeChosen`, `toFront`, `toBack`, `save`,
  `follow` (the state's layout of that id comes in where nothing of the builder's is in the way). `UIState.go` asks (`asking`) before a
  page or another layout drops changes. Every change of `draft.drawing` sends `draw_layout`; `EngineClient.layoutPictures` keeps the
  `layout_picture` of each layout, shown under the canvas while there is an output. With a box chosen there, `LiveKeys` gives the
  arrows to the box, never Go or Back; a click on the canvas, a box or a handle first takes the keys from a typed field
  (`Board.takeKeys`, FIX-41). The slide menu names each slide by its label and first five words (`Words.slideName`, FIX-43),
  from the state's text, which is clean of chords. What *Save* refuses is the engine's: its line comes in `messages`.
- Under the fields the chosen box's type (VSA-05n): tabs *Text*, *Second* (*Live place* on an arrangement), *Chords*, the languages menu
  (slide and next slide), and `TypePanel` on the open one. `LayoutDraft` reads a type with the core's defaults (`TypeStyle`, `type`),
  edits it into the box's JSON as one undo step (`editType`; colour picks in a row are one step), `setLanguages`, `ownType` (the
  second starts as the text's copy, yellow on an arrangement; chords bold yellow 60 %), `chordPart`/`setChordPart` (the chords' size
  is canvas units in the core, a part of the text's on the panel; a new text size keeps the part), `missingFont`. The panel's 175 pt
  stay when no box is chosen, so the canvas never moves under the mouse; every row fits the 494 pt of a 1280 window.
  `JSON.any` gives numbers as `NSNumber`, as JSONSerialization does. Tried by hand in `tests/manual/runs/2026-12-21-VSA-05n.md`.
- Zones and the size (VSA-05o): with nothing chosen the row under the canvas types the layout's name and size (`resize`: 16 to
  16384, refused when a zone would lie outside). `chosen` (a box) and `chosenZone` clear each other. `addZone`, `placeZone` (whole
  units, inside the canvas; its boxes go along; on a stage refused when boxes would overlap), `renameZone` (boxes follow the name),
  `removeZone` and `setZone` keep every box's place on the canvas. A zone is drawn dashed over the boxes, its tag chooses and drags
  it, its handles size it (`inside(keepsSize: false)` clips at the edge); zones do not snap. Typed places stay on the canvas, also
  for a box in a zone. Tried by hand in `tests/manual/runs/2026-12-21-VSA-05o.md`; FIX-47 to FIX-50 are what it left, fixed in #56 and #57. The type panel's labels keep
  one line and the font menu is at most 220 points wide (FIX-50); where scroll bars stay, *Down* is cut (FIX-52).
- The rail's *Songs* (⌘2) puts `SongsPage` in the middle (SNG-04): a field that sends `search` at every change (`Command.search`),
  ↓ ↑ in it move `UIState.song` through `EngineState.picking`, Esc empties it; the state's `found` (`EngineState.found`) in the engine's order, the
  chosen one with a blue edge; `songsNote` says why a list is empty. The engine searches; the page holds no search logic.
  Tried by hand in `tests/manual/runs/2026-12-21-VSA-04c.md`. Return puts the keys in the open song's text.
- The song editor (SNG-05, 01, 02, 03): a click or ↓ ↑ goes through `UIState.go(.song)`, which asks as a layout does; the page then sends
  `open_song`, and `UIState.took` opens the answer as `UIState.songDraft`. `SongDraft` is pure and holds the engine's whole object (`base`);
  what was typed lies over it, so untouched and unknown fields go back as they came. Saved is what the last *Save* sent, once the `song`
  answer comes, never a state. Every change of `breaking` sends `break_song`; `EngineClient.broken` has the slides, labels, notes, headings
  and why *Save* would be refused, all the engine's. `UIState.type(in:)` is the only way to type: a song that was left takes nothing.
  `SongEditor.swift` is the page beside the 160 pt list; its chips drag as `SongDraft.Chip`, a type that is no text, so that one dropped
  on a text field puts nothing there. `SongDraft.saw` keeps the engine's opaque
  `known`, which goes back with the next text (SNG-02); *revert* returns to what went with the last *Save*. The page asks for
  new slides when `sung`, the song without it, changes.
  A field here reads `now`, not the `draft` the page was drawn with: one key behind, a `TextEditor` refills and its cursor jumps to the
  end. Notes are a `TextEditor` too, as Return in a `TextField` selects it all. Tried by hand: `tests/manual/runs/2026-12-28-VSA-04f.md`.
  About 20 ms from a key to the slides (SNG-05). The keys go to the text by AppKit (`KeysInText`): `@FocusState` did not reach a text view
  that is new in the same turn on CI's macOS 15, where the next key could have been GO (FIX-41).
- *New song* (SNG-15) under the list of the *Songs* page: `UIState.go(.newSong(.new(title:)))` with `EngineState.newTitle`, what was
  searched and not found. `SongDraft.isNew` until its *Save* is answered: *Save* is on with nothing typed, leaving asks only for what is typed.
  `engine.titleNotes` (a title that is there) stands at the label *Title*. It has no shortcut.
- *Import…* (SNG-10) beside *New song*: `UIState.importing`, a `SongImport`, is there from the choosing until *Cancel* or *Done*, and `MainScreen` shows
  `ImportPage` in place of `SongsPage` while it is. `SongImport` is pure: what was found, what is chosen, the texts side by side. The app gives
  paths, the engine reads. Only messages with its own `id` are heard; *Read again* takes a new one. *Quit* waits for a saving
  (`Quitting.imported`, 60 s), and lets the operator choose when it fails. Pictures: `CMVERSE_IMPORT_PICTURES=<folder that is there>`.
- `Desk` cannot drag, click what can be dragged (the mouse down may never return), open a menu, an alert or the colour panel: what needs
  those is in `tests/manual/layouts-page.md` and `song-editor.md`.
- *Black*, the clears and *Restore* (LIV-06, 07, 08): keys of the bottom bar, `KeyButton` red when armed; F1, F2 and `.` in `LiveKeys`, F1 and F2 also
  while a text is typed. `EngineState.covers(screen)` is what a preview says; `Mark.cleared` is red where `.live` is green. On a Mac whose
  function keys do its brightness, F1 needs `fn`: a setting of the Mac.
- *Update live* (LIV-09) is there while the state's `changed` is true, at the right end of the row above the keys, on every page; `updateOff` when
  the slide is gone.
- *Add to service* (⌘Return, SVC-17) and *Show now* (⇧⌘Return, LIV-03) on the *Songs* page; `chosenOff` says why both are off, `addOff` for the first. The second sends `show_song`. `EngineState.offList` is that item, in no list of the service: `item(_:)`, the
  middle, the GO block and the part keys use it; what is past and what cannot be removed go by `servicePlace`.
- The daemon is started when the connection is refused and at no other moment. No pid file and no adopting, unlike CMDMX: one that runs
  is simply connected to, and it lives on when the app goes.

## Try it
- `scripts/try.sh` builds the app and the daemon and opens them on a service of made-up songs (`scripts/try.json`); `scripts/try.sh stop` stops
  both. What follows goes to the app: `--port 7461`, `-dayTheme YES`.
- The first song of `scripts/try.json` has a made-up Dutch translation: *Two languages* in the status bar shows it in the room.
- `CMVERSE_PICTURES=<folder> swift test --filter WindowTests` writes what the tests saw as PNGs.

## For the next builds
- `LookTests` reads the sources: colours, fonts, `.opacity`, `.disabled` only in `Theme.swift`, literal words only in `Words.swift`, no `.plain`
  button (SwiftUI dims its label by itself, on top of UI-13's 30 %), no shadow, gradient or animation.
- `Desk` in the tests is a window nobody sees, with `click(x, y)`: AppKit gives clicks only to a window that is there, so it stands far off
  every display.
- URLSession drops a web socket that is silent for `timeoutInterval` and refuses messages over 1 MiB; both are set in `EngineClient`.
- The first text field is the title of a new heading, in an alert: a sheet, so the live keys leave it alone.
- `live.index` counts in the slides the state has now, also after an edit or a new break of what is live (LIV-09). With `gone` no
  slide is marked live, `now` has the title and the words that are on (`words`, UI-10), and the engine's line is in the status. `piece` says which of the slides of a part
  beside the arrangement. The Delete key for *Remove* comes with undo (ENG-10, `DECISIONS.md`).
- The *Songs* page lists `found` (FIX-64) in a `LazyVStack`: a `VStack` made 10 000 rows at every key (FIX-152). `songs` is there for its titles only;
  when the state loses it (FIX-153) nothing else needs it.
- Menus, the alert and dragging cannot be clicked by `Desk` (a menu holds the run loop); they were tried by hand on the bundle. A row of
  the service is a tap, not a `Button`: on the Mac a button keeps a drag from starting, which only that try showed.
- *Identify* on every display row and *Test picture* on every output row (OUT-02, OUT-08), off with `identifyOff` and `testOff`;
  `Standing.test` says *Test picture* in amber unless the output is worse. Clicked with the HP on 2026-12-22.
- A `.help` on a view takes the place of that of every view in it, also when it is empty (FIX-82): never on a row with a control that can be
  `off`. `Desk.helpTags(in:)` reads the tags as AppKit asks for them, without the pointer.
- The editor's menus and number fields were seen in a picture of the tests, not clicked: `Desk` cannot open a menu. They were clicked
  by hand on 2026-12-22 (`tests/hardware/runs/2026-12-22-VSA-05h.md`).
- VSA-09: an item's signals (UI-07) and keys that can be changed (UI-12).
- A part beside the arrangement has no cell: the GO block and the item say its name. A key brings it.
- `--output` and `--output-arg` go to the daemon as `--file` and `--data` do; `scripts/try.sh` at the root uses them.
- The main window's close goes through `QuitOnClose`, found in `Root.onAppear` by the identifier that SwiftUI gives `main`.
- The click on a picture and the large window were tried by hand on the bundle; `Desk` cannot open a SwiftUI window.
- VSA-13: VoiceOver names are there, but nobody has listened to them.

## Checks
`swift build`, `swift test` (about a minute: it draws some eighty windows in memory), `scripts/bundle-app.sh debug`, then
`../../scripts/check-brand.sh`. Run the tests as one: three `xctest` processes at once failed three tests on pixels, as they
probably share the setting `dayTheme`. The icon in `brand/` is a copy from the brand repo (BRD-01); the bundle script stops without it.
