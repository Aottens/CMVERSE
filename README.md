<h1><picture>
<source media="(prefers-color-scheme: dark)" srcset="subprojects/app/brand/lockup-dark.svg">
<img src="subprojects/app/brand/lockup.svg" alt="CMVERSE by Colourmotion" width="360">
</picture></h1>

A live presentation program for Mac and Windows, the Mac first: songs, slides, video and messages, each screen in its own layout. In the room, on
the stream and on the stage. It belongs to [CMDMX](https://github.com/Aottens/CMDMX), looks and handles like it, and runs
complete without it.

![Sketch of the main window](specs/ux/main-screen.png)

*A sketch: there is no program to download yet.*

## Status
GO in the Mac app changes the picture full screen on a second display, on a made-up service; `scripts/try.sh` opens it.
Items of the service are added, moved and removed in the app, also while live, and the screens stay as they are.
Several screens go to several outputs; the Screens page sets the routes, identifies displays and shows a test picture.
Black, clears and Restore work with the stage still on; a corrected text or a song off the list goes on at once.
Looks are chosen live, songs break into slides that fit, in two languages; the stage has next, note and chords.
A wide room is drawn sharp and cut for a splitter; the Layouts page makes layouts, their type, size and zones.
The library is on this Mac, copied daily, each edit a file too; songs are found, made, edited and imported.
An outsider ran a service in it. Next: undo (VSA-04h) or VSA-12. VSA-05e waits for a run with the splitter at the venue.

## What it will do
- **Songs:** one database in your own OneDrive or Google Drive, found by any word, right in every service.
- **Preparing:** at home in the browser on any computer; later from a Planning Center plan, with PowerPoint files.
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
| `scripts/` | `try.sh` opens the whole, `latency.sh` measures Go; tracking check, risk gate and dashboard (Python, from CMDMX) |
| `tests/` | Scenarios for the engine, checklists and runs |

How we work: `CLAUDE.md`. How it will be built: `ARCHITECTURE.md`.

## Licence
GPL-3.0-or-later with an exception for NDI and Blackmagic, see `LICENSE` and `LICENSE-EXCEPTION.md`. Copyright (C) 2026
Colourmotion. The bundled font Inter stays under the SIL Open Font License 1.1 (`subprojects/output/cmverse-draw/fonts/OFL.txt`).

NDI® is a registered trademark of Vizrt NDI AB. ProPresenter, Blackmagic Design, DeckLink, UltraStudio and ATEM are
trademarks of their owners; this project is not connected to them.
