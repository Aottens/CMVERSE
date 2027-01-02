# CMVERSE — State

The handoff, one screen; history is in `BACKLOG.md`. Live: `scripts/dashboard.py`. CI checks it (`tracking.md`).

## Now
- The engine holds a service from a test file and saves where it is; after a power cut it opens there, black. Engine and
  output start each other again within 2 and 3 s, and the picture stays, also while another output waits.
- GO in the Mac app changes the picture full screen on a second display; the next slide is drawn ahead and the picture
  stays when the engine stops; 60 ms or less from command to picture, 95 of 100. Try it: `scripts/try.sh`.
- The app runs a service: GO, Back, any slide by a click, the keys and *Prepare*; the window follows what is live.
  Items are added, moved and removed, also while live; the screens stay. Media and countdown show nothing yet.
- A screen goes to any number of outputs, an output carries several routes side by side for a splitter, black where
  none lies, set on the Screens page and kept; without routes the leading screen goes to the second display.
- A look gives each screen a layout per kind of item and the layers it shows. *Looks* in the status bar chooses another,
  live: every screen changes at once, the place stays, until another look or service; a cut until VSA-06b's fades.
- *Black* (`.`) leaves the stage on and Go goes on under it; F2 clears the slide, F1 all; *Restore*, also after a start.
  *Update live* puts a corrected text on; ⌘Return shows a song off the list and Go returns. All of it cuts.
- A part may carry a translation per language; a box shows the first, the second, or both line by line or under each
  other, the second in its own type. It stays with its part when parts go, come or move; what nothing tells is kept and
  named. CMVERSE begins with five layouts and the looks *Service* (the first one) and *Two languages*.
- A part is as many slides as the leading screen's layout needs, or where the user typed a blank line or a `/`. An edit
  or a new break of what is live moves no screen; the place moves along with the words sung, so Go passes none by.
- The stage shows the next slide (also of the next song) and its title, the live part, the arrangement, the note, and
  chords typed `[G]` over their letter, in the key of the service item; other boxes and the app show the text without.
- Each screen is drawn at its layout's size up to 8K's pixels, cut 1:1 by routes; named zones, shown on other screens.
- The library is SQLite, copied daily, each edit also a file in `Library/Edits`; a damaged one gives way to a copy.
  The *Songs* page (⌘2) searches as one types, makes and edits songs: one text, a tab per language, the order typed or
  dragged, the slides beside. *Import…* lists what text, ChordPro, OpenLyrics and OpenSong files hold; yours stays.
- The *Layouts* page (⌘4) makes, removes (it asks) and edits layouts: boxes added apart in the safe area, dragged with
  snapping, typed, in front or behind, their type, languages and chords; the size and zones; undo, *Save*, *Revert*.
  The output draws it, on no screen; *Save* reaches the screens at the next Go. VSA-05 is built but 05g.
- *Lock screens* is the engine's: on when a service goes live, it refuses routes, layouts, *Identify*, the test picture.
- *Screens* (⌘5) lists each display, what it carries, and each output *On*, *Waiting* or *Gone*, and why. An output
  keeps its display on any cable, renamed, after sleep; no picture leaves a connected one or goes to its twin by itself.
- Screens and slides show as the output drew them, else in words. *Quit* asks while an output or work is open.
- CMVERSE is for every user, first at the owner's church after phase 3 (`specs/PRD.md`, 4). Green PRs merge, red wait.

## Next
1. Nothing chosen. Looked into: adding songs, as VSA-12a; it waits for the owner's card. Advice: that, then VSA-04h.
2. Every open fix row of `BACKLOG.md`, the run's too, is built before that version (ARV-14). First FIX-104 (a blocker),
   102. Decided: 115, 116, 126, 127, 147, 148. A choice first: 102, 104, 121, 122, 128, 129, 137.

## Waiting on the owner
- FIX-77, FIX-87, FIX-91, FIX-94: the cable and a mirror on the HP, 5 minutes, with Claude (`tests/hardware/fix-77.md`).
- VSA-05e: the room's wide picture through the splitter, at the venue (`tests/hardware/vsa-05e.md`).
- The *Layouts* page: a drag with ⌘, help tags, *Add box*, type on a projector (`tests/manual/layouts-page.md`).
- Import: folders on the Desktop and in iCloud, one real SongSelect text file (`tests/manual/import-songs.md`).
- SPK-04: OneDrive or Google Drive, with Windows. SPK-03: CM-NDItoSDI, transparent NDI. CCLI: what to show (SNG-08, 09).

## Blocked
- Nothing.

## Owner to decide
- IDEA-12, adding a song: last, unless an item was clicked? A button on the *Songs* page too? ⌘Return adds there, as
  in ProPresenter, and ⇧⌘Return shows? Advice: yes to all three, so that a slip adds a song and never shows one.
- IDEA-09: say what GO brings next, and from the top again (both operators missed it). IDEA-10: what a save says.
- SNG-19: *Take theirs* and an order you typed? Advice: yours stays, theirs beside it (VSA-11d).
- SNG-17, advice: a ChordPro remark names the section it is in or before, never asks it again (FIX-128, 129, 137).
- SNG-02: a field per part for a translation, so nothing guesses whose it is? A card first (FIX-121, FIX-122; ARV-21).
- PRJ-08: two displays of one Mac slip a refresh every 20 s (`docs/research/display-sync.md`). Advice: promise *in step*
  only on one output with a splitter, separate displays with a warning, a DeckLink card once measured. OUT-11 stays.
- Making, listing, opening services: no criterion; SVC in VSA-12? LIB-05 needs a second computer: VSA-04k or phase 2?
- FIX-104 with FIX-102: which of two displays of one kind is an output's, when nothing tells? A card first (ARV-21).
- LAY-08: *Fill the box*, opacity, radius? IDEA-02, 03, 05 (`IDEAS.md`). The family's price; contributor agreement.
- ARV-05 names no `subprojects/app/Tests/`, so it is `high`: every app fix with its test is red (#49). `medium`?
- IDEA-11, the browser page in the first release (VSA-18; SPK-06 and VSA-12's export first): a song or service changed
  at home? Advice: show both, home's ahead if only home changed it. In phase 2 the shared folder too? Advice: yes.

## Good to know
- What the next build of the engine, the output or the app must know: their own `STATE.md` in `subprojects/`.
