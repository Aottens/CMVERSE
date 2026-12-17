# CMVERSE — State

The handoff, one screen: what is true now, what is next, what waits for whom. No history: what was built is in
`BACKLOG.md`. See it live with `scripts/dashboard.py`. `scripts/check-tracking.py` fails CI when this file drifts from
`BACKLOG.md` (`specs/modules/tracking.md`).

## Now
- The engine runs: the daemon holds a service from a test file, takes Go, Back and jumps from an app and says in plain
  words what is wrong. It saves where the service is, and after a power cut opens there with black screens.
- What it tells the program that draws, and hears back, is fixed too (`subprojects/engine/INTERFACE.md`) tried with a
  fake one. No output yet, so nothing is on a screen.
- The Mac app has its window: it starts the daemon and shows its state, and commands nothing yet.
  Open it with `subprojects/app/scripts/try.sh`.
- The specs of all three phases are approved.
- CMVERSE is designed for every user; the owner's church is where it is tried first, after phase 3 (`specs/PRD.md`, 4).
- Others may use it from the end of phase 1, at their own risk (`specs/PRD.md`, 4).
- The Mac app is SwiftUI, built as CMDMX's; Windows gets its own app, chosen once for both programs (owner, ADR-004).
- CMVERSE is built beside CMDMX and waits for nothing there.

## Next
1. At the same time, each in its own session: VSA-02a (text drawn in memory) and VSA-01g (daemon and output watch
   each other). They share no code.
2. VSA-02b: the picture on a real display. The owner's run must show MED-06 (`docs/research/rust-output.md`).
3. VSA-03b: running a service from the app. Then VSA-02c, which brings the first song on a screen.
4. SPK-01: do two displays refresh in step? It decides what edge blending may promise.

## Waiting on the owner
- HAR-02: the review runs. Make `risk-gate` a required check on `main`; after five PRs in shadow, decide on `AUTOMERGE`.
- SPK-04: OneDrive or Google Drive, with a Windows computer beside the Mac.
- SPK-03: CM-NDItoSDI on the card and the mixer, with a transparent NDI picture.
- Ask CCLI what must be on the screen and what must be reported (SNG-08, SNG-09).

## Blocked
- Nothing.

## Owner to decide
- The word GO is 24 points, as in CMDMX, while UI-02 names 10, 12 and 16. Add it to UI-02 (advice), or make GO 16?
  Review of PR 15, minor: `subprojects/app/Sources/CMVERSE/Theme.swift:61`.
- Licence and price for the whole family (`BACKLOG.md`, open questions); the licence before the first public release.

## Good to know
- What the next build of the engine and of the app must know: their own `STATE.md` in `subprojects/`.
- CMVERSE runs complete without CMDMX; nothing may depend on it (`PROJECT.md`, the ecosystem).
- Xcode is on the owner's Mac, so Swift tests work here, unlike what CMDMX's rules say.
- The repo is public: no song texts under copyright, names or details of a venue's network.
