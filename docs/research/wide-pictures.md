# Research: wide pictures and zones

Read 2026-12-20 by three research agents, for VSA-05e (LAY-07). In our own words. **(?)** marks what no page confirmed.
"Read" is a page fetched whole; "summary" a search summary only. Pages refused: Proclaim's support (403), Logos community
(403), EasyWorship's forum (login), Resolume's forum (403 on one thread), Apple's Metal feature tables (could not be read).
Routes and splitters as such are in `screens-and-routes.md`; warp and blend in `screens-and-formats.md`.

## ProPresenter 7
- **Canvas:** screens are Single, Mirror, Grouped (one picture over a grid of outputs) or Edge Blend (2 to 5 projectors, the
  blend width setting the final size). No maximum size is stated; a *Placeholder* output takes a size typed by hand, to
  build before the hardware is there (read:
  [screen configuration](https://support.renewedvision.com/hc/en-us/articles/360041879173-Screen-Configuration-in-ProPresenter-7),
  [edge blending](https://renewedvision.com/blog/edge-blending-in-propresenter-7)).
- **Zones:** none. A triple-wide theme is made at 5760 × 1080 and ordinary text boxes are put left and right at absolute
  places; a box can take its text from another box of the slide, each with its own type (read:
  [text across screens](https://renewedvision.com/blog/video-working-with-text-across-multiple-screens-using-propresenter)).
  No *fill a section* for media (?).
- **A part of another screen:** not a crop. A splitter's output is cut into a grid (3×1, 2×1, 2×2) and each *screen* takes a
  cell; the tutorial's centre cell is IMAG with its own look (live video and a lower third), not the middle of the room
  (read: [splitters](https://renewedvision.com/blog/using-external-image-splitters-with-propresenter-7)). No crop on an NDI
  output (?).

## EasyWorship 7 and Proclaim
- **EasyWorship:** a triple-wide is a span the system or a Matrox box makes, all displays of one resolution; no grid, blend,
  zone or crop of its own (summary, [support topic](https://support.easyworship.com/support/discussions/topics/24000014452)).
  Its *Alternate Output* shows Main's content in its own theme, but foreground elements of a slide reach Main only, and Logo,
  Black and Clear touch both (read: [7.3](https://easyworship.com/blog/easyworship-7-3-alternate-output)).
- **Proclaim:** double- and triple-wide options and *virtual screens*; blending is left to Millumin through Syphon (summary,
  [triple wide](https://support.proclaim.logos.com/hc/en-us/articles/19864194712077-How-To-Use-Proclaim-In-A-Double-Or-Triple-Wide-Environment)).
  Users ask for splitting and blending of its own ([community](https://community.logos.com/discussion/131772/does-proclaim-support-triple-wide-scenarios),
  summary). Zones or a crop of another screen: not found (?).

## FreeShow and OpenLP
- **FreeShow:** outputs each on a display by X and Y, a size only for an invisible (NDI) window; no limit, region, crop or
  triple-wide guide found (read: [output](https://freeshow.app/docs/output); its issues not searched (?)).
- **OpenLP:** one display rectangle; some Linux cards cap the whole desktop at 2048 × 2048 (read:
  [dual monitors](https://manual.openlp.org/dualmonitors.html)); a size typed by hand misbehaves over several monitors
  (summary, [bug](https://bugs.launchpad.net/bugs/1717780)). No zones.

## QLab 5
- A cue names one *stage*, up to 16384 × 16384, built on Metal; a stage has *regions*, each through a *route* to a device
  (read: [introduction](https://qlab.app/docs/v5/video/introduction-to-video/)). Regions are dragged or typed, in pixels (?,
  a [forum thread](https://groups.google.com/g/qlab/c/DcbtCkX4-Wo)).
- **Placement** is against the stage only: *Fill Stage* (fit, fill, stretch) or a custom place in pixels from the stage's
  centre; no *fill region* (read: [video cues](https://qlab.app/docs/v5/video/video-cues/)). Users asked for a top-left origin.
- **One render:** the stage is drawn once and the regions are taken from it in a second pass, so two outputs of one stage
  show the same pixels; a stage that matches the video's size scales once and costs least (read, forum:
  [render](https://groups.google.com/g/qlab/c/66zaPFoAcu0)). A stream with other content needs a second stage.

## Resolume Arena 7, Millumin 4, MadMapper 6
- **Resolume:** no stated maximum; users name the graphics card's texture size, 16384, and draw larger work in bands
  (summary, [forum](https://www.resolume.com/forum/viewtopic.php?p=92176)). Triple-wide: a 5760 × 1080 composition cut into
  *slices*, each a part of the composition to a place on an output, typed or nudged by a pixel (read:
  [input selection](https://resolume.com/support/en/input-selection)). No named zones; layers have their own place and scale.
- **Millumin:** a canvas is the sum of its outputs; layers sit in pixels from its top left, fit or cropped to the canvas;
  slices take all or part of a canvas to an output, several from one (read: [canvas](https://help.millumin.com/v4/display/canvas/),
  [routing](https://help.millumin.com/v4/display/video-routing/)). Users miss the routing step (read, one
  [thread](https://forum.millumin.com/discussion/comment/5950/)). No zones.
- **MadMapper:** a pixel size per output, no maximum stated; how a surface takes a part of its input in version 6 (?)
  (read: [outputs](https://docs.madmapper.com/madmapper/6/6.-outputs)).

## Dataton WATCHOUT 7
- One stage with displays placed on it, overlaps blended by themselves (read:
  [stage](https://docs.dataton.com/watchout-7/stage/stage.html), [displays](https://docs.dataton.com/watchout-7/stage/displays.html)).
- A *virtual display* is a rectangle of the stage whose pixels become a new media item: the nearest thing to a stream that
  shows the middle of the room (read: [adding displays](https://docs.dataton.com/watchout-7-new/watchout/displays-and-outputs/adding-displays.html)).

## Splitters and the Mac
- **Datapath Fx4:** one input up to 4K over DisplayPort, which macOS sees as one large display; *Wall Designer* gives each
  output any rectangle of the input; a custom EDID (firmware 2.3.2 or later) sets the input's size (read:
  [Viz guide](https://docs.vizrt.com/viz-multiplay-guide/3.2/Using_Datapath_Fx4.html); summary,
  [Datapath FAQ](https://www.datapath.co.uk/resource-center/faqs/guides-troubleshooting/)). For bezels it advises an input larger
  than the screens with gap pixels between them. Whether 5760 × 1080 at 60 Hz is accepted: not found (?); its pixel rate
  (373 Mpx/s) is below 4K60's (497 Mpx/s), our arithmetic.
- **Matrox TripleHead2Go:** 5760 × 1080 at most, Mac support up to macOS 10.12 only (summary,
  [Matrox](https://video.matrox.com/en/products/gxm/connectivity-requirements)): not for a current Mac.
- **Size:** 16384 is the largest texture side of Apple's graphics (?, the feature tables could not be read; CMVERSE's output
  already asks the card, `gpu.rs`). One picture of 5760 × 1080 is 25 MB; 16384 × 16384 would be 1 GiB, several of which an
  output holds (now and next per screen): our arithmetic.

## Practice in churches
- A background over all three screens with lyrics in chosen thirds; during the sermon art in the middle (summary,
  [community](https://community.logos.com/discussion/comment/789317)). The stream gets a look of its own, a lower third over
  video, in ProPresenter's tutorial (read, above). Nobody describes the stream as the middle of the room (?).

## What this means for CMVERSE
- Every product draws one canvas and cuts it; QLab says so, the others behave so. CMVERSE's routes (OUT-01) already cut, but
  every screen is drawn at 1920 × 1080 (`subprojects/output/STATE.md`), so a 5760-wide canvas is letterboxed and its thirds
  are blurred. A screen must be drawn at its own size, one canvas unit a pixel (OUT-05).
- **Named zones that boxes follow exist nowhere.** ProPresenter, QLab, Resolume and Millumin all place against the whole in
  pixels. A zone with a name, and a box counted from its corner, is ours; MED-02 already asks media to fill a zone.
- **A screen that is the middle of another** exists only as WATCHOUT's virtual display. ProPresenter's way is a screen with a
  look of its own, which CMVERSE has (LAY-05, LAY-11). Both are useful: the room's middle on a lobby display or the stream when
  the lyrics stand there, a look of its own for a lower third.
- A ceiling in pixels keeps an output from running out of memory; a larger canvas is drawn smaller in its shape, never dark.

## Borrowed
| Idea | From | Where |
| --- | --- | --- |
| One canvas drawn once, outputs cut from it | QLab, Resolume, Millumin | LAY-07 |
| Up to 16384 on a side, the card's texture limit | QLab, Resolume | LAY-07 |
| A canvas the size of the splitter's signal, scaled once | QLab | LAY-07, OUT-05 |
| A screen that shows a rectangle of another | WATCHOUT (virtual display) | LAY-07 |
| Places counted from the top left, not the centre | Millumin (QLab users asked for it) | LAY-07 |
| Gap pixels between zones for bezels | Datapath | LAY-07 (zones are free rectangles) |

## Pitfalls to avoid
- Thirds that are blurred because the canvas was drawn at another size first (CMVERSE today).
- A stream that is a crop while its lyrics stand in the outer zones: it then shows none. A look of its own is the answer there.
- EasyWorship's foreground elements that reach one output only: a zone screen shows everything its screen shows.
- A Mac that does not offer the splitter's size: the EDID of the Fx4 sets it; the owner's run checks it.
