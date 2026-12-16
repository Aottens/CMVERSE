# CMVERSE — State

The handoff, one screen: what is true now, what is next, what waits for whom. No history: what was built is in
`BACKLOG.md`. See it live with `scripts/dashboard.py`. `scripts/check-tracking.py` fails CI when this file drifts from
`BACKLOG.md` (`specs/modules/tracking.md`).

## Now
- There is no code yet. The harness works, the specs of all three phases are written and wait for the owner (gate 1).
- The first real service is after phase 3: the venue uses all of it today (owner, `specs/PRD.md`, *The switch*).
- The builds of phase 1 start after the first service on CMDMX.

## Next
1. PAR-01: write down, with the owner, what the current program does at the venue; gaps go into the specs.
2. SPK-02: text and a looping video through Metal on the owner's Mac, with the time from command to frame.
3. SPK-01: do two displays refresh in step? It decides what edge blending may promise.
4. VSA-01, the engine, once the specs are approved and CMDMX has had its first service.

## Waiting on the owner
- Approve the specs by merging their PR, with the questions of `specs/PRD.md`, section 7. The name is one of them.
- HAR-02: set the secret for the review: `claude setup-token`, then `gh secret set CLAUDE_CODE_OAUTH_TOKEN`.
- PAR-02: how Planning Center is set up now.
- SPK-04: OneDrive or Google Drive, with a Windows computer beside the Mac.
- PAR-01: the settings of the current program: screens, outputs, corrections, layouts, links (pictures are enough).
- SPK-03: CM-NDItoSDI on the card and the mixer, with a transparent NDI picture.
- Ask CCLI what must be on the screen and what must be reported (SNG-08, SNG-09).

## Blocked
- Nothing.

## Owner to decide
- Licence and price for the whole family (`BACKLOG.md`, open questions).

## Good to know
- CMVERSE runs complete without CMDMX; nothing may depend on it (`PROJECT.md`, the ecosystem).
- Xcode is on the owner's Mac, so Swift tests work here, unlike what CMDMX's rules say.
- The repo is public: no song texts under copyright, names or details of a venue's network.
