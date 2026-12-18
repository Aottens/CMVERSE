# app — State

What is true now, for the next build. History is in git.

## Now
- The app runs a service: GO, Back, a click on a slide, the keys (LIV-01, 02, 04) and *Prepare* (UI-09). What is not built is there, off, with
  *Not built yet* in its help tag.
- `Theme.swift` (colours, type, `off()`, `FlatButton`), `Words.swift` (every word on screen), `EngineState.swift` (the contract, and what the
  window shows of it as pure functions), `EngineClient.swift` (the connection, `Command`, `send`), `UIState.swift` (what is looked at and chosen
  in this window), `LiveKeys.swift` (the keys), `DaemonLauncher.swift`, `MainScreen.swift` (`Zones`, status bar, rail), then a file per zone:
  `ServiceZone`, `SlidesZone`, `ScreensZone`, `BottomBar` (with the GO block). `Controls.swift`: the small parts.
- The service is edited from its `+` and each row's right-click menu (a song, a heading, a blank; move up, down; remove), and
  by dragging rows (SVC-13, 14). Where an item lands is worked out by pure functions in `EngineState` (`adding`, `moved`,
  `dropped`, `removeOff`); the app chooses a new item's id. An edit of another item keeps *Prepare*'s choice.
- A click on an item only looks at it; from then on the middle stays there until *Go to live*, or until that item is live.
- The daemon is started when the connection is refused and at no other moment. No pid file and no adopting, unlike CMDMX: one that runs
  is simply connected to, and it lives on when the app goes.

## Try it
- `scripts/try.sh` builds the app and the daemon and opens them on a service of made-up songs (`scripts/try.json`); `scripts/try.sh stop` stops
  both. What follows goes to the app: `--port 7461`, `-dayTheme YES`.
- `CMVERSE_PICTURES=<folder> swift test --filter WindowTests` writes what the tests saw as PNGs.

## For the next builds
- `LookTests` reads the sources: colours, fonts, `.opacity`, `.disabled` only in `Theme.swift`, literal words only in `Words.swift`, no `.plain`
  button (SwiftUI dims its label by itself, on top of UI-13's 30 %), no shadow, gradient or animation.
- `Desk` in the tests is a window nobody sees, with `click(x, y)`: AppKit gives clicks only to a window that is there, so it stands far off
  every display.
- URLSession drops a web socket that is silent for `timeoutInterval` and refuses messages over 1 MiB; both are set in `EngineClient`.
- The first text field is the title of a new heading, in an alert: a sheet, so the live keys leave it alone.
- VSA-04: an edit of a song or slides changes the live item's slides; then `live.index` no longer counts in what the app sees
  (`subprojects/engine/STATE.md`), and the marks, what is past and how far it is need the place from the core. The Delete key for
  *Remove* comes with undo (ENG-10, `DECISIONS.md`).
- VSA-12: the `+`'s Song menu lists every song of the library (`songs`); adding by typing replaces it.
- Menus, the alert and dragging cannot be clicked by `Desk` (a menu holds the run loop); they were tried by hand on the bundle. A row of
  the service is a tap, not a `Button`: on the Mac a button keeps a drag from starting, which only that try showed.
- VSA-05: the state of each output; `output` in the contract is one for all and the window does not show it yet.
- VSA-09: an item's signals (UI-07) and keys that can be changed (UI-12).
- A part beside the arrangement has no cell: the GO block and the item say its name. A key brings it.
- VSA-03d: `Command.quit` is there, without a button. After sending it the app must start no daemon again, or *Quit* is undone at once.
- `--output` and `--output-arg` go to the daemon as `--file` and `--data` do; `scripts/try.sh` at the root uses them.
- VSA-03d: the screens are text at its place, in a size that fits; the real pictures replace `ScreensZone.Picture`, and those of the cells.
- VSA-13: VoiceOver names are there, but nobody has listened to them.

## Checks
`swift build`, `swift test` (about a minute: it draws some eighty windows in memory), `scripts/bundle-app.sh debug`.
