# Checklist: the displays and the state of each output on real displays (VSA-05b, OUT-02, OUT-04, OUT-09)

Only the owner ticks this (gate 3). The tests check the words and colours with displays that are made up; this run checks them with
real ones, and pulls a cable, which no test can do. About 15 minutes, in the same sitting as `tests/hardware/vsa-05a.md` and
`tests/hardware/spk-01.md`, after part 2 of VSA-05a. Claude may start the runs and read the words with you, in a session of its own.

**You need:** this Mac and the HP P27q G4, extended, not mirrored, the HP's cable within reach, and Terminal.

**To stop** at any time: `scripts/try.sh stop`.

## 1. The Screens page
    scripts/try.sh

In the app, click *Screens* in the rail (or ⌘5).

- [ ] Both displays are listed, numbered 1 and 2, each with its name, its size and its rate; this Mac's own display is marked as the
  operator's.
- [ ] The HP says which output it carries; this Mac's display carries none.
- [ ] The output is *On*, in green. Under the room's picture on the right it says *On* too.
- [ ] ⌘1 (*Service*) shows the slides again.

## 2. Pulled out and back
Leave the Screens page open and GO a slide or two, so that something is on.

- [ ] Pull the HP's cable. Your own display does not blink, and nothing of the HP's picture comes onto it.
- [ ] Within a few seconds the output says *Gone*, in amber, and a line names the HP.
- [ ] GO once while the HP is out.
- [ ] Put the cable back. Within 3 s, without a click, the HP shows the slide that is on now (the one after your GO), and the output
  is *On* again; the line is gone.

## 3. A mirror
- [ ] In System Settings › Displays, set the HP to mirror this Mac. The Screens page names the HP as a mirror, as a problem, and the
  output is not *On* (it says *Gone* for now: FIX-16). Nothing of the HP's picture comes onto this Mac's display.
- [ ] Set it back to an extended display: within a few seconds the HP shows the slide again and the output is *On*.

## 4. After
- [ ] `scripts/try.sh stop`. Tell Claude what you saw, or write it in a run file `tests/hardware/runs/<date>-VSA-05b.md`.
