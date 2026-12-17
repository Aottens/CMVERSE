# Module spec: media (MED)

Owner: `cmverse-core` (entries), `cmverse-daemon` (files), `subprojects/output` (playing).
Status: **approved** 2026-12-16 (SPC-01, #1). Phase 1. The model follows CMDMX's media library.

## Criteria
- **MED-01** **The library** holds images (PNG, JPEG, HEIC, TIFF, PDF pages) and video (MOV, MP4, M4V) as entries with a name,
  tags, size, length and a thumbnail. Files are copied into `~/Documents/CMVERSE/Media`; the same file is not stored
  twice. Tests `med_01_…`.
- **MED-02** **Filling a screen:** *Fill*, *Fit* or *Stretch*, with a point that stays in view when it is cut; over the whole
  canvas or one zone (LAY-07). Tests `med_02_…`.
- **MED-03** **Backgrounds loop** without a visible jump and go on under changing slides, also from one song to the next when
  both have the same. They make no sound. Tests `med_03_…`; what is possible comes from SPK-02.
- **MED-04** **A video** plays with sound, shows its time left in the app and on the stage, and can be paused, moved to a
  point and set to a begin, an end and a volume. At its end: hold the last frame, clear, or Go. Tests `med_04_…`.
- **MED-05** **Sound** goes to the chosen device of the Mac, and with NDI. When the device is gone the picture goes on and the
  app says so. Picture and sound differ at most 40 ms on a display. Tests `med_05_…` and the run.
- **MED-06** **Smooth.** A 1080p video at 25, 30 and 60 fps and a 4K one at 30 fps drop no frame in ten minutes with three
  screens on, on the owner's Mac. `scripts/latency.sh --video` counts them.
- **MED-07** **Live pictures in:** an NDI source as a background or in a box. When it is gone for 1 s, the layer is empty and
  the app says so; when it is back, so is the picture. Tests `med_07_…`.
- **MED-08** **Missing files** are looked for by their content, then named once; the item shows its thumbnail with a mark and
  Go skips nothing. Tests `med_08_…`.

## Music (owner 2026-12-17, IDEA-01)
For before and after a service, and under a moment in it. Own files only: no streaming service (IDEA-01 says why).
- **MED-09** **Playlists.** The library also holds sound (WAV, AIFF, MP3, M4A, FLAC) and playlists of it: a name, an order, shuffle,
  in a loop or once, a volume, and 0–10 s in which one piece fades into the next. A dropped folder becomes a playlist.
  *Borrowed:* ProPresenter's audio playlists; the sound files as CMDMX's TML-15. Tests `med_09_…`.
- **MED-10** **With the service.** An item can start a playlist: the announcements, the countdown, the collection. By default it
  fades out as soon as anything of another item is live, by Go, Back, a click, a key or a song off the list (LIV-01..04), so that
  nobody sings over it; with *Keep playing* it goes on until it is stopped or
  another one starts. Tests `med_10_…`.
- **MED-11** **By hand.** Play, pause, the next piece, the volume and *Fade out* (F6) are live commands (LIV-15). The app shows what
  plays and how long it still has. Music is not a picture: the clears, Black and Logo leave it. A video with sound fades it
  away and brings it back at its end. Rehearsal (LIV-10) starts no music. Tests `med_11_…`.
- **MED-12** **It plays on** when the app or the daemon stops, as a video does (ENG-05, ENG-06). It has its own sound device. When that is
  gone, the music is silent, the app says so, and it comes back with the device; it never jumps to another speaker by
  itself. A missing file is named by *Ready?* (SVC-08) and skipped. Music goes into NDI only where that is ticked.
  *Borrowed:* CMDMX's TML-18. Tests `med_12_…`.
