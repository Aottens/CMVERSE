# Module spec: layouts and looks (LAY)

Owner: `cmverse-core` (resolving), `subprojects/output` (drawing), `subprojects/app` (the editor).
Status: **approved** 2026-12-16 (SPC-01, #1). Phase 1.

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
- **LAY-04** **Languages.** A text box shows the first language, the second, or both, line by line or under each other,
  each with its own type. Tests `lay_04_…`.
- **LAY-05** **Looks.** A look gives each screen a layout per item kind and the layers it shows. *Service* may put full text
  in the room and a lower third on the stream; *Sermon* only the stream's. Choosing another look is a live command with
  its own fade; an item can bring its look (SVC-04). *Borrowed:* ProPresenter. Tests `lay_05_…`.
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
  so a new user shows a song without making any.
- **LAY-10** **Drawn once, the same everywhere.** The preview in the app, the display and NDI show the same picture: the app
  shows what the output drew, not its own drawing. Tests `lay_10_…`.
- **LAY-11** **A screen with less room** than the leading one, such as subtitles on the stream beside full text in the room,
  shows the same whole slide in its own layout: one Go changes both. The text fits as in LAY-03. *Borrowed:* ProPresenter. Tests `lay_11_…`.
