# Module spec: engine (ENG)

Owner: `cmverse-core`, `cmverse-daemon`, the contracts with `subprojects/app` and `subprojects/output`.
Status: **approved** 2026-12-16 (SPC-01, #1). Phase 1. Structure: ADR-001. ENG-10 made precise 2026-12-21 (owner, the split of VSA-04).

## Purpose
The screens go on whatever happens to the rest, and they follow the operator at once.

## Definitions
- **Live state:** what is on now: the service item, the slide, the media, the message, the countdown, the music,
  black or logo, what was cleared.
- **Scene:** everything one screen shows, resolved: layers with text, style, media, position and transition.
- **Live command:** one of `live.md`'s commands. Nothing else changes a screen.

## Criteria
- **ENG-01** **Scenes are computed.** `scene(library, service, look, live state, screen)` is a pure function in the core.
  The same input gives the same scene. Tests `eng_01_…`, scenarios `ENG-01-*.json`.
- **ENG-02** **Only live commands change a screen.** Editing, searching, importing, syncing, opening a window or another
  service changes no scene. One exception, chosen by the user: *Update live* on an edited song (LIV-09). Tests run every
  other command against a running service and compare the scenes. Tests `eng_02_…`.
- **ENG-03** **Fast.** From a live command in the daemon to the first changed frame handed to a display: at most 50 ms at
  60 Hz, 95 of 100 times, with three screens, one NDI output and a 1080p background playing. The output measures it and
  `scripts/latency.sh` prints it; a PR that touches this path carries its line. On NDI the receiver's delay is not counted.
- **ENG-04** **The next one is ready.** The daemon sends each screen's next scene ahead of time; the output has its text
  drawn and its media opened before Go. A jump to another slide is at most 100 ms by the same measure. Tests `eng_04_…`.
- **ENG-05** **The app may go.** An app that crashes, hangs, is killed or starts again changes no screen and stops no video.
  The new app shows the live state within 2 s of its window opening. Only *Quit* stops everything: it asks first while an
  output is on (UI-14), then the output and the daemon stop and are not started again. Tests `eng_05_…` and the run.
- **ENG-06** **The daemon may go.** When the daemon stops, the output keeps its scenes, a video plays on and a countdown
  counts on. The output starts the daemon again within 2 s; it reads the saved live state, compares it with what the
  output says is on, and changes nothing on screen. Tests `eng_06_…` with a fake output.
- **ENG-07** **The output may go.** When the output stops, the daemon starts it again and sends the current scenes; the
  picture is back within 3 s, a video at the place where it would be. The app says what happened. Tests `eng_07_…`.
- **ENG-08** **Nothing is lost.** The service and the live state are saved within 1 s after a change, to a temporary file
  that is then renamed. After a power cut CMVERSE opens the last service where it was, with the screens **black** until
  the operator presses *Restore* or Go. A *Black*, a clear and a song off the list (LIV-03, 06, 08) are part of the live state: after a crash of the
  engine, the app or the output they are as they were and no screen changes (ENG-06, ENG-07). After a power cut they come back under the black of the start, so that a *Black* that was on stays on after
  Go. Tests `eng_08_…`.
- **ENG-09** **The library is safe.** SQLite in `~/Library/Application Support/CMVERSE/`, every edit one transaction; a copy
  a day in `~/Documents/CMVERSE/Backups`, 30 kept. A damaged library is set aside with its name and date, the last good
  copy is opened and the app says so. Tests `eng_09_…`.
- **ENG-10** **Undo.** Every edit of a song, service, layout or look can be undone, 100 steps, in one history, as CMDMX's (its
  `undo.md`): *Undo* and *Redo* name the step they take. An undone edit is saved as a new edit (LIB-03), so it is a version too (SNG-12).
  While a text is typed, ⌘Z is that field's own until it is saved; the *Layouts* page keeps its own undo until it is left (LAY-08), and
  its *Save* is one step. Live commands are not undo
  steps; a mistake there is taken back with *Back* and *Restore* (LIV-04, LIV-07). Tests `eng_10_…`.
- **ENG-11** **Local only.** The app's port listens on this Mac alone and refuses a browser (a request with `Origin`).
  Nothing is sent anywhere without the user turning it on; CMVERSE runs a service without internet. Tests `eng_11_…`.
- **ENG-12** **Errors in plain words.** Each failure gives the operator one line that says what and where ("The stream
  screen has no output"), once, and stays in the messages until it is solved. Tests `eng_12_…`.
- **ENG-13** **No sleep.** While an output is on, the Mac and its displays do not sleep and no screen saver starts.
