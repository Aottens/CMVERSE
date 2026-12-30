# Module spec: outputs (OUT, SDI)

Owner: `subprojects/output`, `cmverse-daemon` (routes, the watch over the process).
Status: **approved** 2026-12-16 (SPC-01, #1); OUT-01 extended and OUT-12 added 2026-12-19 (owner, VSA-05a); OUT-02, 04, 08, 09 and 10 made precise and OUT-13
added 2026-12-19 (owner, VSA-05b). OUT is phase 1,
SDI is phase 2. Projector correction is `projectors.md`. Research: `docs/research/screens-and-routes.md`.

## Purpose
Content goes to a screen with a name. Which plug that is, is set once and can change without touching a service.

## Definitions
- **Screen:** a canvas with a name, a size and a kind: **Audience**, **Stream** or **Stage**.
- **Output:** a real way out: a display, an NDI sender, (phase 2) an SDI connector or a pair of them for fill and key.
- **Route:** which part of which screen goes to which place on which output. *Borrowed:* QLab.

## Outputs (phase 1)
- **OUT-01** **Screens and routes.** At least 8 screens; a screen goes to any number of outputs. An output carries one route
  or several beside each other, each from a screen of its own choice, for a splitter that turns one signal into several
  pictures: a route takes the whole screen, or a part of it, to a place on the output in its pixels, scaled to fit without
  changing its shape. A route names a screen and an output, never the output's kind, so displays, NDI senders and SDI
  connectors are routed alike, and several screens go to several outputs of one kind at once, such as two screens to
  the two fill-and-key pairs of one card. The routes of one output change in the same frame. Where no route lies the output is black; a display
  that carries no route is not touched. The routes belong to the computer, not to the library. Services, looks and layouts
  name screens, never outputs. Until a route is set, the leading screen goes whole to the one display that is neither the
  main one nor a mirror, so a new user sees a song without setting anything up (`DECISIONS.md`, 2026-12-17); the main
  display is never taken by itself. *Borrowed:* QLab and Resolume (routes, slices), ProPresenter and Millumin (a splitter as
  places on one output, the second display by default). Tests `out_01_…`.
- **OUT-02** **Displays.** The Screens page (the rail's *Screens*, ⌘5) lists every display the system gives, with its name,
  size and rate, the main one marked as the operator's, and the output it carries or none. A display that mirrors another
  is named as the problem it is and carries no output. *Identify* puts that display's number, as on the page, with its
  name, size and rate in the middle of the display for 5 s, over what it shows, and then it goes by itself. Displays are
  known again by their identity, not their order, after a restart or with another cable; two of a kind on other cables
  are not guessed, the operator chooses (`DECISIONS.md`, 2026-12-17). *Borrowed:* ProPresenter, Proclaim, OpenLP and
  Resolume (identify), Millumin (the main display marked). Tests `out_02_…`.
- **OUT-03** **Nothing of the Mac** shows on a display in use: no menu bar, Dock, pointer, notification, other window or
  desktop, with *Displays have separate Spaces* on and off. The app's own window never opens there. Tests: the run
  `tests/manual/displays.md`, with a photo of each case.
- **OUT-04** **Pulled out and back.** When a display goes, the others do not blink, its output is *Gone* (OUT-09) and a
  line in the app names the display until it is back. Its routes are kept. When it is back it shows the current scene
  within 3 s, without a click. In between its picture does not move to another display. *Borrowed:* QLab (a route kept
  as *missing*). Tests `out_04_…`, and the owner's run on displays.
- **OUT-05** **Size and rate.** A screen is drawn at its own size and scaled once to the output, sharp at 1:1. Each display
  runs at its own rate. Colours are sRGB in the file and on the display, measured within ΔE 2 in the drawn picture.
- **OUT-06** **NDI.** Any screen or part can be an NDI sender with a name, a size and a rate (25, 29.97, 30, 50, 59.94, 60),
  with or without the background and with **transparency**: straight alpha, so that text lies clean over a camera.
  Tests `out_06_…` receive the picture on this Mac and compare pixels and alpha.
- **OUT-07** **NDI's library** is loaded when the output starts, from NDI's own places on the Mac. Without it the NDI
  outputs are unavailable with a line that says how to get it, and all else works. The NDI page, the About window and
  the manual carry the trademark line and the link to ndi.video that its licence asks for.
- **OUT-08** **Test picture** per output, switched on and off on the Screens page: the output's name, size and rate, a
  grid, the safe area, grey steps, a line that moves, and the edges of each route with its screen's name. It takes the
  place of that output's routes, on that output alone; Go goes on underneath, and when it is switched off the output
  shows the current scene at once. The app marks the output in amber with *Test picture* as long as it is on. It is
  refused while *Lock screens* is on. *Borrowed:* Resolume (the size and a moving line), QLab (a route's edges and
  name). Tests `out_08_…`.
- **OUT-09** **State and lock.** Each output says its state in a colour and a word, on the Screens page and under the
  preview of each screen it carries (UI-11): *On* (green) when it shows what the engine sent; *Waiting* (amber) when it
  has no picture yet or its display is not there, with the reason in its help tag; *Gone* (amber) when its display went
  while it ran (OUT-04). *Lock screens*, a switch in the status bar (UI-05), refuses changes of routes and layouts, the
  test picture and *Identify*, until the operator opens it; what it refuses is off, with the reason in its help tag
  (UI-13). It locks by itself at the live command that brings a slide while none was on, so when a service goes live,
  and once opened it stays open until the operator closes it or a service goes live again. *Black* and a clear do not end
  a service: when they go, an opened lock stays open. *Restore* after a start (ENG-08) is a service that goes live. It is the engine's, so every
  app shows the same. *Borrowed:* FreeShow (a state per output, a lock), MadMapper (a lock). Tests `out_09_…`.
- **OUT-10** **After a restart** of CMVERSE or the Mac, all routes are back by themselves and each output shows black, with
  nothing of the Mac visible, until the operator starts (ENG-08). An output whose display is not there yet is *Waiting*
  and gets its picture when the display comes. A background video plays again as before (VSA-07). Tests `out_10_…`.
- **OUT-11** **Two things at once.** The audience's displays, the stage and NDI change with the same Go in the same frame of
  the output's clock; what each display adds is its own refresh.
- **OUT-12** **Which screens count.** The engine's *on* and *ready* (ENG-04, ENG-06) count every screen that has a route, and
  until a route is set the leading one. A screen without a route is a normal state and nobody waits for it: its picture is
  still drawn for the app (UI-11). A screen whose route goes to a display that is gone counts, so it is not on. An output
  that shows nothing yet is not on. *Borrowed:* ProPresenter (placeholder outputs), QLab (a region without a route is no
  error). Tests `out_12_…`.
- **OUT-13** **Routes on the Screens page.** An output is made by choosing a display of the list and giving it a name; its
  size is the display's. Each route takes a screen by its name, whole or a part of it, to a place on the output in its
  pixels (OUT-01); a new route takes the whole screen to the whole output. A change goes to the output at once and is
  written to the routes of this computer within a second, whole or not at all, so a failed write never loses the routes
  before it; the app then says so. Without any route the default of OUT-01 is back. A change of routes changes no slide
  and nothing that is live (ENG-02). *Borrowed:* QLab and Resolume (routes apart from the content). Tests `out_13_…`.

## Blackmagic SDI (phase 2)
Starts from the owner's CM-NDItoSDI: its device, keyer and playback code is the first version of the output.
- **SDI-01** **Devices.** DeckLink and UltraStudio outputs are listed with their connectors and the video modes each can do,
  asked from the device. Without Blackmagic's Desktop Video the page says so and links to it.
- **SDI-02** **A screen to SDI** in any mode the device has, 1080p25 and 1080p50 at least, 8-bit.
- **SDI-03** **Fill and key** on two connectors for a mixer's keyer, when the device can key from outside; a device or mode
  that cannot is refused with that reason, never sent without a key in silence. The SDI clock leads: each frame takes
  the newest picture, repeats the last one when there is none, and never stutters to catch up.
- **SDI-04** **Transparency right.** The fill is sent premultiplied by default, with a switch; the manual says what to set on
  an ATEM. The key of text on nothing is exactly 0 outside the text and its shadow.
- **SDI-05** **Gone and back.** A pulled cable or a restarted driver stops only that output, and it starts again by itself.
- **SDI-06** **SDI in:** a connector as a live picture, as MED-07.
- **SDI-07** **Three hours** of 1080p50 fill and key beside three displays: no dropped frame after the first minute, and no
  growth of memory over 10 MB in the second half. `tests/hardware/sdi.md`, the owner's run with a mixer.

## Open
- Loading NDI's and Blackmagic's libraries in a notarised app may need `disable-library-validation`. If so, only
  `cmverse-output` gets it, never the app or the daemon. The owner decides with the first release.
