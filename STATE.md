# CMVERSE — State

The handoff, one screen: what is true now, what is next, what waits for whom. No history: what was built is in
`BACKLOG.md`. See it live with `scripts/dashboard.py`. `scripts/check-tracking.py` fails CI when this file drifts from
`BACKLOG.md` (`specs/modules/tracking.md`).

## Now
- The engine has its core: what each screen shows, and Go, Back and jumps. Nothing runs yet: no daemon, output or app.
- The specs of all three phases are approved.
- CMVERSE is designed for every user; the owner's church is where it is tried first, after phase 3 (`specs/PRD.md`, 4).
- Others may use it from the end of phase 1, at their own risk (`specs/PRD.md`, 4).
- All of CMVERSE comes to Windows too, after the Mac; the core stays in Rust (owner, ADR-004).
- CMVERSE is built beside CMDMX and waits for nothing there.

## Next
1. SPK-02: text and a looping video from Rust on the owner's Mac. It decides how the output is made (ADR-004).
2. SPK-05: the main window as one app for Mac and Windows, for the owner to judge. It decides how the app is made.
3. SPK-01: do two displays refresh in step? It decides what edge blending may promise.
4. VSA-01c and VSA-01d: the daemon, its contract with the app, and errors in plain words. They need no trial.

## Waiting on the owner
- HAR-02: the review runs. Make `risk-gate` a required check on `main`; after five PRs in shadow, decide on `AUTOMERGE`.
- SPK-04: OneDrive or Google Drive, with a Windows computer beside the Mac.
- SPK-03: CM-NDItoSDI on the card and the mixer, with a transparent NDI picture.
- Ask CCLI what must be on the screen and what must be reported (SNG-08, SNG-09).

## Blocked
- Nothing.

## Owner to decide
- LIV-02 does not say which chorus `C` goes to when it is sung more than once. Built: the first from the live slide on,
  else the last before it. A part the arrangement leaves out is shown, and Go goes on where it was. Advice: keep it.
- Licence and price for the whole family (`BACKLOG.md`, open questions); the licence before the first public release.

## Good to know
- The engine's own state and what its next build must know: `subprojects/engine/STATE.md`.
- CMVERSE runs complete without CMDMX; nothing may depend on it (`PROJECT.md`, the ecosystem).
- Xcode is on the owner's Mac, so Swift tests work here, unlike what CMDMX's rules say.
- The repo is public: no song texts under copyright, names or details of a venue's network.
