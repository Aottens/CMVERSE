# CMVERSE by Colourmotion

A live presentation program for Mac and Windows, the Mac first: songs, slides, video and messages, each screen in its own layout. In the room, on
the stream and on the stage. It belongs to [CMDMX](https://github.com/Aottens/CMDMX), looks and handles like it, and runs
complete without it.

![Sketch of the main window](specs/ux/main-screen.png)

*A sketch: there is no program to download yet.*

## Status
The specs are approved and the engine runs: a program in the background that holds a service, handles Go, tells an app
and the program that draws what each screen shows, and opens where it was after a power cut, with black screens.
The app for the Mac runs a service: GO, any slide by a click, keys, and a switch to choose first. It shows text only.
The program that draws puts a slide over a looping video on a display, full screen; the run on a second display is
to do (VSA-02b). Next Go brings the first song on a screen (VSA-02c), and then the two restart each other (VSA-01g).
Still to try: whether two displays refresh in step, which edge blending needs (SPK-01).
The first service at the owner's own venue comes when all three phases are built.

## What it will do
- **Songs:** one database in your own OneDrive or Google Drive, found by any word, right in every service.
- **Preparing:** at home on a Mac or Windows, from a Planning Center plan, with PowerPoint files.
- **Live:** one GO button, a clear per layer, Black and Logo, and one key back from every mistake.
- **Music:** playlists of your own files, before, after and during a service.
- **Screens:** a layout per screen, a lower third for the stream, the next line for the stage, wide pictures.
- **Outputs:** displays and NDI with transparency; later Blackmagic SDI with fill and key.
- **Projectors**, later: corner pin, edge blending, masks.
- **Light:** every verse and chorus can send MIDI and OSC, to CMDMX or any other desk.

## Layout
| Path | What |
| --- | --- |
| `specs/` | Product requirements, module specs with numbered criteria, ADRs, the sketch |
| `subprojects/engine/` | The engine, in Rust: `cargo test` runs it |
| `subprojects/output/` | The program that draws the screens, in Rust: `cargo test` measures its pictures, `scripts/try.sh` shows one |
| `subprojects/app/` | The Mac app, in SwiftUI: `scripts/try.sh` there opens it |
| `docs/research/` | How other programs do it, with sources |
| `trials/` | Small trials that are thrown away after their choice |
| `scripts/` | Tracking check, risk gate and dashboard (Python, ported from CMDMX) |
| `tests/` | Scenarios for the engine, checklists and runs |

How we work: `CLAUDE.md`. How it will be built: `ARCHITECTURE.md`.

## Licence
To be decided. Until then all rights are reserved by Colourmotion.

NDI® is a registered trademark of Vizrt NDI AB. ProPresenter, Blackmagic Design, DeckLink, UltraStudio and ATEM are
trademarks of their owners; this project is not connected to them.
