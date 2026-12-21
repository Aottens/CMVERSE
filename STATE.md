# CMVERSE — State

The handoff, one screen: what is true now, what is next, what waits for whom. No history: what was built is in
`BACKLOG.md`. See it live with `scripts/dashboard.py`. `scripts/check-tracking.py` fails CI when this file drifts from
`BACKLOG.md` (`specs/modules/tracking.md`).

## Now
- The engine runs: the daemon holds a service from a test file, takes Go, Back and jumps from an app and says in plain
  words what is wrong. It saves where the service is, and after a power cut opens there with black screens.
- GO in the Mac app changes the picture full screen on a second display; the next slide is drawn ahead and the picture
  stays when the engine stops; 60 ms or less from command to picture, 95 of 100. Try it: `scripts/try.sh`.
- The app runs a service: GO, Back, any slide by a click, the keys and *Prepare*; the window follows what is live.
- Items are added (a song, a heading, a blank), moved and removed in the app, also while live; the screens stay as
  they are and Go follows the new order. Media and countdown items are in the list; what they show comes later.
- Engine and output start each other again, the engine within 2 s, the output within 3 s, and the picture stays.
- A screen goes to any number of outputs, an output carries several routes side by side for a splitter, black where
  none lies; until a route is set the leading screen goes to the second display. On displays after the owner's run.
- The routes are set on the Screens page: an output on a display, named, with routes of a screen, whole or a part, to
  a place. A change goes to the output at once and to `routes.json` within a second, whole; a restart brings them back.
- A look gives each screen a layout per kind of item and the layers it shows. *Looks* in the status bar chooses another,
  live: every screen changes at once, the place stays, until another look or service; a cut until VSA-06's fades.
- A part may carry a translation per language; a box shows the first, the second, or both line by line or under each
  other, the second with its own type and shrinking with the first. CMVERSE begins with five layouts and the looks
  *Service* and *Two languages*; a service without a look starts with *Service*. Typing translations comes with VSA-04.
- The stage shows the next slide (also of the next song) and its title, the live part, the arrangement, the note, and
  chords typed `[G]` over their letter (the try's *Morning Over Water*); other boxes and the app show the text without.
- Each screen is drawn at its layout's size up to 8K's pixels, cut 1:1 by routes; named zones, shown on other screens.
- The *Layouts* page (⌘4) makes, removes (it asks) and edits layouts: boxes added apart in the safe area, dragged with
  snapping, typed, in front or behind, their type, languages and chords; the size and zones; undo, *Save*, *Revert*.
  The output draws it, on no screen; *Save* goes to `layouts.json`, to screens at the next Go. VSA-05 is built but 05g.
- *Lock screens* (status bar) is the engine's: on when a service goes live, it refuses routes and layouts until opened.
  *Identify* and the test picture, on the Screens page, are refused while locked too. Tried in memory so far.
- The Screens page (⌘5) lists each display with its size, rate and what it carries; each output *On*, *Waiting*, *Gone*.
- The app shows each screen as the output drew it, before GO too, large on a click; *Quit* asks while an output is on.
- CMVERSE is for every user, tried first at the owner's church after phase 3; others may use it from the end of
  phase 1, at their own risk (`specs/PRD.md`, 4).
- The Mac app is SwiftUI, built as CMDMX's; Windows gets its own app, chosen once for both (owner, ADR-004). All three
  phases' specs are approved; a green PR merges by itself, amber is fixed first, red is the owner's.

## Next
1. VSA-04a, the own copy: the first of the library's eleven builds, once the owner approves the split (`BACKLOG.md`).
2. In SPK-01's sitting on two displays: a fix block of FIX-16 and FIX-18, the runs of VSA-05a, 05b, 05h and 05i
   (`tests/hardware/`); VSA-05e's at the venue. Then SPK-01's numbers: whether PRJ-08 or OUT-11 changes.

## Waiting on the owner
- SPK-01: the run on two displays when the HP is back next week (`tests/hardware/spk-01.md`); the trial is ready.
- VSA-05a, VSA-05b, VSA-05h, VSA-05i: routes, the Screens page, a pulled cable, the lock (`tests/hardware/`).
- VSA-05e: the room's wide picture through the splitter, at the venue (`tests/hardware/vsa-05e.md`).
- The *Layouts* page: a drag with ⌘, help tags, *Add box*, type on a projector (`tests/manual/layouts-page.md`).
- SPK-04: OneDrive or Google Drive, with a Windows computer beside the Mac; before sharing, not before VSA-04.
- SPK-03: CM-NDItoSDI on the card and the mixer, with a transparent NDI picture.
- Ask CCLI what must be shown and reported (SNG-08, 09); the UK terms found match SNG-08, so VSA-04j need not wait.

## Blocked
- Nothing.

## Owner to decide
- The split of VSA-04, SNG-02, 05, 09, 13, ENG-10 and SPK-04 made precise. Making, listing and opening services
  has no criterion (VSA-04a opens the last): SVC in VSA-12? LIB-05's side-by-side choice now (VSA-04k) or with sharing?
- IDEA-03, editing looks in the app: its phase, and on which page (`IDEAS.md`).
- IDEA-05: *Fill the box*, one size per item, opacity and radius in the editor; does LAY-08 name them (`IDEAS.md`).
- Price of the family (`BACKLOG.md`); a contributor agreement before outside code, for paid builds (`DECISIONS.md`).
- LAY-08 says *Add box* has every kind of LAY-01; image, clock, countdown and rights come with their builds (VSA-02d).
- ARV-05 names no `subprojects/app/Tests/`, so it is `high`: every app fix with its test is red (#49). `medium`?
- IDEA-02, a guest source plugged into the room's picture: its phase and its open questions (`IDEAS.md`).

## Good to know
- What the next build of the engine, the output or the app must know: their own `STATE.md` in `subprojects/`.
- CMVERSE runs complete without CMDMX; nothing may depend on it (`PROJECT.md`, the ecosystem).
- The repo is public: no song texts under copyright, names or details of a venue's network.
