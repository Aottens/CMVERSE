# Module spec: the service (SVC)

Owner: `cmverse-core`, `cmverse-daemon`. Status: **proposed** 2026-12-16 (SPC-01). Phase 1.

## Purpose
The order of service, built in minutes, run from top to bottom, and changed while it runs.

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
  then taken from the song, the service, the look, in that order. Tests `svc_04_…`.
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
