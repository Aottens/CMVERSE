# CMVERSE — State

The handoff, one screen: what is true now, what is next, what waits for whom. No history: what was built is in
`BACKLOG.md`. See it live with `scripts/dashboard.py`. `scripts/check-tracking.py` fails CI when this file drifts from
`BACKLOG.md` (`specs/modules/tracking.md`).

## Now
- The engine runs: the daemon holds a service from a test file, takes Go, Back and jumps from an app and says in plain
  words what is wrong. It saves where the service is, and after a power cut opens there with black screens.
- The first song is on a screen: GO in the Mac app changes the picture of the output, one screen of text, full screen
  on a second display. The next slide is drawn ahead; the picture stays when the engine stops.
- Try all of it: `scripts/try.sh`, or `scripts/try.sh window` with the picture in a small window on the one display.
- From the command to the picture being seen took 60 ms or less in 95 of 100 times (`scripts/latency.sh`).
- The app runs a service: GO, Back, any slide by a click, the keys and *Prepare*; the window follows what is live.
- Items are added (a song, a heading, a blank), moved and removed in the app, also while live; the screens stay as
  they are and Go follows the new order. Media and countdown items are in the list; what they show comes later.
- Engine and output start each other again: the output brings a stopped engine back within 2 s, the engine a stopped
  output within 3 s, and the picture stays.
- The app shows each screen as the output drew it, also one without a display; a click opens it large in a window.
- *Quit* (⌘Q, the menu, closing the window) asks while an output is there, then stops all three for good.
- The specs of all three phases are approved.
- CMVERSE is designed for every user; the owner's church is where it is tried first, after phase 3 (`specs/PRD.md`, 4).
- Others may use it from the end of phase 1, at their own risk (`specs/PRD.md`, 4).
- The Mac app is SwiftUI, built as CMDMX's; Windows gets its own app, chosen once for both programs (owner, ADR-004).
- CMVERSE is built beside CMDMX and waits for nothing there.
- A green PR merges by itself; amber is fixed first, red is the owner's (`specs/modules/autoreview.md`).

## Next
1. SPK-01: do two displays refresh in step? It decides what edge blending may promise.
2. VSA-05: several screens and their displays; then each picture in the app can say whether a display shows it.

## Waiting on the owner
- SPK-04: OneDrive or Google Drive, with a Windows computer beside the Mac.
- SPK-03: CM-NDItoSDI on the card and the mixer, with a transparent NDI picture.
- Ask CCLI what must be on the screen and what must be reported (SNG-08, SNG-09).

## Blocked
- Nothing.

## Owner to decide
- Licence and price for the whole family (`BACKLOG.md`, open questions); the licence before the first public release.
- May "an output that was not told another shows the leading screen" be a criterion? It was built in #20 and stands only
  in `DECISIONS.md:8`; proposed for OUT-01, with VSA-05 (plausible finding of the review).
- UI-11 says the previews come *at least 5 a second* (`specs/modules/ui.md:37`); #25 sends one on each change, which
  holds for slides but not for a moving picture. Change it to *on each change, 5 a second while it moves*, with VSA-07?

## Good to know
- What the next build of the engine, the output or the app must know: their own `STATE.md` in `subprojects/`.
- CMVERSE runs complete without CMDMX; nothing may depend on it (`PROJECT.md`, the ecosystem).
- Xcode is on the owner's Mac, so Swift tests work here, unlike what CMDMX's rules say.
- The repo is public: no song texts under copyright, names or details of a venue's network.
