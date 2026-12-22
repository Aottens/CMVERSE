# Research: do several displays of one Mac show a Go in the same refresh? (SPK-01)

Written 2026-12-18, measured on two displays on 2026-12-22 (`tests/hardware/runs/2026-12-22-SPK-01.md`). **(?)** marks what is not
measured or what no source confirmed. The trial is `trials/spk-01/`.

**Answer: no.** Two displays of one Mac that both say 60 Hz ran at 60.0003 and 59.9508 Hz, so they slip a whole refresh against
each other every 20 s, whatever the program does. One feed for both changes nothing in that.

## The question
When one Go changes the picture on two displays of one Mac, do both show it in the same refresh, how far apart are they, and does
that hold over minutes? With one output per display, and with one feed for both (as one wide picture would be). The answer
decides what PRJ-08 (blending projectors) may promise and what the page must advise.

## How it is measured
`trials/spk-01` uses the output itself as a library: the same windows, the same feed per display, the same pace (wake 8 ms before
a refresh on a thread with macOS's time constraint) and the same present times that Metal reports for each picture. It shows
*Go 1*, *Go 2*, … on every display at once, every 1.5 s and a few ms more each time, so the Go lands everywhere in a refresh. From
the present times it works out:
- **each display's own rate**, to a ten-thousandth of a Hz, from the span of all its refreshes;
- **its phase**: how long after a refresh of the first display the other refreshes, and how fast that moves (ms a minute);
- **one Go on both**: how far apart the two displays showed it, and how often one of them took a refresh longer than usual.
  A display in a window shows each Go a refresh later than full screen, it was thought; the judge takes that refresh off first, so the
  number should compare the displays and not the window. The run showed that the compositor does **not** add exactly one:
  it changed by whole refreshes during a run. So this number is only good when both displays are full screen.

`cargo test` tries the judge on made-up displays: two of 60 and 59.95 Hz slip 50 ms a minute, two of equal rate keep their phase,
a Go held back a refresh on one display is counted, and a window's extra refresh is taken off one Go on both. A film at 240 fps is the check that the present times tell the truth;
it is optional and the owner's (`tests/hardware/spk-01.md`, part 4).

## What others say
- **No public way to lock them on a Mac.** No Apple document says the displays of one Mac are refreshed in step, and there is no
  genlock or framelock for an app. A program gets a display link per display, each on that display's own time:
  [Apple forums](https://developer.apple.com/forums/thread/112468), [CVDisplayLink](https://thume.ca/2017/12/09/cvdisplaylink-doesnt-link-to-your-display/),
  [Firefox](https://bugzilla.mozilla.org/show_bug.cgi?id=1759232). Whether the outputs of one Apple chip share a clock: no source (?).
- **Millumin** (Mac media server) says outputs of one Mac are not guaranteed to be in step
  ([forum](https://forum.millumin.com/discussion/comment/5940/), [forum](https://forum.millumin.com/discussion/comment/2427/)).
- **Resolume** says outputs are not necessarily in step even on one graphics card, and advises one output into a Datapath Fx4
  ([support](https://resolume.com/support/en/lots-of-outputs)).
- **ProPresenter** documents edge blending with a Matrox DualHead2Go or TripleHead2Go: one wide output, split in hardware
  ([ProPresenter 6](https://support.renewedvision.com/hc/en-us/articles/360011790053-Setting-Up-Edge-Blending-in-ProPresenter6),
  [ProPresenter 7](https://renewedvision.com/blog/edge-blending-in-propresenter-7),
  [splitters](https://renewedvision.com/blog/using-external-image-splitters-with-propresenter-7)). No statement about blending across
  separate outputs was found (?).
- **Windows**: NVIDIA Mosaic and Quadro Sync put several outputs on one timing, so a picture does not tear across them
  ([NVIDIA](https://www.nvidia.com/object/IO_10794.html), [framelock](https://http.download.nvidia.com/solaris/435.17/README/framelock.html));
  ordinary cards do not promise it. Watchout and disguise ask for workstation cards with sync for one seamless wall
  ([Watchout](https://www.dataton.com/watchout-users-guide/installation/hardware-synchronization)).
- **Splitters.** The Datapath Fx4's manual says its four outputs are genlocked to each other
  ([manual](https://www.manualslib.com/guide/4414330/datapath-fx4-multi-display-controller-user-guide.html)); its delay is one to two
  refreshes by users' reports, not by a data sheet ([Resolume forum](https://resolume.com/forum/viewtopic.php?p=58005)). Several Fx4s
  drift against each other unless they share a sync signal ([Millumin](https://help.millumin.com/v4/tutorials/how-to-synchronize-multiple-datapath-fx4/)).
  That a TripleHead2Go's outputs are in step follows from one input signal, but no source says so (?).

- **DeckLink cards** (looked up 2026-12-22, on the owner's question). Blackmagic's
  [SDK](https://sdk-doc.blackmagicdesign.com/decklink-sdk/HighLevel/synchronized.html) can start several outputs as one *playback
  group*, when the card says it can. Each output then needs a common reference signal; the DeckLink 8K Pro is the exception, whose
  own outputs keep step without one. Users' experience is mixed: Resolume says Blackmagic outputs always need an external
  reference ([support](https://resolume.com/support/en/lots-of-outputs)). A Millumin user saw two outputs of an 8K Pro out of step
  even with a sync generator. Millumin answered that the program must keep step too, and says it has since released
  that ([forum](https://forum.millumin.com/discussion/comment/5112)). Not tried here (?).
- **ProPresenter, once more** (2026-12-22): version 7 blends separate outputs or thirds of one wide output, as the user likes
  ([tutorial](https://renewedvision.com/blog/edge-blending-in-propresenter-7)). No promise that separate outputs are in step was found, and
  no warning either (?).

## What was expected before the run
Each display refreshes on its own clock. Then the second refreshes some fixed part of a refresh after the first, anywhere from 0
to 16.7 ms at 60 Hz; when their rates differ by a hundredth of a Hz, that part moves by 10 ms a minute and goes round in under two
minutes. One Go then reaches the two displays up to one refresh apart, never more unless one of them misses a refresh. For a still
slide that is one refresh of a cross-fade: probably not seen (?). For moving video across a blend, the two halves show different
frames for that part of every refresh, which is what the forums call tearing at the seam. Feeding both from one thread changes
nothing in this: the display, not the program, decides when it shows a picture.

## Two displays (2026-12-22)
The HP P27q G4 full screen beside the Mac's own display with a window, ten minutes each way:

| | One feed per display | One feed for both |
| --- | --- | --- |
| Rates by the present times | 60.0003 and 59.9508 Hz | the same |
| Slip | 49.536 ms a minute, a refresh in about 20 s | the same |
| The two show a different frame of a moving picture | 53 % of the time | 55 % of the time |
| Held a refresh too long, of 36,000 | 9 (Mac), 5 (HP) | 31 (Mac), 2 (HP) |

- The expectation holds: each display has its own clock. The slip is as large as two rates 0.05 Hz apart must give.
- One feed for both is worse: it follows one display's clock, so the other holds a picture a refresh too long every 20 s.
- **One Go** cannot be judged finely, as the Mac's display had a window. As shown, uncorrected, it reached the two displays 18 ms apart
  (median; 95 %: 32 ms) and with one feed 14 ms (95 %: 23 ms). Both full screen is expected to be a refresh at most (?).

## One display, a window (2026-12-18)
A window of 352 × 198 on the Mac's own display, 20 s: 60.0003 Hz by its present times, 1,221 refreshes, no picture held too long,
13 Go's shown after 31 ms (median; 95 %: 39 ms). The window costs a refresh more than full screen, as in SPK-02. This only shows
the trial works; it answers nothing of the question.

## What it means for PRJ-08 and OUT-11
- **PRJ-08:** the Mac cannot keep separate displays in step. *In step* can be promised for routes on one output (one wide output with
  a splitter), and by PRJ-08's own words the page then says so and advises that splitter. The advice: write that in PRJ-08 in place of
  *SPK-01 measures whether the Mac can*; allow separate displays with the warning; promise a DeckLink card's outputs only
  after measuring them on that card, in phase 2. The owner decides later (`STATE.md`).
- **OUT-11** can stay as it is: it promises the same frame of the output's clock and says each display adds its own refresh.

## Not measured, and why
- **Two displays that are both full screen**: the Mac's own display is the owner's and was not covered.
- **A DeckLink card** with several outputs: not tried.
- **Two equal displays** and a **third display**: this Mac has neither. Two equal displays of the same make would show whether equal
  rates keep a steady phase; a third whether more displays behave the same.
- **Projectors**, a **splitter**, and **Windows**: none at hand.
