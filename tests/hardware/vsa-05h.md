# Checklist: routes set on the Screens page, kept after a restart, and *Lock screens* (VSA-05h, OUT-13, OUT-10, OUT-09)

Only the owner ticks this (gate 3). The tests set routes and the lock with outputs and displays that are made up; this run checks
them with a real display, which no test can open. About 15 minutes, in the same sitting as `tests/hardware/vsa-05a.md`,
`tests/hardware/vsa-05b.md` and `tests/hardware/spk-01.md`, after VSA-05b's run. Claude may start the runs and read the words with
you, in a session of its own.

**You need:** this Mac and the HP P27q G4, extended, not mirrored, and Terminal.

**To stop** at any time: `scripts/try.sh stop`.

## 1. The lock comes by itself
    scripts/try.sh

In the app, click *Screens* in the rail (or ⌘5).

- [ ] Nothing is live yet: *Lock* in the status bar is open. The HP is black, nothing of the Mac on it.
- [ ] GO: the HP shows the room, and *Lock* is on by itself.
- [ ] On the Screens page everything that changes a route is off; its help tag says the lock is on.
- [ ] Click *Lock* to open it, and GO twice more: it stays open.

## 2. An output on the HP
- [ ] Only the HP offers to make an output; this Mac's own display does not (OUT-03: the app's window is there).
- [ ] Make an output on the HP. It has the HP's size and one route: the room, whole, on the whole output. The HP shows the room
  as before, nothing of the Mac on it, and the slide does not change.
- [ ] Give the output another name. The name changes on the page; the HP's picture does not move.
- [ ] Add a route and choose the stream: the HP shows the stream over the room at once (the later route lies on top).
- [ ] Set the stream's place to the right half of the HP (x 1280, y 0, w 1280, h 1440 on a 2560 × 1440 display): the stream
  lies in the right half, over the room, keeping its shape; the left half shows the room.
- [ ] Click *Lock* to close it: the Screens page is off again.

## 3. Kept after a restart
    scripts/try.sh stop
    CMVERSE_KEEP=1 scripts/try.sh

- [ ] The HP is black, nothing of the Mac on it; the Screens page has the same output and routes.
- [ ] GO: the HP shows the room and the stream as you left them, and *Lock* is on by itself.

## 4. No routes
- [ ] Open the lock, remove the output: the HP shows the room whole by itself again (OUT-01's default), and the slide does not
  change.

## 5. After
- [ ] `scripts/try.sh stop`. Tell Claude what you saw, or write it in a run file `tests/hardware/runs/<date>-VSA-05h.md`.
