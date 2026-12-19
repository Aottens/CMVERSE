# Research: screens, outputs, routes and splitters

Read 2026-12-19 by three research agents, for VSA-05a (OUT-01, OUT-12). In our own words. **(?)** marks what no page confirmed.
Canvas, warp and blend are in `screens-and-formats.md`; whether outputs are in step is in `display-sync.md`.

## ProPresenter 7
- A *screen* is a picture the program makes; an *output* sends it to a device (a display, SDI, NDI, Syphon, or a *placeholder*
  to be connected later). Screens are Audience or Stage, and single, mirrored to several outputs, grouped over a wall, or edge
  blended ([screens and outputs](https://support.renewedvision.com/hc/en-us/articles/360041879993-What-s-the-Difference-Between-Screens-and-Outputs),
  [screen configuration](https://support.renewedvision.com/hc/en-us/articles/360041879173-Screen-Configuration-in-ProPresenter-7)).
  No limit on the number of screens was found beyond the hardware's (?).
- **Splitters:** an output's target is *Full* by default and can be cut into a grid (2×1, 3×1, quadrants) for a Matrox
  Dual-, Triple- or QuadHead2Go; each screen then takes a cell, so one 5760 × 1080 signal carries three screens
  ([splitters](https://renewedvision.com/blog/using-external-image-splitters-with-propresenter-7/)). The Fx4 is not named (?).
- Looks have a column per screen, by name; content never names an output
  ([looks](https://renewedvision.com/blog/using-looks-with-multiple-screens-in-propresenter-7)). A screen can be disabled on one
  computer without changing the shared setup.
- Not found: what an uncovered part of an output shows, what happens to a missing display, a status per output (?). Users
  report a dongle that goes blank without any warning ([Apple forum](https://discussions.apple.com/thread/251852509)).

## EasyWorship 7 and Proclaim
- **EasyWorship:** three fixed outputs (Main, Alternate, Foldback), each to a display, a place or NDI; Alternate shows Main's
  content in its own theme ([7.3](https://easyworship.com/blog/easyworship-7-3-alternate-output)). No splitting (?). Users report the
  chosen display lost after a reboot ([forum](https://support.easyworship.com/support/discussions/topics/24000021105)).
- **Proclaim:** each output is a virtual screen with a monitor chosen in its settings
  ([display outputs](https://support.proclaim.logos.com/hc/en-us/articles/19864180144013-How-Do-I-Configure-My-Display-Outputs),
  search summary only). A projector that was off at start makes it move the output to another display
  ([community](https://community.logos.com/discussion/51072/proclaim-display-issues)).

## FreeShow and OpenLP
- **FreeShow:** no screens apart from outputs; as many outputs as wanted, each with a style, and a slide can be limited to some
  outputs, so content does name outputs ([outputs](https://freeshow.app/docs/outputs)). Each output can be an NDI sender
  ([NDI](https://freeshow.app/docs/ndi)). Defaults, uncovered parts and a missing display: not documented (?).
- **OpenLP:** one live display, full screen or at a typed place on a monitor ([configure](https://manual.openlp.org/configure.html)).
  On a first run the live display is off until a display is chosen and the program restarts; a missing display disables it
  with an error, and on one display its logo covers the program ([bug](https://bugs.launchpad.net/openlp/+bug/1832939)).

## QLab 5
- A cue names a *stage* (a canvas up to 16384 × 16384), never a device. A stage has *regions*, a region goes through a *route*
  to a *device*; several stages can share a device, stacked by layer. A route can use a part of one large display, which is how
  a Dual-, Triple-, QuadHead2Go or Datapath Fx4 is used ([video output](https://qlab.app/docs/v5/video/video-output/)).
- A region without a route is drawn dotted in the editor and is no error; a cue without a stage is broken (red). A route whose
  device is gone keeps its settings and says *(missing)* (same page; the warnings by search summary only).
- While nothing plays, a routed display shows the desktop unless *keep rendering* is on: the opposite of our show-proof rule.
  Users lose display assignments when hardware changes ([forum](https://groups.google.com/g/qlab/c/vNSzPeUTPmk)).

## Resolume Arena, Millumin, MadMapper
- **Resolume:** a *screen* is one output; it holds *slices*, each a part of the composition (or a layer, or another screen) at a
  place of its own. An output has one screen, and giving it to a second screen makes the first virtual. Without a second display
  the setup opens with a virtual screen, so it can be built without hardware ([screens](https://resolume.com/support/en/screens),
  [slices](https://resolume.com/support/en/slice-routing)). Setups are saved apart from the content. A forum reply says slices
  follow a screen's index, not its name (?). For many outputs it advises one port into an Fx4: one large output, all on one
  graphics card ([lots of outputs](https://resolume.com/support/en/lots-of-outputs)).
- **Millumin:** the main display is marked against accidents and the second one is chosen by default
  ([outputs](https://help.millumin.com/v4/display/outputs/)). An Fx4 is one 4K display to macOS; Millumin cuts it in four,
  also four side by side ([forum](https://forum.millumin.com/discussion/comment/2935)). One Fx4's outputs do not tear against each
  other; several drift unless they share a sync signal
  ([Fx4 sync](https://help.millumin.com/v4/tutorials/how-to-synchronize-multiple-datapath-fx4/)).
- **MadMapper:** an output has a size in pixels; one canvas can be cut over several displays; an output can be locked, and
  switching one off ends its picture at once ([outputs](https://docs.madmapper.com/madmapper/6/6.-outputs)).

## Datapath Fx4
From its [manual](https://www.manualslib.com/guide/4414330/datapath-fx4-multi-display-controller-user-guide.html): one input up to
3840 × 2160 at 60 Hz over DisplayPort (HDMI at 30 Hz), four outputs up to 1920 × 1080 at 60 Hz. Its *Wall Designer* gives each
output any rectangle of the input, overlaps allowed, scaled in the box; 2×2, 4×1 and 1×4 are the usual layouts. Without an input
it shows a logo, not black. Whether 7680 × 1080 is accepted: not found (?).

## A live input straight to an output
Asked for by the owner (2026-12-19): CM-NDItoSDI exists because ProPresenter could not turn two NDI streams into two SDI
outputs. Read 2026-12-19 by web search, from summaries of the pages below; no product page was read in full (?).
- **ProPresenter 7:** an NDI or SDI source is a *video input* that is put on a screen as content; outputs carry screens, SDI
  and NDI among them ([vMix and ProPresenter](https://images.vmix.com/knowledgebase/article.aspx/218/sending-and-receiving-between-vmix-and-propresenter-using-ndi),
  [broadcast](https://www.renewedvision.com/industries/broadcast)). A path from an input to an output that passes no screen was
  not found (?). Users report SDI and NDI outputs that stopped updating, fixed in a later version.
- **Resolume Arena:** an NDI source is a live input played as a clip in a layer; a slice can take another screen as its input
  ([NDI](https://resolume.com/support/NDI_inputs_and_outputs), [slices](https://resolume.com/support/en/slice-routing)). Whether a
  slice can take an NDI source directly: not found (?).
- **Millumin:** NDI and Blackmagic inputs are in its library and are played like media; its developer says an input cannot go to
  NDI without being played, and advises a second Millumin for a pure conversion
  ([forum](https://forum.millumin.com/discussion/comment/4078/), [capture](https://help.millumin.com/v4/connect/capture/)).
- So none of the three has a pass-through of its own: each puts the input on a canvas and routes that. What CM-NDItoSDI adds
  is that the picture does not depend on the service: no Go, *Black* or clear touches it.

## A guest source on a wide picture
The owner's case (2026-12-19): a visiting source plugged into the room's triple-wide picture, as a band into the house PA.
Read 2026-12-19 by web search, from summaries; no page read in full (?).
- **ProPresenter 7** switches several live inputs; a live input is a background with slides on top, and a look turns the input
  layer off per screen ([switching inputs](https://renewedvision.com/blog/?p=891)). An edge-blended screen is one screen of up
  to five projectors ([edge blending](https://renewedvision.com/blog/edge-blending-in-propresenter-7)), so an input on it covers
  the whole width. No feature named for a guest was found (?).
- **Resolume:** an input on a layer of its own, mixed by opacity or a crossfade; a forum user keeps one input on one layer and
  routes from there ([forum](https://www.resolume.com/forum/viewtopic.php?p=87330)). Nothing named for a guest (?).
- **Millumin:** an input is dragged onto a layer, given an opacity and faded with a column
  ([forum](https://forum.millumin.com/discussion/2295/live-camera-over-video-tracks)).
- So operators take a guest in as a layer of the house's canvas, and the house's fades and covers stay in their hands. Recorded as
  IDEA-02.

## The Screens page, identify, test picture, state and lock (VSA-05b)
Read 2026-12-19 by three research agents, for OUT-02, OUT-04, OUT-08, OUT-09 and OUT-10. Most pages came through a summarising
fetch or a search summary, so much is **(?)**. Not read: ProPresenter's user guide (PDF), Proclaim's help pages (refused).

### ProPresenter 7
- **Page:** *Screens* (Single, Mirror, Grouped, Edge Blend) apart from *Outputs* (System, Blackmagic, NDI, Syphon, Placeholder). An
  output gets a device and a resolution from a list on the Hardware tab; the list shows name and size, not the rate (?)
  ([screen configuration](https://support.renewedvision.com/hc/en-us/articles/360041879173)). A *Placeholder* builds screens without
  hardware. Whether a display is known again by identity or by order: not found (?).
- **Identify:** *Identify Screens* and *Identify Outputs* in the screen configuration, one at a time, and only while the outputs are on
  (search summary of the same page). What it shows and for how long: not found (?); it seems a switch, not a timer (?).
- **Test patterns:** under View, or a button in the screen configuration: eleven, among them colour bars, grey scale, focus, lines,
  a blend grid and three that move ([test patterns](https://support.renewedvision.com/hc/en-us/articles/23669417696147)). Per output
  or for all, how the app marks it and whether it names the output: not found (?).
- **State, lock, restart:** nothing documented (?). Users report a dongle that goes blank without a word (above).

### EasyWorship 7 and Proclaim
- **EasyWorship:** an output monitor chosen from a list in the options, by number (?)
  ([options](https://support.easyworship.com/support/solutions/articles/24000020390-options)); no identify, test pattern, state or lock
  found (?). One user saw the choice reset after a restart (forum, above).
- **Proclaim:** the display settings list the monitors; *Identify Displays* puts each output's name large on its screen (search summary of
  [display outputs](https://support.proclaim.logos.com/hc/en-us/articles/19864180144013)). No test pattern: its advice is to go on air
  and look (same). A monitor off at start makes it move the output elsewhere (forum, above).

### Resolume Arena 7
- **Page:** *Advanced Output* lists its screens; each takes a connected display, named with its size, from a list
  ([screens](https://resolume.com/support/en/screens)). Giving a display to a second screen makes the first one virtual without a word.
  Rate, main display and identity: not documented (?); users report numbers that shift after a restart and assignments made again by hand
  ([forum](https://resolume.com/forum/viewtopic.php?p=77329)).
- **Identify:** *Identify Displays* lays a coloured number over every output, the system's numbers; *Show Display Info* shows each
  display's EDID and graphics card ([article 20](https://resolume.com/article/20)). Both cover what is on while they are on (?).
- **Test card:** *Show Test Card*: colour bars, the resolution and the time, and a moving diagonal line (same article). It seems to be
  for all outputs at once and to cover all slices (?, a forum reply).
- **State:** a switch per screen turns its output off; a shortcut turns all off, for an output that landed on the operator's display
  ([screens](https://resolume.com/support/en/screens)). No state for a missing display; a display pulled out while it runs gives black
  or a crash, by users' reports (forum above). **Lock:** none.

### Millumin 4 and MadMapper 6
- **Millumin:** the output panel lists the displays as macOS does, marks the main one against accidents and chooses the second by
  default ([outputs](https://help.millumin.com/v4/display/outputs/)). No identify (?); no test card for one canvas, by its staff on
  the forum (?). State, lock and restart: not documented (?).
- **MadMapper:** an output's *Destination* names the display with its graphics card, size and rate; *Show Test Pattern* is a switch
  per output ([outputs](https://docs.madmapper.com/madmapper/6/6.-outputs)), its content not described (?). Outputs can be locked and
  unlocked from their list, and an output switched off ends its picture at once (same page); what the lock refuses: not described (?).

### FreeShow, OpenLP and QLab 5
- **FreeShow:** an output's window is put on a display by a guided choice or by typed X and Y; no size or rate per display (?)
  ([output](https://freeshow.app/docs/output)). A dot on each preview: green presenting, red not, blue NDI connected, grey an invisible
  window disconnected, yellow locked. A padlock locks all outputs, a click on a preview's title one; a locked output does not change
  until it is opened. What exactly it refuses, and whether it locks by itself: not said (?). One yellow dot hides whether it is on.
  No identify, no test pattern (?). After a restart the operator presents again (?).
- **OpenLP:** a monitor list for the live display (*Screen 1 (Primary)*, *Screen 2*: by order (?)), full screen or a typed place, and an
  *Identify Screens* button ([configure](https://manual.openlp.org/configure.html)); what it shows: not said (?). No test pattern,
  state or lock (?).
- **QLab 5:** the output devices are listed with their maker's name, size and, for many, the rate; a missing device keeps its route,
  in italics with *(missing)* ([video output](https://qlab.app/docs/v5/video/video-output/)). It knows a display again by name, then by
  the system's number, which macOS can swap after a restart; two of a kind can trade places, and its developer says the system does not
  tell enough to know them apart ([forum](https://groups.google.com/g/qlab/c/vNSzPeUTPmk)). No identify button (?): *Guides* per route
  draw its outline, centre lines and its name over the whole output, to find and align devices; *Grid* per region shows a grid
  (same page). No colour bars or grey steps (?). No lock for outputs (?).

### What this means for CMVERSE
- Identify is common (ProPresenter, Proclaim, OpenLP, Resolume); none says for how long or over what. A number that goes by itself after
  a few seconds cannot be left on a wall by accident.
- A test picture names little elsewhere: Resolume's has the size, the time and a moving line; QLab's guides the edges and name of a route.
  Ours adds the output's name, the safe area and grey steps, and is refused while the screens are locked.
- Only FreeShow shows a state per output, and its *locked* hides *on*. Nobody shows a display that went: QLab's *(missing)* is closest.
  Ours keeps state and lock apart: the lock is in the status bar, the state on each output.
- Only FreeShow and MadMapper lock outputs, by hand, and neither says what is refused. Nobody locks by itself during a show (?): that part
  of OUT-09 is our own, from the show-proof rules.
- Nobody documents displays known again by identity; QLab's developer calls it hard. OUT-02 keeps the rule of 2026-12-17: two of a kind
  on other cables are not guessed.

## What nobody documents
What a part of an output without a route shows, and what happens when a display that has routes is gone. So CMVERSE says it:
black where no route lies, and the route kept while its display is gone (OUT-04).

## Borrowed
| Idea | From | Where |
| --- | --- | --- |
| Content names a screen; a route takes a part of it to a place on an output | QLab, Resolume | OUT-01 |
| A splitter is several routes at pixel places on one output | ProPresenter, QLab, Millumin | OUT-01 |
| A screen without an output is a normal state, not a fault | ProPresenter (placeholder), QLab | OUT-12 |
| The main display is never taken by itself; the second one is the default | Millumin | OUT-01 |
| A route whose display is gone keeps its settings and says so | QLab | OUT-04 |
| The setup of the outputs belongs to the computer, apart from the content | Resolume, ProPresenter | OUT-01 |
| A live input is a layer of a screen, and that screen is routed | ProPresenter, Resolume, Millumin | MED-07, IDEA-02 |
| A button that puts a number on each display | ProPresenter, Proclaim, OpenLP, Resolume | OUT-02 |
| The main display marked on the page | Millumin | OUT-02 |
| A route kept while its display is missing, marked as such | QLab | OUT-04, OUT-09 |
| A test picture with size, a moving line, and each route's edges and name | Resolume, QLab | OUT-08 |
| A state per output by colour and word | FreeShow | OUT-09 |
| A lock on the outputs | FreeShow, MadMapper | OUT-09 |

## Pitfalls to avoid
- A display that shows the desktop when nothing plays (QLab), or a logo window that covers the program (OpenLP).
- Nothing on screen until the first setup and a restart (OpenLP); a lost assignment after a reboot or a moved cable
  (EasyWorship, Proclaim, QLab). OUT-02 knows displays by identity.
- An output that goes blank with no word to the operator (ProPresenter users).
