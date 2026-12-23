# Checklist: what is said of a display that goes, and comes back (FIX-77, OUT-12)

Only what a real cable shows; the tests do the rest with displays that are made up. About 3 minutes. Claude starts it, reads the
engine's state beside it and writes the run; the owner does the cable and the setting.

**You need:** this Mac and the HP P27q G4, extended, not mirrored, its cable within reach.

**To stop** at any time: `scripts/try.sh stop`.

    scripts/try.sh

- [ ] *Stap 1/4* GO: the HP shows the slide, the output is *On* and `output.on` is true.
- [ ] *Stap 2/4* Cable out, then GO once: the output is *Gone*, `output.on` is false and stays false, also after the GO; the app's own
  picture of the room follows the GO.
- [ ] *Stap 3/4* Cable in, touch nothing: within 3 s the HP shows the slide of that GO, the output is *On* and `output.on` is true.
- [ ] *Stap 4/4* System Settings › Displays: the HP mirrors this Mac. The output is *Waiting* and `output.on` is false. Extended again: the
  slide is back, *On*, and `output.on` is true.
