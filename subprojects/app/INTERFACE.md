# app — Interface

## Consumes
- The daemon's `state` message (`subprojects/engine/INTERFACE.md`), whole, on connecting and after every change. The app keeps the last one
  and draws that. Keys, messages and item kinds it does not know are skipped. A `v` other than 1 is named and not drawn.
- The daemon's `picture` messages: the last one of each screen on this connection, shown while the state has an `output` (UI-11).
- The daemon's `layout_picture` messages: the last one of each layout on this connection, under the Layouts page's canvas (LAY-08).

## Publishes
- The live commands of the same contract: `go`, `back`, `slide` and `part`, the edits `add`, `move` and `remove` (SVC-13, 14), and `quit`
  after UI-14's question (UI-18), the layout editor's `draw_layout`, `layout` and `remove_layout` (LAY-08), and the *Songs* page's `search`
  at every change of its field (SNG-04). Only
  while a state of version 1 is there; a command that cannot go out is dropped, never kept for later.

## Owns
- What the operator looks at and has chosen with *Prepare*, and the song chosen on the *Songs* page (`UIState`). The engine never
  hears of it.
- The id of an item it adds, and where an added, moved or dropped item lands, as "after this item" (SVC-13, 14).
- Which key was typed, and when a part's letter and number are complete (LIV-02). Which slide that is, is the engine's.
- The window, the theme (kept on this Mac) and the words on screen: one file, `Words.swift`, so that Dutch can be added (UI-16).
- What is wrong with the connection, in plain words, beside the daemon's own `messages`.
- Starting `cmverse-daemon` from its own bundle when nobody listens on the port, and again when it stopped, after 2, 4, 8, 16 and then
  30 s. Its output goes to `~/Library/Logs/CMVERSE/daemon.log`.

## Does not do
- Stop anything but by *Quit* (UI-18): a crash, a hang or a kill leaves the daemon and what is on the screens as they are (ENG-05).
- Presentation logic: what is live, what Go brings and what a screen shows come from the state. If it is decided here, it is a review failure.
- Draw what a screen looks like: it shows the output's pictures (LAY-10).

## Arguments
`--port <n>` (7330), and `--file <path>` and `--data <folder>`, which go to the daemon the app starts. An engine that runs already keeps
its own.

## Environment
macOS 14 or later, Apple Silicon or Intel. Built with SwiftPM, no `.xcodeproj`. `swift test` needs Xcode.
