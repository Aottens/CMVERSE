# CMVERSE — Ideas inbox

The owner drops ideas in chat, in any form. Claude records each one here with an id, proposes a phase and the module it
belongs to, says what it touches now, and asks the owner to confirm the phase. An idea is **not** a commitment and gets no
acceptance criteria until its phase is planned. Status: new, triaged, specced, backlog, done or rejected (with the reason).

Every `### IDEA-nn` section has a row in the table (`scripts/check-tracking.py`). The idea this project comes from is
IDEA-87 in CMDMX's `IDEAS.md`.

## Ideas

| Id | Idea | Status | Phase | Module |
| --- | --- | --- | --- | --- |
| IDEA-01 | Music during a service: playlists, from Spotify or of our own | specced: `media.md` MED-09..12 (VSA-16 todo) | 1 (owner 2026-12-17) | MED, SVC |
| IDEA-02 | A guest source plugged into the room's picture, as a band plugs into the house PA | triaged | 1 with NDI in (VSA-08), SDI in with phase 2 (proposed) | MED, LIV, OUT |
| IDEA-03 | Editing looks in the app: which layout each screen gets per kind of item, and its layers | new | 1 (proposed) | LAY, UI |
| IDEA-04 | Colour calibration of projectors in the software, and blends that hold on light pictures | triaged | 3 with PRJ (owner 2026-12-20) | PRJ, OUT |
| IDEA-05 | The editor also sets *Fill the box* and one size per item (LAY-03), and a box's opacity and corner radius (LAY-01) | new | 1 (proposed) | LAY, UI |
| IDEA-06 | CMVERSE and CMDMX on one network work together without setup: CMDMX's cues and looks fetched by name, tied to a slide, part or item, and looks opened in CMDMX for what is on screen | triaged | 2 with LNK-07 (owner 2026-12-21) | LNK, SVC |
| IDEA-07 | Import an EasyWorship library, and an import manager that turns EasyWorship's and ProPresenter's templates into CMVERSE layouts, before beside after | new | 1 with VSA-11 (proposed) | SNG, LAY |
| IDEA-08 | Development moves to a Mac that is always on, so that the work can go on without the owner at the desk | new | harness, after the version for the desk (proposed) | ARV, CHO, OPR |
| IDEA-09 | Say what GO brings next without showing it, and put the service back at its beginning | new | 1 (proposed) | LIV, UI |
| IDEA-10 | The app says what was saved and where it counts, what *Lock* does, and shows a song in its sung order | new | 1 (proposed) | UI, SNG |
| IDEA-11 | Prepare at home in the browser, without installing anything, and take the service to the venue as one file | triaged | 1, in the first release (owner 2027-01-01), by file; by the shared folder in 2 (proposed) | WIN, SVC, LIB |
| IDEA-12 | Adding songs to the service that works with a thousand of them: dragging, typing, and from the *Songs* page | specced: `service.md` SVC-02, 13, 15..17 (VSA-12a todo) | 1, as VSA-12a (proposed) | SVC, UI |

