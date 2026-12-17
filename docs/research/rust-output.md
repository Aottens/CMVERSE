# Research: can the output be written in Rust with wgpu? (SPK-02)

Measured 2026-12-17 on the owner's Mac: a MacBook Air with an M4 (Mac16,12; 10 cores, 8 GPU cores, 16 GB), macOS 27.2.1, its
own 60 Hz display, wgpu 31.0.1, Rust 1.99.1. Nothing here is a promise for another Mac. **(?)** marks what was not measured
or what no page confirmed. The trial is `trials/spk-02/`; every run is in `tests/manual/runs/2026-12-17-SPK-02.md`.

## The answer: yes
| Asked | Measured | Wanted |
| --- | --- | --- |
| The loop | at 144 seams of nine clips no frame missing, repeated or held wrongly: H.264 and HEVC at 25, 30 and 60 | no visible jump (MED-03) |
| Ten minutes, 150 seams | 4K at 30: none missing. 1080p at 60: 23 of 36,000 frames, or 130 with the quick Go | no frame dropped (MED-06): **open**, see *Time* |
| Go, until the picture is handed to the display | median 9 to 11 ms, 95 % within 18 ms, 204 commands a run | 50 ms (ENG-03) |
| Go, until the display says it is shown | median 31 to 33 ms, 95 % within 40 to 45 ms, in a window | stricter than ENG-03 |
| A jump, nothing drawn ahead, until shown | 95 % within 75 ms, at most 90 ms | 100 ms (ENG-04) |
| Copies of the decoded picture | none | none |

The Go and jump rows are with a 1080p video, three pictures of 1080p drawn per refresh and one read back whole, as NDI
would need. NDI itself was not used. No Swift version was made, because Rust did not fall short.

## Text: Parley and vello_cpu
- **Right, by the pixels.** In seven cases every drawn pixel, outline and shadow included, is inside the box: a line that
  breaks, high accents on capitals, twelve lines that shrink from 120 to 46 px, a word of 56 letters that shrinks instead
  of breaking, and text that grows to fill the box (LAY-03).
- **Sharp.** 92 % of the steps from black outline to white letter are at most one grey pixel wide; the rest are curves.
- **Fast enough.** Finding the size takes 0.01 to 0.3 ms (12 tries at most). Drawing a 1080p slide with outline and shadow
  takes 2 to 42 ms on one core. So it is drawn ahead, as ENG-04 says, and never on the thread that feeds the display.

| Library | For | Against |
| --- | --- | --- |
| **Parley 0.14 + vello_cpu 0.5** | Breaks, aligns, letter and line spacing; outline and soft shadow are there; needs no wgpu, so wgpu can move without it | Young: names still change; its filters say *experimental* and do not work with several threads |
| cosmic-text 0.19 (+ swash) | Used by a whole desktop | No outline or shadow in it: we would draw both |
| glyphon 0.12 | Draws on the GPU | On cosmic-text; no outline or shadow; was on wgpu 30 when 31 was out |
| Vello (GPU) | Same authors, everything on the GPU | Calls itself experimental; tied to a wgpu version; not tried |
| Core Text | The Mac's own | Mac only: lines would break elsewhere on Windows |

All are MIT or Apache, so they leave the licence of CMVERSE open. That a line breaks at the same place on Windows follows
from using no system text code, with the same font file; not tried (?).

## Video
- **How.** AVAssetReader decodes the file once; the next reader is opened while the first still plays, and its pictures
  join the same queue of six. The display's refreshes are counted and say which frame is due, so nothing drifts.
- **Judged from pixels.** Each test frame carries its number as black and white cells. They are read back out of the
  picture that goes to the display, next to the time the display says it was shown. The judge is tried on made-up faults.
- **The seam.** In runs of a minute the decoder's longest wait there was 18 ms, against 100 ms of pictures in the queue.
  Opened only when the last one is over, it was 19 ms (one short run): also enough, with less to spare.
- **A queue of six is thin.** Once in the ten minutes of 4K the decoder kept us waiting 182 ms, not at a seam, and one picture was
  left. Nothing showed, but VSA-07 should hold a quarter of a second or more.
- **Also seamless:** HEVC in 10 bits, HEVC in 4K at 30 and ProRes 422 HQ.
- **Not tried (?):** 23.976, 29.97 and 50 fps, files with sound, sound with a picture (MED-04, 05), transparency, HDR, and
  whether the colours equal QuickTime's.

## No copy
The decoder writes into an IOSurface. CoreVideo gives a Metal texture on it, and wgpu takes that texture. For every
picture of every run the texture's IOSurface was the decoder's own. Wrapping one costs 0.04 to 0.35 ms.

**What it needs of wgpu's open side:** five calls, all `unsafe` or behind `as_hal`: the device, the queue, `texture_from_raw`,
`create_texture_from_hal`, and for the display the same two again. It is about 260 lines, in two files.

**What it costs in upkeep.** wgpu had ten major versions from July 2024 to December 2026, about one a quarter. Of these five
calls, versions 22 to 28 changed little; 29, 30 and 31 each changed one or two, and 29.0 had no way to reach the queue.
Each is an hour's repair (?), but only a run on a Mac shows whether the picture is still right. So: pin one version, move
when there is a reason, and measure again when moving.

## Time: what VSA-02 must know
1. **Do not use `CAMetalDisplayLink` for the pace.** It asks for a picture 50 ms before it is shown, also with the latency
   set to 1. Seen on the glass that gives 95 % within 66 ms at best.
2. **Draw late.** Wake 8 ms before the refresh on a thread of high priority, and take what is true then. An ordinary
   thread wakes 5 ms late, misses the refresh, and Go then takes a refresh longer.
