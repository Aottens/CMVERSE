# CMVERSE — State

The handoff, one screen: what is true now, what is next, what waits for whom. No history: what was built is in
`BACKLOG.md`. See it live with `scripts/dashboard.py`. `scripts/check-tracking.py` fails CI when this file drifts from
`BACKLOG.md` (`specs/modules/tracking.md`).

## Now
- The engine runs: the daemon holds a service from a test file, takes Go, Back and jumps from an app and says in plain
  words what is wrong. It saves where the service is, and after a power cut opens there with black screens.
- What it tells the program that draws, and hears back, is fixed too (`subprojects/engine/INTERFACE.md`), tried with a
  fake one.
- The output puts a slide and a looping video on a display, full screen, with nothing of the Mac on it
  (`subprojects/output/STATE.md`). It is not connected to the engine yet.
  Try it with `subprojects/output/scripts/try.sh`.
- The Mac app runs a service: GO, Back, any slide by a click, the keys and *Prepare*; the window follows what is live.
  It is not connected to the output yet, so nothing is on a display. Open it with `subprojects/app/scripts/try.sh`.
- The specs of all three phases are approved.
- CMVERSE is designed for every user; the owner's church is where it is tried first, after phase 3 (`specs/PRD.md`, 4).
- Others may use it from the end of phase 1, at their own risk (`specs/PRD.md`, 4).
- The Mac app is SwiftUI, built as CMDMX's; Windows gets its own app, chosen once for both programs (owner, ADR-004).
- CMVERSE is built beside CMDMX and waits for nothing there.
- A green PR merges by itself; amber is fixed first, red is the owner's (`specs/modules/autoreview.md`).

## Next
1. VSA-02c: Go changes the display, which brings the first song on a screen.
2. VSA-01g: daemon and output watch each other.
3. VSA-03c: items added, moved and removed, also while live.
4. SPK-01: do two displays refresh in step? It decides what edge blending may promise.

## Waiting on the owner
- VSA-02b: the picture on a second display or projector, about 40 minutes with `tests/hardware/displays.md`.
- SPK-04: OneDrive or Google Drive, with a Windows computer beside the Mac.
- SPK-03: CM-NDItoSDI on the card and the mixer, with a transparent NDI picture.
- Ask CCLI what must be on the screen and what must be reported (SNG-08, SNG-09).

## Blocked
- Nothing.

## Owner to decide
- Licence and price for the whole family (`BACKLOG.md`, open questions); the licence before the first public release.

## Good to know
- What the next build of the engine, the output or the app must know: their own `STATE.md` in `subprojects/`.
- CMVERSE runs complete without CMDMX; nothing may depend on it (`PROJECT.md`, the ecosystem).
- Xcode is on the owner's Mac, so Swift tests work here, unlike what CMDMX's rules say.
- The repo is public: no song texts under copyright, names or details of a venue's network.
