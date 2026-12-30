# Module spec: layouts and looks (LAY)

Owner: `cmverse-core` (resolving), `subprojects/output` (drawing), `subprojects/app` (the editor).
Status: **approved** 2026-12-16 (SPC-01, #1); LAY-04, 05 and 09 made precise 2026-12-19 (owner, VSA-05c); LAY-06 made precise 2026-12-20 (owner, VSA-05d); its chords made precise 2026-12-20 (owner, VSA-05k); LAY-07 made precise 2026-12-20 (owner, VSA-05e); LAY-08 made precise 2026-12-20 (owner, VSA-05f). Phase 1.
Research: `docs/research/presentation-apps.md`, `docs/research/looks-and-languages.md`, `docs/research/stage.md`,
`docs/research/wide-pictures.md`, `docs/research/layout-editor.md`.

## Purpose
The same verse is large and centred in the room, two lines low in the picture on the stream, and readable with the next
line on the stage. Made once by the builder, right every week.

## Definitions
- **Layout:** what one slide looks like on one screen: boxes with their place, type and rules.
- **Look:** for every screen, which layout each kind of item gets and which layers show.

## Criteria
- **LAY-01** **Boxes.** A layout has a size and boxes: text (slide text, title, rights, free text, the part, the arrangement),
  image, shape, clock, countdown, next slide, next title, operator's note. A box has a place, size, order, opacity and corner radius, in units of the
  canvas, so that a layout fits every resolution of its shape. Tests `lay_01_…`.
- **LAY-02** **Type.** Font, weight, size, smallest size, line and letter spacing, capitals, colour, alignment in both
  directions, outline, shadow, and a plate behind the text (per line or per block) with colour, opacity and margin.
  Fonts come from the Mac; one that is missing is named and replaced by the app's own. Tests `lay_02_…`.
- **LAY-03** **It always fits.** Each text box has a font size of its own and takes care of the rest: by default the
  text has that size and gets smaller when it does not fit; with *Fill the box* it also grows until the box is full. A
  typed line wider than the box first continues on the next line at that size, and only when the lines do not fit does
  the text get smaller (owner, 2026-12-17): in a box two lines high, a long line becomes two lines before it shrinks.
  Nothing is cut off or left out, and nothing runs outside its box or the safe area. A box can keep one size for a whole
  item, that of its fullest slide, so that the text does not jump. Text below the box's smallest size: on the screen
  that leads, the slide breaks (SNG-06); on any other it gets smaller still, and *Ready?* (SVC-08) names the slide.
  *Borrowed:* ProPresenter, FreeShow; one size per item: EasyWorship. Tests `lay_03_…` measure the drawn pixels.
- **LAY-04** **Languages.** The song's own text is the first language. The second is a part's translation (SNG-02) in the
  language the look names, or, when it names none, the part's first translation by the name of its language. A text box shows
  the first language, the second, or both: line by line (each line, then its translation) or under each other (the second as
  a block below the first). The second has its own type (LAY-02) and keeps its size in proportion to the first: when the text
  gets smaller (LAY-03) both do, by the same part. A part without that translation shows the first language, also in a box for
  the second only. Line by line with more lines in one language than in the other: paired from the top, the rest after the
  last pair. *Borrowed:* Holyrics, Quelea, OpenLyrics (`docs/research/looks-and-languages.md`). Tests `lay_04_…`.
- **LAY-05** **Looks.** A look gives each screen a layout per kind of item (song, slides, media, countdown, blank), one
  layout for the kinds it does not name, and the layers that screen shows (background, slide, overlay, message; all of them
  unless it says otherwise), and may say whether *Black* covers it (LIV-08). *Service* may put full text in the room and a lower third on the stream; *Sermon* only the
  stream's. The service names the look it starts with. Choosing another look is a live command: every screen shows the live
  slide in the new look at once, the place in the service stays, and the look stays until another is chosen or another
  service is opened. It has its own fade, a time per look, 0 a cut; until the transitions of LIV-11 are built it is a cut.
  An edited look reaches the screens at the next live command (ENG-02). An item can bring its look (SVC-04). The status bar
  names the live look; one click there chooses another. *Borrowed:* ProPresenter, EasyWorship, Proclaim, FreeShow
  (`docs/research/looks-and-languages.md`). Tests `lay_05_…`.
- **LAY-06** **The stage.** A stage layout is for those who sing or speak; there can be several, such as one for the singers
  and one for the speaker, each on a screen of its own in a look (LAY-05). Besides the slide box it can have:
  - **the next slide:** what Go will bring (LIV-01), the next slide of the item or else the first slide of the next item that
    has slides; empty after the last slide of the service. It shows its languages and keeps one size as a slide box does
    (LAY-03, LAY-04), over the slides of its own item.
  - **the next title:** the title of the next slide's item, empty while that is the live item, so the singers see which song
    comes when the last slide of one is up.
  - **the part:** the label of the live part as an arrangement writes it (`V1`, `C`), also of a part from aside; empty for a
    slide without a part.
  - **the arrangement:** the labels of the live song in the order Go takes them, a space between, with the place in it in the
    box's second type (the second language's, LAY-04; without one, in yellow). While a part from aside is live, the place where
    Go goes on stays marked.
  - **the note:** the note of the live item (SVC-04), for whoever reads the stage.
  - **chords:** a slide or next slide box with a chord type (LAY-02: font, weight, colour, and its size as a part of the text's)
    shows the chords of the song's text (SNG-13) over the first language; every other box shows the text without them. A chord
    sits on a row of its own above its line, the left of the chord at the left of the letter after it, and no pixel of it on a
    letter of the text; a line without chords gets no row. Two chords never touch: where a chord needs more room than the text up
    to the next chord, the text is pushed apart there, so that each chord stays over its letter. A chord with no letter after it,
    at the end of a line or before a space, sits where it is written; a line of chords only is a row of chords with a space of the
    chord type between them and no empty line under it. A line that wraps (LAY-03) takes each chord along with its letter. The
    chord rows count when the text is fitted (LAY-03) and the chords shrink with the text, by the same part; the smallest size is
    the text's. With two languages the chords stand over the first only, line by line and under each other; a box of the second
    only shows none. The slide and next slide boxes of the stage layout CMVERSE begins with ask for chords: bold, yellow, 60 % of
    the text's size. *Borrowed:* ChordPro, FreeShow, ProPresenter (`docs/research/stage.md`).
  - a clock, the countdown, the time a video has left and a message for the stage only (LIV-13, MED-04, LIV-12).
  The stage changes with a live command only, as every screen: an edit of the service reaches the next slide at the next live
  command (ENG-02). The slide and next slide boxes of the stage layout CMVERSE begins with have a smallest size of 4 % of the
  height, and the editor gives a new one that too; its boxes do not overlap, and the editor does not let the boxes of a stage
  layout overlap (LAY-08). *Borrowed:* ProPresenter, OpenLP, FreeShow, Proclaim (`docs/research/stage.md`). Tests `lay_06_…`.
- **LAY-07** **Wide pictures and zones.**
  - **Size:** a layout may be any size from 16 to 16384 canvas units on a side. A screen is drawn once, at its layout's size,
    one canvas unit a pixel, and its routes (OUT-01) take their parts of that one picture: a room of 5760 × 1080 behind a
    splitter gives each of three projectors 1920 × 1080 at 1:1 (OUT-05). A canvas with more pixels than 7680 × 4320, or wider
    or higher than the graphics card holds, is drawn smaller in its own shape, and the output says so once; the picture never
    goes dark for it.
  - **Zones:** a layout may have zones, each a name (*Left*, *Centre*, *Right*) and a rectangle in canvas units inside the
    layout, the names unique in it; zones may overlap or leave gaps, for a splitter's bezels. A box may be placed against a
    zone: its place is then counted from the zone's top left corner, so a moved zone takes its boxes along; without a zone,
    or against a zone the layout does not have, from the canvas's. The safe area is the canvas's, not each zone's. Media fill
    a zone as MED-02 says.
  - **A screen that shows a zone:** in a look a screen may show a zone of another screen in place of layouts of its own. It
    then shows the pixels that screen draws in that zone, at the zone's size: the same slide, layout and layers, changed by the
    same Go. Where that screen's layout of the moment has no zone by that name, it shows that screen whole. A look in which
    such a screen names a screen the look lacks, or a screen that itself shows a zone, is refused with that reason when it is
    chosen. For a stream with its own lower third the screen keeps a layout of its own (LAY-11).
  *Borrowed:* QLab, Resolume, Millumin (one canvas cut into outputs, 16384), WATCHOUT (a virtual display); named zones are our
  own (`docs/research/wide-pictures.md`). Tests `lay_07_…`.
- **LAY-08** **The editor.** The *Layouts* page (⌘4) lists the library's layouts; *New layout* and *New stage layout* make one,
  *Remove* removes one that no look uses.
  - **The picture:** the layout at its real proportion, also 16384 wide, drawn by the output (LAY-10) with the slide of the open
    service that has the most characters, or a slide of the service the builder chooses; without a service, a made-up text. The
    app draws the outlines and handles of the boxes and zones over it. The picture of a change is there within 0.5 s.
  - **Boxes:** a box of every kind of LAY-01 is added, removed, and put in front or behind; dragged and sized by its handles,
    moved by the arrow keys (1 unit, 10 with Shift), and its place and size typed in canvas units.
  - **Snapping:** an edge or the middle of a box snaps to the edges and middles of other boxes and zones, to the middle of the
    canvas and to the safe area, within 6 points on the screen, with a line where it snaps; dragging with ⌘ does not snap.
  - **Type:** all of LAY-02 per box, the languages and the second's type (LAY-04), and the chord type (LAY-06).
  - **Zones and size:** the size is typed, 16 to 16384 units a side; zones are added, named, dragged and removed, their names
    unique and not empty, each inside the canvas. A box placed against a zone, or taken out of one, keeps its place on the canvas
    (LAY-07).
  - **The stage:** a layout is a stage layout or not (the one CMVERSE begins with is). In a stage layout a dragged box stops
    against another, and a typed place or size that would overlap is refused; two boxes overlap when they share more than an
    edge, counted on the canvas (with their zones). A new slide or next slide box gets a smallest size of 4 % of the height (LAY-06).
  - **Undo** is per step: a drag, a typed value, a box added or removed; 100 steps, until the page is left.
  - **Save:** a change reaches no screen before *Save*, and after it only at the next live command (ENG-02). *Save* and *Remove*
    are refused with one line saying why while *Lock screens* is on (OUT-09); *Save* also for a layout the core refuses: a size
    out of 16 to 16384, a zone name empty or twice, a zone not inside the canvas, boxes of a stage layout that overlap. *Revert*
    drops what was not saved; leaving the page with changes asks first. Until the library is there (VSA-04) saved layouts are
    `layouts.json` in the data folder, which wins over the file's layouts and those CMVERSE begins with.
  *Borrowed:* ProPresenter, Keynote (snapping, ⌘, the arrow keys), OpenLP (typed places), Proclaim (a real slide); the fullest
  slide, the zones and no overlap on the stage are our own (`docs/research/layout-editor.md`). Tests `lay_08_…`.
- **LAY-09** **To begin with** CMVERSE has five layouts (full text, lower third, title, two languages, stage) and two looks,
  so a new user shows a song without making any. Both looks have the screens *Room* (leading), *Stream* and *Stage*. *Service*:
  the room full text, the stream the lower third, the stage the stage layout. *Two languages*: the room both languages under
  each other, the stream the lower third in the first language, the stage the stage layout. In both, media and countdown get
  the title layout. A library without them gets them at start; a layout or look of the library with the same id stays as it
  is. A service that names no look, or one the library lacks, starts with *Service*. Tests `lay_09_…`.
- **LAY-10** **Drawn once, the same everywhere.** The preview in the app, the display and NDI show the same picture: the app
  shows what the output drew, not its own drawing. Tests `lay_10_…`.
- **LAY-11** **A screen with less room** than the leading one, such as subtitles on the stream beside full text in the room,
  shows the same whole slide in its own layout: one Go changes both. The text fits as in LAY-03. *Borrowed:* ProPresenter. Tests `lay_11_…`.
