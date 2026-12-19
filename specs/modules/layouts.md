# Module spec: layouts and looks (LAY)

Owner: `cmverse-core` (resolving), `subprojects/output` (drawing), `subprojects/app` (the editor).
Status: **approved** 2026-12-16 (SPC-01, #1); LAY-04, 05 and 09 made precise 2026-12-19 (owner, VSA-05c). Phase 1.
Research: `docs/research/presentation-apps.md`, `docs/research/looks-and-languages.md`.

## Purpose
The same verse is large and centred in the room, two lines low in the picture on the stream, and readable with the next
line on the stage. Made once by the builder, right every week.

## Definitions
- **Layout:** what one slide looks like on one screen: boxes with their place, type and rules.
- **Look:** for every screen, which layout each kind of item gets and which layers show.

## Criteria
- **LAY-01** **Boxes.** A layout has a size and boxes: text (slide text, title, rights, free text), image, shape, clock,
  countdown, next slide, operator's note. A box has a place, size, order, opacity and corner radius, in units of the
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
  unless it says otherwise). *Service* may put full text in the room and a lower third on the stream; *Sermon* only the
  stream's. The service names the look it starts with. Choosing another look is a live command: every screen shows the live
  slide in the new look at once, the place in the service stays, and the look stays until another is chosen or another
  service is opened. It has its own fade, a time per look, 0 a cut; until the transitions of LIV-11 are built it is a cut.
  An edited look reaches the screens at the next live command (ENG-02). An item can bring its look (SVC-04). The status bar
  names the live look; one click there chooses another. *Borrowed:* ProPresenter, EasyWorship, Proclaim, FreeShow
  (`docs/research/looks-and-languages.md`). Tests `lay_05_…`.
- **LAY-06** **The stage.** A stage layout shows the current and the next slide, part labels, the arrangement with the place
  in it, chords, a clock, the countdown, the time a video has left, and a message for the stage only. The current
  and the next slide each have a box with its own size (LAY-03), whose smallest size starts at 4 % of the height. Boxes
  cannot overlap. It is made and changed in the editor like any other (LAY-08), and there
  can be several, such as one for the singers and one for the speaker. Tests `lay_06_…`.
- **LAY-07** **Wide pictures.** A canvas may have any size up to 16384 × 16384 and **zones** with a name (*Left*, *Centre*,
  *Right*). Boxes and media are placed against a zone or the whole. Another screen may show one zone, as the stream
  shows the centre of a triple-wide room. Tests `lay_07_…`.
- **LAY-08** **The editor** shows the layout at its real proportion with the longest slide of the current service in it. Boxes
  are dragged and typed, with snapping to each other, the middle and the safe area. A change reaches no screen before
  *Save* (ENG-02). Undo works per step.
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