3. **Watch the queue.** One to a few times a minute macOS showed a picture one refresh late although it had it in time.
   Every later picture then waits behind it: without care Go drifted to 80 ms. Leaving out one new picture empties the
   queue, but at 60 fps that skips a video frame: 5 or 6 a minute here, at 30 fps none. Doing it only at a change of
   slide would hide it (?).
4. **Present it yourself.** wgpu cannot say when a picture was shown. With our own command buffer Metal does, and both
   numbers of ENG-03 can be measured for good.
5. **GPU times** read in the same command buffer come back as 0; read them two refreshes later.

**So a window at 60 fps gives one or the other**, and VSA-02 has to choose or find both. Both keep ENG-03, which counts
until the picture is handed over:

| 1080p at 60 fps, in a window | Go, shown (95 %) | Frames missing |
| --- | --- | --- |
| The display link's pace | 82 ms | 1 in a minute, 23 in ten |
| Late, and the queue emptied | 40 to 45 ms | 5 or 6 in a minute, 130 in ten |

Of those 130, 110 fell in the first two minutes, when the Mac was busy with other work (load average above 5); 20 in the
other eight. So the quick way also suffers more from a busy Mac (?).

**Is that Rust?** Not all of it. At the display link's pace a bare Swift and Metal window without video also slipped: 8
pictures late and 4 never shown in five minutes. The trial, with video and three pictures to draw, had 22 and 20 in ten:
late about as often, never shown more than twice as often. So a part comes from macOS's window compositor, and what the
rest comes from is not known (?). Three of the trial's missing frames were its own: the drawing thread once stood still
for 58 ms, cause unknown (?). The 130 of the quick way come from its own rule for emptying the queue, on top of those
slips; that way was not tried in Swift (?). On a display of its own, full screen, macOS may do without the compositor,
and Go may be a refresh faster (?): no display was taken over for this trial. **MED-06, no frame dropped in ten minutes,
was therefore still open** after the trial. VSA-02b's run is below.

### Full screen (VSA-02b, 2026-12-17)
**Ten minutes of 1080p at 60, with three pictures per refresh: none of 36,000 frames lost, none held too long**, on the Mac's own display, with a window over
all of it (`tests/manual/runs/2026-12-17-VSA-02b.md`). What differs from the trial: the window covers the whole display; the thread has macOS's time
constraint policy; the queue is never emptied, and a video never skips to catch up. Which of these did it was not tried (?). Go was handed over within 25 ms and
shown within 57 ms, 95 % of the time. A second display is still to be tried, so MED-06 waits for the owner's run.

A thread of ours has no autorelease pool: opening a reader for each time round left some 90 MB an hour behind, until it got one.

## Load while it plays
| | One 1080p picture | Three and a full readback |
| --- | --- | --- |
| This program | 6 to 18 % of one core | 21 to 36 % |
| The system's decoder | 1 to 5 % | 2 to 4 % |
| GPU time per refresh (of 16.7 ms) | 0.4 to 0.9 ms | 1.1 to 1.5 ms |
| Memory | 160 to 230 MB | 255 to 310 MB |

The whole GPU was 20 to 40 % busy by macOS's own count, at whatever clock it chose, the desktop included. The window itself
makes WindowServer use 40 % of a core.

## Windows, from documentation only
Nothing was run on Windows. Read by one research agent, 2026-12-17.
- **The same shape fits.** Media Foundation's [source reader](https://learn.microsoft.com/en-us/windows/win32/medfound/source-reader) gives
  pictures without a clock of its own, and [decodes on the GPU](https://learn.microsoft.com/en-us/windows/win32/medfound/mf-source-reader-d3d-manager)
  when it is given a Direct3D 11 device. No page promises a seamless loop. Going back to the start
  [lands on a key frame](https://learn.microsoft.com/en-us/windows/win32/api/mfreadwrite/nf-mfreadwrite-imfsourcereader-setcurrentposition), so
  a second reader opened ahead is the way there too (?). `IMFMediaEngine` can loop by itself but is not exact per frame.
- **Probably one copy, on the GPU.** The decoder hands out a slice of a
  [Direct3D 11 texture array](https://learn.microsoft.com/en-us/windows/win32/medfound/supporting-direct3d-11-video-decoding-in-media-foundation); wgpu draws
  with Direct3D 12 or Vulkan. The slice is copied into a texture both can open, as
  [vtsampler](https://docs.rs/crate/vtsampler/0.1.1/source/src/bridge/d3d11.rs) does in Rust. It never passes the processor. Sharing the
  decoder's own texture: (?). Who waits for whom (a fence) is not worked out there (?).
- **Formats.** [H.264](https://learn.microsoft.com/en-us/windows/win32/medfound/h-264-video-decoder) is in Windows, decoded by the GPU for sure
  only up to 1920 × 1088. HEVC is not in [Microsoft's list](https://learn.microsoft.com/en-us/windows/win32/medfound/supported-media-formats-in-media-foundation)
  and needs an extension from the Store (?). ProRes is not there at all. The [N editions](https://support.microsoft.com/en-us/topic/media-feature-pack-list-for-windows-n-editions-c1c6fffa-d052-8338-7a79-a4bb980a700a)
  need a media pack first.
- **So the piece is:** starting Media Foundation with a Direct3D 11 device; two readers in turn; a few shared textures
  filled by a GPU copy; opening them in wgpu; a fence; a lost device; and a plain word when a format is missing. More work
  than on the Mac. When Windows gets screens (phase 4), a file that cannot play there is best named at import.
