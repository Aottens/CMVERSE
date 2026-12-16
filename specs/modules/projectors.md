# Module spec: projectors (PRJ)

Owner: `subprojects/output` (the correction), `cmverse-core` (its numbers), `subprojects/app` (the Projectors page).
Status: **approved** 2026-12-16 (SPC-01, #1). Phase 3; looked at again when it is planned and after SPK-01.

## Purpose
Two or more projectors make one picture, each put straight on the wall, set up in one evening and then left alone.

## Definitions
- **Correction:** per route (`outputs.md`), in this order: the part of the canvas, colour and blend, geometry, mask.
- **Overlap:** the strip that two neighbouring projectors both show.

## Criteria
- **PRJ-01** **Order and place.** The correction belongs to the route, not to the screen or the service, so three projectors
  behind one splitter each have their own. Off means the picture goes through untouched, pixel for pixel.
  Tests `prj_01_…` compare drawn pictures.
- **PRJ-02** **Corner pin.** Four corners, each dragged in the app or moved with the arrow keys by 1 pixel, with ⌥ by 0.1 and
  with ⇧ by 10. Straight lines stay straight, the middle is computed with perspective. The chosen corner is marked on
  the wall, so that one person at the projector sees which one moves. Tests `prj_02_…` against computed points.
- **PRJ-03** **A bent wall.** After the corners a grid of 2 × 2 up to 16 × 16 points, straight or smooth between them. More
  points keep the shape that is there. Tests `prj_03_…`.
- **PRJ-04** **Edge blend.** For projectors beside and above each other the overlaps follow from the parts of the canvas they
  show; each can be typed too. In the overlap the two add up to the light of one. While setting up, the overlap can
  be shown hatched and the blend switched off to line up the grids. *Borrowed:* QLab. Tests `prj_04_…` add up the drawn
  pictures through the chosen gamma and allow 1 %.
- **PRJ-05** **The curve:** gamma overall (1.0–3.0, default 2.2) and per colour, and the steepness of the fade, seen on the
  wall while turning. *Borrowed:* Resolume.
- **PRJ-06** **Making them equal:** per projector the brightness and the gain per colour, and a black level that lifts
  everything outside the overlaps, because a projector's black is not dark. *Borrowed:* Millumin, Resolume.
- **PRJ-07** **Masks:** shapes with a soft edge that stay black, for a pillar or a lamp.
- **PRJ-08** **In step.** Blended pictures show the same frame within one refresh. Routes on one output always do. For
  several outputs SPK-01 measures whether the Mac can. When it cannot, or the displays differ in size or rate, the page
  says so in plain words and advises one wide output with a splitter (OUT-01).
- **PRJ-09** **Saved and locked.** A correction has a name and a date, several per venue, and goes to a file. It is locked as
  OUT-09. Opening another service never changes it.
- **PRJ-10** **Speed.** Three blended pictures of 1920 × 1200 with a grid each, on three outputs or on one, stay within
  ENG-03 and MED-06.
- **PRJ-11** **Help in order.** The page leads through it: parts and overlap, focus and place the projectors, corners, grid,
  blend, colour, black. Each step shows the test picture it needs. `tests/hardware/projectors.md` walks the same.

## Not now
Setting up by camera, projectors on two Macs, curved canvases from a 3D model.
