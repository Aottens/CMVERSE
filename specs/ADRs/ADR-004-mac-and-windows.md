# ADR-004 — All of CMVERSE on Mac and Windows, the Mac first

Status: **proposed** 2026-12-16; approved by merging its PR. Changes ADR-001 (the output and the app) and replaces ADR-003.

## Context
The owner: the whole of CMVERSE runs on Mac and Windows in the end, screens included; macOS is released first. And the core
stays in Rust, as in CMDMX. ADR-001 made the output and the app in Swift, which runs on the Mac only, and ADR-003 gave
Windows a separate editor. Nothing of either is built yet.

## Decision
1. **The core and the daemon stay in Rust** (owner). What differs per system, such as MIDI and where files live, sits behind
   one small piece each. The engine's tests run on Windows in CI from the first build of the daemon.
2. **The output is one Rust program** too, drawing with wgpu (Metal on the Mac, Direct3D or Vulkan on Windows), as
   CMDMXVIZ does through Bevy. Text is laid out by one Rust library on both, so with the same font a line breaks at the
   same place. Playing video, SDI and placing a window on a display get a piece per system: AVFoundation and Media
   Foundation, and the owner's CM-NDItoSDI code for DeckLink.
3. **The app** is either one app for both, or SwiftUI on the Mac and another on Windows. SPK-05 makes the main window as a
   shared app, the owner lays it beside CMDMX and chooses. Until then no window is built (VSA-03 waits for it).
4. **Windows comes in two steps:** preparing, without outputs, in phase 2; driving screens after phase 3.

## Alternatives considered
- **Swift for the output now, another one for Windows later** (ADR-001). The safest for video and text on the Mac. Not
  chosen: the hardest part would be written, tested and kept equal twice.
- **C++ and Qt for everything.** Proven on both. Not chosen: the owner wants Rust, and the show-proof rules lean on it.
- **The Mac app on Windows through a layer.** SwiftUI does not exist there.

## Consequences
- Video is the risk: handing a decoded picture to wgpu without copying it goes through a part of wgpu that still changes
  (`docs/research/screens-and-formats.md`). SPK-02 tries it before VSA-02. When it fails, the output on the Mac is Swift
  as in ADR-001, and the contract with the daemon stays the same. Automatic breaks on Windows are then *about* again (WIN-05).
- Nothing in the core, the contracts or the files may name something that only a Mac has.
- The rules for Swift in `CLAUDE.md` become those for Rust; the output gets its own crates, apart from the engine's.

## Reversal trigger
SPK-02 cannot loop a video without a gap or stay within ENG-03 in Rust on the Mac.
