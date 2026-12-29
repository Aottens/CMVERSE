# CMVERSE — State

The handoff, one screen: what is true now, what is next, what waits for whom. No history: that is in `BACKLOG.md`.
Live: `scripts/dashboard.py`; `scripts/check-tracking.py` fails CI when this drifts (`specs/modules/tracking.md`).

## Now
- The engine runs: the daemon holds a service from a test file, takes Go, Back and jumps from an app and says in plain
  words what is wrong. It saves where the service is, and after a power cut opens there with black screens. Engine and
  output start each other again within 2 and 3 s, and the picture stays, also while another output waits.
- GO in the Mac app changes the picture full screen on a second display; the next slide is drawn ahead and the picture
  stays when the engine stops; 60 ms or less from command to picture, 95 of 100. Try it: `scripts/try.sh`.
- The app runs a service: GO, Back, any slide by a click, the keys and *Prepare*; the window follows what is live.
- Items are added (a song, a heading, a blank), moved and removed in the app, also while live; the screens stay as
  they are and Go follows the new order. Media and countdown items are in the list; what they show comes later.
- A screen goes to any number of outputs, an output carries several routes side by side for a splitter, black where
  none lies, set on the Screens page and kept; without routes the leading screen goes to the second display.
- A look gives each screen a layout per kind of item and the layers it shows. *Looks* in the status bar chooses another,
  live: every screen changes at once, the place stays, until another look or service; a cut until VSA-06's fades.
- A part may carry a translation per language; a box shows the first, the second, or both line by line or under each
  other, the second with its own type and shrinking with the first. CMVERSE begins with five layouts and the looks
  *Service* and *Two languages*; a service without a look starts with *Service*.
- A part is as many slides as the leading screen's layout needs, or where the user typed a blank line or a `/`. An edit
  or a new break of what is live moves no screen; the place moves along with the words sung, so Go passes none by.
- The stage shows the next slide (also of the next song) and its title, the live part, the arrangement, the note, and
  chords typed `[G]` over their letter, in the key of the service item; other boxes and the app show the text without.
- Each screen is drawn at its layout's size up to 8K's pixels, cut 1:1 by routes; named zones, shown on other screens.
- The library is SQLite, copied daily, each edit also a file in `Library/Edits`; a damaged one gives way to a copy.
  The *Songs* page (⌘2) searches it as one types, 10 000 songs in 12 ms, and makes and edits songs: one text, a tab per
  language, the order typed or dragged, the slides beside. *Save* loses no text, for every service; what is on waits.
- The *Layouts* page (⌘4) makes, removes (it asks) and edits layouts: boxes added apart in the safe area, dragged with
  snapping, typed, in front or behind, their type, languages and chords; the size and zones; undo, *Save*, *Revert*.
  The output draws it, on no screen; *Save* reaches the screens at the next Go. VSA-05 is built but 05g.
- *Lock screens* is the engine's: on when a service goes live, it refuses routes, layouts, *Identify*, the test picture.
- The Screens page (⌘5) lists each display and what it carries; each output *On*, *Waiting* or *Gone*, and why. An
  output keeps its display on every cable and when it is renamed; a picture never leaves a display that is connected,
  and of two of a kind it does not go to the other by itself, after sleep neither.
- The app shows each screen as the output drew it, before GO too, large on a click; *Quit* asks while an output is on.
- The app wears the family's mark in Finder, the Dock and *About*, the README its lockup: copies from the brand repo.
- CMVERSE is for every user, first at the owner's church after phase 3 (`specs/PRD.md`, 4). Green PRs merge, red wait.

## Next
1. VSA-04g, pictures of slides that are not on, for the slides zone and the song editor.
2. Before the first service: FIX-104 (a blocker) with FIX-102, in one block; only with two displays of one kind.
3. FIX-61, 67, 68, 71 to 74, 79 to 81, 83, 105, 106, 109, 110, 112, 113: later. FIX-111 goes with VSA-04g's hand check.

## Waiting on the owner
- FIX-77, FIX-87, FIX-91, FIX-94: the cable and a mirror on the HP, 5 minutes, with Claude (`tests/hardware/fix-77.md`).
- VSA-05e: the room's wide picture through the splitter, at the venue (`tests/hardware/vsa-05e.md`).
- The *Layouts* page: a drag with ⌘, help tags, *Add box*, type on a projector (`tests/manual/layouts-page.md`).
- SPK-04: OneDrive or Google Drive, with a Windows computer beside the Mac; before sharing, not before VSA-04.
- SPK-03: CM-NDItoSDI on the card and the mixer, with a transparent NDI picture.
- Ask CCLI what must be shown and reported (SNG-08, 09); VSA-04j need not wait.

## Blocked
- Nothing.

## Owner to decide
- PRJ-08: two displays of one Mac slip a refresh every 20 s (`docs/research/display-sync.md`). Advice: promise *in step*
  only on one output with a splitter, separate displays with a warning, a DeckLink card once measured. OUT-11 stays.
- *Quit* loses a song or layout that is not saved: a line at UI-14 that it asks (advice: yes; FIX-109)?
- Two `[Chorus]` with other words: does `C … C` sing the first, then the second (FIX-110)?
- Making, listing, opening services: no criterion; SVC in VSA-12? LIB-05 needs a second computer: VSA-04k or phase 2?
- IDEA-03, editing looks: phase and page (`IDEAS.md`). The price of the family; contributor agreement (`DECISIONS.md`).
- IDEA-05: *Fill the box*, one size per item, opacity and radius in the editor; does LAY-08 name them (`IDEAS.md`).
- LAY-08 says *Add box* has every kind of LAY-01; image, clock, countdown and rights come with their builds (VSA-02d).
- ARV-05 names no `subprojects/app/Tests/`, so it is `high`: every app fix with its test is red (#49). `medium`?
- IDEA-02, a guest source plugged into the room's picture: its phase and its open questions (`IDEAS.md`).

## Good to know
- What the next build of the engine, the output or the app must know: their own `STATE.md` in `subprojects/`.
