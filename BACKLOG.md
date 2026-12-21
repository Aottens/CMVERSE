# CMVERSE — Backlog

Status: `todo`, `doing`, `done (date, #PR)`, `gate3: <checklist path>` or `blocked: <why>`. Sizes: S under half a day, M a
day, L several days, as in CMDMX. `scripts/check-tracking.py` checks this file.

## Harness and specs

| Id | Task | Spec | Size | Status |
| --- | --- | --- | --- | --- |
| HAR-01 | Port the CMDMX harness: tracking check, risk gate, review, dashboard, orchestrator, working rules. | TRK, ARV, RSC | S | done (2026-12-16) |
| SPC-01 | Product requirements, ADR-001, the module specs of all phases and the sketch of the main window, after field research. Owner approves. | all | L | done (2026-12-16, #1) |
| HAR-02 | Turn the review on: the secret `CLAUDE_CODE_OAUTH_TOKEN` is set (2026-12-16) and #2 is the first PR reviewed; fifteen PRs in shadow are in `tests/manual/runs/2026-12-17-HAR-02.md`. The owner turned `AUTOMERGE` on (2026-12-17). | ARV-16 | S | done (2026-12-17, #16) |

## Trials

Small, thrown away after, each ends in a run file with numbers and a line in `DECISIONS.md`. They may change criteria.
Each comes before the build it decides: SPK-02 before VSA-02, SPK-04 before VSA-04; SPK-01 and SPK-03 during phase 1.
Builds: each apart; they share nothing.

| Id | Task | Spec | Size | Status |
| --- | --- | --- | --- | --- |
| SPK-01 | Two and three displays on one Mac: do they show the same frame in the same refresh, with equal and unequal displays? Filmed at 240 fps and from present times. Decides what PRJ-08 may promise. | PRJ-08, OUT-11 | S | gate3: `tests/hardware/spk-01.md` |
| SPK-02 | The output in Rust with wgpu on the owner's Mac: text and a looping 1080p video. Is the loop seamless, does the video reach the GPU without a copy, how long from command to frame? If not good enough, the same with Swift and Metal. Decides ADR-004's output and the player for MED-03. | ADR-004, ENG-03, MED-03, 06 | M | done (2026-12-17, #10) |
| SPK-03 | CM-NDItoSDI on the owner's card and mixer with a transparent NDI picture: is fill and key clean? The switch needs it, so a problem here is found during phase 1. Needs the hardware, so the owner. | OUT-06, SDI-03 | S | todo |
| SPK-04 | A folder of small files in OneDrive and in Google Drive, between a Mac and a Windows computer: how long an edit takes, files on demand, thousands of files, both offline at once. Decides ADR-002. Needs the owner's accounts. | LIB-03, 07, 14 | S | todo |
| SPK-05 | The main window as one app for Mac and Windows, with made-up songs: list, slides, GO, previews, in CMDMX's look. The owner uses it beside CMDMX and chooses: one app, or SwiftUI on the Mac. Says which toolkits were weighed and why this one. | ADR-004, UI-01..11 | M | done (2026-12-17, #9) |

## Phase 1: a whole service, at the desk

Built beside CMDMX (`specs/PRD.md`, 5). Each row is a build of its own unless a `Builds:` line
says otherwise; the L rows are split into tasks when they are next. VSA-01 (the engine), VSA-02 (the output) and VSA-03 (the app) come first and have their own tables below.

| Id | Task | Spec | Size | Status |
| --- | --- | --- | --- | --- |
| VSA-04 | The library: edits as files, the own database, search, the song editor, arrangements, breaks, versions, undo. | SNG-01..09, 12..14, LIB-03..06, 08, ENG-09, 10 | L | todo |
| VSA-06 | All of live: clears, restore, black, logo, transitions, messages, countdown, rehearsal. | LIV-03, 06..13 | L | todo |
| VSA-07 | Media: library, backgrounds, video with sound. `scripts/latency.sh` again, with a background that plays. | MED-01..06, 08, ENG-03, UI-11 (a moving picture at least 5 a second) | L | todo |
| VSA-16 | Music: sound files, playlists, with an item or by hand. After VSA-07. | MED-09..12, LIV-15 | M | todo |
| VSA-08 | NDI out with transparency, and in. `scripts/latency.sh` again, with an NDI output: the whole of ENG-03. | OUT-06, 07, MED-07, ENG-03 | M | todo |
| VSA-09 | Control and signals, with a run beside CMDMX on Art-Net. | LNK-01..06, UI-12 | M | todo |
| VSA-11 | Imports and export of songs. | SNG-10, 11 | L | todo |
| VSA-12 | The rest of the service: adding by typing, per item settings, piles, from an earlier one, export, *Ready?*. | SVC-02, 04..08 | L | todo |
| VSA-13 | Easy, both languages, VoiceOver, the CPU budget. | LIV-14, UI-15..17 | M | todo |
| VSA-14 | Packaging: the app bundle, DMG, notarisation, the manual. Its spec is ported from CMDMX's `release.md` first. The first public release follows VSA-15 and says *at your own risk*; its licence is decided (GPL-3.0-or-later with the NDI and Blackmagic exception). | new REL | M | todo |
| VSA-15 | Last Sunday's service at the desk, beside the current program, compared slide by slide: the end of phase 1. | PRD 4 | S | todo |

### Screens, layouts and the stage (VSA-05, split 2026-12-19)

VSA-05 was too large for one build; the owner approved this split on 2026-12-19. Clock, countdown, video time and the stage's message come with VSA-06 and VSA-07.
Builds: VSA-05a; VSA-05b; VSA-05h; VSA-05i; VSA-05c; VSA-05j; VSA-05d; VSA-05k; VSA-05e; VSA-05f; VSA-05l; VSA-05m; VSA-05n; VSA-05o; VSA-05g. Each a build of its own, in this order: the editor last of the building, so that everything it edits exists; VSA-05g after SPK-01's run. VSA-05b was too large for one build and became three (2026-12-19): what the displays are and how each output is, then routes and the lock, then identify and the test picture, which need a display more than the others. VSA-05c was two M and became two builds (2026-12-19): looks first, then languages with the layouts and looks to begin with, which need both. The stage was two M and became two builds (2026-12-19): its boxes first, then chords, which need drawing of their own. The editor, VSA-05f, was an L and became five builds (owner, 2026-12-20): the rules and *Save* without a page, the picture of a layout being edited, the page with its boxes, their type, then zones and the size.

| Id | Task | Spec | Size | Status |
| --- | --- | --- | --- | --- |
| VSA-05a | Several screens and routes: a screen to any number of outputs, several routes on one output for a splitter, black where no route lies, the leading screen until a route is set, and which screens count for `output.on` and `output.ready`. | OUT-01, OUT-12, FIX-10 | M | gate3: `tests/hardware/vsa-05a.md` |
| VSA-05b | Displays and their state on the Screens page. Tasks: the output tells its displays and the state of each output, with a line while a display is gone (M); the daemon passes both to the apps (S); the Screens page shows them (S). | OUT-02 (the list), OUT-04 (the rest), OUT-09 (the state) | M | gate3: `tests/hardware/vsa-05b.md` |
| VSA-05h | Routes set on the Screens page, written for the next start, and *Lock screens*. Tasks: the command and its file (S), the editor (M), the lock (S). | OUT-13, OUT-10, OUT-09 (the lock) | M | gate3: `tests/hardware/vsa-05h.md` |
| VSA-05i | *Identify* and the test picture, each on one display by a command. Tasks: the commands in the daemon (S), the picture in the output (M), the buttons in the app (S). | OUT-02 (identify), OUT-08 | M | gate3: `tests/hardware/vsa-05i.md` |
| VSA-05c | Looks. Tasks: a layout per kind and the layers per screen, and the command that chooses a look, in the core and the daemon (M); the live look in the status bar (S); one Go for a room and a stream each in its own layout, drawn (S). | LAY-05, LAY-11 | M | done (2026-12-19, #32) |
| VSA-05j | Languages and what CMVERSE begins with. Tasks: a part's translation in the core and in the scene (S); two languages drawn in one box, each with its own type (M); the five layouts and two looks (S). The editing of translations is VSA-04's (SNG-02). | LAY-04, LAY-09, SNG-02 | M | done (2026-12-19, #35) |
| VSA-05d | The stage, with the next slide and operator's note boxes of VSA-02d. Tasks: the boxes next slide, next title, part, arrangement and note in the core and the scene, with an item's note (M); the arrangement drawn with its place in its own type (S); the stage layout to begin with, drawn and measured (S). | LAY-06, LAY-01 | M | done (2026-12-20, #36) |
| VSA-05k | Chords on the stage: `[G]` in the text drawn over its syllable in a slide box that asks for them, and taken out of every other box. Moving them to the item's key is VSA-04's (SNG-13). | LAY-06 (chords), SNG-13 (shown) | M | done (2026-12-20, #37) |
| VSA-05e | Wide pictures and zones. Tasks: each screen drawn at its own size up to 8K's pixels, routes cutting that one picture (M); zones, and boxes placed against them, in the core (S); a screen that shows a zone of another, in the core and the drawing (S). | LAY-07 | M | gate3: `tests/hardware/vsa-05e.md` |
| VSA-05f | The editor's rules and *Save*, without a page yet. Tasks: a layout is a stage layout or not, and `Layout::check` in the core (S); the commands that save and remove a layout in the daemon, refused while locked or when the check fails, written to `layouts.json`, reaching the screens at the next live command (M); the state carries the layouts whole and the app reads them (S). | LAY-08 (the stage, *Save*), LAY-06 (overlap), OUT-09 (layouts) | M | done (2026-12-20, #41) |
| VSA-05l | The picture of a layout being edited. Tasks: the slide with the most characters in the core (S); the daemon sends a layout being edited with a slide to the output (S); the output draws it, never on a display's thread (M). | LAY-08 (the picture), LAY-10 | M | done (2026-12-20, #43) |
| VSA-05m | The *Layouts* page. Tasks: the list, new, new stage layout and remove; the canvas with the picture, dragging, typed places, undo, *Save* and *Revert* (M); snapping, and a stage box that stops against another (S); boxes of every kind added, removed and put in front or behind, with the stage's 4 % (S). | LAY-08 (boxes, snapping, undo, the stage), UI-06 | M | done (2026-12-20, #44) |
| VSA-05n | The type of a box. Tasks: all of LAY-02 (M); the languages, the second's type and the chord type (S). | LAY-08 (type), LAY-02, LAY-04, LAY-06 | M | done (2026-12-21, #54) |
| VSA-05o | Zones and the size in the editor. Tasks: the size, 16 to 16384 (S); zones added, named, dragged and removed, and a box into or out of a zone keeping its place (S). | LAY-08 (zones and size), LAY-07 | S | done (2026-12-21, #55) |
| VSA-05g | Measuring with three screens: `scripts/latency.sh` again with three screens, and LAY-10 for every screen. After SPK-01's run (gate 3, `tests/hardware/spk-01.md`). | OUT-11, ENG-03, LAY-10 | S | todo |

### The engine (VSA-01, split 2026-12-16)

Four builds, in this order, and a last one after VSA-02, which can start after the third. Songs and services come from a test file until VSA-04. What
CMDMX already has tested (the lints, the local server, saving) is copied with its origin noted. Crates for imports and
control are made when VSA-11 and VSA-09 need them.
Builds: VSA-01a + VSA-01b; VSA-01c + VSA-01d; VSA-01e + VSA-01f; VSA-01g; VSA-01h.

| Id | Task | Spec | Size | Status |
| --- | --- | --- | --- | --- |
| VSA-01a | The workspace with its lints and CI job; in the core a small song, service, look and layout, and `scene()` as a pure function, with the runner for `tests/scenarios/`. | ENG-01 | M | done (2026-12-16, #5) |
| VSA-01b | Live commands in the core: Go, Back, a jump to any slide or part, a second Go that is ignored. Every other command leaves the scenes as they were. | ENG-02, LIV-01, 02, 04, 05 (the core's half) | S | done (2026-12-16, #5) |
| VSA-01c | The daemon and its contract with the app (`INTERFACE.md`): state out, commands in, on this Mac alone, a browser refused. An app that goes and comes back changes nothing and gets the state at once. CI runs the engine's tests on Windows too (ADR-004). | ENG-05, 11 | M | done (2026-12-17, #8) |
| VSA-01d | Errors as one line in plain words, once, until solved. | ENG-12 | S | done (2026-12-17, #8) |
| VSA-01e | Saving the service and the live state within 1 s; after a power cut it opens where it was, with the screens black. | ENG-08 | S | done (2026-12-17, #13) |
| VSA-01f | The contract with the output (`INTERFACE.md`): the scene, the next one ahead of time, answers back. With a small fake output that the tests use. | ENG-04 (the daemon's half) | M | done (2026-12-17, #13) |
| VSA-01g | Daemon and output watch each other: whichever stops is started again by the other and nothing changes on screen; a real quit stops both. The daemon's half, tried with the fake output. | ENG-05, 06, 07 | M | done (2026-12-18, #21) |
| VSA-01h | After VSA-01g and VSA-02: the same watch in the real output. It starts the daemon again, stops on *Quit*, and is tried by killing each process with a picture on a display. | ENG-05, 06, 07 | S | done (2026-12-18, #23) |

### The output (VSA-02, split 2026-12-17)

In Rust with wgpu (ADR-004). What the trial learned: `docs/research/rust-output.md`; its code in `trials/spk-02/` goes when VSA-02 and VSA-07 have what they need.
VSA-02a can be built beside the engine; VSA-02c needs VSA-01f.
Builds: VSA-02a; VSA-02b; VSA-02c; VSA-02d. Apart: the first three are an M each, VSA-02b waits for the owner's run, and VSA-02d is done a kind at a time.

| Id | Task | Spec | Size | Status |
| --- | --- | --- | --- | --- |
| VSA-02a | The output's crates with their lints and CI job; a scene in, a picture in memory out: boxes and type as the layout says, and text that always fits. The type joins the layout in the core. | LAY-01, 02, 03 | M | done (2026-12-17, #14) |
| VSA-02b | The picture on a real display, full screen, with nothing of the Mac on it and the Mac awake. The owner's run also plays the trial's video for ten minutes at 60 fps without a lost frame (MED-06). | OUT-01 (one route), 02, 03, 05, ENG-13 | M | done (2026-12-18, #24) |
| VSA-02c | On the daemon's contract: Go changes the display, the next slide is ready ahead. `scripts/latency.sh` prints when a picture was handed over and when it was shown. First thing on a wall. Measured with one screen of text; VSA-05, VSA-07 and VSA-08 measure again with theirs. | ENG-03, 04 | M | done (2026-12-17, #20) |
| VSA-02d | The boxes of LAY-01 that wait for what they show, each in the build that brings it: rights (VSA-04), clock and countdown (VSA-06), image (VSA-07), each also in the *Layouts* page's *Add box* (LAY-08, `LayoutDraft.kinds`). Slide text, title, free text and shapes are there since VSA-02a; next slide and operator's note since VSA-05d (#36). | LAY-01 | S | todo |

### The app (VSA-03, split 2026-12-17)

SwiftUI, built as CMDMX's app, with its code copied where it fits and the origin noted (ADR-004). What the trial learned: `docs/research/app-toolkits.md`.
Builds: VSA-03a; VSA-03b; VSA-03c; VSA-03d. Apart: the first three are an M each, and the last waits for the output.

| Id | Task | Spec | Size | Status |
| --- | --- | --- | --- | --- |
| VSA-03a | The Swift package and its CI job, CMDMX's theme and type, the main window with its zones, the connection with the daemon and what is wrong in plain words. | UI-01..05, 13 | M | done (2026-12-17, #15) |
| VSA-03b | Running a service: the rail, the service, the slides, the GO block, the keys, a click is live, *Prepare*. The contract first gets what the app found missing (`subprojects/app/STATE.md`). | UI-06..10, LIV-01, 02, 04, 05 (the app's half) | M | done (2026-12-17, #19) |
| VSA-03c | Item kinds, and adding, moving and removing items, also while live: core, contract and app. | SVC-01, 03, 13, 14 | M | done (2026-12-18, #22) |
| VSA-03d | After VSA-02c and VSA-01h: the real pictures of the screens in the app, and *Quit* that asks first. | UI-11, 14, 18 | S | done (2026-12-18, #25) |

## Phases 2 and 3
Tasks are made when the phase is planned: `outputs.md` SDI-01..07, `links.md` LNK-07..11, `projectors.md` PRJ-01..11,
`library.md`, `editor.md` WIN-01..09, `planning-center.md` PCO-01..09, `service.md` SVC-09..12. All come before the switch. Phase 4, the screens on Windows,
follows after it (ADR-004).

## The switch

| Id | Task | Spec | Size | Status |
| --- | --- | --- | --- | --- |
| PAR-01 | With the owner, shortly before: everything the current program does at the venue, from its settings and the cabling, against `tests/hardware/service.md`. It does not order the design or hold up building. Details of the venue stay out of this public repo. | PRD 4 | S | todo |
| PAR-02 | With the owner, before Planning Center is connected there: what is untidy in its plans and what to clean up. | PCO | S | todo |
| VSA-10 | The first real service on CMVERSE, after phase 3, two full rehearsals and a tried way back. | PRD 4 | M | todo |

### Fixes from reviews (ARV-13, ARV-14)

| Id | Finding | Spec | Size | Status |
| --- | --- | --- | --- | --- |
| FIX-01 | The risk gate stopped with an error on a picture under `specs/` (`scripts/risk-gate.py:350`): it read every changed spec as text. Ported with the script from CMDMX. | ARV-05 | S | done (2026-12-16, #1) |
| FIX-02 | No row built the output's half of the watch (`BACKLOG.md:63`): VSA-01g left it to VSA-02, whose criteria did not name it. Now VSA-01h. | ENG-05, 06 | S | done (2026-12-16, #4) |
| FIX-03 | `docs/research/rust-output.md:66` says the display link gives "95 % within 66 ms at best"; 66 ms is the best median, the 95 % is 81-82 ms, as its own table says. | ENG-03, SPK-02 (#10) | S | todo |
| FIX-04 | `trials/spk-02/src/video.rs:88`: the wait at the seam counts opening the next reader in both ways of looping, so `docs/research/rust-output.md:44` may not say that opening ahead gains time. The 144 clean seams stand. Measure it right in VSA-07, or take the sentence out. | MED-03, SPK-02 (#10) | S | todo |
| FIX-05 | The split of VSA-02 left the rest of OUT-01, several screens and routes, without a row (`BACKLOG.md:75`). Now in VSA-05. | OUT-01 | S | done (2026-12-17, #12) |
| FIX-06 | `subprojects/output/cmverse-output/src/system/mac/stage.rs:284`: one display that could not be read for a moment kept every window from following the displays, and nothing asked again; a picture could land on the operator's display. | OUT-03 (#17) | S | done (2026-12-17, #18) |
| FIX-07 | `subprojects/output/cmverse-output/src/gpu.rs:220`: one slot for all faults of the graphics card, so a fault of the painter or of one display could cost another display a picture and its warning. | OUT-05 (#17) | S | done (2026-12-17, #18) |
| FIX-08 | `subprojects/output/cmverse-output/src/main.rs:301`: a scene that cannot be used ended the program when its window was already up. | OUT-03 (#17) | S | done (2026-12-17, #18) |
| FIX-09 | `subprojects/output/cmverse-output/src/pace.rs:41`: a display that changed its rate dropped the `--lead` that was asked for, and the report still named it. | OUT-05 (#17) | S | done (2026-12-17, #18) |
| FIX-10 | `subprojects/output/cmverse-output/src/follow.rs:111`: the output answers for the one screen it shows, the daemon asks for every screen (`subprojects/engine/cmverse-daemon/src/output.rs:77`), so `output.on` and `output.ready` stay false for a look with more screens. Nothing reads them yet. VSA-05a says which screens count (OUT-12) when one has no output; counting only those in the answer would call an output that shows nothing yet in step. | ENG-06 (#20) | S | done (2026-12-19, #27) |
| FIX-11 | `subprojects/engine/cmverse-daemon/src/save.rs:96`: a write that fails is tried again only after a whole second, so one short refusal of the disk is already over ENG-08's second. Plausible: `eng_08_every_change_is_saved_within_a_second_and_only_whole` failed once on CI's Windows runner, with nothing saved after 1 s, and `out_13_routes_are_written_within_a_second_whole` with `routes.json` twice in one run (#31), the same saver; a runner that stood still explains it as well. Let the test show what the daemon said, then try sooner. A defect: after a failure the saver now tries again 50 ms later, the first 10 times in a row, then every second; `eng_08_a_write_refused_for_a_moment_is_saved_within_a_second_all_the_same` failed before. ENG-08's and OUT-13's waits now say what the daemon says when they are too late. | ENG-08, OUT-13 (#20, #31) | S | done (2026-12-20, #42) |
| FIX-12 | `subprojects/engine/cmverse-daemon/src/watch.rs:198`: a start that works after failed ones sets `stops` to 0 without `set_keeps(false)`, so after three stops, a failed start and a good one, *The output keeps stopping* stays in the app while the output runs, until it stops again. Add `self.set_keeps(false)` there. | ENG-07 (#21) | S | todo |
| FIX-13 | `subprojects/output/cmverse-output/src/system/mac.rs:142`: `separate_spaces()` says off while *Displays have separate Spaces* is on (the owner's run, `tests/hardware/runs/2026-12-18-VSA-02b.md`), so a run cannot tell which way it was made. | OUT-03 | S | todo |
| FIX-14 | Plausible: the owner's run lost 3 frames of the video in the minute of Mission Control, a desktop change and a full-screen window on the other display (`tests/hardware/runs/2026-12-18-VSA-02b.md`); none in ten minutes hands off. Find which one, and whether the output can keep its frames. | MED-06, OUT-03 | S | todo |
| FIX-15 | `subprojects/output/cmverse-output/src/live.rs:481`: a scene that gets no picture (its drawing failed, or the picture is over 768 KiB) sends nothing, so the daemon and the app keep the slide before as that screen's picture, with nothing saying it is old. Not reachable with today's scenes; with photos or video (VSA-06, VSA-07) it is. Let the app show *No picture* when the picture's `id` is not what the state says is on. | UI-11, LAY-10 (#25) | S | todo |
| FIX-16 | `subprojects/output/cmverse-output/src/system/mac/stage.rs:519`: a display that turns into a mirror while its output runs makes that output *Gone*, with the words of a display that went; the Screens page names the mirror, the output's line does not. Say *Waiting* with the mirror's words (`display::mirror_line`). Found in the review of VSA-05b. | OUT-09, OUT-02 | S | todo |
| FIX-17 | `subprojects/engine/cmverse-daemon/src/main.rs:382`: a `routes.json` that could not be read at start left *no screen is routed* in `messages` after the app had set routes and saved a good file. Found in the review of VSA-05h (#29), merged before the fix. | OUT-13 (#29) | S | done (2026-12-19, #30) |
| FIX-18 | `subprojects/output/cmverse-output/src/live.rs:604`: a test picture switched on while its output waits is drawn at the size it had then (1920×1080 without a declared size) and without a rate; when the display comes, `retry()` sends that picture as it is, until the next Go or route change. Make the picture again after the open, before `resend`. | OUT-08 (#31) | S | todo |
| FIX-19 | `subprojects/engine/cmverse-core/src/show.rs:263`: a look chosen while one service is live and another is open was tied to the open one only, so a Back or Part in the live service dropped it. Found in the review of VSA-05c (#32), merged before the fix. | LAY-05 (#32) | S | done (2026-12-19, #33) |
| FIX-20 | `subprojects/engine/cmverse-core/src/show.rs:199`: a chosen look the library no longer has (removed, or a start with a file that lacks it) made every live command fail with *no look*. Found in the review of VSA-05c (#32), merged before the fix. | LAY-05 (#32) | S | done (2026-12-19, #33) |
| FIX-21 | `subprojects/engine/cmverse-core/src/show.rs:77`: a `live.json` written by #32 with a look chosen (`chosen.service`) could not be read after #33 renamed it to `services`, so the place was lost (ENG-08). Found in the review of #33, merged before the fix. | ENG-08, LAY-05 (#33) | S | done (2026-12-19, #34) |
| FIX-22 | `subprojects/engine/cmverse-core/src/scene.rs:198`: with one size for an item in a box with both languages, a slide whose part has no translation gets no `second`, so it is sized on the first language alone and drawn larger than the translated slides: the text jumps. Found in the review of VSA-05j (#35). | LAY-03, LAY-04 (#35) | S | done (2026-12-19, #35) |
| FIX-23 | `subprojects/output/cmverse-draw/src/text.rs:137`: line by line, a line of chords only took a translation line, so every later pair of the part was one line out. Found in the review of VSA-05k (#37), merged before the fix. | LAY-06, LAY-04 (#37) | S | done (2026-12-20, #38) |
| FIX-24 | `subprojects/app/Tests/CMVERSETests/ConnectionTests.swift:192`: `test_eng_12_a_daemon_that_stops_is_named_and_started_again_but_not_in_a_loop` failed on the macOS runner ("it waits before the second start") and passed on rerun, in #36 and #37: a timing test that flakes on a slow runner. Plausible; also #40. The test slept 20 × 20 ms against the launcher's 2 s wait on the wall clock; a stalled runner overran it. The launcher now takes its time as a parameter (`DaemonLauncher.now`), the test sets it and also sees the start after 2 s. | ENG-12 (#36, #37, #40) | S | done (2026-12-20, #42) |
| FIX-25 | `subprojects/output/cmverse-output/tests/live.rs:1026`: `out_08_the_test_picture_takes_the_place_of_one_output_and_the_scene_is_back_at_once` failed once on the Windows runner (the scene back after 1.05 s, against the test's 1 s) and passed on rerun. Plausible. No defect in the code: the loop sends the test picture away in the step that hears it and the feed shows the scene at the next refresh, both tested in steps; the 1 s on the wall clock, through a daemon, an output and a file, was the test's own. It now waits for the scene with a deadline. | OUT-08 (#41) | S | done (2026-12-20, #42) |
| FIX-26 | `subprojects/output/cmverse-output/tests/live.rs:791`: `eng_05_quit_ends_the_output_also_while_it_cannot_start_the_daemon` failed once in a whole `cargo test` (passed alone five times): it frees a port and binds it again 1.5 s later, and a test running beside it can take that port meanwhile. Plausible. Found in the run of VSA-05l. | ENG-05 | S | todo |
| FIX-27 | `BACKLOG.md:65`: VSA-05m done against LAY-08's *Boxes* ("a box of every kind of LAY-01") while *Add box* offers only the kinds the core draws; image, clock, countdown and rights were tracked nowhere for the editor. Found in the review of #44; VSA-02d's row now names *Add box* for each. | LAY-08 (#44) | S | done (2026-12-20, #44) |
| FIX-28 | `subprojects/app/Sources/CMVERSE/LayoutDraft.swift:53`: `place` rounded the place and the size apart, so a handle snapped to a half unit moved the opposite edge by 1, and on a stage layout the resize against a neighbour was refused. Found in the third review of #44, after its fix rounds. Edges are rounded now. | LAY-08 (#44) | S | done (2026-12-20, #45) |
| FIX-29 | `BACKLOG.md:65`: LAY-08 still says "a box of every kind of LAY-01", while *Add box* offers image, clock, countdown and rights only with the builds that draw them (VSA-02d, FIX-27). Plausible. Found in the third review of #44. Whether LAY-08's wording changes is the owner's, in `STATE.md`. | LAY-08 (#44) | S | done (2026-12-20, #45) |
| FIX-30 | `subprojects/app/Sources/CMVERSE/Controls.swift:188`: on the *Layouts* page the x, y, w and h under the canvas show the place before the last drag, key or typed value, one step behind; a field is right again only when its own value changes once more. Plausibly `onChange(of: value) { _ in text = shown }` and `onSubmit`'s `text = shown` (`:185`) read `shown` from before the change; `{ _, new in }` would give the new value. Found in the hand check of VSA-05m (`tests/manual/runs/2026-12-20-VSA-05m.md`). | LAY-08 (#48) | S | done (2026-12-20, #49) |
| FIX-31 | `subprojects/app/Sources/CMVERSE/LayoutDraft.swift:250`: *New stage layout* fills the canvas with its two boxes (54 units free above and below), and the smallest box *Add box* places is 108 high (`:176`), so a new stage layout refuses every kind with *No room for another box* until the builder shrinks a box, without saying which. Leave room for a row of boxes, or let *Add box* place a smaller one. Found in the hand check of VSA-05m. | LAY-08 (#48) | S | done (2026-12-20, #49) |
| FIX-32 | `subprojects/app/Sources/CMVERSE/LayoutsPage.swift:94`: *Remove* takes a saved layout away at once, without a question and without undo; one click by mistake loses a layout. Plausible: LAY-08 does not say it asks. Ask first, as leaving with changes does. Found in the hand check of VSA-05m. | LAY-08 (#48) | S | done (2026-12-20, #50) |
| FIX-33 | `subprojects/app/Sources/CMVERSE/LayoutDraft.swift:156`: the amber line of a refused place (*The boxes of a stage layout may not overlap.*) stays after *Revert*, though nothing is refused any more; `revert` and `undo` leave `note` (*Undo* read in the code, not tried). Found in the hand check of VSA-05m. | LAY-08 (#48) | S | done (2026-12-20, #49) |
| FIX-34 | `tests/manual/layouts-page.md:42`: the last step (`scripts/try.sh stop`, then `scripts/try.sh`: the saved layout is still there) cannot pass, because the try empties its data folder at every start (`subprojects/app/scripts/try.sh:21`); with `CMVERSE_KEEP=1` it passes. Found in the hand check of VSA-05m. | LAY-08 (#48) | S | done (2026-12-20, #51) |
| FIX-35 | `subprojects/app/scripts/try.json:50`: the try's library brings its own `full`, `lower` and look `service` beside the five layouts and two looks CMVERSE begins with (`subprojects/engine/cmverse-core/src/begin.rs:74`), so the *Layouts* list has two *Full text* and two *Lower third*, and *Two languages* shows the screens *Room*, *Stage* and *Stream* where *Service* shows *room*, *lobby* and *stream*; a route made for `room` does not follow the look. Found in the hand check of VSA-05m. | LAY-09, LAY-05 (#48) | S | done (2026-12-20, #51) |
| FIX-36 | `subprojects/app/scripts/try.json`: no song of the try has chords, so the stage's chords (VSA-05k) cannot be tried by hand. Give one made-up song chords typed `[G]`. Found in the hand check of VSA-05m. | LAY-06 (#48) | S | done (2026-12-20, #51) |
| FIX-37 | `subprojects/engine/cmverse-daemon/src/state.rs:45`: before the first live command the screens zone says *No screens.* while the output is on and the look has three screens: the state's `screens` comes from `Show::screens` (`subprojects/engine/cmverse-core/src/show.rs:203`), empty until something goes live, so the app (`subprojects/app/Sources/CMVERSE/ScreensZone.swift:28`) gets no names. Plausible: VSA-03d's run saw it and took it as meant. The engine lists the open look's screens with `null` scenes before going live, or the app falls back to `screen_names`; each screen then shows black with its name and its output's state. Found in the hand check of VSA-05m. | UI-11, UI-05 (#48) | S | done (2026-12-21, #52) |
| FIX-38 | `subprojects/app/Sources/CMVERSE/LayoutDraft.swift:178`: boxes added one after another on a plain layout all land on the same spot, so only the top one can be clicked; and the slide menu of the canvas (`LayoutsPage.swift:133`) names slides by number only. Plausible: LAY-08 asks neither; for VSA-05n and 05o to weigh. Found in the hand check of VSA-05m. | LAY-08 (#48) | S | done (2026-12-20, #50) |
| FIX-39 | `BACKLOG.md:166`: FIX-37 gave the app's `orderedScreens` as the cause of *No screens.*, but it lists every key, also those without a scene; the engine sends no screens before the first live command. Found in the review of #48; FIX-37 now names the engine. | UI-11 (#48) | S | done (2026-12-20, #48) |
| FIX-40 | `subprojects/output/cmverse-output/tests/live.rs:821`: `lay_10_each_slide_reaches_the_app_as_the_picture_the_output_drew_within_200_ms` failed on the macOS runner in #48 (252 ms), which changes no code, and on `main` the same afternoon (213 ms); it passes on rerun. Plausible: a timing test on the wall clock through a daemon, an output and a socket, which a slow runner overruns, as FIX-24 and FIX-25 were. Measure from the moment the output sends the picture, or give the runner a margin the criterion allows. | UI-11, LAY-10 (#48) | S | done (2026-12-21, #52) |
| FIX-41 | `subprojects/app/Sources/CMVERSE/LayoutsPage.swift:251`: after typing in x, y, w or h, a click on the canvas chooses a box but leaves the keys in the field, so the arrow keys move the caret and not the box (LAY-08: moved by the arrow keys). The VSA-05m run saw it too. A click on the canvas could take the keys from the field. Found in the hand check of fix block 1 (`tests/manual/runs/2026-12-20-FIX-30-31-33.md`). | LAY-08 (#49) | S | done (2026-12-21, #53) |
| FIX-42 | `subprojects/app/Sources/CMVERSE/LayoutDraft.swift:180`: *Add box* on a stage scans from the top left of the canvas, so a new part or arrangement box lands at y 0, above the safe area; the builder moves it down by hand. Plausible: LAY-08 does not say where a new box lands; for VSA-05n and 05o to weigh with FIX-38. Found in the hand check of fix block 1. | LAY-08 (#49) | S | done (2026-12-20, #50) |
| FIX-43 | `subprojects/app/Sources/CMVERSE/LayoutsPage.swift:137`: the slide menu of the *Layouts* page names an item's slides *Slide 1*, *Slide 2*, …, so the builder cannot tell which slide holds the longest line without trying each. Plausible: LAY-08 asks only for "a slide of the service the builder chooses". Name each by its first words, or by its part label (`V1`). The second half of FIX-38, which fix block 2 left. | LAY-08 (#50) | S | done (2026-12-21, #53) |
| FIX-44 | `subprojects/app/Sources/CMVERSE/SlidesZone.swift:86`: the app shows a slide's text with its chord marks, `[G]The morning comes [C]over the water`, in the slide tiles, the live line above GO and *Next* in the GO block (`Words.swift:155`); every box of a screen leaves them out unless it asks for chords (SNG-13). Plausible: SNG-13 speaks of boxes, not of the operator's view. Show the text without chords there, as the room does. Found in the hand check of fix block 3 (`tests/manual/runs/2026-12-20-FIX-34-35-36.md`), the first with a song with chords. | SNG-13, UI-08, UI-10 (#51) | S | done (2026-12-21, #52) |
| FIX-45 | `subprojects/app/Sources/CMVERSE/LayoutsPage.swift:178`: on the *Layouts* page at a 1280 window the amber line of a missing font is cut off (*…Inter, in its pl…*): the 175 points under the canvas leave it one line. The font's name is seen; what is drawn in its place is not. Let it wrap, or say it shorter (`Words.fontMissing`). Found in the hand check of VSA-05n (`tests/manual/runs/2026-12-21-VSA-05n.md`). | LAY-02 (VSA-05n) | S | done (2026-12-21, #55) |
| FIX-46 | `subprojects/app/Sources/CMVERSE/LayoutDraft.swift:385`: colour picks in different wells of one box (text, then outline) merged into one undo step, against LAY-08's undo per step. Minor; found by the review of #54 and fixed there, the well is part of the pick (`test_lay_08_a_pick_in_another_colour_well_is_its_own_undo_step`). | LAY-08 (#54) | S | done (2026-12-21, #54) |
| FIX-47 | `subprojects/app/Sources/CMVERSE/LayoutsPage.swift:398`: on the *Layouts* page the name tags of two zones that share a corner lie on each other, so one cannot be read or grabbed. Found in the hand check of VSA-05o (`tests/manual/runs/2026-12-21-VSA-05o.md`). | LAY-08 (VSA-05o) | S | todo |
| FIX-48 | `subprojects/app/Sources/CMVERSE/LayoutsPage.swift:185`: the amber line of a refusal stands under the panel's 175 points, so the canvas moves up a line when it comes and down when it goes. Give the line its room always. Found in the hand check of VSA-05o (`tests/manual/runs/2026-12-21-VSA-05o.md`). | LAY-08 | S | todo |
| FIX-49 | `subprojects/app/Sources/CMVERSE/LayoutDraft.swift:372`: the amber line of a refused size stays after *Save*; `save` leaves `note` as it was. Found in the hand check of VSA-05o (`tests/manual/runs/2026-12-21-VSA-05o.md`). | LAY-08 (VSA-05o) | S | todo |
| FIX-50 | `subprojects/app/Sources/CMVERSE/TypePanel.swift:58`: at a 1280 window a long font name in the font menu wraps the labels *Weight* and *Colour* onto two lines each. Found in the hand check of VSA-05o (`tests/manual/runs/2026-12-21-VSA-05o.md`). | LAY-02 (VSA-05n) | S | todo |

## Open questions
- Price of the whole family: CMDMX's IDEA-21. The licence is decided (`DECISIONS.md`, 2026-12-20): GPL-3.0-or-later with an exception for NDI and Blackmagic.
