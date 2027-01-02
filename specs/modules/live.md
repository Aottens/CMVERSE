# Module spec: live (LIV)

Owner: `cmverse-core` (the live state), `subprojects/app`. Status: **approved** 2026-12-16 (SPC-01, #1); LIV-03 and LIV-06 to LIV-09
made precise 2026-12-29 (VSA-06a; what they do was agreed by the owner that day, text checked by the spec reader). Phase 1.
Research: `docs/research/presentation-apps.md`, `docs/research/live-commands.md`.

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
- **LIV-03** **Off the list.** A song or image found by search can be shown without putting it in the service (⇧⌘Enter, and *Show now*): the
  chosen song of the *Songs* page, as it is saved, from its first slide, in the live look. Off, with the reason, when that song is not among
  what the page's search finds. A part key that still waits (LIV-02) goes before it, and a key that is held counts once. Go, Back, a click
  and the part keys work in it as in any item. After its last slide Go returns to the service: the slide it would have brought had the song
  not come between, or the first when nothing was on. Back from its first slide brings the slide that was on in the service. The place in
  the service follows edits of the service meanwhile, and the item it is in cannot be removed (SVC-03). A click on a slide of the service
  ends it too. Opening another service leaves it on (ENG-02); Go after its last slide then brings the first slide of that service. A second
  song off the list takes the place of the first; the place in the service stays. The app says that the song is not in the service.
  *Borrowed:* FreeShow. Its key, ⌘Enter, adds here as in ProPresenter (SVC-17; owner, 2027-01-02), so that a slip shows nothing. Tests
  `liv_03_…`.
- **LIV-04** **Back** brings the slide before, over items too. Tests `liv_04_…`.
- **LIV-05** **Twice is once.** A second Go within 150 ms of the first is ignored, so that a nervous clicker does not skip a
  verse; the time is a setting, 0 turns it off. Tests `liv_05_…`.
- **LIV-06** **Clear per layer.** F2 the slide, F3 the background, F4 the overlay, F5 the message, F1 all four. Each takes the layer
  away with its fade and leaves the place in the service: Go brings the next slide as it would have, Back the one before, and any slide
  that is brought (Go, Back, a click, a part, a song off the list) ends the clear of the slide. Another look does not. A clear reaches
  every screen; a stage layout loses only the live slide's words and its part, and keeps the next slide, its title, the arrangement and
  the note. With nothing on, or already cleared, a clear changes nothing, but for F1 as LIV-07 says. The function keys work while a text
  is typed too. The live slide's cell and the GO block say *Cleared* in red in place of *LIVE*. A key whose layer does not exist yet is
  off, with the reason. *Borrowed:* ProPresenter (there F5 is the audio and F6 the messages), FreeShow. Tests `liv_06_…`.
- **LIV-07** **Restore** brings back what the last clear, *Black* or *Logo* took away, and only that; pressed again, what the one before
  it took. It brings the slide that was on, not the next one. What has come back in another way (*Black* switched off, a slide brought)
  is not restored again. F1 is *Restore* when F1 was the last to take something away and it is still away; else it clears. After F2, F1
  counts as one clear with it, so F2, F1, F1 brings the slide back. The black of a start (ENG-08) goes with the first *Restore*. A
  second F1, or a second `.`, within 0.5 s of the first is ignored, so that a nervous press does not undo it; a key that is held counts
  once. The button is off when there is nothing to restore. Tests `liv_07_…`.
- **LIV-08** **Black** (`.`) **and Logo** (`L`) cover the screens the builder ticked for them, audience and stream by default, the stage
  not. Under them the service can go on; the app says on each preview that it is covered. *Black* is a switch: Go, a click, a clear or
  another look does not lift it, only `.` again or *Restore*. It can be on before the first Go. In a text field `.` is a full stop
  (LIV-02); the button always works. The tick is the screen's in a look (LAY-05), so another look brings its own ticks. Without one a
  screen is covered unless its layout there, the one for the kinds the look does not name, is a stage layout (LAY-08): so the stage
  stays on for every kind of item. A screen that shows a zone (LAY-07) is as the screen it shows. Tests `liv_08_…`.
- **LIV-09** **An edit of what is live** waits. The app shows that the live song was changed, with *Update live*, which changes the text
  in place without a transition. Go to the next slide takes the new text by itself. *Update live* shows when a screen would then look
  different, counted as if nothing were cleared or covered. It puts on the slide where the live words are now, in the look and layouts
  that are on: an edited layout waits for the next Go (ENG-02). It lifts no clear and no *Black*: the new words come when those go.
  *Restore* alone brings the words that were on. When the slide that is on is not in the song any more it is off, with the reason, and
  Go brings the next one. Tests `liv_09_…`.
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
