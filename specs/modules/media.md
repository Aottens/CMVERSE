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
