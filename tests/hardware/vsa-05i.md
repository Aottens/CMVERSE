# Checklist: *Identify* and the test picture on real displays (VSA-05i, OUT-02, OUT-08, OUT-09)

Only the owner ticks this (gate 3). The tests draw the number and the test picture in memory and measure them, and give the
commands with made-up displays; this run checks them on a real display, which no test can open. About 10 minutes, in the same
sitting as `tests/hardware/vsa-05a.md`, `vsa-05b.md`, `vsa-05h.md` and `spk-01.md`, after VSA-05h's run. Claude may start the runs
and read the words with you, in a session of its own.

**You need:** this Mac and the HP P27q G4, extended, not mirrored, and Terminal.

**To stop** at any time: `scripts/try.sh stop`.

## 1. Identify
    scripts/try.sh

In the app, click *Screens* in the rail (or ⌘5). Nothing is live yet, so *Lock* is open.

- [ ] Each display has *Identify*. Click it on the HP: the HP shows its number as on the page, with its name, size and rate, in
  the middle third, over what it shows (black or the room), and after 5 s it goes by itself. The rest of the HP's picture does
  not move or blink.
- [ ] Click *Identify* on this Mac's own display: the same, in the middle of this Mac's screen, for 5 s; the app's window can still
  be clicked around it, and the pointer is not moved away.
- [ ] Click *Identify* on the HP twice, 3 s apart: the number stays until 5 s after the second click.
- [ ] With the displays mirrored (System Settings, Displays), the mirror's *Identify* is off and its help tag says why. Back to
  extended.

## 2. The test picture
- [ ] GO, then open *Lock*. Switch on the test picture of the HP's output: the HP shows the output's name, size and rate, a grid of
  squares, the safe area, grey steps from black to white, a white line that crosses it once every 4 s, and the edges of the route
  with the screen's name. The output is marked in amber with *Test picture*, on the page and under the room's preview.
- [ ] The line moves evenly, without jumps.
- [ ] GO while it is on: the HP keeps the test picture; the app shows the new slide live.
- [ ] Switch it off: the HP shows the slide of now at once, and the amber mark goes.

## 3. The lock
- [ ] Switch the test picture on, then close *Lock*: the test picture's switch and every *Identify* are off, with the lock in their
  help tag. Open *Lock* and switch the test picture off.

## 4. After
- [ ] `scripts/try.sh stop`. Tell Claude what you saw, or write it in a run file `tests/hardware/runs/<date>-VSA-05i.md`.
