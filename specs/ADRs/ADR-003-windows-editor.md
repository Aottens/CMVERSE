# ADR-003 — Windows gets an editor, on the same Rust core

Status: **replaced** by ADR-004, 2026-12-16: its reversal trigger came true, the owner wants all of CMVERSE on Windows.

## Context
Volunteers mostly have Windows. The screens, the media and the outputs are on the Mac at the venue. The Mac app is
SwiftUI and the output is Metal; neither runs on Windows.

## Decision
CMVERSE Editor, a Windows program for songs and services: the Rust crates of the engine with a web page as its window
(Tauri, on the WebView2 that Windows 11 has). It drives no screens.

## Alternatives considered
- **All of CMVERSE on Windows.** Not chosen: the output, NDI, SDI and projectors would be built and tested twice.
- **One app for both, in web technology.** One set of windows to build. Not chosen: the Mac app would lose CMDMX's feel and
  speed there, where it matters on Sunday.
- **A native Windows app** (WinUI, C#). Not chosen: a third language, and a bridge to the Rust core.
- **Only a web page.** Nothing to install. Not chosen: it needs a server, and works badly without internet.

## Consequences
- The song editor and the service list are drawn twice, in SwiftUI and for Windows. All rules stay in the core, or they
  drift apart.
- Windows joins CI. Installing without a warning needs a certificate that costs money every year.
- Slides are drawn by another text engine there, so automatic breaks are *about* (WIN-05).

## Reversal trigger
The owner wants screens on Windows, or keeping two editors the same costs more than a build per phase.
