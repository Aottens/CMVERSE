# CMVERSE — Product requirements

Status: **proposed** 2026-12-16 (SPC-01, CMDMX's IDEA-87). The owner approves by merging its PR (gate 1).
Research: `docs/research/presentation-apps.md`, `docs/research/screens-and-formats.md`.

## 1. In one paragraph
CMVERSE puts songs, slides, video and messages on every screen: the room, the stream and the stage, each in its own
layout. The operator builds the service from one song database, presses **Go** and sees at every moment what each screen
shows and what comes next. It looks and handles like CMDMX. It runs without CMDMX; when both run, a chorus brings its
light along.

## 2. Users
- **The operator:** often a volunteer, once a month, with sixty people watching. Needs: what is live, what is next, one
  large button, and a way back from a mistake.
- **The builder:** makes layouts, looks and screens once, and the service during the week. Needs speed and precision.
- **The musicians and the speaker:** read the stage screen from ten metres.

## 3. What makes it worth building
1. **One system.** Song, screen and light know the same song, the same verse. Nobody else offers more than loose MIDI.
2. **Calm under pressure.** Editing never changes a screen. Every mistake has one key back.
3. **One song database for all computers**, that keeps every edit. The weak spot of every program in the research.
4. **Fast.** Any song on screen in three seconds from the keyboard, the next slide within two frames.

## 4. Phases
### Phase 1 — A whole service on CMVERSE
Finish line: a real service from the first slide to the last, with nothing else running for the screens (VSA-10).
| Module | What | Spec |
| --- | --- | --- |
| Engine | Processes, state, speed, recovery | `engine.md` ENG |
| Songs | Database, search, editing, arrangements, imports | `songs.md` SNG |
| Service | The order of service | `service.md` SVC |
| Layouts and looks | What a slide looks like, per screen | `layouts.md` LAY |
| Live | Go, layers, black, logo, messages, countdown | `live.md` LIV |
| Media | Images, looping backgrounds, video with sound | `media.md` MED |
| Outputs | Screens, displays, NDI, the stage | `outputs.md` OUT |
| Links | Keys, MIDI, OSC; the light with the song | `links.md` LNK-01..06 |
| The app | Look and feel, the main window | `ui.md` UI |

### Phase 2 — Connected
Blackmagic SDI (`outputs.md` SDI), ATEM, a second Mac on one song database, a phone remote, the deeper link with CMDMX
(`links.md` LNK-07..11).

### Phase 3 — Projectors
Corner pin, edge blend, masks and test patterns (`projectors.md` PRJ). A wide picture over several projectors that share
one output, through a splitter that blends, already works in phase 1: it is one wide screen.

The criteria of phases 2 and 3 are written now so that phase 1 does not build them out. They are looked at again, with
what was learned, when their phase is planned.

## 5. Order
- The specs, the harness and the trials (SPK) can go on now. The builds of phase 1 start after the first service on CMDMX
  (owner, 2026-12-16), unless the owner says otherwise: there is one tester for both.
- **First the risks:** three small trials on the real Mac decide what the specs may promise (`BACKLOG.md`, SPK-01..03).
- Then thin slices: each one can be run. The first is a song on one display with Go.

## 6. Not now
Bible translations in the program (licences; paste the text), PowerPoint import, Planning Center, timecode, animated
text, recording or streaming, Windows, a web editor. Each is an idea when the owner asks for it.

## 7. Questions for the owner
Each has a recommendation. Merging the PR accepts them, unless the owner says otherwise.
1. **The name CMVERSE.** *Recommended* as working name: no known product found under it; cmverse.com and .nl are taken by
   others. Changing it is cheap until the first release.
2. **The structure of ADR-001:** a Rust engine, a Swift output, a Swift app. *Recommended.*
3. **Which Macs.** *Recommended:* macOS 14 and later, Apple silicon and Intel, so that an older Intel Mac can still run it
   after an upgrade of macOS. Only Apple silicon is less work to test.
4. **Is SDI needed for the first service?** *Recommended:* no. NDI with transparency (OUT-06) into CM-NDItoSDI gives fill
   and key to the mixer. If that app does not hold up, SDI moves to phase 1.
5. **ProPresenter import in phase 1** (SNG-10). *Recommended:* yes, reading only, or nobody can switch.
6. **What a song shows about its rights** (SNG-08). *Recommended:* title, authors, copyright and the church's licence
   number, small on the first slide, switchable. The owner asks CCLI what is required.
7. **A lower third on the stream beside full text in the room** (LAY-11). *Recommended:* the stream shows the slide in
   pieces and Go walks through them while the room stands still. It costs one more press per slide. The other way is
   smaller text on the stream, which each look can choose.
8. **Licence and price** of the family: open in CMDMX too (its IDEA-21). Nothing has to be decided to start building.
