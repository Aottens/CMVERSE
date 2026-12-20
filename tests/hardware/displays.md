# Checklist: the picture on a real display (VSA-02b)

Only the owner ticks this (gate 3). It shows OUT-02, OUT-03, OUT-05, ENG-13 and the open question of MED-06: does a video play for
ten minutes without losing one picture? The program counts and writes down; you look and tick. About 45 minutes, 10 of them hands off.

**You need:** this Mac on its charger, a second display or projector with its cable, a phone for photos, and Terminal.

**To start,** type this in Terminal and press Return:

    cd ~/Documents/Projects/CMVERSE/subprojects/output && scripts/try.sh

**To stop,** at any time: press Control and C in that Terminal window. Or type in another one:

    ~/Documents/Projects/CMVERSE/subprojects/output/scripts/try.sh stop

The first start takes some minutes: it builds the program and makes the test video, which needs `ffmpeg` (it is on the owner's Mac). The picture comes on the **second** display only;
your own display keeps your windows. It stops by itself.

## 1. Before
- [ ] Connect the second display. In System Settings › Displays it is an *extended display*, not a mirror, and its refresh rate is 60 Hz.
- [ ] In System Settings › Lock Screen, write down what *Turn display off on power adapter when inactive* says, and set it to 5 minutes.
- [ ] Close what makes the Mac work hard. CMDMX may stay open.

## 2. Ten minutes, hands off (MED-06, ENG-13)
- [ ] Start with `scripts/try.sh`. Each display first shows its number for a few seconds, with its name, size and rate (OUT-02). They are right.
- [ ] A moving pattern fills the second display, with a small counting number at the top left, and a slide that changes every few seconds.
      A display that is not 16:9 has black bars above and below it, or beside it. That is right.
- [ ] Letters are sharp and the colours look right (OUT-05).
- [ ] Do not touch the Mac until it stops by itself. Neither display went dark and no screen saver came.
- [ ] Terminal says after *Minutes: 10*: **Smooth: no picture of the video was lost.** If it says something else, that is an answer too: do
      not repeat it until it is right.
- [ ] Copy the lines from Terminal, or the file it names, to Claude.
- [ ] Put *Turn display off* back to what it was.

## 3. Nothing of the Mac on the picture (OUT-03)
Start again with `scripts/try.sh 8`. Look at the **second** display while you do each of these, and take a photo of each.
- [ ] Push the pointer to the second display, slowly and fast. It comes back. A short flash at the edge: write it down.
- [ ] Move it to the bottom edge on that side and wait. No Dock comes up there.
- [ ] Drag a window to the second display and let go. Nothing of it covers the picture.
- [ ] In another Terminal window: `osascript -e 'display notification "Test" with title "Test"'`. It does not show on the picture.
- [ ] Open Mission Control (swipe up with three fingers), and go to another desktop. The picture stays as it is.
- [ ] Make a window on your own display full screen, and back. The picture stays as it is.
- [ ] Terminal says at the end: **Nothing lay over the picture.**, or it names what did. The pointer is named too when you pushed it there.

## 4. The same with *separate Spaces* the other way round (OUT-03), optional
- [ ] System Settings › Desktop & Dock › *Displays have separate Spaces*: turn it the other way. Log out and in again.
- [ ] Do part 3 once more. Terminal says in its first lines whether separate Spaces is on or off.
- [ ] Turn it back, and log out and in again.

## 5. Known again (OUT-02)
- [ ] `scripts/try.sh displays` shows each display with a long code. Copy the lines.
- [ ] Pull the cable out during `scripts/try.sh 2`. The picture does **not** jump to your own display. Put it back: the picture is back.
- [ ] Use another port of the Mac, or another cable, and restart the Mac. `scripts/try.sh displays` shows the same code, at least up to the third dash.
- [ ] Turn mirroring on in System Settings › Displays. `scripts/try.sh displays` says which display mirrors which. Turn it off again.

## 6. The first song (ENG-03, ENG-04)
- [ ] In Terminal: `~/Documents/Projects/CMVERSE/scripts/try.sh`. The app opens on your own display; the second display is black.
- [ ] Press GO through the first song. The second display shows each slide at once, the same as *Room* in the app.
- [ ] Click a slide further on, and go back. The right slide is there.
- [ ] `~/Documents/Projects/CMVERSE/scripts/latency.sh`, about two minutes. Copy its lines. Then `scripts/try.sh stop`.

## After
- [ ] What you saw and the copied lines go to Claude, who writes the run file in `tests/hardware/runs/`. Photos help, but are not needed.
