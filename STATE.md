# CMVERSE — State

The handoff, one screen: what is true now, what is next, what waits for whom. No history: what was built is in
`BACKLOG.md`. See it live with `scripts/dashboard.py`. `scripts/check-tracking.py` fails CI when this file drifts from
`BACKLOG.md` (`specs/modules/tracking.md`).

## Now
- The engine runs: the daemon holds a service from a test file, takes Go, Back and jumps from an app and says in plain
  words what is wrong (`subprojects/engine/INTERFACE.md`). No output or app yet, so nothing is on a screen.
- The specs of all three phases are approved.
- CMVERSE is designed for every user; the owner's church is where it is tried first, after phase 3 (`specs/PRD.md`, 4).
- Others may use it from the end of phase 1, at their own risk (`specs/PRD.md`, 4).
- All of CMVERSE comes to Windows too, after the Mac; the core stays in Rust (owner, ADR-004).
- CMVERSE is built beside CMDMX and waits for nothing there.

## Next
1. VSA-02: the output, in Rust with wgpu (ADR-004). It is an L, so its builds are proposed to the owner first.
   What the trial learned for it: `docs/research/rust-output.md`. Its first run on a real display must show MED-06.
2. SPK-01: do two displays refresh in step? It decides what edge blending may promise.
3. VSA-01e and VSA-01f: saving the live state, and the contract with the output. They need no trial.

## Waiting on the owner
- SPK-05: try the window beside CMDMX, `trials/spk-05/open.sh`, with `tests/hardware/spk-05-window.md`; then choose.
- HAR-02: the review runs. Make `risk-gate` a required check on `main`; after five PRs in shadow, decide on `AUTOMERGE`.
- SPK-04: OneDrive or Google Drive, with a Windows computer beside the Mac.
- SPK-03: CM-NDItoSDI on the card and the mixer, with a transparent NDI picture.
- Ask CCLI what must be on the screen and what must be reported (SNG-08, SNG-09).

## Blocked
- Nothing.

## Owner to decide
- The app (ADR-004, point 3): one app for Mac and Windows as in SPK-05, or SwiftUI on the Mac and another on Windows.
  Advice: one app, in Tauri; why, and what it costs, is in `docs/research/app-toolkits.md`. VSA-03 waits for this.
- UI-01 and UI-15 disagree: CMDMX's faintest grey is too faint for UI-15. Lighter in CMVERSE, or as in CMDMX? (VSA-03)
- Licence and price for the whole family (`BACKLOG.md`, open questions); the licence before the first public release.

## Good to know
- The engine's own state and what its next build must know: `subprojects/engine/STATE.md`.
- CMVERSE runs complete without CMDMX; nothing may depend on it (`PROJECT.md`, the ecosystem).
- Xcode is on the owner's Mac, so Swift tests work here, unlike what CMDMX's rules say.
- The repo is public: no song texts under copyright, names or details of a venue's network.
