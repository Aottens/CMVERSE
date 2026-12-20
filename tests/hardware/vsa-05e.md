# Checklist: a wide picture through the splitter (VSA-05e, LAY-07)

Only the owner ticks this (gate 3). The tests draw a 5760-wide room in memory, cut it into thirds and a zone, and measure the
pixels at 1:1; this run checks it through the room's splitter and projectors, which no test can reach. About 20 minutes, at the
venue. Claude may write the layout file and read the words with you, in a session of its own.

Write no sizes, names or addresses of the venue into this repository: they go in your own notes, or in the run file only as
"the splitter's size".

**You need:** the Mac on the splitter's input as it is used today, the splitter's own setup program, the projectors on, and
Terminal.

**To stop** at any time: `scripts/try.sh stop`.

## 1. The size the splitter gets today
- [ ] In System Settings, Displays, read the size the Mac gives the splitter now, and how far the projectors overlap. Write
  both in your own notes.
- [ ] Ask Claude for a layout of exactly that size, with a zone per projector where its picture lies (overlapping where the
  projectors overlap), a plate of its own colour in each zone, a thin white line one unit wide just inside each zone's left
  edge, and the slide in the middle zone. Claude puts it in a service file for `scripts/try.sh`.

## 2. The room, sharp
    scripts/try.sh

- [ ] On the Screens page, make an output on the splitter's display and route the room whole to it.
- [ ] GO: each projector shows its own colour over its whole picture, nothing letterboxed, and the slide's text in the middle.
- [ ] Each white line is one projector pixel wide and sharp, not two grey ones: the room is drawn at 1:1.
- [ ] Where projectors overlap, both show the same picture there (the blend itself is the splitter's or the projectors' work, or
  later PRJ's).
- [ ] The app's preview of the room shows the whole wide picture in its shape.

## 3. A screen that shows a zone
- [ ] Ask Claude to add a screen *Stream* to the look that shows the middle zone of the room, and route it to this Mac's
  second display or the trial window (`scripts/try.sh window`).
- [ ] It shows the same slide as the middle projector, the same pixels, and changes with the same GO.

## 4. If you want: 5760 × 1080
- [ ] Only if you want to try it: set the splitter to a 5760 × 1080 input (its setup program; the Mac then offers that size in
  Displays) and repeat 1 to 3 with a layout of 5760 × 1080. Afterwards set the splitter back as it was.

## 5. After
- [ ] `scripts/try.sh stop`. Tell Claude what you saw, or write it in a run file `tests/hardware/runs/<date>-VSA-05e.md`, without
  the venue's sizes or names.
