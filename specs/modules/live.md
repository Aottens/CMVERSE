# Module spec: live (LIV)

Owner: `cmverse-core` (the live state), `subprojects/app`. Status: **approved** 2026-12-16 (SPC-01, #1). Phase 1.

## Purpose
Running the service: one large button, everything else one key away, and every mistake undone with one press.

## Definitions
- **Layers,** bottom to top: **Background** (image, video), **Slide** (text), **Overlay** (a logo or banner that stays),
  **Message** (short text over everything, for example a car to be moved).
- **Over all layers:** *Black* or *Logo*, per screen or everywhere.

## Criteria
- **LIV-01** **Go** brings the next slide; after the last slide of an item, the first of the next item. Space, →, Page Down,
  the GO button, a clicker and any mapped control do the same. What Go will bring is always in view. Tests `liv_01_…`.
- **LIV-02** **Any slide, any time.** A click on a slide makes it live. The keys `V`, `C`, `B`, `P`, `T` with a number go to
  that part of the live song (`C` alone: the chorus), and Go goes on from there in the arrangement. Of a part that is sung more than once: the live one
  from its first slide, else the next one, else the last one before. A part the
  arrangement leaves out is shown too, and Go then goes on from where it was. In a text field
  letters are just letters. Tests `liv_02_…`.
- **LIV-03** **Off the list.** A song or image found by search can be shown without putting it in the service (⌘Enter). Go
  then returns to the service where it was. Tests `liv_03_…`.
- **LIV-04** **Back** brings the slide before, over items too. Tests `liv_04_…`.
- **LIV-05** **Twice is once.** A second Go within 150 ms of the first is ignored, so that a nervous clicker does not skip a
  verse; the time is a setting, 0 turns it off. Tests `liv_05_…`.
- **LIV-06** **Clear per layer.** F2 the slide, F3 the background, F4 the overlay, F5 the message, F1 all four. Each takes the
  layer away with its fade and leaves the place in the service: Go brings the next slide as it would have. *Borrowed:*
  ProPresenter, FreeShow. Tests `liv_06_…`.
- **LIV-07** **Restore** (F1 again, or the button) brings back what the last clear, *Black* or *Logo* took away. Tests
  `liv_07_…`.
- **LIV-08** **Black** (`.`) **and Logo** (`L`) cover the screens the builder ticked for them, audience and stream by default, the stage not.
  Under them the service can go on; the app says on each preview that it is covered. Tests `liv_08_…`.
- **LIV-09** **An edit of what is live** waits. The app shows that the live song was changed, with *Update live*, which
  changes the text in place without a transition. Go to the next slide takes the new text by itself. Tests `liv_09_…`.
- **LIV-10** **Rehearsal** runs the service in the app's previews and on the stage, and leaves the audience and stream screens
  as they are. The status bar says so in amber the whole time. Tests `liv_10_…`.
- **LIV-11** **Transitions:** cut or dissolve, 0–5 s, per look, per item and per kind (slide to slide, item to item,
  background). Equal text in two slides does not flicker. A Go during a dissolve starts the next from what is on
  screen, never from black. Tests `liv_11_…` measure frames.
- **LIV-12** **Messages.** A message has a text with blanks to fill in (`Car [number] please`), a layout, and a time after
  which it goes. It is shown on the chosen screens and changes nothing below it. Tests `liv_12_…`.
- **LIV-13** **Countdown** to a time of day or of a length, shown in any layout with a box for it, with an end: stop, go on
  counting in red, or Go. It keeps the time when the Mac is busy. Tests `liv_13_…` with an injected clock.
- **LIV-14** **Easy.** A screen of its own for a volunteer: the service, what is live, what is next, GO, Back, Black. No
  editing, no library, left with a code, as CMDMX's Easy mode. A slip there can change nothing for next week.
- **LIV-15** **Music** (`media.md`): play, pause, the next piece, the volume and *Fade out* (F6) are live commands like the others, so keys,
  MIDI and OSC reach them (LNK-01). They change no screen. Opening a service, or starting again after a power cut (ENG-08),
  starts no music by itself. Tests `liv_15_…`.
