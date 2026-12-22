# Checklist: several screens and routes on real displays (VSA-05a, OUT-01, OUT-12)

Only the owner ticks this (gate 3). The tests check the routes with pictures in memory; this run checks the windows on real
displays, which no test can open. About 20 minutes. It fits in the same sitting as SPK-01 (`tests/hardware/spk-01.md`),
with VSA-05b's run (`tests/hardware/vsa-05b.md`) after part 2.
Claude may start the runs and read the words with you, in a session of its own.

**You need:** this Mac and a second display (the HP P27q G4), extended, not mirrored, and Terminal.

**To stop** at any time: `scripts/try.sh stop`.

## 1. No routes: the leading screen on the second display
    scripts/try.sh

- [ ] The second display shows the room's slide full screen, nothing of the Mac on it. Your own display is not covered.
- [ ] GO in the app changes it; the room's picture in the app says it is shown (*Output*), and no line of trouble.

## 2. Two screens side by side on one display, as with a splitter
    scripts/try.sh stop
    subprojects/output/target/release/cmverse-output displays

Copy the identity of the HP from that list (the long code at the end of its line) into a file `~/routes.json`, in place of `IDENTITY`:

    {"outputs": [{"name": "HP", "display": "IDENTITY", "width": 3840, "height": 1080, "routes": [
      {"screen": "Room", "part": null, "place": {"x": 0, "y": 0, "w": 1920, "h": 1080}},
      {"screen": "Stream", "part": null, "place": {"x": 1920, "y": 0, "w": 1920, "h": 1080}}]}]}

    CMVERSE_ROUTES=~/routes.json scripts/try.sh

- [ ] The HP shows the room in its left half and the stream in its right half, each keeping its shape, black above and below.
- [ ] One GO changes both halves at once; watch a few.
- [ ] The app says every screen is shown; the stage, which has no route, is no trouble.

## 3. A display that is not there
Change the first four characters of the identity in `~/routes.json`, and start again as in part 2. (Another last digit is not enough: a display is
known by its maker, model and serial number, also on another cable.)

- [ ] No display is covered. The app says, in one line, that the output *HP* waits for its display.

## 4. After
- [ ] `scripts/try.sh stop`. Tell Claude what you saw, or write it in a run file `tests/hardware/runs/<date>-VSA-05a.md`.
