# Research: one app for Mac and Windows (SPK-05)

**Outcome (owner, 2026-12-17):** no shared app. The Mac gets SwiftUI as CMDMX has, Windows an app of its own (ADR-004). The trial is
removed; it is in git at #9. What it learned for VSA-03 is below and still counts, and so do the notes for a Windows app.

Read 2026-12-17 by three research agents, mostly search results and a few whole pages, in our own words; then the main window
was made in one toolkit and measured on the owner's Mac. **(?)** marks what no page or measurement confirmed.

## Weighed
| Toolkit | For | Against |
| --- | --- | --- |
| **Tauri 2** ([2.13.1](https://v2.tauri.app/release/tauri/v2.13.1/), December 2026) | The app's own half is Rust, beside the engine. Small. Text fields, spelling, screen readers and drag come with the system's web view. MIT / Apache. | Two web views: WebKit on the Mac, Chromium on Windows; the Mac's [follows macOS](https://v2.tauri.app/reference/webview-versions/). Pictures travel as bytes. |
| **Electron** ([45](https://releases.electronjs.org/)) | The same Chromium on both. FreeShow [uses it](https://github.com/ChurchApps/FreeShow) for this very job. | Ships a browser of its own (about 80-250 MB); the app's half is JavaScript, so Rust is a step away; a new major version [every 8 weeks](https://endoflife.date/electron). |
| **Slint** ([1.19](https://github.com/slint-ui/slint/blob/master/CHANGELOG.md), November 2026) | Rust throughout, takes wgpu pictures without a copy, screen readers through AccessKit, dragging since 1.17. | No spelling check found; condensed SF Pro (?); no live program found that uses it. Its free licence asks for [credit](https://slint.dev/pricing). |
| **Qt 6** ([6.12 LTS](https://www.qt.io/development/qt-framework/latest-releases)) | Proven; OpenLP [is made with it](https://en.wikipedia.org/wiki/OpenLP). | C++ or QML beside the Rust engine, through a [bridge](https://www.qt.io/blog/rust-bindings-cxx-qt-vs-qt-bridge) still young; [LGPL duties](https://www.qt.io/development/open-source-lgpl-obligations) or a yearly price; open reports on [Narrator](https://bugreports.qt.io/browse/QTBUG-108272) and [VoiceOver](https://bugreports.qt.io/browse/QTBUG-135845). |
| **Flutter** ([3.50](https://docs.flutter.dev/release/whats-new)) | Draws the same on both. | A third language (Dart). Several windows are [not in the stable version](https://flutter.dev/blog/desktop-windowing-apis) as far as found. |
| **egui** ([0.38](https://github.com/emilk/egui/blob/master/CHANGELOG.md)) | Rust, simple, live pictures are easy. | Text editing is basic; native menus and spelling are not there. Made for tools, less for a program someone prepares songs in all evening. |
| **Iced** ([0.14](https://github.com/iced-rs/iced/releases/tag/0.14.0)) | Rust, tidy. | [No screen readers](https://github.com/iced-rs/iced/issues/552); calls itself experimental; no release in a year. UI-15 rules it out. |

GPUI (Zed) and Dioxus were looked at shortly: both before 1.0 and changing fast.

**What others use.** FreeShow and [Bitfocus Companion](https://desktopinsights.com/apps/companion): Electron. OpenLP: Qt. Resolume: JUCE (an old
[forum post](https://forum.juce.com/t/are-there-any-games-built-with-juce/23091)). [Cloud of Worship](https://cow-labs.github.io/cloudofworship/), small: Tauri. ProPresenter 7 says it was
[rewritten](https://renewedvision.com/blog/?p=561) to be equal on Mac and Windows; its job ads ask for Rust and C++ in a shared core, with engineers
per system, so probably a window per system (?). No source for EasyWorship, Proclaim, QLab, MadMapper and Millumin.

## Why Tauri
1. It leans on the owner's choice for Rust: the same process can speak with the daemon, as CMDMX's app does in Swift.
2. Preparing is mostly **text**: typing, pasting, undo, spelling, accents, screen readers. Every Rust toolkit still works on that.
3. The look of CMDMX is flat: lines, squares and condensed type. A page does that exactly, with CMDMX's own colours.
4. **It is not a dead end.** The window is a page that gets state and sends commands. If the two web views differ too much, the same page
   goes into Electron; if the Mac must be native, SwiftUI speaks to the same daemon.
5. Signing for the Mac, an [installer without an administrator](https://v2.tauri.app/distribute/windows-installer/) and [updates](https://v2.tauri.app/plugin/updater/) are part of it. Read, not tried.

Slint is second: the one to take when live pictures matter more than text.

## What each choice costs
- **One app:** CMDMX's Swift code (theme, buttons, editors) cannot be taken over, only its look and its rules. Twice the memory of a
  SwiftUI window. Every change is looked at in two web views. Menus, full screen and dragging files need care to feel like the Mac.
- **SwiftUI on the Mac and another on Windows:** the window closest to CMDMX, with parts of its code. But the service, the song editor, the
  layout editor, media, *Ready?* and every later change are made, translated and tested twice, and have to stay equal (WIN-04). As a
  measure: CMDMX's app is about 23 500 lines of Swift, all of it for the Mac alone. Phase 2 already needs the Windows one (WIN).

## Measured
MacBook with an M4 and 16 GB, macOS 27, its own display (1470 × 828 window). Release builds. Other sessions worked on the Mac at the same
time (load 2.6 to 5.8), so take small differences as none. `trials/spk-05/measure.sh` counts processor time over 20 s and adds up
the program and WebKit's three helper processes. The system's own window drawing is not counted, for neither.

| | Trial (Tauri) | CMDMX's app (SwiftUI) |
| --- | --- | --- |
| Window on screen after the start | 220-280 ms, the first time 510 ms | 390 ms, the first time 910 ms |
| First finished picture in it | 390-420 ms | not measured |
| Memory | 175-180 MB, 230-240 MB in use | 108 MB |
| Processor at rest (UI-17: 5 % of a core) | 1 % | 1.7-3 % |
| Go once a second | 5 % | no equal |
| Three previews at 10 a second (UI-17: 15 %) | 13-14 % | no equal (its demo: 9 %) |
| Space to the changed window | 8-10 ms in the middle of 75 presses, 18 ms at most | not measured |
| Size | 6.4 MB, zipped 2.2 MB | 16.7 MB, the app's program alone |

- CMDMX does far more than this trial, so size, memory and processor say what is **possible**, not who wins.
- The key is timed from the system's event queue until the page has finished its frame. The keyboard before it and the display after it
  are not in it.
- The previews send three whole pictures (640 × 200 and twice 640 × 360, uncompressed). That is the load UI-11 asks twice over; at 5 a
  second about half. It is also the largest cost, and close to UI-17's limit: the output should send small pictures, only when
  they changed.

## Windows
The same code, not one line changed for it, was built and opened by CI on a Windows machine (Windows Server 2025, a virtual one without a
graphics card): `.github/workflows/spk-05-windows.yml`. The program is 8.7 MB and runs by itself on Windows 11, which has the web view.

- 40 presses of Go: 9 ms in the middle, 16 ms at most from press to change. There the page makes the key itself, so the system's keyboard
  path is not in it.
- About 200 MB of memory in seven processes. The very first start took 3 s, with the web view making its profile on a slow machine;
  how long a laptop takes: (?).

| Mac | Windows |
| --- | --- |
| ![The trial window on the Mac](spk-05-mac.jpg) | ![The trial window on Windows](spk-05-windows.jpg) |

## Learned for the real app (VSA-03)
- **Type on Windows.** SF Pro and SF Mono may not go with a Windows program, whatever the toolkit. The trial takes Bahnschrift and Cascadia or
  Consolas, which Windows has. UI-02 and WIN-04 name no font for Windows yet.
- **UI-01 and UI-15 disagreed** (settled 2026-12-17: CMDMX's colours stay). CMDMX's third text grey `#55595E` has a contrast of 2.2-2.6 : 1 on our surfaces; UI-15 asks 4.5 : 1. The
  trial keeps CMDMX's value, for shortcuts and cell numbers.
- **Dragging by pointer, not by HTML drag and drop.** The first did not start from a list row; on Windows Tauri takes the second for
  [files from Explorer](https://wyhinton.github.io/2026/01/14/Tauri-DragAndDrop-Issues). Files from Finder or Explorer are not tried.
- **A letter that has more parts waits.** `C` in a song with C and C2 waits 0.7 s for a digit, otherwise it goes at once. LIV-02 does not
  say this; showing C first and then C2 would put the wrong words on the screens for a moment.
- **Restore remembers what was taken away, not how it was.** With a copy of the whole state, Black switched off by hand came back with
  Restore (LIV-07). The daemon needs the same: a list of what each clear, Black or Logo took.
- **A letter waiting for its digit is dropped by any newer command,** or it undoes the Go that came after it.
- Every name and button of the page was in the tree that screen readers use. Nobody has listened to VoiceOver or Narrator yet.

## Not tried
VoiceOver, Narrator and other languages' keyboards by a person; the F-keys; a real Windows laptop; the owner's ultrawide (seen in a
browser at 3200 wide only); real pictures from the output process; signing, installing and updating; a whole service long.
