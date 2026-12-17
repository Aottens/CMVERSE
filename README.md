# CMVERSE by Colourmotion

A live presentation program for Mac and Windows, the Mac first: songs, slides, video and messages, each screen in its own layout. In the room, on
the stream and on the stage. It belongs to [CMDMX](https://github.com/Aottens/CMDMX), looks and handles like it, and runs
complete without it.

![Sketch of the main window](specs/ux/main-screen.png)

*A sketch: there is no program to download yet.*

## Status
The specs are approved and the first code is there: the engine's core knows what each screen shows and handles Go.
Nothing can be run yet. Next for the engine is the background program that the app talks to (VSA-01c).
The program that draws the screens will be written in Rust: a trial on a real Mac showed that it can.
It comes next too, with the first song on a screen (VSA-02). Two more trials follow: one app for Mac and
Windows (SPK-05), and whether two displays refresh in step, which edge blending needs (SPK-01).
The first service at the owner's own venue comes when all three phases are built.

## What it will do
- **Songs:** one database in your own OneDrive or Google Drive, found by any word, right in every service.
- **Preparing:** at home on a Mac or Windows, from a Planning Center plan, with PowerPoint files.
- **Live:** one GO button, a clear per layer, Black and Logo, and one key back from every mistake.
- **Screens:** a layout per screen, a lower third for the stream, the next line for the stage, wide pictures.
- **Outputs:** displays and NDI with transparency; later Blackmagic SDI with fill and key.
- **Projectors**, later: corner pin, edge blending, masks.
- **Light:** every verse and chorus can send MIDI and OSC, to CMDMX or any other desk.

## Layout
| Path | What |
| --- | --- |
| `specs/` | Product requirements, module specs with numbered criteria, ADRs, the sketch |
| `subprojects/engine/` | The engine, in Rust: `cargo test` runs it |
| `docs/research/` | How other programs do it, with sources |
| `scripts/` | Tracking check, risk gate and dashboard (Python, ported from CMDMX) |
| `trials/` | Small programs that answered a question; each goes when the real thing is there |
| `tests/` | Scenarios for the engine, checklists and runs |

How we work: `CLAUDE.md`. How it will be built: `ARCHITECTURE.md`.

## Licence
To be decided. Until then all rights are reserved by Colourmotion.

NDI® is a registered trademark of Vizrt NDI AB. ProPresenter, Blackmagic Design, DeckLink, UltraStudio and ATEM are
trademarks of their owners; this project is not connected to them.
