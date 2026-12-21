# Checklist: the *Layouts* page by hand (LAY-08, UI-06)

The tests change layouts in memory and draw the page in pictures, but they cannot drag with a mouse, open a menu or hold ⌘.
This run does, on this Mac alone: no second display is needed. About 15 minutes. Claude may start the run and read the words
with you, in a session of its own.

**You need:** this Mac and Terminal.

**To stop** at any time: `scripts/try.sh stop`.

## 1. The page
    scripts/try.sh

- [ ] Click *Layouts* in the rail (or ⌘4). The middle shows the list of layouts and the first one open; the service, the
  screens on the right and the GO block stay as they were.
- [ ] Within half a second the canvas shows the layout with the service's fullest slide, the outlines of its boxes over it.
- [ ] The menu at the top right chooses another slide of the service, each named by its part and first words: the picture
  follows. *Fullest slide* goes back.
- [ ] Click a box: its outline is blue with eight handles; click beside the boxes: none is chosen.

## 2. Moving and sizing
- [ ] Drag a box: it follows the pointer and lands where you let go. A handle sizes it; the other side stays.
- [ ] Drag a box near another box's edge or middle, the canvas's middle or the safe area: it snaps, with an amber line.
- [ ] The same drag with ⌘ held: no snapping, no line.
- [ ] With a box chosen, the arrow keys move it 1, with Shift 10; the slide on the screens does not change (no Go). Also
  after typing in x and a click on the box.
- [ ] Type x, y, w and h under the canvas and press Return: the box moves there. After a drag, a key or a typed value the
  four fields show the new place at once.
- [ ] *Undo* (⌘Z) takes back one drag, one key or one typed value at a time; *Revert* takes back all of them.

## 3. Boxes
- [ ] *Add box* adds each kind in the menu, chosen: the first in the middle, the next ones each on a spot of their own inside
  the safe area, apart where there is room; *In front*, *Behind* and *Remove box* do what they say.

## 4. The stage
- [ ] Open *Stage*. Drag a box onto another: it stops at the other's edge and slides along it.
- [ ] Type a place that would overlap: refused, with an amber line saying why. *Revert* or *Undo* takes the line away.
- [ ] *New stage layout*: a slide box and a next slide box under a free row at the top; *Add box* puts a part and an
  arrangement box in that row, inside the safe area, not in the margin above it. On a full stage it says to make a box smaller or remove one.

## 5. Type (LAY-02, LAY-04, LAY-06)
- [ ] Open *Full text* and click its slide box: the type panel under the canvas shows its font, weight, size, smallest size,
  line and letter spacing, colour, capitals and the alignment across and down. Click a shape (*Add box*): no panel.
- [ ] Choose another font and weight from their menus, type a size and press Return: the picture follows within half a second.
- [ ] *Capitals*, then *Left* and *Top*: the text is in capitals, at the top left of its box.
- [ ] Click the colour well and pick a colour in the panel: the text follows while you pick; one *Undo* takes the whole pick back.
- [ ] Tick *Outline*, *Shadow* and *Plate* in turn: each shows its fields and the picture its outline, shadow or plate; *Per line*
  puts a plate behind each line. Untick: gone.
- [ ] Open a layout with a font this Mac lacks (`layouts.json` by hand, or the try's): one amber line names it, Inter is drawn.
- [ ] Open *Two languages*, click its slide box: *Languages* chooses first, second, line by line or under each other; *Second*
  gets a type of its own, which starts as the first's. With the try's translated song in the picture, both follow.
- [ ] Open *Stage*, click the slide box: *Chords* on starts bold and yellow at 60 % of the text; change the part and the text's
  size: the chords keep their part. The arrangement box's *Second* starts yellow.
- [ ] *Undo* takes back each of these one at a time.

## 6. Zones and the size (LAY-07, LAY-08)
- [ ] Open *Full text* with nothing chosen: the row under the canvas holds the layout's name and its size, 1920 × 1080.
  Type 5760 as the width, Return: the canvas is three times as wide, the box stays where it was. 15 or 16385: refused, with
  an amber line saying why.
- [ ] *Add zone* three times: *Zone 1*, *Zone 2* and *Zone 3*, each a third of the width, side by side, dashed, the newest blue
  with handles. The row under the canvas holds the chosen zone's name and place.
- [ ] Name the zones *Left*, *Centre* and *Right*: the tag on the canvas follows. An empty name or *Left* twice: refused, with
  an amber line.
- [ ] Click the slide box: *Zone* in the row under the canvas, set to *Centre*: the box stays where it is on the canvas.
  Drag *Centre* by its tag: the box goes along while dragging and after; the zone stops at the canvas's edge. A handle
  sizes it; typed x, y, w and h move it; the arrows move it 1, with Shift 10.
- [ ] Choose *Canvas* in the box's *Zone* menu: the box stays. Put it in *Centre* again, choose the zone, *Remove zone*: the
  box stays where it was, and *Undo* brings the zone back with its box in it.
- [ ] Type a width that leaves *Right* outside the canvas: refused, with an amber line naming it. The canvas does not move
  when the line comes or goes; *Save*, *Undo* and *Revert* take it away.
- [ ] *Add zone* until a zone lies on *Zone 1*'s corner: their tags lie under each other, each read and grabbed on its own.
- [ ] *Undo* takes back each of these one at a time. *Save*, GO: the room's preview on the right is the wide picture.

## 7. Saving
- [ ] GO once (*Lock* comes on by itself) and open *Lock* again. Open *Full text* (the room's), change it and *Save*: the
  screens do not change. GO again: the room shows the change.
- [ ] *Lock* on in the status bar: *Save* and *Remove* are off, with the reason in their help tag. The canvas still works.
- [ ] Change something and click *Service* (⌘1): the app asks first. *Stay* keeps the change; *Leave* drops it.
- [ ] *New layout*, give it a name, *Save*: it is in the list. *Remove* asks first: *Cancel* keeps it; *Remove* in the
  question takes it away.
- [ ] `scripts/try.sh stop`, then `CMVERSE_KEEP=1 scripts/try.sh`: the saved layout is still there. Without
  `CMVERSE_KEEP=1` the try empties its data folder at every start.

## Open points
