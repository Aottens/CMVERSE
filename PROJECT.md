# CMVERSE

A live presentation program for Mac and Windows, the Mac first: songs, slides, video and messages on every screen in the room, on the stream and
on the stage. It looks and feels like CMDMX, works complete on its own, and works together with CMDMX when both run.

CMVERSE is a working name (owner may still change it): *verse* as in a song, in the family of CMDMX and CMDMXVIZ.

## Client / Stakeholder
- Owner: Colourmotion. Product owner, reviewer, hardware tester.
- Users: the person at the screens computer, often a volunteer; the technician who builds the layouts and the screens.
  Churches first, events as well.

## The first venue
The owner's church is where CMVERSE is tried first. It is the playground, not what orders the design: every criterion is
written for any user and any venue (owner, 2026-12-16; as in CMDMX).

## The ecosystem (owner, 2026-12-16)
CMDMX (light), CMDMXVIZ (3D) and CMVERSE (screens) are complete programs that each run without the others. A user
adopts the whole system or only a part of it. So CMVERSE never needs CMDMX to start, to open a file or to run a service,
keeps its own data, and its links also work with other makers' products over MIDI, OSC and NDI.

## What matters most to the owner
Blackmagic, NDI, several screens, one central song database, screen formatting and layouts, ease of use, speed, edge
blending and corner pin per projector, and the link with CMDMX.

## Scope by phase (`specs/PRD.md`)
The phases are the order of building. The first service at the owner's venue is after phase 3, because it uses all
of it today.
- **Phase 1, a whole service on CMVERSE:** songs, the service list, layouts per screen, live running, images and video,
  displays and NDI, messages out to CMDMX and others.
- **Phase 2, connected:** Blackmagic SDI with fill and key, ATEM, a phone remote; the library in OneDrive or Google Drive, an
  app on Windows to prepare with, Planning Center, PowerPoint.
- **Phase 3, projectors:** corner pin, edge blending, masks, test patterns.
- **Phase 4, Windows complete:** the screens, outputs and projectors on Windows too.

## Out of scope
- Planning people and rehearsals, sheet music, streaming or recording the picture, a video mixer.
- Linux.

## Stack
- `subprojects/engine/`: Rust. Songs, service, live state, imports, control, the daemon (ADR-001).
- `subprojects/output/`: Rust and wgpu, with a small piece per system for video (ADR-004, after SPK-02). Draws the screens
  and holds the last picture.
- `subprojects/app/`: renders state and sends commands; no presentation logic. One app for Mac and Windows or SwiftUI on
  the Mac: the owner chooses after SPK-05 (ADR-004).

## Reference material
- The harness and the look come from CMDMX: <https://github.com/Aottens/CMDMX>.
- CM-NDItoSDI, the owner's own app: NDI in, DeckLink fill and key out. The start of the SDI output (`outputs.md`).
- Field research: `docs/research/presentation-apps.md`, `docs/research/screens-and-formats.md`.

## Status
See `STATE.md`.
