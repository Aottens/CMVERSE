# ADR-001 — Three processes: a Rust engine, a Swift output, a Swift app

Status: **approved** 2026-12-16 with the first specs (#1). Three processes, the Rust engine and
the SwiftUI app stand; the language of the output changed in ADR-004.

## Context
During a service the screens must never go black, freeze or show the desktop. The program needs a song database, fast
search, MIDI, OSC and the network; text and video on Metal; NDI and DeckLink; and an app that looks like CMDMX.

## Decision
1. `cmverse-daemon` (Rust) holds the library, the service and the live state, and talks to the outside.
2. `cmverse-output` (Swift, Metal) draws one scene per screen, plays media and keeps the last picture.
3. `CMVERSE.app` (SwiftUI) is a client without logic.

## Alternatives considered
- **All in Swift, with the output as a second process.** One language and one build, and Xcode is on the owner's Mac, so
  Swift tests are possible. Not chosen: CMDMX's tested Rust code for MIDI, OSC, IPC, the login and the show-proof lints
  is the largest head start there is, and Swift stops the program on a wrong index or a forced optional.
- **One process.** Least work. Not chosen: an app that hangs takes the screens with it.
- **Everything drawn in Rust (wgpu).** Portable. Not chosen: Core Text, AVFoundation, ProRes and colour management on
  macOS would have to be rebuilt or bridged.
- **A web stack (Electron), as FreeShow.** Fast to build. Not chosen: latency, memory, and it would not be CMDMX's app.

## Consequences
- Two contracts to keep: app ↔ daemon and daemon ↔ output, each in an `INTERFACE.md`.
- macOS only for the screens and the app.
- NDI and DeckLink libraries are not ours: loading them in a notarised app needs an entitlement to decide (`outputs.md`).

## Reversal trigger
The daemon and the output turn out to exchange so much per frame that the split costs latency the owner can see.
