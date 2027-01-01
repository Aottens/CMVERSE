# CMVERSE — Product requirements

Status: **approved** 2026-12-16 by merging #1 (SPC-01, CMDMX's IDEA-87).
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
3. **One song database for all computers**, Mac and Windows, in the cloud folder a church already has, that keeps every
   edit. The weak spot of every program in the research.
4. **Fast.** Any song on screen in three seconds from the keyboard, the next slide within two frames.

## 4. Phases
The three phases are the order of building, not three moments to switch. The owner's venue already runs everything named
here on its current program, so it switches once, **after phase 3** (owner, 2026-12-16). See *The switch* below.

Others may use CMVERSE from the end of phase 1 (VSA-15), **at their own risk** (owner, 2026-12-16). The download page, the
release notes and the About window say so: not yet proven in a real service, so keep the program you use now at hand.

### Phase 1 — A whole service on CMVERSE
Finish line: last Sunday's service from the first slide to the last on a Mac with its own monitors, away from the venue
(VSA-15).
| Module | What | Spec |
| --- | --- | --- |
| Engine | Processes, state, speed, recovery | `engine.md` ENG |
| Songs | Database, search, editing, arrangements, imports | `songs.md` SNG |
| Service | The order of service | `service.md` SVC |
| Layouts and looks | What a slide looks like, per screen | `layouts.md` LAY |
| Live | Go, layers, black, logo, messages, countdown | `live.md` LIV |
| Media | Images, looping backgrounds, video with sound, music | `media.md` MED |
| Outputs | Screens, displays, NDI, the stage | `outputs.md` OUT |
| Links | Keys, MIDI, OSC; the light with the song | `links.md` LNK-01..06 |
| The app | Look and feel, the main window | `ui.md` UI |

Also in phase 1, so in the first release (owner, 2027-01-01): **preparing at home in the browser**, songs and a service, with one file to and
from the Mac (IDEA-11, VSA-18). Its criteria are written when it is planned.

### Phase 2 — Connected
Blackmagic SDI (`outputs.md` SDI), ATEM, a phone remote and the deeper link with CMDMX (`links.md` LNK-07..11). And preparing
together: the library in OneDrive or Google Drive (`library.md` LIB), Planning
Center (`planning-center.md` PCO) and PowerPoint (`service.md` SVC-09..12). Media stay on the Mac at the venue.

### Phase 3 — Projectors
Corner pin, edge blend, masks and test patterns (`projectors.md` PRJ).

### Phase 4 — Windows
Everything on Windows that the Mac does, the screens included (owner, 2026-12-16; ADR-004), for whoever wants to run services on Windows.
Preparing there (`editor.md` WIN) moved here from phase 2, because the browser serves who prepares at home (owner, 2027-01-01). macOS is released first. Until
then nothing is built that only a Mac can do, unless it sits in a small piece of its own.

The criteria of phases 2 and 3, and WIN's for phase 4, are written now so that phase 1 does not build them out. They are looked at again, with
what was learned, when their phase is planned.

### The switch — the first service on CMVERSE (VSA-10)
This is about one venue, the owner's. It is where CMVERSE is tried first, not what it is designed for (owner, 2026-12-16).
- **Everything the venue uses now is there.** PAR-01 checks that before the switch, from the current program and its
  cabling, with `tests/hardware/service.md`. What is missing becomes a criterion only when other users need it too; what
  only this venue needs is solved at the venue.
- **One switch, with a way back.** The current program stays installed with the same service, and changing back is tried
  before, with a clock.

### Testing before the switch
Nothing of this replaces the current program, and it keeps a fault from waiting until the end:
- **At the desk,** after each phase: the service of the week beside the current program, compared slide by slide.
- **At the venue, outside a service:** one output at a time. SDI into a free input of the mixer after phase 2, the
  projectors on an evening of their own during phase 3.
- **A full rehearsal** with everything connected, at least twice, before the first service.

## 5. Order
- **CMVERSE is built beside CMDMX** (owner, 2026-12-16); it waits for nothing there.
- **The risks early:** six small trials decide what the specs may promise (`BACKLOG.md`, SPK-01..06). A trial comes before
  the build it decides: SPK-02 before VSA-02, SPK-04 before the library is shared
  (owner, 2026-12-21: not before VSA-04, whose storage works on one computer whatever SPK-04 finds). SPK-01 and SPK-03, edge blend and SDI, can stop the
  switch, so they are done during phase 1, not found out in phases 2 and 3.
- Then thin slices: each one can be run. The first is a song on one display with Go.

## 6. Not now
Bible translations in the program (licences; paste the text), timecode, animated text, recording or
streaming. Each is an idea when the owner asks for it.

## 7. Questions for the owner
Each has a recommendation. Merging #1 accepted them; the owner can change each one later.
1. **The name CMVERSE.** *Recommended* as working name: no known product found under it; cmverse.com and .nl are taken by
   others. Changing it is cheap until the first release.
2. **The structure of ADR-001:** a Rust engine, a Swift output, a Swift app. *Changed* 2026-12-16 (ADR-004): the
   engine and the output in Rust, the app in SwiftUI as CMDMX's, Windows with an app of its own (owner, 2026-12-17).
3. **Which Macs.** *Recommended:* macOS 14 and later, Apple silicon and Intel, so that an older Intel Mac can still run it
   after an upgrade of macOS. Only Apple silicon is less work to test.
4. **Edge blend and corner pin: in CMVERSE or in the projectors and the splitter?** *Recommended:* CMVERSE does
   it, for everyone (PRJ), and can leave it off where the projectors or a splitter already do it well.
5. **ProPresenter import in phase 1** (SNG-10). *Recommended:* yes, reading only, or nobody can switch.
6. **What a song shows about its rights** (SNG-08). *Recommended:* title, authors, copyright and the church's licence
   number, small on the first slide, switchable. The owner asks CCLI what is required.
7. **A lower third on the stream beside full text in the room** (LAY-11). *Answered* 2026-12-16: each
   screen has its own layout and shows the whole slide; one Go for all. No pieces.
8. **Windows** *Answered* 2026-12-16: all of CMVERSE on Windows too, the Mac first (ADR-004).
9. **The library as a folder of edits** (ADR-002). *Recommended:* yes, in the OneDrive or Drive of the church, not of a person.
10. **The inbox** (LIB-10): media live only at the venue, and what someone adds at home passes through the cloud folder for a
    few days. *Recommended:* yes, or nobody can add a speaker's PowerPoint from home.
11. **Planning Center: reading only** (PCO-02). *Recommended:* yes, until its plans are in order.
12. **Licence and price** of the family: open in CMDMX too (its IDEA-21). Nothing has to be decided to start building; the
    licence has to be before the first public release, after phase 1.
