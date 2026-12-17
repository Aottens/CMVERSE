# Research: screens, projectors, Mac video and song formats

Read 2026-12-16 by two research agents; the Blackmagic facts also from the owner's app CM-NDItoSDI. In our own words.
**(?)** marks what no page confirmed.

## Canvas, warp and blend
- **QLab 5** ([video output](https://qlab.app/docs/v5/video/video-output/)): a *stage* (a raster up to 16384 × 16384), *regions*
  of it, *routes*, and *devices* (a display, NDI, Syphon). Cues know the stage only, so a projector is swapped without
  touching the show. Overlaps are computed from the regions, with a manual setting; one blend gamma per stage; the blend
  drawn hatched; a warp per route (perspective, linear, bezier) with a grid.
- **Resolume Arena** ([edge blending](https://resolume.com/support/en/edge-blending),
  [warp](https://resolume.com/support/en/output-transformation)): four large corner points first, finer points after; overlap of
  at least 15 %; gamma overall and per colour, power and luminance of the fade; black level compensation that lifts what
  does not overlap; a test card.
- **Millumin** ([soft edge](https://help.millumin.com:443/docs/display/softedge)): projectors of one resolution, an overlap of
  5–10 %, the brightest projector dimmed to match. Says itself that soft edge does not remove the black level.
- **MadMapper** ([guide](https://download.madmapper.com/softedgeressource/MadMapper-Soft-Edge.pdf)): a default gamma of 1.8; all
  outputs on one GPU to stay in time.
- **WATCHOUT** ([docs](https://docs.dataton.com/watchout-7-new/watchout/displays-and-outputs/edge-blending.html)): geometry first, blend
  after it, or the overlap differs along the edge.

## Several displays on one Mac
- How many depends on the chip ([Apple](https://support.apple.com/en-us/101571)). Ask the Mac, never promise a number.
- No source says two displays on a Mac refresh in step, and none says they do not. An edge blend with moving video
  depends on it: **measure before building** (SPK-01).
- Trouble others report: mirroring left on, the *separate Spaces* setting, the menu bar on an output, video that does not
  come back after a restart.

## Drawing
- Metal can [compile shaders from source at run time](https://developer.apple.com/documentation/metal/mtldevice/makelibrary(source:options:)).
- ProRes 4444 is the codec macOS plays with transparency; HAP needs [its own decoder](https://github.com/Vidvox/hap-in-avfoundation).
- Whether AVFoundation loops a video without a visible gap: yes, read as a file and fed by ourselves (`rust-output.md`).

## NDI
- Straight-alpha BGRA works; UYVA costs less to send ([frame types](https://docs.ndi.video/all/developing-with-ndi/sdk/frame-types)).
- Royalty-free; link to ndi.video near each place it is used, the trademark line in the About window, and our licence
  text must cover NDI's when the library is shipped ([licensing](https://docs.ndi.video/all/developing-with-ndi/sdk/licensing),
  [distribution](https://docs.ndi.video/all/developing-with-ndi/sdk/software-distribution)). The licence file in the SDK itself was not read.

## Blackmagic
- The [DeckLink SDK](https://sdk-doc.blackmagicdesign.com/decklink-sdk/section1.html) needs Blackmagic's Desktop Video on the Mac. An
  app with the hardened runtime [could load it](https://developer.apple.com/forums/thread/756555) only with library validation off.
- **CM-NDItoSDI** has this working in code: finding devices, `IDeckLinkKeyer` external keying, scheduled playback with
  the SDI clock leading and the newest picture winning, BGRA frames, black when the source is gone. Its README (2026-11-12)
  says it was not yet tried on a card.
- Blackmagic's [specifications](https://www.blackmagicdesign.com/products/decklink/techspecs) name a Mac Pro for the cards with
  four or more connectors. Such a card in a Thunderbolt chassis is what that app is written for; not yet tried.
- [UltraStudio Express HD](https://www.blackmagicdesign.com/products/ultrastudio/techspecs) is listed with fill and key.
- **ATEM:** an [official SDK](https://blackmagicdesign.com/developer/products/atem/sdk-and-software), and a network protocol others have
  worked out. Licences not checked.

## Songs
- **OpenLyrics** (XML), **ChordPro** (text), **OpenSong** (XML): open formats others read.
- **ProPresenter `.pro`:** protobuf. A [community schema](https://github.com/greyshirtguy/ProPresenter7-Proto) (MIT, unofficial) follows
  new versions and warns against writing. Reading only.
- **SongSelect:** CCLI [takes no new API partners](https://documenter.gw.postman.com/view/metadata/TzseGkmA). What a member can download by
  hand depends on the plan (?).
- What CCLI wants on the screen and reported: (?), the owner asks CCLI.

## Mac and Windows (read 2026-12-16, search results only, not the whole pages)
- **ProPresenter 7** was written again for both at the same time ([Renewed Vision](https://renewedvision.com/blog/propresenter-7-from-renewed-vision-now-available)).
  Whether the two share their code: (?).
- **Video into wgpu without a copy** works through its `hal` layer, which still changes and needs code per system; one
  developer put it off for that reason ([March 2026](https://ginokent.github.io/en/posts/2026-03-04-wgpu-video-playback-pipeline)).
  [moq-video](https://doc.moq.dev/lib/rs/crate/moq-video) does it on the Mac. Tried and measured: `rust-output.md`.
- **Text:** [Parley](https://github.com/linebender/parley) and [cosmic-text](https://github.com/pop-os/cosmic-text) lay text
  out the same on every system. Outline and shadow with them: (?).

## Borrowed
| Idea | From | Where |
| --- | --- | --- |
| Content knows a screen; a screen is routed to outputs | QLab | OUT-01 |
| Corners first, fine points after; geometry before blend | Resolume, WATCHOUT | PRJ-02, 04 |
| Blend gamma overall and per colour, black level lift | Resolume | PRJ-05, 06 |
| Overlap computed from the regions, drawn hatched | QLab | PRJ-04 |
| Dim the brightest projector to match | Millumin | PRJ-06 |
| Fill and key with the SDI clock leading, newest picture wins | CM-NDItoSDI | SDI-03 |
