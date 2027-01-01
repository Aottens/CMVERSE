# Module spec: preparing on Windows (WIN)

Owner: `subprojects/app`. Status: **approved** 2026-12-16 (SPC-01, #1); moved from phase 2 to phase 4 by the owner, 2027-01-01. Structure:
ADR-004: this is the part of CMVERSE on Windows that prepares, without outputs. What it is made with is chosen once, for CMDMX's Windows app too, before this is
planned. The screens are in phase 4 too and get criteria when that is planned. Until then who prepares at home is to use the
browser (IDEA-11). The criteria below are still those of the first plan: preparing alone, in phase 2, with a Mac for the screens. When phase 4 is
planned they are written again, for one app that also runs a service, and for a church without a Mac (WIN-01, 05, 06; *Screens Mac* in LIB).

## Purpose
Volunteers prepare at home, and most have Windows. They make songs and services there; the Mac at the venue shows them.

## Criteria
- **WIN-01** **What it does in phase 2:** songs (SNG-01..08, 10..12, 14), services (SVC-01..04, 06, 09..12), Planning Center (PCO), and
  choosing layouts, looks and media by card. It drives no screens and has no live controls.
- **WIN-02** **The same library,** by the same folder (`library.md`), complete without internet.
- **WIN-03** **The same rules.** Parsing, arrangements, search, joining edits and imports come from `cmverse-core` and
  `cmverse-import`, the crates the Mac uses. No such rule is written a second time. The engine's tests run on Windows
  in CI.
- **WIN-04** **The same look** (UI-01..04, 13) and the same words, in Dutch and English, with Ctrl where the Mac has ⌘.
- **WIN-05** **Slides as they will look,** in the chosen layout with its card as background. When both lay text
  out with the same library (ADR-004, after SPK-02) and the layout's font is installed, the lines break as on the screens
  Mac. Otherwise breaks the user put in are exact and the automatic ones are marked *about*; the screens Mac decides,
  and *Ready?* names a slide that came out otherwise.
- **WIN-06** **Safe.** Nothing done here changes a screen (ENG-02, LIB-11). What is not yet at the venue is marked until the
  screens Mac has seen it.
- **WIN-07** **Easy to get:** Windows 11, installed without an administrator, signed, and it updates itself after asking.
- **WIN-08** **Easy to start.** The first window asks for the library folder and finds it in OneDrive and Google Drive by
  itself. After that it opens on the coming service.
- **WIN-09** **Light:** open within 3 s on a laptop with 8 GB, and a song of SNG-04's library found within 50 ms of a key.

A volunteer with a Mac uses CMVERSE itself, without outputs.

## Not now
A version for a tablet. Preparing in the browser is no longer here: it comes in phase 1, with a spec of its own (IDEA-11).
