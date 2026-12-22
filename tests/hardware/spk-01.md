# Checklist: do two displays show a Go in the same refresh? (SPK-01)

Only the owner ticks this (gate 3). It answers what PRJ-08 may promise for edge blending on several outputs. The program measures and
writes down; you connect, start and watch. About 30 minutes, 20 of them hands off. Claude may start the runs and read the numbers
with you, in a session of its own.

**You need:** this Mac on its charger, the HP P27q G4 (or any second display) with its cable, and Terminal. For part 4 only: a phone
that films at 240 frames a second, and a stand or a steady hand.

**Once, to build:**

    cd ~/Documents/Projects/CMVERSE/trials/spk-01 && cargo build --release

**To stop** at any time: Control and C in that Terminal window. Each run also stops by itself.

The HP shows a large *Go 1*, *Go 2*, … over all of it. Your own display gets a small window at the right with the same; it never
takes your keyboard. You may go on working, but do not type into that window and leave the pointer off the HP.

## 1. Before
- [ ] Connect the HP. In System Settings › Displays it is an *extended display*, not a mirror, at 60 Hz.
- [ ] Close what makes the Mac work hard. CMDMX may stay open.

## 2. One feed per display, ten minutes (as VSA-05 will build it)

    target/release/spk-01 run secs=600 csv=each.csv

- [ ] The HP shows *Go 1*, *Go 2*, … and the window on your display the same numbers. Nothing lies over the picture on the HP.
- [ ] At the end the program prints a report. Copy it into the run file, or leave it to Claude.

## 3. One feed for both, ten minutes (one wide picture)

    target/release/spk-01 run secs=600 feeds=one csv=one.csv

- [ ] As in part 2. Copy the report.

The window on your display shows each Go later than the HP does full screen, by a number of refreshes that changes during a
run. The report takes one refresh off and says so, so its *One Go on both* is worth nothing with a window (run of 2026-12-22). If you can leave the Mac alone for ten minutes, `cover=all,all` covers both displays and needs no
such correction: the cleanest answer, but your own display is then covered too.

## 4. Optional: filmed at 240 fps (checks that the present times tell the truth)
- [ ] Start part 2 again with `secs=60`.
- [ ] Hold the phone so that the HP and the small window on your own display are both in the picture. Film 30 seconds in slow motion at 240 fps.
- [ ] Send the film to Claude, or count yourself: for ten Go's, the frames of the film between the number changing on one display and on the
      other. One frame of the film is 4.2 ms; the report's *One Go on both* should be about the same.

## 5. After
- [ ] Note anything odd you saw: a number that came late on one display, a flicker, a picture that stood still.

Done on 2026-12-22 (`tests/hardware/runs/2026-12-22-SPK-01.md`). What is not measured with this Mac and these displays, and stays open: two **equal** displays, and a **third** display.
