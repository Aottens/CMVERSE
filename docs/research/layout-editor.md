# Research: the layout editor (LAY-08)

Read 2026-12-20 for VSA-05f, by one research subagent (RSC-04). The vendors' documents say little about how their editors
handle; `(?)` marks what no source found says. Some pages refused the fetch; what came from a search result only is marked
*(snippet)*. Findings in our own words (RSC-07).

## What is in the editor while designing
- **ProPresenter 7:** a theme is previewed on the user's own slides before it is applied; which text the editor itself shows (?).
  Stage layouts are built from boxes that stand for live data: the current and the next slide, a clock, a timer
  ([themes](https://support.renewedvision.com/hc/en-us/articles/34551484745875-Guide-to-Using-Themes-in-ProPresenter),
  [stage](https://support.renewedvision.com/hc/en-us/articles/360041407794)).
- **EasyWorship 7:** placeholder text in the theme editor; a click on it gives a box to move and resize
  ([forum](https://support.easyworship.com/support/discussions/topics/24000013997)).
- **Proclaim:** the Slide Canvas edits the text blocks of a real slide *(snippet)*
  ([canvas](https://support.proclaim.logos.com/hc/en-us/articles/30368912260621-Design-Custom-Slides-with-Slide-Canvas)).
- **OpenLP:** a form, with a preview of outlines only: the main area and the footer, no text ([manual](https://manual.openlp.org/themes.html)).
- **FreeShow:** (?).
- Nobody documents showing the longest slide. Good: a real slide shows what the operator will get. Bad: a placeholder hides
  the slide that will shrink most.

## Moving and sizing boxes
- Dragging boxes and their handles: ProPresenter, EasyWorship, Proclaim, FreeShow, Keynote
  ([Life.Church on stage layouts](https://tech.life.church/a/879930-stage-display-layouts)).
- Numbers for place and size: OpenLP has X, Y, width and height, units not said; Proclaim has none, by its users *(snippet)*
  ([thread](https://community.logos.com/discussion/252146/how-to-enter-x-y-w-h-fields/p1)); ProPresenter (?).
- Arrow keys: Keynote moves 1 point, 10 with Shift *(snippet)* ([Keynote](https://support.apple.com/guide/keynote/tan738df74cb/mac));
  Adobe Express the same in pixels. The presentation programs (?).
- ProPresenter can lock an object against moving by accident
  ([editor](https://www.renewedvision.com/blog/using-the-presentation-editor-in-propresenter-7)).

## Snapping
- **ProPresenter:** to the middle of the screen, and an edge or middle to other objects' edges and middles; optional guides, a grid
  and a ruler ([editor](https://www.renewedvision.com/blog/using-the-presentation-editor-in-propresenter-7)).
- **Keynote:** guides for middles, edges and equal spacing, drawn while dragging; Command while dragging turns them off *(snippet)*.
- **Proclaim:** centring lines while dragging *(snippet)*. FreeShow, EasyWorship: (?). OpenLP: no dragging.
- How near before it snaps, and snapping to the safe area: nobody documents it.

## Undo and saving
- Whether one drag is one undo step: no source says; it is how Keynote-like editors behave.
- **OpenLP:** a wizard that ends with *Finish*. **EasyWorship:** *Apply* and *OK* (a forum title). **ProPresenter:** a theme is
  applied by choosing it on slides. Whether an open edit reaches the screens at once: (?) for all.

## Boxes on the stage that overlap
- No program found has a rule or a tool against overlap. ProPresenter can fill a shape with a slide or a preview, so layering is
  used. Overlap is a complaint about EasyWorship 6's editor
  ([forum](https://support.easyworship.com/support/discussions/topics/24000014405)). Not overlapping is our own rule (LAY-06, owner).

## Size and zones in the editor
- ProPresenter's layout follows the screen's resolution; 1920 × 1080 is advised for the stage
  ([screens](https://support.renewedvision.com/hc/en-us/articles/360041879173-Screen-Configuration-in-ProPresenter-7)).
- No program found edits zones or regions inside the layout editor; zones are our own (LAY-07, `wide-pictures.md`).

## Type in the editor
- ProPresenter: font, size, capitals, scaling, outline, shadow, linked text. FreeShow: shrink to fit by default, grow as an
  option ([editing](https://freeshow.app/docs/editing)). EasyWorship and Proclaim: shrink to fit. OpenLP: font, outline, shadow,
  background. All of it is in LAY-02 already.

| Behaviour | Who | In LAY-08 |
| --- | --- | --- |
| Drag boxes and handles | all but OpenLP | yes |
| Place and size typed | OpenLP | yes, in canvas units |
| Snap to the middle and to other boxes' edges and middles, with lines | ProPresenter, Keynote, Proclaim | yes, and to zones and the safe area (own) |
| A modifier turns snapping off | Keynote (Command) | yes, ⌘ |
| Arrow keys 1, Shift 10 | Keynote, Adobe | yes |
| A real slide in the editor | Proclaim; ProPresenter's preview | yes, the fullest of the service (own) |
| Save first, then the screens | OpenLP, EasyWorship | yes, and only at the next live command (ENG-02) |
| One drag one undo step | convention | yes |
| No overlap on the stage | nobody | yes, owner (LAY-06) |
| Lock an object, grid, ruler | ProPresenter | no: not asked |

## A new stage layout, and a new box on a full one (FIX-31)
Read 2026-12-20 for FIX-31, by one research subagent (RSC-04); our own words (RSC-07).
- **ProPresenter 7:** a new stage layout is made with the `+` by *Layouts*, blank or as a copy of another; a new item comes in the
  middle of the layout and is then dragged and sized. Its size, and whether it may overlap, (?); the editor is free-form
  ([stage](https://support.renewedvision.com/hc/en-us/articles/360041407794), [guide](https://tech.life.church/a/879930-stage-display-layouts)).
- **FreeShow:** *New layout* in the Stage tab; items from a menu, sized on the canvas. What a new layout holds, where an item
  lands (?) ([stage](https://freeshow.app/docs/stage)).
- **EasyWorship:** no stage layout editor; the foldback shows a fixed set (now, next, clock, messages) *(snippet)*
  ([foldback](https://support.easyworship.com/support/solutions/articles/24000020394-display-foldback-stage-display-)).
- **Proclaim:** confidence templates formatted like a slide; what a new one holds (?) *(snippet)*
  ([templates](https://support.proclaim.logos.com/hc/en-us/articles/19864203176845-Custom-Confidence-Templates)).
- **OpenLP:** no editor: a stage view is a web page copied and edited by hand ([stage view](https://manual.openlp.org/stage_view.html)).
- Nobody has a full stage, because nobody forbids overlap: a new item simply lands on top. CMVERSE forbids it (LAY-06), so a
  new stage layout must leave room for what is added first, and a refusal must say what to do.

## The type panel (VSA-05n)
Read 2026-12-21 for VSA-05n, by one research subagent (RSC-04); our own words (RSC-07). LAY-02 already names every value; this is
about how the editors lay them out.
- **ProPresenter 7:** font and bold first; an *advanced* button holds capitals, letter spacing and line spacing; then colour with the
  scaling (shrink, grow), alignment, then *Stroke* and *Shadow* as sections of their own, and *Lines only*, a line behind each row.
  Units and whether stroke and shadow are toggles (?) ([editor](https://www.renewedvision.com/blog/using-the-presentation-editor-in-propresenter-7)).
  A missing font gives a warning, how it is replaced (?) *(snippet)*. Chords on the stage get a colour in the stage editor *(snippet)*;
  their size and font (?).
- **Keynote:** font, typeface, size and colour together; alignment and spacing below; *Outline* and *Shadow* are checkboxes that show
  their fields when ticked (colour, width; blur, offset, angle, opacity). A text background is the box's fill, not the text's
  ([text](https://support.apple.com/guide/keynote/tanf5b867e04/mac)). A missing font is a notice at the top of the window with a
  button to choose another ([fonts](https://support.apple.com/guide/keynote/tane1c9a464f/mac), *(snippet)*).
- **Taken:** one panel per box, font, weight, size and colour first; alignment and spacing next; outline, shadow and the plate each
  a checkbox that shows its fields (Keynote); a missing font named in one line (Keynote's notice, LAY-02). Shadow as x and y, not
  Keynote's angle: that is what the core stores. Nobody documents a plate per line or a chord size as a part of the text's: ours.

## Zones and the size in the editor (VSA-05o)
Read 2026-12-21 for VSA-05o, by one research subagent (RSC-04); our own words (RSC-07). LAY-07 and LAY-08 already say what a zone
is and that a box keeps its place on the canvas; this is about how editors handle regions of one wide canvas.
- **Resolume Arena:** slices of the composition are dragged on its stage and typed as numbers; the arrows move 1 pixel, 10 with
  Shift; they snap to the stage's edges, its middle and other slices, a key turns that off. A slice is a window on the composition:
  what is drawn belongs to the composition, not to the slice. A new slice's name and size, what a removed slice leaves (?)
  ([advanced output](https://resolume.com/article/50)).
- **ProPresenter 7:** a screen's resolution comes from its output, or is typed for a placeholder; one picture over several outputs
  is *Grouped* or *Edge Blend*. No regions dragged inside a layout (?)
  ([screens](https://support.renewedvision.com/hc/en-us/articles/360041879173-Screen-Configuration-in-ProPresenter-7)).
- **Millumin:** the canvas is outputs across by outputs down, each with its resolution, not a typed size; a canvas is renamed by a
  double click. How slices are dragged (?); users ask for exact numbers *(snippet)* ([canvas](https://help.millumin.com/docs/display/canvas)).
- **Figma:** a frame is sized by handles and typed width and height, and grabbed by its name above it *(snippet)*; what it holds
  stays put when it is sized, by default ([frames](https://help.figma.com/hc/en-us/articles/360041539473)).
- Nobody documents what happens to what is placed in a region when it is renamed or removed, or when the canvas changes size.

**Taken:** a zone is dragged by its name on the canvas (Figma's frame), sized by its handles and typed in canvas units (Resolume);
the arrows move it as they move a box. A new zone is a third of the width and the whole height, beside the last, so three make a
room behind a splitter of three; its name is *Zone n*. Our own, as LAY-08 says: a box keeps its place on the canvas when it is put
against a zone, taken out, when its zone is renamed (it follows the name) or removed. A new size keeps boxes and zones where they
are; a size that leaves a zone outside is refused. Zones do not snap: LAY-08 asks it for boxes only.
