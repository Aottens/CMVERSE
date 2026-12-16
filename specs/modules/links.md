# Module spec: links (LNK)

Owner: `cmverse-control` (pure), `cmverse-daemon` (ports and sockets).
Status: **proposed** 2026-12-16 (SPC-01). LNK-01..06 are phase 1, LNK-07..11 phase 2.

## Purpose
CMVERSE works with what is there: a clicker, a MIDI pad, any lighting desk, a mixer. With CMDMX it goes further, and
neither ever waits for the other.

## Phase 1
- **LNK-01** **Control in:** keys, presentation clickers, MIDI and OSC can do every live command of `live.md`, made with
  *Learn*: choose the command, press the button. Tests `lnk_01_…`.
- **LNK-02** **Signals out:** at the start of an item, a part or a slide, at the end of a video, and at each clear, *Black*,
  *Logo* and *Restore*, CMVERSE can send MIDI notes, programs, controls, or OSC. Set once for all songs (`every chorus:
  note 61`), per song or per item; the closest one wins. Tests `lnk_02_…`.
- **LNK-03** **OSC that explains itself.** With OSC on, CMVERSE always sends `/cmverse/item`, `/cmverse/part` and
  `/cmverse/slide` with names and numbers, and `/cmverse/state` with what is covered. A lighting desk can react without a
  setting per song. Tests `lnk_03_…`.
- **LNK-04** **CMDMX by Learn.** CMDMX takes these as any MIDI or OSC control, and can send CMVERSE's commands back. The
  manual has the recipe: a light for each chorus, the front light down while a video plays, up at its end. The run
  `tests/manual/cmdmx.md` does it with both on one Mac, listening to Art-Net.
- **LNK-05** **Never in the way.** A receiver that is gone, slow or answering nonsense delays no slide and shows one
  warning. Signals go out after the scene, within 10 ms. Tests `lnk_05_…`.
- **LNK-06** **Off means off.** A switch *Signals* in the status bar stops everything going out, for preparing a service
  while the lights are in use. Rehearsal (LIV-10) has it off unless the user turns it on.

## Phase 2
- **LNK-07** **CMDMX by name.** CMVERSE finds a CMDMX on the network, logs in as CMDMX's own second Mac does, and shows its
  cue lists, cues and looks by name. An item or part gets a light by choosing it from that list; CMDMX keeps the light,
  CMVERSE a reference. A light that no longer exists is named by *Ready?* (SVC-08). The other way, a cue in CMDMX can
  call an item or part here.
- **LNK-08** **One library on all Macs.** One Mac holds the library; others log in with a password, keep a full copy and
  go on working without the network. Edits made apart are put together per song when they meet again; when both changed
  the same song, both versions are kept and the user chooses. No edit is ever lost. Tests `lnk_08_…` with a network that
  fails at every step.
- **LNK-09** **Two at the controls.** A second Mac can follow the live service and, when allowed, run it.
- **LNK-10** **A phone or tablet** in the browser, behind a password: the service, the current and next slide, Go, Back, Black;
  and a stage page for musicians. As CMDMX's Easy page.
- **LNK-11** **ATEM:** the state of the keyer and the program input shown in the app, and the keyer on and off with an item
  or a look. The licence of the way to talk to it is checked first.
