# Module spec: the service (SVC)

Owner: `cmverse-core`, `cmverse-daemon`. Status: **approved** 2026-12-16 (SPC-01, #1). Phase 1.

## Purpose
The order of service, built in minutes, run from top to bottom, and changed while it runs.
Research: `docs/research/presentation-apps.md`, `docs/research/service-editing.md` (SVC-13, 14).

## Criteria
- **SVC-01** **A service** has a name, a date, a look to start with and a list of items. Item kinds: **Song** (a song, an
  arrangement, a key), **Slides** (own titles and text, or pictures in a row), **Media** (an image or video),
  **Countdown** (to a time or of a length), **Heading** (only for the list) and **Blank** (the background alone).
  Tests `svc_01_…`.
- **SVC-02** **Adding is typing.** ⌘F, then some letters: songs and media that match; Enter puts the first result below the
  chosen item and empties the field for the next one. Dragging from the Library or Finder does the same at the place of the drop. Tests `svc_02_…`.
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
- **SVC-13** **Adding from the list.** The + above the service and an item's right-click menu add a song of the library, a
  heading with its title, or a blank: below the item the slides show, or below the item that was right-clicked; at the end
  of a service where nothing is shown. Also while the service runs. *Borrowed:* ProPresenter, FreeShow. Tests `svc_13_…`.
- **SVC-14** **Moving and removing.** An item is moved by dragging it in the list, or one place up or down from its
  right-click menu, and removed from that menu without a question. The live item's *Remove* is off and says why.
  *Borrowed:* OpenLP, Quelea, FreeShow. With undo (ENG-10) the Delete key removes the chosen item
  too (FIX-59, 2026-12-21). Tests `svc_14_…`.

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
