# Module spec: the service (SVC)

Owner: `cmverse-core`, `cmverse-daemon`. Status: **approved** 2026-12-16 (SPC-01, #1); SVC-02 and 13 made precise, SVC-15
to 17 new 2027-01-02 (IDEA-12), text checked by the spec reader 2027-01-02, choices by the owner that day. Phase 1.

## Purpose
The order of service, built in minutes, run from top to bottom, and changed while it runs.
Research: `docs/research/presentation-apps.md`, `docs/research/service-editing.md` (SVC-02, 13 to 17).

## Criteria
- **SVC-01** **A service** has a name, a date, a look to start with and a list of items. Item kinds: **Song** (a song, an
  arrangement, a key), **Slides** (own titles and text, or pictures in a row), **Media** (an image or video),
  **Countdown** (to a time or of a length), **Heading** (only for the list) and **Blank** (the background alone).
  Tests `svc_01_…`.
- **SVC-02** **Adding is typing.** ⌘F, then some letters: with the field a list of the songs that match, and the media once there are (MED),
  best first as in SNG-04 and as fast, and how many there are. It scrolls through all of them; with nothing typed through the library, by
  title. Enter adds the one chosen with ↓ or ↑, else the first; a click adds the one clicked. The field is then empty and the list stays.
  It lands at the end of the service, or below the item of the service that was clicked, the live one too; a heading takes no click, *Add
  below* (SVC-13) is there for it. The next one lands below the one just added, so that what is added in a row stands in that order, also when
  the list was closed in between. When the last one added is taken out again, the next lands below the one before it in the row, else below
  the clicked item; when that is gone too, at the end. The clicked item counts, on every page, until another is clicked, *Go to live*, another
  service, or until it comes on or the service leaves it; once one has been added below it, those last two wait until the list closes or
  the *Songs* page is left. The field says where it adds, at the end or below which item, and a × there sets it to the end. The service
  scrolls to what was added, no further than needed, and each one added is seen to come: the open list lies beside the service, over the
  slides, never over the service, a warning or the keys of the bottom bar, and stays where it opened until it closes. ⌘F's field is the bottom
  bar's own, with the list above it; the next item that comes on is in view again (UI-07). What the
  slides show does not change. What the *Songs* page has searched stays as it was, and so does the search of another app. *Borrowed:*
  FreeShow (Enter adds). Tests `svc_02_…`.
- **SVC-03** **Changing while live.** Items are moved, added and removed during the service. The live item cannot be removed;
  moving it changes nothing on screen. What comes next follows the new order at once. Tests `svc_03_…`.
- **SVC-04** **Per item:** a background, a look, a layout, a colour and a note for the operator, each empty by default and
  then taken from the song, the service, the look, in that order; and a playlist (MED-10), empty by default. Tests `svc_04_…`.
- **SVC-05** **A pile of slides** can run by itself: seconds per slide, in a loop or once, until the operator goes on. For
  the announcements before a service. A folder can be the source: what is put in it plays, what is taken out does not,
  by the next round. Tests `svc_05_…`.
- **SVC-06** **From an earlier one.** *New from…* copies a service with the order, the headings and the piles, and empties the
  songs, or keeps them. Tests `svc_06_…`.
- **SVC-07** **Take it along.** *Export…* writes one file with the service, its songs, layouts, looks and media. Opening it on
  another Mac asks about songs that differ, as SNG-10. *Borrowed:* Quelea's schedule. Tests `svc_07_…`.
- **SVC-08** **Ready?** A check before the service names what is wrong: a missing file, a song without text, a screen without
  an output, text that only fits below the smallest size, a video the Mac cannot play smoothly. Each line jumps to its
  place. Tests `svc_08_…`.
- **SVC-13** **Adding from the list.** The + above the service and *Add below* in an item's right-click menu open SVC-02's field and list beside the service, at the height of
  the + or of the item, with *Heading…*, which asks its title, and *Blank* beside it; no menu lists the library. The first that is added lands where
  SVC-02 says, or below the item that was right-clicked; the next ones, a heading and a blank too, below the one before. When that list closes the
  right-clicked item counts no more, and the clicked one does again. Also while the
  service runs. *Borrowed:* ProPresenter, FreeShow; Planning Center (typing at the place). Tests `svc_13_…`.
- **SVC-14** **Moving and removing.** An item is moved by dragging it in the list, or one place up or down from its
  right-click menu, and removed from that menu without a question. While it is dragged a line shows where it lands, as in SVC-15 (owner,
  2027-01-02): above, between or below the items. At its own place there is no line, and without a line a drop does nothing. The live item's *Remove* is off and says why.
  *Borrowed:* OpenLP, Quelea, FreeShow. With undo (ENG-10) the Delete key removes the chosen item
  too (FIX-59, 2026-12-21). Tests `svc_14_…`.
- **SVC-15** **Dragging a song in.** A song is dragged from the list of the *Songs* page (UI-06) into the service, also while it runs. A line above, between or
  below the items shows where it lands, in an empty service at the top; without a line a drop does nothing. The screens stay, no song is
  opened, and a text field takes nothing of it. Media from the Library and a file from Finder do the same once there are media (MED).
  *Borrowed:* ProPresenter, EasyWorship, OpenLP, Quelea. Tests `svc_15_…`.
- **SVC-16** **Adding shows nothing.** While SVC-02's list is open its field has the keys, also after a click in the list or in the field, so a letter,
  a space or an arrow is never a live command. Choosing and adding bring nothing on a screen. ⌘Return adds there as Enter does and is the
  field's alone; ⇧⌘Return does nothing, whatever page is open. Page Down,
  Page Up (a speaker's clicker) and the function keys (LIV-06) work as always. Esc empties the field; when it is empty Esc closes the list,
  and only then the keys are the service's again. A click elsewhere closes it too and does what it always does. The second click of
  a double click adds nothing, and a key that is held counts once. Enter with nothing typed and nothing chosen, or nothing found, adds
  nothing. Enter pressed before the results of its text are there waits for them, and never adds one of an earlier text; another key or Esc
  takes it back, and after 2 s without results nothing is added and one line says so. With undo (ENG-10) ⌘Z in the empty field is the
  service's, so it takes the last one added out again. *Borrowed:* Quelea (Enter waits). Tests `svc_16_…`.
- **SVC-17** **Adding from the *Songs* page.** *Add to service* stands beside *Show now* and adds the chosen song, as it is saved; ⌘Return does the same, also from
  the page's search and from the song's text. It lands where SVC-02 says, in the same row, and the page says where, with the same ×. It changes
  no screen, opens nothing, sends no part key that still waits (LIV-02) and leaves unsaved changes as they are. The second click of a double
  click and a key that is held add nothing; pressing again adds it again. With words in the page's search and no song chosen it adds the first one
  found, as ⌘F's field does (owner, 2027-01-02), which waits for the results of those words as in SVC-16; *Show now* always needs a chosen song. Off,
  with the reason, when no song is chosen and no words are typed or nothing is found, when the chosen one is
  not among what the page's search finds, for a new song that was never saved, and without an engine. *Borrowed:* ProPresenter (the key).
  Tests `svc_17_…`.

## PowerPoint (phase 2)
- **SVC-09** **As pictures:** a `.pptx` becomes Slides, one picture each, as its maker saw it. PowerPoint draws them when it is
  on the computer, else Keynote on the Mac; the sheet says which, and names fonts that are missing. Without either, the
  user is asked for a PDF, which always works. From Windows the file goes through the inbox (LIB-10), with the PDF that
  PowerPoint made there.
- **SVC-10** **As text:** titles, text and speaker's notes become slides in the service's own layout, and pictures become
  media. This needs no PowerPoint. *Borrowed:* ProPresenter. Tests `svc_10_…` with files made for this repo.
- **SVC-11** **What does not come along** is named before the import: animations, transitions, sound. A video in a slide
  becomes a Media item after it. Old `.ppt` files only come in as pictures. A damaged file stops nothing else.
- **SVC-12** **A newer version** of the same file, ten minutes before the service, replaces the slides at their place, keeps
  look, notes and signals, and never touches the slide that is live (ENG-02). Tests `svc_12_…`.
