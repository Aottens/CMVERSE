# Module spec: the app (UI)

Owner: `subprojects/app`. Status: **approved** 2026-12-16 (SPC-01, #1); UI-14 and 18 extended 2026-12-29 (owner, FIX-109). Phase 1.
Sketch: `specs/ux/main-screen.html` (picture: `specs/ux/main-screen.png`). The look is CMDMX's (its `ui.md` UI-02..05,
UI-28): who knows one knows the other.

## Purpose
CMDMX's look and feel, turned towards presenting: what is on the screens is the largest thing in the window.

## The look, taken over from CMDMX
- **UI-01** **Same tokens.** Dark: chassis `#08090A`, background `#121314`, panel `#16181A`, surfaces `#1A1C1E` and `#222427`, lines
  `#2A2C2F` and `#3A3D41`, text `#D8DADC`, `#8A8E93`, `#55595E`. A day theme beside it with CMDMX's values. The app never follows the
  Mac's appearance. The values come from CMDMX's `Theme.swift` with their origin noted.
- **UI-02** **Type.** Condensed SF Pro for names and titles, SF Mono with even digits for every number and time, in three
  sizes (10, 12, 16); only the word GO is larger, 24, as in CMDMX. Slides in the app are pictures of the screen, so their type is the layout's.
- **UI-03** **Colour means state, the same as in CMDMX:** green is on now, blue is chosen, red is armed or covers a screen
  (Black, Logo, a clear that can be restored), amber is a warning or not for real (rehearsal, a test picture), cyan comes
  from the song, violet is a look. Never only colour: each state has a word or a shape too.
- **UI-04** **Flat and square:** zones touch with 1-pixel lines, cells have a number top left, a name below and a thin strip at
  the bottom for state, as CMDMX's palettes. No shadows, no gradients, no bouncing.

## The main window
- **UI-05** **Zones** as in the sketch. Top: the status bar (service, saved, outputs, link, signals, lock, clock). Left: the
  rail and the service. Middle: the slides. Right: the screens as they are now, under each other, the room largest.
  Bottom: search, layers with their clears, Restore, Black and Logo, Back, and the **GO block** with now and next.
- **UI-06** **The rail:** Service, Songs, Media, Layouts, Screens, Control (⌘1–⌘6). Choosing one changes the middle only; the
  service, the screens and the GO block always stay.
- **UI-07** **The service** shows per item its kind, name, key, number of slides and signals; the live one has a green edge
  with how far it is, the chosen one a blue one. What is past is dim, not gone. The edge and how far stay in red while the slide is
  cleared (LIV-06), and in grey on the item the service is in while a song is off the list (LIV-03). Tests `liv_06_…`, `liv_03_…`.
- **UI-08** **The slides** of the chosen item are cells with the slide's picture, its part (`V1`, `C`) and its key. The live one
  has a green edge, the next one a thin green one. Cells are 3 to 8 in a row. The live slide scrolls into view unless
  the user is looking at another item; then *Go to live* shows.
- **UI-09** **Click is live** (LIV-02), as a click on a playback is in CMDMX. With *Prepare* on (a switch in the status bar), a
  click only chooses and Enter makes live.
- **UI-10** **The GO block** says what is on and what Go brings, with its first words, and is never smaller than
  210 × 120 points. It is at the same place as in CMDMX. While an edit waits (LIV-09) it has the words that are on the screens, not the
  new ones. Tests `liv_09_…`.
- **UI-11** **The previews** are the real pictures (LAY-10): a changed picture is in the app within 0.2 s of the screen showing it,
  and a moving picture comes at least 5 a second. Each has the screen's name, its output's state, and what covers it. A click
  opens one large.
- **UI-12** **Keys for everything** needed during a service, shown on the control they belong to, changeable under Control.
  Function keys do layers as in ProPresenter; CMDMX's F1–F5 for workspaces are ⌘1–⌘6 here.
- **UI-13** **Off looks the same everywhere:** one dim level, as CMDMX, with the reason in the help tag.
- **UI-14** **Quitting asks** while an output is on, and says that the screens go dark. It also asks when a song or a layout has changes
  that are not saved, as leaving its page does (LAY-08), with *Save*, *Don't Save* and *Cancel*; both at once is one question. *Cancel*
  leaves everything as it is. *Save* quits only after the engine has answered that it is saved, and the engine writes it to the library
  before it ends. Refused, or without an answer within 3 s, the app stays open with the changes and says why. What cannot be saved now
  (a song without a title, a layout while *Lock screens* is on) has *Save* off, with the reason in the question. Tests `ui_14_…`.
- **UI-15** **Readable for all.** Every control has a name for VoiceOver, and the window works from 1280 × 800. The
  colours are CMDMX's (UI-01, owner 2026-12-17). In both themes its two main text colours have a
  contrast of 4.5 : 1 or more on every surface. Its faintest grey has 1.6 to 2.8 : 1, so that one is only for what nobody has to
  read during a service, such as shortcuts and cell numbers. What is off is dimmed as in CMDMX (UI-13), without a minimum.
- **UI-16** **The languages** of the app are Dutch and English, following the Mac, with a setting.
- **UI-17** **Light on the Mac.** The app takes at most 5 % of one core while nothing changes and 15 % while a service runs; the
  output process is counted apart. `scripts/app-cpu.sh` measures it, as in CMDMX.
- **UI-18** **One way out.** *Quit CMVERSE* in the app menu, ⌘Q and closing the main window are one and the same *Quit*:
  they ask UI-14's question, whose default button is *Cancel*, so Return never quits. After *Quit* the app sends `quit`
  (ENG-05) and starts no engine again. With no engine to reach it closes without a question, unless a song or a layout is not
  saved: then it asks UI-14's question all the same, with *Save* off and the reason. Closing another window closes only that
  one. *Borrowed:* CMDMX (its UI-36).
