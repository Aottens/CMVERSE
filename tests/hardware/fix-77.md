# Checklist: a display that goes, and comes back (FIX-77, OUT-12; FIX-87, FIX-91, FIX-94, OUT-02, OUT-04)

Only what a real cable and a real window show; the tests do the rest with displays that are made up. About 5 minutes. Claude builds and
starts it, reads the engine's state beside it and writes the run; the owner does the cable and the setting.

**You need:** this Mac and the HP P27q G4, extended, not mirrored, its cable within reach, and a second port of this Mac (or a second cable) for it.

**To stop** at any time: `scripts/try.sh stop`.

    scripts/try.sh

- [ ] *Stap 1/6* *Screens* in the rail (⌘5), then GO: the HP shows the slide, the output is *On* and `output.on` is true. *Lock* in the
  status bar closes by itself.
- [ ] *Stap 2/6* Cable out, then GO once: the output is *Gone*, `output.on` is false and stays false, also after the GO; the app's own
  picture of the room follows the GO.
- [ ] *Stap 3/6* Cable in, touch nothing: within 3 s the HP shows the slide of that GO, the output is *On* and `output.on` is true.
- [ ] *Stap 4/6* Cable out, and in again at the other port: the slide is back. Claude compares the display's identity with the one before; if it
  is the same, this step shows nothing of FIX-87 and FIX-94 and the run says so. Back to the first port, and once more to the other: the
  slide is back each time. Open *Lock* in the status bar: until then *Identify* is off.
  *Identify* on the HP: its number for 5 s. When the number is gone, drag the HP to the other side of this Mac in System Settings ›
  Displays › *Arrange*: the HP keeps the slide, never the desktop, and the output stays *On*.
- [ ] *Stap 5/6* *Lock* is still open. *Make output* on the HP, then another name in the field of that output, and Return: after each of the
  two the HP shows the slide again within a second, and the output is *On*. It may be black for a moment; the desktop never stays.
  Then the cable to the first port, and back: the slide is there each time.
- [ ] *Stap 6/6* System Settings › Displays: the HP mirrors this Mac. The output is *Waiting* and `output.on` is false. Extended again: the
  slide is back, *On*, and `output.on` is true.