### IDEA-01 — Music during a service (2026-12-17)
**Owner's words:** "idee, spotify integratie voor in service muziek afspelen, of specifieke playlists binnenhalen".
**Research (2026-12-17):**
- Spotify's [developer policy](https://developer.spotify.com/policy) (the text effective 7 January 2027) forbids what playing it inside
  CMVERSE needs: no sound synchronised with a slideshow or video, no mixing or overlapping with other sound, no link
  with another service's lyrics, no products aimed at businesses. It names no churches: (?). Spotify itself is for
  [personal use](https://support.spotify.com/us/article/spotify-public-commercial-use/) only and points to Soundtrack for the rest.
- The same policy does let a user take the metadata of their own playlists, so the list of titles, to another service.
  Without Spotify's approval such an app has at most
  [five users](https://developer.spotify.com/documentation/web-api/tutorials/february-2026-migration-guide).
- ProPresenter plays [playlists of its own](https://renewedvision.com/blog/how-to-trigger-an-audio-playlist-in-propresenter-7) from audio
  files, started by a slide or an action. A link with Spotify was not found; its maker
  [advises against](https://renewedvision.com/blog/live-stream-music-what-music-streaming-app-should-i-use) such apps for an audience.
- [Soundtrack](https://api.soundtrackyourbrand.com/v2/docs) (paid, made for public places) can be controlled by another program,
  and [takes over](https://encoresupportcenter.freshdesk.com/support/solutions/articles/158000426894) public Spotify playlists. Price, and whether a
  church can subscribe: (?).

**Triage:** three parts, the first worth having without the others.
1. **Playlists of our own,** from audio files: an item in the service that plays in order or shuffled, in a loop, fades out on Go
   or at a time, and goes to the chosen sound device. Module MED and SVC, on top of VSA-07's sound.
2. **Soundtrack** as a source: start, stop and choose a playlist from the service. Module LNK.
3. **Titles from a Spotify playlist,** matched to our own files. Little gain while five users is the limit.

Playing Spotify inside CMVERSE: advised against, for the reasons above.
**Phase:** 1 (owner, 2026-12-17), for part 1. Parts 2 and 3 wait until someone asks for them again.
**For a venue to find out itself:** whether its licence covers recorded music (Buma and Sena in the Netherlands). The manual says so.

### IDEA-02 — A guest source plugged into the room's picture (2026-12-19)
**Owner's words:** "Die routing flexibiliteit wil ik wel in mijn software" (CM-NDItoSDI exists because ProPresenter could not
turn two NDI streams into two SDI outputs), and "dat maakt 'inprikken' in ons triplewide setup mogelijk, net als dat met
bandartiesten gebeurt op een bestaande PA."
**Intent:** a visiting source (a guest's laptop, a band's visuals, another program's NDI) goes onto the house's screens, the
whole wide room picture or one zone of it, while the house keeps control: the operator takes it in and out, and can always
cover it. Also the plain case of CM-NDItoSDI: an NDI picture out on SDI, whatever the service does.
**Research (2026-12-19, `docs/research/screens-and-routes.md`):** ProPresenter, Resolume and Millumin have no pass-through of their
own. Each puts the live input in a layer of a canvas (ProPresenter: a video input as background, slides on top, switched per
screen by a look; Resolume: an input clip on its own layer, mixed by opacity; Millumin: an input on a layer, faded with a column),
and routes the canvas. No product was found with a feature named for a guest taking over a wide or blended output (?).
**What it touches now:** nothing in VSA-05a. OUT-01 routes screens, never sources, so an input in a layer of the wide room screen
(LAY-07's canvas, or one zone) reaches the three projectors through the same routes; nothing in OUT-01 blocks it.
MED-07 already puts an NDI source in a layer; SDI-06 does so for SDI in.
**Proposal:** a *guest* layer above the slides, a live command to take it in and out with a fade, on the screens and zone the
builder chose. Not "no live command changes it": the house must keep control.
**Open questions for the owner:**
- While the guest is up, does Go change the slides underneath (as LIV-08's *Black* lets the service go on), and does the slide
  text stay on top or go?
- Do *Black* and *Logo* cover the guest? The proposal: yes, they are the house's last word.
- Its own clear key, beside F2..F5 (LIV-06), or part of F1?
- Sound with the guest's picture (NDI carries it): through CMVERSE or not?
- The plain NDI-to-SDI case: a screen whose only content is the input, routed to an SDI pair, whose look ignores Go and the
  clears. Enough, or does it need its own setting?
**Phase:** proposed with NDI in (VSA-08, phase 1) for NDI, with SDI in (phase 2) for SDI; the owner confirms.

### IDEA-03 — Editing looks in the app (2026-12-20)
**Where from:** VSA-05f's gate 1: LAY-08 edits layouts, and no row edits looks; the owner agreed to record it here (2026-12-20).
**Intent:** the builder makes and changes looks in the app: the screens of a look, the layout per kind of item (LAY-05), the layers,
the second language, a screen that shows another's zone (LAY-07), whether *Black* covers it (LIV-08, VSA-06a). Today looks come from the file or are those CMVERSE begins with.
**What it touches now:** nothing in VSA-05f..05o. The check that a look's screens and zones exist (`Look::check_zones`) is there.
**Open questions for the owner:** its phase; whether it lives on the *Layouts* page or the *Screens* page.
**Phase:** proposed 1, after VSA-05o; the owner confirms.

### IDEA-04 — Colour calibration of projectors (2026-12-20)
**Owner's words:** "beamer kleur calibratie in de software, ik weet nog niet hoe, maar het moet erin".
**And (2026-12-20):** "Wat altijd opvalt met de huidige edge blend is dat lichte afbeeldingen altijd slecht gaan! Dus dat moet in
onze software beter".
**Intent:** projectors that show the same colours: each other's in a blended wide picture, and, if wanted, the same as the
other screens and the stream. Set up in the software, not in each projector's own menu.
**What it touches now:** PRJ-05 (gamma overall and per colour) and PRJ-06 (brightness and gain per colour per projector, black
level) already let an operator match projectors by eye, per route (PRJ-01), in phase 3. Nothing in phase 1 or 2 blocks it:
the correction sits in the output, after the picture is drawn.
**Light pictures in the overlap:** dark pictures show a projector's black (PRJ-06 lifts it); light ones show where the blend's
curve does not match the projector's own, or where the two projectors differ in brightness or white: a band lighter, darker
or tinted. The goal for phase 3: a full white and light greys across every overlap look even, judged on the wall, not only
in the drawn picture that PRJ-04's test adds up. At the first venue the presentation program blends today (owner,
2026-12-20), so the problem is that program's blend, not the splitter's or the projectors'.
**Possibly new beyond PRJ-05/06,** to be researched when phase 3 is planned:
- colour test pictures that lead the eye: white, greys, primaries side by side across the overlaps (with PRJ-11's steps);
- a white point and a colour space per projector (a 3D LUT per route), not only gain per colour;
- measuring instead of judging by eye: a colorimeter, or a phone or camera aimed at the wall, that sets the numbers;
- what others do (?): projector makers' own multi-projector colour matching, media servers with camera-based calibration.
**Open questions for the owner:**
- What should be equal: the projectors among themselves, or also with the side screens and the stream's picture?
- By eye with good test pictures, or measured with a device? Is buying a colorimeter acceptable?
- Is a correction per projector enough, or also per zone of the wall (a coloured wall, light from the windows)?
**Phase:** 3, with PRJ, as an extension of PRJ-04 to PRJ-06 (owner, 2026-12-20). The open questions are asked when phase 3 is planned.

### IDEA-05 — The rest of a box's look in the editor (2026-12-21)
**Where from:** the hand check of VSA-05n (`tests/manual/runs/2026-12-21-VSA-05n.md`): LAY-08 asks the editor for "all of LAY-02 per
box", so its type panel has no *Fill the box* or one size per item (LAY-03), and nothing sets a box's opacity or corner radius
(LAY-01), though the core keeps and draws all four (`fill_box`, `same_size`, `opacity`, `radius`).
**Intent:** the builder sets them on the *Layouts* page too; today only a layout from the file or one CMVERSE begins with has them.
**What it touches now:** LAY-08 (a criterion to extend), the type panel (`TypePanel.swift`) and `LayoutDraft`; the engine and the
output need nothing.
**Open questions for the owner:** whether LAY-08 should name them; with VSA-05o or a build of its own.
**Phase:** proposed 1, with or after VSA-05o; the owner confirms.

### IDEA-06 — CMVERSE and CMDMX working together without setup (2026-12-21)
**Owner's words:** "Kan CMVERSE straks als hij koppelt aan zijn CMDMX die op hetzelfde netwerk draait, automatisch cues ophalen
die aan slides kunnen worden gekoppeld? Dat er in CMDMX bepaalde looks ge-unlocked worden ofzo over het netwerk? Geen idee nog hoe
we dit gaan doen, maar het moet een volledig intuitieve samenwerking worden."
**Intent:** with a CMDMX on the same network, the two work as one program to the operator: no MIDI notes or OSC addresses to
learn, the light follows what is on screen, and each side shows the other's things by name.
**What is planned already:**
- Phase 1: LNK-02 and LNK-03 send MIDI or OSC at each item, part and slide, with names; LNK-04 lets CMDMX react to them by
  *Learn*. It works, but it is set up by hand.
- Phase 2: LNK-07 finds a CMDMX on the network, logs in as CMDMX's second Mac does, and shows its cue lists, cues and looks by
  name. An item or part gets a light from that list; CMDMX keeps the light, CMVERSE a reference; *Ready?* names a light that is
  gone. A cue in CMDMX can call an item or part here.
**What this idea adds beyond LNK-07:**
- A light per slide, not only per item or part.
- Looks *unlocked* in CMDMX for what is on screen: the looks that belong to this song or part come forward on CMDMX's side,
  ready for its operator, instead of firing by themselves (to be made clear with the owner, see below).
- Without setup: found by itself, and lights proposed by the kind of part (every chorus the chorus look), which the operator
  only confirms.
- What others do, to be researched when phase 2 is planned (`specs/modules/research.md`): ProPresenter with lighting desks
  (its own DMX lights, MIDI and timecode), desks that follow a presentation program, and media servers linked to a desk.
**What it touches now:** nothing in phase 1. CMVERSE stays complete without CMDMX (`PROJECT.md`), and neither may wait for the
other (LNK-05). CMDMX's side (looks unlocked, a list of CMVERSE's items) is a spec in CMDMX's repository, written with it.
**The owner's answers (2026-12-21):**
- *Unlocked*: both must be possible. CMDMX offers the look to its operator, or fires it itself when there is one operator: a
  kind of *take control* that the single operator switches on.
- A light per slide must be possible, not only per part or item.
- CMDMX may overrule CMVERSE, certainly with two operators.
- One operator or two depends on the situation, so both ways of working must be easy.
**Open questions for later:** how *take control* is switched (on which side, and whether it shows on both); what CMVERSE shows
when CMDMX has overruled its light.
**Phase:** 2, with LNK-07, as its extension (owner, 2026-12-21).

### IDEA-07 — Import an EasyWorship library, and its templates (2026-12-21)
**Owner's words:** "Ik wil ook easyworship libraries kunnen importeren trouwens! Dan hebben we de 2e grootste te pakken."
**Intent:** a church that leaves EasyWorship brings its whole song library in one go, as SNG-10 already promises for
ProPresenter 7. With both, CMVERSE reads the libraries of the two programs most churches use.
**And (2026-12-21):** "Met een soort manager ertussen die templates om kan zetten ofzo. Dan krijg je een voor > na te zien, idem
voor ProPresenter".
**The template manager:** between the old program and CMVERSE, a step that turns the other program's templates (EasyWorship's
themes, ProPresenter's themes and their slide designs) into CMVERSE layouts and looks: each one shown before (as the old program
drew it, from its own file) beside after (as CMVERSE draws it, LAY-08's picture), so the user sees what came across, adjusts it
on the *Layouts* page, and chooses what to keep. Today SNG-10 imports songs only, with no themes or templates from any
program, so this is new for both programs. Fonts that are not on the computer, backgrounds, and effects CMVERSE does
not draw are named, never dropped in silence.
**What it touches now:** SNG-10 lists the formats the import reads; EasyWorship is not among them. It would be one more format
in the same import, with the same sheet: new, the same, or changed against yours, unknown content named, a broken file stopping
only itself. It lives in `cmverse-import` (pure), built in VSA-11. Nothing in VSA-04 changes for it.
**To research when VSA-11 is planned** (`specs/modules/research.md`):
- Which EasyWorship versions and files: the library folder of recent versions (as far as known a set of databases, with the
  words stored as formatted text), older versions' tables, and the song or schedule files it exports. Which ones churches still
  have.
- What other programs read, and how well: OpenLP and FreeShow both import EasyWorship.
- What comes across: titles, authors, copyright and CCLI numbers, parts and their order; what EasyWorship keeps that CMVERSE
  has no place for, so the import names it.
- How each program stores a template (boxes, fonts, colours, backgrounds), and how close CMVERSE's layouts (LAY-01..07) come.
- Fixtures written for this repo: made-up songs, no copyrighted text.
**Open questions for the owner:**
- Which EasyWorship version is in use where you know it, and can you get a made-up test library from it?
- Besides songs and templates, also media and schedules (services)?
- The *before* picture: from a picture the old program saved with its template, or drawn by CMVERSE from the template's own
  description, which may differ from the old program?
**Phase:** proposed 1, with VSA-11: SNG-10 extended by one format, and the template manager as a new criterion next to it; the
owner confirms. The template manager may be large enough for a build of its own after VSA-11.

### IDEA-08 — Development on a Mac that is always on (2026-12-29)
**Owner's intent:** the building of CMVERSE moves to the owner's Mac mini later, so that it can always go on. CMDMX has a related idea, its
IDEA-102: there the same Mac brings pull requests in one by one, each tested on the newest `main`.
**What it touches now:** little, as nothing in the rules or scripts may name one Mac: no path, port, display or user name. A question for the
owner can wait (CHO-12). What the operator run needs of a Mac is a list in its skill.
**What it touches later:**
- The gates before a PR: they measure on the Mac they run on (LAY-10's 200 ms, ENG-03's 50 ms). CI draws on no Apple chip any more (HAR-04), so that Mac
  becomes the only one that measures.
- Hand checks and operator runs: so far only tried logged in, with an unlocked screen and somebody near for the dialogs.
- Full screen, a second display and gate 3: they stay where the displays and the owner are.
**Open questions for the owner:**
- What may go on while a red PR waits? Every build of the core, the daemon or the output is red (ARV-05) and builds go one at a time, so a night's work
  stops at the first one.
- Does CMVERSE get the merge train of CMDMX's IDEA-102, or only CMDMX?
- Is a display connected to that Mac, or does it share its screen? Who answers a permission dialog, and may that be done from afar?
- One user on that Mac for both projects, or one each? Both use computer use, and that has one screen.
**Phase:** proposed: harness, after the version that can be used at the desk; the owner confirms. Nothing is set up yet: no Mac, no schedule, no runner.

### IDEA-09 — What comes next, without showing it (2026-12-30)
**Where from:** the first operator run (`tests/manual/runs/2026-12-30-OPR-98854db.md`): both operators missed it, each in another way.
**Intent:** the operator points at a slide or an item and GO brings that one, while the screens stay as they are: after a song that stops halfway, for a song that
is not sung, and to put the service back at its beginning after trying it.
**What it touches now:** as written nothing is wrong: a clear leaves the place (LIV-06), Back stops at the first slide (LIV-04), and with *Prepare* on a click
chooses and Enter makes live (UI-09), while GO stays with the service. It would be a live command of the core, so that GO's place is not the app's.
**To research when it is planned** (`specs/modules/research.md`): how ProPresenter, EasyWorship and FreeShow go back to the start or choose what is next.
**Open questions for the owner:** a choice of its own on a slide or an item, or *Prepare* that also moves GO? *From the top* as a command of its own?
**Phase:** proposed 1; the owner confirms.

### IDEA-10 — The app says what happened (2026-12-30)
**Where from:** the same run. Small, and each time the operator had to go and look.
**Intent:** after *Save* a song says that it is saved and in which open service it counts; *Saved* at the top says what it is about; *Lock* has a help tag that says
what it does and that it goes on by itself; the *Songs* page can show a song in its sung order, without showing it to the room.
**What it touches now:** UI-05 (*Saved* is the service's), UI-13 (a help tag only for what is off), OUT-09, SNG-05 (each part once beside the text), SNG-07.
**Open questions for the owner:** all four, or only the first three, which are words?
**Phase:** proposed 1; the owner confirms.

### IDEA-11 — Prepare at home in the browser (2027-01-01)
**Owner's words,** from a friend: "Wat wel vet zou zijn is als je in de browser wel voorbereiding kan doen en dan de build downloaden of importeren, voor mensen
die thuis werken? Weet niet of dat het te ingewikkeld maakt". The owner: "Dit moeten we hebben, dat is een gamechanger!"
**Intent:** a volunteer opens a web page on any computer, makes or changes songs and a service, sees the slides, and downloads one file. The Mac at the venue
imports it. Nothing to install, no account. Read here: *the build* is the service with its songs.
**What is planned already:**
- SVC-07 (phase 1, VSA-12): a service with its songs, layouts, looks and media in one file, and on opening a question about songs that differ.
- WIN (phase 2 until this idea, now 4): an app on Windows to prepare with, on the shared folder of LIB. Its *Not now*, and `specs/PRD.md` 6, had the browser until the owner's decision below.
**Does it make things too complicated?** Less than it seems; it was turned down in ADR-003 because "it needs a server, and works badly without internet".
- A page of files alone needs no server of ours that keeps anything: the songs stay in the browser and in the file, so no song text is uploaded.
- `cmverse-core` and `cmverse-import` have no I/O, so the same rules (the song as text, search, arrangements, import) could run in the page as WebAssembly,
  and none is written twice (WIN-03). `cmverse-draw` needs no window or GPU, and its font library has a stand-in for the browser, without the computer's own
  fonts. Read in the code, not tried: a small trial comes first.
- What is new work: the windows, a third time beside the Mac's and Windows'; the fonts of the layouts, which the page has to get from the file; and a toolkit
  that CMDMX does not have, which needs the owner's word (ADR-004).
**What others do (2027-01-01, their own pages):** [Proclaim](https://proclaim.logos.com/) edits in any modern browser and syncs to the computer that runs the
service. [ProPresenter Cloud](https://renewedvision.com/propresenter/cloud) says it has no web editor: who prepares at home installs the app, two seats
included and then paid each. FreeShow's page names none; WorshipTools': (?).
**Proposal, in two steps:**
1. **By file.** The Mac exports a service or the songs, the page opens it or starts empty, and gives a file back that the Mac imports: new, the same or changed
   against yours, as SNG-10. Nothing on a screen changes by it (ENG-02). Media as cards with a small picture (LIB-09), so that the file stays small.
2. **By the shared folder,** without a file to carry: Edge and Chrome can let a page work in a folder the user points at (?), so in the OneDrive or Google
   Drive folder of LIB. Other browsers keep the file.
**What it touches now:** only SVC-07. Its file must be readable and writable by the page: nothing in it that only a Mac has, a version number, and a form without
the media. That is cheap when VSA-12 is planned and dear afterwards.
**To research when it is planned** (`specs/modules/research.md`): how long each browser keeps what a page saved (Safari may clear it (?)), so that nobody
loses an evening's work; the page without internet; whether a layout's font may travel in the file; a tablet.
**Open questions for the owner:**
- Answered (owner, 2027-01-01): the page comes first and the app on Windows later, in phase 4 with the screens, for who wants to run services on
  Windows. It is not dropped.
- In phase 2, does the page also work on the shared folder, and with Planning Center and PowerPoint? With the app on Windows in phase 4, a volunteer with
  Windows otherwise carries a file until then. Advice: yes, at least the folder and Planning Center. Asked when phase 2 is planned.
- A song corrected at home and brought back: an import keeps the Mac's unless one chooses (SNG-10), so the old words would be sung. What does the operator
  see, and what is chosen beforehand? And a service changed on both sides? On a card before VSA-12's export
  is built, with SNG-19, because the file's form depends on it. Advice: the file says which version it was made from, so nothing is guessed. Changed only
  at home: the list proposes home's and the operator confirms. Changed on both sides: both are shown, and the operator chooses. The other can be taken back.
- Songs and services only, or also layouts? Advice: songs and services first.
- Where the page lives, and under which name.
**Phase:** 1 for step 1, by file (owner, 2027-01-01): "Ik wil dit in de eerste release erin hebben, want dit maakt of breekt hoe vrijwilligers ermee werken".
The first release is the one after VSA-15. Step 2 follows the shared folder, phase 2 (proposed). In `BACKLOG.md`: SPK-06 (todo) and VSA-18 (todo).

### IDEA-12 — Adding songs with a large library (2027-01-02)
**Where from:** the first operator run and the owner's own try (`tests/manual/runs/2026-12-30-OPR-98854db.md`): both dragged a song towards the service, and that is not
there. The `+` does add one, but its menu lists the whole library.
**Owner's words:** "Leuk dat + je, maar niet als je 1000 songs hebt..." And on the advice below: good, but "niet direct bouwen", "we moeten niet naar conclusies
springen". So nothing of this is decided.
**The advice:**
- the `+` and the right-click menu open a search field in place of a list: some letters, Enter, and the song stands at that place;
- the field at the bottom (⌘F) does the same below the chosen item, and is empty again for the next song (SVC-02);
- a song is dragged from the *Songs* page to a place in the service (SVC-02), or put there with a button on that page;
- tried with a large library: SNG-04 asks for results within 50 ms with 10 000 songs.
**What it touches now:** SVC-02 has the typing and the dragging, SVC-13 the `+` and the right-click menu, which would change; the button is in no criterion. All of it was part
of VSA-12, an L; VSA-12a is proposed as a build of its own.
**What it rests on:** the owner and one operator, and that operator was a Claude session; eleven songs. No volunteer has tried it.
**Looked into (2027-01-02),** `docs/research/service-editing.md`, *Adding a song when the library is large*:
- Dragging and typing are what the other programs have, and the two that differ enough to need both: one for who sees the song, one for who knows its name. The `+` and the
  right-click menu need no way of their own: they open the same field (SVC-02, 13, 15, 16, written).
- The danger is not in adding but in the keys beside it: ⌘Return adds in ProPresenter and shows here (LIV-03).
- With 10 000 songs the engine finds in 27 ms, and the *Songs* page freezes for seconds (FIX-152). It is a repair of one place, not a limit.
- The field needs a search of its own, as the engine's one is the *Songs* page's.
**The owner's answers (2027-01-02):** a song lands at the end unless an item was clicked; a button on the *Songs* page; ⌘Return adds and ⇧⌘Return shows
(SVC-02, 16, 17, LIV-03). Not said yet: whether it is built before undo (VSA-04h). Advice: yes, since a song added by mistake goes with one right click.
**Phase:** proposed 1; the owner confirms.
