# CMVERSE — Architecture

Approved 2026-12-16 with the first specs (ADR-001). Mac and Windows, the Mac first (ADR-004).

```
        ┌──────────────────────────────┐
        │ CMVERSE, the app             │  shows state, sends commands
        └──────▲───────────────┬───────┘
         state │  WebSocket    │ commands
               │  JSON, local  │
        ┌──────┴───────────────▼───────┐      MIDI, OSC, (phase 2) CMDMX,
        │ cmverse-daemon (Rust)        │◄───► ATEM, Stream Deck, phone,
        │ core: songs, service, live   │      Planning Center
        │ import · control · library   │──► library.sqlite, backups
        └──────────────┬───────────────┘      ⇅ the library folder (OneDrive, Drive) ⇄ other computers
                scenes │ ▲ acks, player state, screens found
                       ▼ │
        ┌────────────────┴─────────────┐      displays (HDMI, DisplayPort)
        │ cmverse-output (Rust, wgpu)  │────► NDI
        │ draws, plays, holds          │      (phase 2) DeckLink fill + key
        └──────────────────────────────┘
```

## Why three processes
- **The screens outlive everything else.** `cmverse-output` draws what it was last told. If the app or the daemon
  stops, the picture and a playing video stay; when they are back, they take over what is on screen.
- **The app can be restarted during a service** without anyone in the room seeing it.
- **Logic is tested without a screen.** What is on each screen is decided in `cmverse-core`, a pure function of the
  library, the service, the look and the commands. The output only draws scenes.

## Subprojects
- `subprojects/engine/`
  - `cmverse-core`: pure. Songs, arrangements, slides, service, layouts, looks, live state, scenes. No I/O, no clock.
  - `cmverse-import`: pure readers (text, ChordPro, OpenLyrics, OpenSong; later ProPresenter) and the comparing with a library. Bytes in,
    songs and what was not understood out.
  - `cmverse-control`: pure. MIDI and OSC encode, decode and mappings.
  - `cmverse-daemon`: the only Rust crate with I/O: SQLite, sockets, MIDI, files, the watch over the output process. It measures
    slide breaks with `cmverse-draw`'s text layout, so that they are what the screens can hold (SNG-06).
- `subprojects/output/`: one scene per screen in, pictures out; `cmverse-draw` is the part without a window or GPU, `cmverse-output` the program. Text and drawing in Rust with wgpu; displays, windows and video through
  a piece per system, its `src/system/` (ADR-004). NDI and DeckLink are loaded at run time; without them those outputs are unavailable and all else works.
- `subprojects/app/`: the operator's app. SwiftUI on the Mac, built as CMDMX's. Windows gets its own
  in phase 4, to prepare with (WIN) and to drive screens; its kind is chosen once for CMDMX and CMVERSE (ADR-004).

## Cross-cutting
- **A scene** is everything one screen shows: layers with their resolved text, style, media and transition. The daemon
  sends the current scene and, ahead of time, the next one, so the output can prepare it (`engine.md`).
- **Time** comes into the core as a parameter.
- **References, not copies:** a service points at songs and layouts; an edited song is right everywhere.
- **The library** is a folder of edits that never change, shared by any sync program; each computer has its own database
  built from it (ADR-002). Media files are only on the Mac that drives the screens.
- **Code from CMDMX** (MIDI and OSC, the IPC server, the login for a second Mac) is copied with its origin noted. A
  shared crate is made when the same fix is needed twice, not before.
