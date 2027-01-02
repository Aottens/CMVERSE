# engine — Interface

The two contracts of `cmverse-daemon`: with the app, and below it with the output.

# The contract with the app

## The connection
- WebSocket on `ws://127.0.0.1:7330`, text messages in JSON. `--port <n>` takes another port, 0 a free one. The daemon
  prints `listening on 127.0.0.1:<port>` on stdout once it listens and its first state is ready. The port takes connections a
  little earlier; who comes then waits for that state.
- It listens on this computer alone and refuses a request with `Origin`, which every browser sends (ENG-11).
- Several apps may be connected. One that leaves, breaks off or stops reading loses its own connection and nothing else
  changes (ENG-05). It connects again and has the state at once. So does one that sends more than 1 MiB in one message.
- `v` is 1. It goes up only when an older reader would misread a message: a key removed or renamed, or a changed meaning. A new
  key, message or command does not raise it, so skip what you do not know. *As CMDMX, IPC-41.*

## State, from the daemon
The whole state, first thing on every connection and then after every change, never in parts: the app keeps the last one and
draws that.

```json
{"v": 1, "type": "state", "look": "service", "looks": [{"id": "service", "name": "Service"}],
 "service": {"id": "sunday", "name": "Sunday", "look": "service", "items": [
   {"id": "welcome", "kind": "slides", "title": "Welcome", "key": null, "slides": [{"label": null, "text": "Good morning"}], "aside": []},
   {"id": "song1", "kind": "song", "title": "Morning Over Water", "key": "G", "slides": [{"label": "V1", "text": "The morning …"}],
    "aside": [{"label": "B", "text": "Hold on, hold on"}]}]},
 "songs": [{"id": "morning", "title": "Morning Over Water", "key": "G"}],
 "search": "morn",
 "found": ["morning"],
 "saved": true,
 "live": {"item": "song1", "index": 0, "aside": null},
 "words": {"label": "V1", "text": "The morning …"},
 "black": false, "black_on": false, "covered": [], "cleared": false, "restore": false, "changed": false, "off_list": null, "service_place": null,
 "next": {"item": "song1", "index": 1, "aside": null},
 "why": null,
 "screens": {"room": {"slide": {"width": 1920, "height": 1080, "safe": 0.05, "boxes": [{"x": 160, "y": 140, "w": 1600, "h": 800, "text": "The morning …", "opacity": 1, …}]}}},
 "leading": "room",
 "output": {"on": true, "ready": false},
 "displays": [{"display": "0610-a050-00000001-1", "name": "Projector", "width": 1920, "height": 1080, "rate": 60, "main": false, "mirrors": null}],
 "outputs": [{"name": "", "display": "0610-a050-00000001-1", "screens": ["room"], "state": "on", "why": null, "test": false}],
 "routes": [],
 "layouts": [{"id": "full", "name": "Full text", "width": 1920, "height": 1080, "safe": 0.05, "boxes": [{"x": 160, "y": 140, "w": 1600, "h": 800, "content": "slide", …}]}],
 "screen_names": ["room", "stage", "stream"],
 "locked": true,
 "messages": [{"text": "The screen stage has no layout: “notes” does not exist any more."}]}
```

- `service`: the open one, its items in order. `kind` is `song`, `slides`, `heading`, `media`, `countdown` or `blank` (SVC-01).
  `slides` are in the order Go takes them, each `text` as the room sees it: a song's without its chord marks (SNG-13), a
  slides item's as typed. A song's part is as many slides as the leading screen's layout breaks it into (SNG-06), each with the
  part's `label`, and the breaks change with a layout or an edit, also of the live song. A `blank` has one empty slide, which shows the background alone. `media` and `countdown`
  have none until their builds (VSA-07, VSA-06), so Go passes them by.
  A song that the library does not have has an empty `title` and no slides; Go passes it by. `key` is the song's, as it was typed;
  `null` when it has none; that of the item goes before the song's (SVC-01). `aside`: the parts of the song that its arrangement leaves out, each with its text; `part` brings them (LIV-02).
  A part there with several slides has several entries with its label, in their order.
- `songs`: every song of the library, by title, whatever was searched: the list that `found` points into. The `+` of the service asks with `find_songs`.
- `search`: the text of the last `search`, as typed; `""` until one comes. Not saved: after a start it is `""` again. One for all
  apps: a search from one app changes the `found` of every app.
- `found`: the ids of the songs that `search` finds, in SNG-04's order; with nothing searched every song, by title. What the
  *Songs* page lists.
- `saved`: `false` while the service and what is on cannot be saved; a line in `messages` then says where. `true`: they are on the
  disk, or will be within a second (ENG-08).
- `live`: the slide that is on, `null` before the first Go. `index` counts in the `slides` of its item. `aside` names a part that
  is shown although the arrangement leaves it out; `index` is then the place Go goes on from (LIV-02), and `piece`, there only when it
  is not 0, which of that part's entries in `aside` is on. `index` counts in the slides as they are now: an edit or a new break of what
  is live changes no screen, and `index` and `piece` move along with the words (LIV-09). `"gone": true`, there only then: the slide that is on is
  not in the item any more; `index` is then the slide Go brings, or the number of slides when Go leaves the item, and `messages` says so
  while it is on. What the screens show is in `screens`, never in the item's `slides`.
- `words`: the part and the text of the live slide as the screens have it, `null` before the first Go: while an edit waits, not those
  of `items` (UI-10, LIV-09), and still there when `live` is `gone`. What covers or clears it does not change it.
- `black`: `true` after a start that found a live slide (ENG-08) and no output that still shows it (ENG-06): `live` says where the
  service was and every screen is black, until a live command works. Go then brings `next`; `live` itself comes back with the command `restore` or `slide`.
- `black_on`: *Black* is on (LIV-08), also before the first Go; `covered`: the screens it covers now, by name, `[]` while it is off.
- `cleared`: the live slide was cleared (LIV-06): `live` says where the service is, its words are on no screen.
- `restore`: there is something for the command `restore` to bring back (LIV-07).
- `changed`: a screen would look different after `update_live` (LIV-09), counted as if nothing were cleared or covered; also `true` when the
  live slide is `gone`, and `update_live` is then refused. Another layout or look is no change: those wait for the next live command.
- `off_list`: the song that is on without being in the service (LIV-03), as an item of `service.items`, with an `id` of its own that `live`,
  `next`, `slide` and `watch_slides` use; else `null`. `service_place` is then where the service is, as `live`: `null` when nothing of it was on.
- `next`: what Go will bring, with `aside` and `piece` as in `live`. `null` when it brings nothing; `why` then says why, in words for the operator.
- `look`: the id of the look on the screens while a slide is live; else the one the next live command brings: the chosen one, else the service's own, else `service` when the service names none or the library lacks it (LAY-05, LAY-09).
- `looks`: every look of the library as `{"id", "name"}`, by id: what the command `look` can take.
- `screens`: what each screen of the live look shows, by name; `null` when it cannot be drawn. Before the first live command: the
  screens of the look it brings (`look`), each `null`. `slide` is `null` when empty. The keys of a layer and its boxes are under *A layer*.
- A look's screen may be `{"zone": {"screen": "room", "zone": "Centre"}}` in place of layouts: it shows that screen's scene through the zone, or the whole of it where its layout of the moment has no such zone (LAY-07). A look whose zone screen names a screen the look lacks, or one that shows a zone itself, is refused when chosen.
- `leading`: the screen of the live look that leads, normally the room (SNG-06), before the first live command that of the look it brings; `null` when there are no screens.
- `output`: what the output says back; `null` when there is none. `on`: every screen that counts shows what `screens` says. `ready`: what Go will bring is
  prepared on every screen that counts, or there is nothing to prepare. The screens that count are those with a route, or the leading one
  until a route is set (OUT-12); a screen without a route is not waited for. A screen that counts and is missing from the output's `on` is not on.
- `displays`: every display of this computer, as the output tells them (OUT-02), in the system's order: the first is number 1. Empty while
  no output tells any.
- `outputs`: every output of this computer (OUT-09): those of `routes.json` in their order, or, until a route is set, the one output
  `""` that carries the leading screen. `display`: the identity of the display it is on or waits for, `null` when it has none.
  `screens`: the screens its routes take, each once, in the order of its routes. `state`: `on`, `waiting` or `gone`, as the output says;
  `waiting` while no output says anything of it. `why`: the words for the operator when it is not `on`, else `null`. `test`: it shows
  the test picture in place of its routes (OUT-08).
- `routes`: the routes of this computer (OUT-13), as `routes.json` holds them and `outputs` in *Scenes* below has them: what the Screens
  page edits. Empty until a route is set.
- `layouts`: every layout of the library, whole as a layout is written, by id (LAY-08).
- `screen_names`: every screen that the looks of the library name, each once, by name: what a route can take (OUT-13), also before a look
  is live.
- `locked`: *Lock screens* is on (OUT-09): `routes`, `layout`, `remove_layout`, `test` and `identify` are refused. It comes on by itself
  when a slide comes on while none was on: the first live command of a service, the first after a start (black until then), or an output
  that still shows the saved slide after a start (ENG-06). Once opened it stays open until the command `lock` closes it or a slide comes on
  while none was on again. It is not saved: after a start nothing is on, so it is open until the service is live again.
- `messages`: what is wrong now, one line each in words for the operator (ENG-12). A line is there once, however often the same thing
  fails, and goes when it is solved: that of a screen when it can be drawn again, that of a refused command when a command
  works (a later refusal takes its place), that of a file that could not be used when the daemon starts again, that of a failure to
  save when saving works again, that of the output when it says so or is gone, that of an output that stopped and was started
  again when a live command works. An app that comes
  back finds what is still wrong. A line that is new in the list is new to the operator.

## Pictures, from the daemon
What a screen really shows, as the output drew it (UI-11, LAY-10): the output's `picture` message (below), passed on unchanged to every
app when it comes, and after the first `state` to an app that connects later, one for each screen that has one.

```json
{"v": 1, "type": "picture", "screen": "room", "id": "0f3a…", "png": "iVBORw0KGgo…"}
```

- `png`: the picture, 960 × 540, as PNG in base64. It changes only when what the screen shows changes.
- A screen without one has no picture yet. They go with the output's connection: while `output` is `null` none is right.

## The picture of a layout being edited, from the daemon
The output's `layout_picture` message (below), passed on unchanged to every app when it comes (LAY-08, LAY-10). It is not kept: an app
that comes later has none until it asks again.

```json
{"v": 1, "type": "layout_picture", "layout": "full", "id": "5d1e…", "png": "iVBORw0KGgo…"}
```

- `layout`: the id of the layout being edited, as `draw_layout` gave it. `id`: the scene drawn, as in *Scenes*.
- `png`: the layout at its real proportion, as large as fits in 1920 × 1080, as an RGB PNG in base64.

## The pictures of slides, from the daemon
The pictures of slides that are not on (UI-08, SNG-05, LAY-10): what a click on each would put on the leading screen, in the look of the
open service. Two messages, no state, and nothing on a screen changes for them.

```json
{"v": 1, "type": "slide_ids", "item": "song1", "song": null, "slides": [{"index": 0, "text": "The morning …", "id": "5d1e…"}]}
```

- The answer to `watch_slides`, to the app that sent it alone, and again each time one of these slides would be drawn otherwise or has
  another text: an edit, another break, look or layout. It comes after the `state` or the `broken` of the same change.
- `item` or `song`: as asked, the other `null`. `slides`: those asked that are there, in the order asked. `text`: as in the `state` or the
  `broken`; a picture belongs to a slide only while this is its text. `id`: the scene, as in *Scenes*; `null` when the leading screen
  shows no slide (a blank, a look without the slide layer) or cannot draw it: it has no picture.
- Slides with the same `id` have the same picture, and an `id` always means the same picture: an app may keep it, also while there is no output.

```json
{"v": 1, "type": "slide_picture", "id": "5d1e…", "png": "iVBORw0KGgo…"}
```

- The output's message (below), passed on unchanged to every app that asked for this `id` with `draw_slides` and has not had it. Not
  kept. `png`: the slide at its real proportion, as large as fits in 480 × 270, as an RGB PNG in base64; `null` when it cannot be drawn.

## A song being edited, from the daemon
Two answers for the song editor (SNG-05), each to the app that asked alone; they are no state and nothing on a screen changes for them.

```json
{"v": 1, "type": "song", "song": {"id": "morning", "title": "Morning Over Water", "authors": ["A. Maker"], "key": "G", "tempo": 72,
  "arrangements": {"Standard": "V1 C V2 C"}, "text": "[Verse 1]\nThe [G]morning …\n\n[Chorus]\nSing …",
  "translations": {"Dutch": "[Verse 1]\nDe morgen …\n\n[Chorus]\nZing …"}}}
```

- The answer to `open_song`, and to a `song` that was saved. A typed song: every field of SNG-01, those that are empty left out, with its
  parts as one `text` (a line `[Verse 1]` before each) and as a text per language in `translations`. `arrangements` always has a
  `Standard`, empty when the song has none: that is the order of the text (SNG-03). Send it back with what changed
  and every key you do not know; the engine reads the parts from the text.

```json
{"v": 1, "type": "broken", "song": "morning", "slides": [{"label": "V1", "text": "The morning …", "translations": {"Dutch": "De morgen …"}}], "refused": null,
  "labels": ["V1", "C", "V2"], "order": ["V1", "C", "V2", "C"], "notes": [{"text": "This song has no V9.", "arrangement": "Standard"}],
  "headings": "[Verse 1]\n\n[Chorus]\n\n[Verse 2]", "known": {"parts": [{"label": "V1", "text": "The morning …", "first": "The morning …"}], "tabs": {"Dutch": [{"label": "V1", "text": "De morgen …", "of": 0}]}}}
```

- The answer to `break_song`. `song`: its id. `slides`: the slides of every part in the order of the text, as the leading screen breaks
  them now (SNG-06), without chord marks, each with its part's `label`
  and its lines per language in `translations`, left out when it has none (SNG-02). `refused`: why the song cannot be saved as it is, in words for the operator, else `null`.
  `labels`: its parts without repeats, in the order of the text, to make an arrangement of. `order`: every part in the order of the text, repeats included: what an empty arrangement line stands for (SNG-03). `notes`: what is wrong with an arrangement (SNG-03), by name of
  the arrangement and then in the order of its line: a word that is no label, a label without a part, a part never sung, a label in the line that a later part has with other words (it gives a free one); then what is wrong with a
  language, with `language` in place of `arrangement`: a label the song lacks, or one some of whose lines belong to no part with it, kept with the song under it and on no
  slide (SNG-02). Before all of these, for a new song whose title a library song has already (as its title or another one, folded as the
  search folds): a note with `"field": "title"` (SNG-15). They stop no save. A language's text in `translations` of the `song` message may end with such labels.
  `headings`: the song's labels as the text of a language that has nothing yet: what a new language begins with.
  `known`: what the engine knows of the typed song, its parts and each language's sections with the part each is of,
  which tells whose a translation is where a label stands more than once (SNG-02). Opaque to the app: it sends it back, untouched, as `known` in the `song` of the next `break_song` or `song`.

## Songs found, from the daemon
The answer for the field that adds to the service (SVC-02), to the app that asked alone; it is no state and nothing on a screen changes for it.

```json
{"v": 1, "type": "songs_found", "text": "morn", "from": 0, "total": 123, "songs": [{"id": "morning", "title": "Morning Over Water", "key": "G"}]}
```

- The answer to `find_songs`. `text` and `from`: what it answers. `total`: how many songs match `text`. `songs`: at most 50 of them from place
  `from`, counted from 0, in SNG-04's order; empty past the end.

## An import, from the daemon
Four messages for the sheet of an import (SNG-10, SNG-16 to 18), each to the app that asked alone; they are no state and nothing on a
screen changes for them. `import` is the id the app gave. An app has one import at a time: a new one takes the place of the one before,
of which nothing more is heard.

```json
{"v": 1, "type": "import_progress", "import": "i1", "phase": "reading", "done": 120, "of": 480}
```

- At most five a second. `phase`: `reading` (the files, and comparing them) or `saving`, which comes once. `of`: `null` while the folders are still being read.

```json
{"v": 1, "type": "import_list", "import": "i1", "rows": [{"row": 0, "is": "changed", "title": "Morning Over Water", "file": "Songs/morning.xml",
  "format": "OpenLyrics", "against": "morning", "differs": ["words", "order"], "says": ["The comments are in the notes."], "look": ["Part “Interlude” is now O."], "why": null}],
  "passed": 28, "more": 0, "deeper": 0}
```

- What was found, once everything is read. `rows` in the order to show them: `is` first `changed`, then `unread`, `new` and `same`, and in
  each by title. `row`: its number in the two commands below. `file`: the path from the folder that was chosen, `""` for pasted text.
  `format`: `Text`, `ChordPro`, `OpenLyrics` or `OpenSong`, `null` for an `unread` one. `against`: the id of the library's song it is
  compared with, else `null`. `differs`: `title`, `authors`, `copyright`, `number`, `key`, `tempo`, `words`, `chords`, `order`, `translations`. `says`:
  lines for the operator; `look`: those that ask to be looked at. `why`: why a file is not read. `passed`: files that are no songs. `more`: files beyond the limit, not looked at. `deeper`: folders
  below the eighth level, not looked into.

```json
{"v": 1, "type": "import_row", "import": "i1", "row": 0, "theirs": {"id": "", "title": "…", "text": "…"}, "yours": {"id": "morning", "title": "…", "text": "…"}}
```

- The answer to `import_row`: both as a typed song (above), `yours` `null` when there is none.

```json
{"v": 1, "type": "imported", "import": "i1", "added": 312, "saved": true, "why": null}
```

- The answer to `import_save`, after the `state` that has the songs. `saved`: they are on the disk; when that fails it comes with `false` and
  `why`, the engine keeps trying, and it comes once more with `true` when it succeeded.

## Commands, from the app

| Command | What it does |
| --- | --- |
| `{"v": 1, "cmd": "go"}` | The next slide (LIV-01). A second one within 150 ms is ignored (LIV-05). |
| `{"v": 1, "cmd": "back"}` | The slide before (LIV-04). |
| `{"v": 1, "cmd": "slide", "item": "song1", "index": 2}` | Any slide of the service (LIV-02). |
| `{"v": 1, "cmd": "part", "part": "V2"}` | A part of the live song (LIV-02). |
| `{"v": 1, "cmd": "clear", "layer": "slide"}` | Takes the words of the live slide away on every screen (LIV-06); a stage layout keeps its next slide, title, arrangement and note. The place stays, and any slide that is brought ends it. `slide` is the only layer there is yet; another is a fault of the app. |
| `{"v": 1, "cmd": "clear"}` | Clears everything (LIV-06). Sent again when it was the last to take something away it is *Restore* (LIV-07), but within 0.5 s it is ignored. |
| `{"v": 1, "cmd": "restore"}` | Brings back what the last clear, `black` or start took away, and only that (LIV-07). |
| `{"v": 1, "cmd": "black", "on": true}` | *Black* on or off (LIV-08): covers the screens in `covered`; Go goes on under it. A second one within 0.5 s is ignored. |
| `{"v": 1, "cmd": "update_live"}` | Puts the text of the live slide on as it was edited (LIV-09), in place: the slide, the look and its layouts, a clear and *Black* stay. Refused with a line when the live slide is `gone`. |
| `{"v": 1, "cmd": "show_song", "song": "morning"}` | Puts the first slide of a song of the library on without putting it in the service (LIV-03), as saved, in the live look. Go after its last slide and Back before its first return to the service. A song without slides, or one that is not in the library, is refused with a line. |
| `{"v": 1, "cmd": "look", "look": "sermon"}` | Chooses a look: every screen shows the live slide in it at once and the place stays (LAY-05). It stays until another is chosen or another service is opened, and is saved with the place (ENG-08). With nothing live, the first Go brings it. A look that is not in the library is refused with a line in `messages`. |
| `{"v": 1, "cmd": "add", "item": {"id": "x1", "kind": "heading", "title": "Prayer"}, "after": "song1"}` | Puts an item right after `after`; `null` puts it first (SVC-13). The app chooses the new `id`; one that is there already is refused. `item` is as in the file: `{"kind": "song", "song": "<id of the library>"}`, `{"kind": "blank", "title": "…"}` and so on. |
| `{"v": 1, "cmd": "move", "item": "song1", "after": null}` | Moves an item right after `after`, or first (SVC-14). |
| `{"v": 1, "cmd": "remove", "item": "welcome"}` | Removes an item (SVC-14). The live one is refused (SVC-03). |
| `{"v": 1, "cmd": "routes", "outputs": [{"name": "Wall", "display": "0610-a050-00000001-1", "width": 3840, "height": 1080, "routes": [{"screen": "room", "part": null, "place": null}]}]}` | All the routes of this computer, in place of those before (OUT-13), as `outputs` in *Scenes*. They go to the outputs at once and to `routes.json` within a second. `[]` is no route: the leading screen goes to the second display again (OUT-01). Two outputs with one name, or on one display, and an output without a name are refused as a fault of the app. Changes nothing that is live. |
| `{"v": 1, "cmd": "layout", "layout": {"id": "full", "name": "Full text", "width": 1920, "height": 1080, "boxes": []}}` | Saves a whole layout from the editor (LAY-08), in place of the one of that id. A layout the core refuses (a size outside 16 to 16384, a zone outside the layout, boxes over each other on a stage layout) is a line in `messages` and nothing is saved; one that works takes the line away. Refused while *Lock screens* is on. A malformed layout is a fault of the app. Changes nothing that is live: the screens draw it from the next live command (ENG-02). Goes to the library (ENG-09) within a second. |
| `{"v": 1, "cmd": "remove_layout", "layout": "full"}` | Removes the layout of that id (LAY-08), unless a look uses it: that is a line in `messages` naming the look. An id that is not there changes nothing. Refused while *Lock screens* is on. Goes to the library, and its id is never begun again (LAY-09). |
| `{"v": 1, "cmd": "draw_layout", "layout": {"id": "full", "name": "Full text", "width": 1920, "height": 1080, "boxes": []}, "slide": {"item": "song1", "index": 2}}` | Has the output draw a layout being edited, for the editor's picture (LAY-08): with that slide of the open service, or, with `slide` `null` or left out or a slide the service does not have, the slide of the open service with the most characters (chord marks of a song not counted, the first of equal ones), or without any slide a made-up text. The layout is not checked, saved or put in the library, and nothing on a screen changes; also while *Lock screens* is on. Its picture comes as `layout_picture`. Not answered; without an output nothing happens. A malformed layout is a fault of the app. |
| `{"v": 1, "cmd": "watch_slides", "item": "song1", "slides": [0, 1, 2]}` | Names the slides this app has in sight, counted from 0: of an item of the open service, or with `"song": "morning"` in place of `item` those of the song this app last sent with `break_song`, as typed there. Answered by a `slide_ids` to this app, now and after each change of them. In place of the slides it named before; `[]` ends it. Of more than 200 the first 200 count. An item or song that is not there has no slides. Also while *Lock screens* is on. |
| `{"v": 1, "cmd": "draw_slides", "ids": ["5d1e…"]}` | Has the output draw these of the last `slide_ids`, in this order: each comes as a `slide_picture`. In place of what this app asked before and has not had. Of more than 16 the first 16 count: ask the next when these are there. An id that is not in the last `slide_ids` is left out. Without an output they are drawn when there is one. Not answered. Also while *Lock screens* is on. |
| `{"v": 1, "cmd": "lock", "on": true}` | Closes (`true`) or opens (`false`) *Lock screens* (OUT-09). While it is on, `routes`, `layout`, `remove_layout`, `test` and `identify` are refused with a line in `messages`. |
| `{"v": 1, "cmd": "test", "output": "Wall", "on": true}` | Puts the test picture on an output of `outputs` in place of its routes, or takes it away (OUT-08); `""` is the one output until a route is set. Go goes on underneath. An output that is not there changes nothing; one that goes from the routes loses its test picture. Not saved: after a start every test picture is off. Changes nothing that is live. |
| `{"v": 1, "cmd": "identify", "display": "0610-a050-00000001-1"}` | Puts the number of a display of `displays`, with its name, size and rate, in the middle of it for 5 s (OUT-02): passed on to every output as `identify`. Changes no state, so it is not answered. |
| `{"v": 1, "cmd": "search", "text": "morn"}` | Finds songs (SNG-04): the state's `found` becomes the ids of what matches `text`, its `search` that text; `songs` stays every song. Title, other titles, authors, CCLI number and the text of the parts (without chord marks) and their translations; capitals, accents and punctuation do not count, nor the order of the words; the last word may be unfinished, the others are whole. Order: a title (or other title) that starts with it, one that holds it, the first line of the first part, then the rest; the same place goes by title, then id. Text without words is every song. Changes nothing on the screens and nothing that is saved. Answered by the state when `found` or `search` changes. |
| `{"v": 1, "cmd": "find_songs", "text": "morn", "from": 0}` | Finds songs to add to the service (SVC-02), as `search` does: answered by a `songs_found` to this app alone. `from` left out is 0. Changes no state, so `search` and `found` stay and other apps hear nothing. A missing `text` or a negative `from` is a fault of the app. |
| `{"v": 1, "cmd": "open_song", "song": "morning"}` | Asks for a song of the library, to edit it (SNG-05): answered by a `song` to this app alone. An id that is not in the library is a fault of the app. Changes nothing. |
| `{"v": 1, "cmd": "break_song", "song": {"id": "morning", "title": "Morning Over Water", "text": "V1:\nThe morning …"}}` | Has a song being typed broken into slides (SNG-05), whole as in the `song` message: answered by a `broken` to this app alone. Send it at every change; the answers come in the order asked, so the last one is the newest. A new song, with an id the app chose, is broken the same way. The song is not checked, saved or put in the library, and nothing on a screen changes. A malformed song is a fault of the app. An optional `known` in `song` is what the last `broken` for this song said, untouched; left out, the song is read against the song as saved (SNG-02). |
| `{"v": 1, "cmd": "song", "song": {"id": "morning", "title": "Morning Over Water", "text": "V1:\nThe morning …"}}` | Saves a whole song from the editor (SNG-01, SNG-05) in place of the one of that id, or as a new song when the library never had the id (the app chooses it, SNG-15), as one edit: answered by a `song` to this app, and the state to every app when that changed. It counts in every service (SNG-07). A song without a title, or one that was removed, is a line in `messages`: nothing is saved and no `song` comes. Not refused while *Lock screens* is on. A malformed song is a fault of the app. Changes nothing that is live: the screens keep their slide, `live` moves along with its words, and Go takes the new text (LIV-09). Takes `known` as `break_song` does. Goes to the library (ENG-09) within a second. |
| `{"v": 1, "cmd": "quit"}` | Stops the outputs and the daemon for good (ENG-05): see *The watch*. Not answered. The app asks first (UI-14) and starts no daemon after it (UI-18). |
| `{"v": 1, "cmd": "import", "import": "i1", "paths": ["/…/Songs"], "text": null}` | Reads files and folders, or pasted `text`, and answers with `import_list` (SNG-10). Nothing is saved. The daemon reads the paths itself, beside the live commands. |
| `{"v": 1, "cmd": "import_row", "import": "i1", "row": 0}` | Both texts of a row: `import_row`. |
| `{"v": 1, "cmd": "import_save", "import": "i1", "leave": [3], "both": [0]}` | Saves the `new` rows but those in `leave`, and of the `changed` rows those in `both`, each as a new song. No song that is there changes. Not refused while locked. |
| `{"v": 1, "cmd": "import_cancel", "import": "i1"}` | Forgets the list, also while it is being made. No answer; no effect once it is being saved. |

A command that changes something is answered by the new state, to every app; one that changes nothing is not answered. One that is
refused changes no screen and gives a line in `messages`, so a refusal that is there already is not answered either. A
message that is no command of this contract is a fault of the app and not for the operator: its sender alone gets
`{"v": 1, "type": "error", "message": "…"}`, and the connection stays.

`add`, `move` and `remove` edit the service: they change no screen and no `live`, only what comes next (ENG-02, SVC-03). They are no live
command, so the line of an output that was started again stays. They change no item's slides. `layout` and `song` can: a
layout breaks the songs anew (SNG-06), a song has other words; `live.index` then follows the live words (LIV-09).

# The contract with the output

The output draws what it was last told and knows no songs or services. It connects to the daemon as an app does, on the same port
with the path `/output`: `ws://127.0.0.1:7330/output`. `v`, the errors, the refused `Origin` and what happens to one that stops reading are the same.
Both sides send all they have to say after every change, never a part of it, so a new connection is no case of its own; only the
pictures go one screen at a time.

**Without a connection** the output keeps everything as it is and goes on trying to connect (ENG-06). **The output speaks first:** the
daemon sends nothing until it knows what is on. How the two start, watch and stop each other is under *The watch*; which screen
goes to which display comes with the output's own rows, without raising `v`.

## Scenes, from the daemon

```json
{"v": 1, "type": "scenes", "leading": "room", "screens": {
  "room": {"now": {"id": "0f3a…", "scene": {"slide": {"width": 1920, "height": 1080, "safe": 0.05, "boxes": [{"x": 160, "y": 140, "w": 1600, "h": 800, "text": "The morning …", "opacity": 1, …}]}}},
           "next": {"id": "77c1…", "scene": {"slide": null}}},
  "stage": {"now": null, "next": null}},
 "outputs": [{"name": "Wall", "display": "0610-a050-00000001-1", "width": 3840, "height": 1080, "routes": [
   {"screen": "room", "part": null, "place": {"x": 0, "y": 0, "w": 1920, "h": 1080}},
   {"screen": "stage", "part": {"x": 0.5, "y": 0, "w": 0.5, "h": 1}, "place": null}]}],
 "test": ["Wall"]}
```

- `leading`: the screen of the live look that leads, before the first Go that of the look that comes. An output shows it when it was not told
  another. `null` when there are no screens.
- `outputs`: the routes of this computer (OUT-01), from `routes.json`. Absent until a route is set; the output then shows the leading screen
  whole. An output is named by `name`, its `display` (a display's identity, as `cmverse-output displays` prints it; the one kind there is
  today) and its size in pixels. A route names a screen and an output, never the output's kind. `part`: the part of the screen, in fractions
  of it (0 to 1); `null` is all of it. `place`: where it goes on the output, in the output's pixels; `null` is all of the output.
- `test`: the outputs, by name, that show the test picture in place of their routes (OUT-08); `""` is the one of the leading screen until a
  route is set. Absent when none does. What their routes show is still followed and said in `on`, so it is there at once when the test
  picture goes.
- `screens`: every screen of the look that is live and of the one that comes. One that is not named any more shows nothing.
- `now`: what the screen shows. The `now`s of one message go on in the same frame (OUT-11). Of two messages only the newest counts.
  `null`: it cannot be drawn, so the picture that is on stays; the daemon has told the operator.
- `next`: what Go will bring, to be made ready (ENG-04). It is never shown before it is a `now`. `null` when there is nothing to prepare.
- `scene`: as in the app's `screens`; a layer that is `null` is empty, and a scene without layers is black. Skip a key you do not know.
- `id`: says which scene this is, and nothing else. The same scene has the same id on every message, also after the daemon started
  again, and two that differ do not. So an `id` that is on already asks for nothing: a chorus after itself does not flicker.

## A layer
Also in the app's `screens`. Units are those of the canvas, `width` by `height`; colours are `[red, green, blue, alpha]`, 0 to 255.

```json
{"width": 1920, "height": 1080, "safe": 0.05, "boxes": [
  {"x": 160, "y": 140, "w": 1600, "h": 800, "text": "The morning …", "opacity": 1, "radius": 0, "fill": null,
   "style": {"font": "", "weight": 700, "size": 80, "smallest": 0, "fill_box": false, "same_size": true,
             "line_spacing": 1.2, "letter_spacing": 0, "capitals": false, "color": [255, 255, 255, 255],
             "align": "center", "vertical": "middle",
             "outline": {"width": 0.03, "color": [0, 0, 0, 255]},
             "shadow": {"x": 0.04, "y": 0.04, "blur": 0.08, "color": [0, 0, 0, 200]},
             "plate": {"per_line": false, "margin": 0.2, "color": [0, 0, 0, 160]}},
   "same_size_as": ["The morning …", "Sing, for …"]}]}
```

- `view`: `{x, y, w, h}` in canvas units, left out when none: only that part of the canvas is shown, at its own size, as a screen that shows a zone of another screen gets it (LAY-07). `safe`: the part of the width and height that text keeps free at every edge. `boxes`: in the order they are drawn, the last on top.
- `fill`: the box is a shape of this colour and its `text` is empty. `radius` rounds a shape and a plate.
- `font`: a family on the computer, empty is CMVERSE's own. `smallest` 0 is no limit. `align`: `left`, `center`, `right`; `vertical`: `top`, `middle`, `bottom`.
  `outline`, `shadow` and `plate` may be `null`. Their numbers and both spacings are parts of the text's size.
- `same_size_as`: the texts of all slides of the item, which share one size (LAY-03). Left out when there is nothing to share.
- `second`: `{"text", "style", "line_by_line", "same_size_as"}`, the second language in the same box (LAY-04). `line_by_line`: line for line with
  the first; false: a block under it. Its `same_size_as` holds the translations at the places of the box's own. Left out when the box shows one language; with one size for an item it is there also when the slide has no translation, with an empty `text`.
- `mark`: `{"start", "end", "style"}`, a piece of `text` in bytes drawn in its own type: the live place in an arrangement (LAY-06).
  Left out in every other box; a mark that does not fit the text is not drawn.

## What is on, from the output

```json
{"v": 1, "type": "output", "on": {"room": "0f3a…"}, "ready": ["77c1…"], "failed": [{"text": "The stream screen has no output."}],
 "displays": [{"display": "0610-a050-00000001-1", "name": "Projector", "width": 1920, "height": 1080, "rate": 60, "main": false, "mirrors": null}],
 "outputs": {"": {"state": "on", "display": "0610-a050-00000001-1", "why": null}}}
```

First thing on every connection, then after every change. All five are always there; a daemon reads an answer without the last two
as an older output's, which tells no displays and no outputs.
- `on`: the scene that each screen shows, by its `id`. A screen that shows nothing yet is left out, and so is one that this output has no display for,
  or of which one of the displays is gone or mirrors another, until that display is back and took the picture (OUT-12). After a connection
  was lost it is still what is on, so a daemon that started again can compare it with what it saved and leave the screens alone (ENG-06,
  VSA-01g). For that reason alone the answers before the first `scenes` of a connection name what each screen's displays took last,
  also of a display that is gone; an output that never took a picture is left out of that.
- `ready`: the ids of the `next`s that can go on without waiting: text drawn, media opened.
- `failed`: what the output cannot do now, one line each in words for the operator. They are in the app's `messages` for as long as they are here (ENG-12).
  While the display of an output is gone a line names that display and the output (OUT-04).
- `displays`: every display the system gives, in its order (OUT-02): its identity (as `cmverse-output displays` prints it), the name the
  system gives it, its size in pixels and its rate in Hz, whether it is the main one, and `mirrors`: the name of the display whose picture it
  shows as well, else `null`. Empty where the output cannot list displays (`--memory`, a system without displays yet).
- `outputs`: each output the scenes ask for, by name (`""` for the one of the leading screen until a route is set), with its `state`
  (OUT-09): `on` once its display took a picture, and again after it was away, `waiting` while it has none or its display is not there or mirrors another, `gone`
  while the display it was on is away (OUT-04). `display`: the identity of the display it is on or waits for, else `null`. `why`: the words for the operator when
  it is not `on`, else `null`.

## Pictures, from the output

```json
{"v": 1, "type": "picture", "screen": "room", "id": "0f3a…", "png": "iVBORw0KGgo…"}
```

For the apps (UI-11). After the answer that says a screen shows the scene `id`, or, while a display of that screen is gone, once
the output holds it for when the display is back, the output sends that scene's picture for the screen, drawn by the same painter at 960 × 540, as an RGB PNG in base64; for a screen it has no display for, as soon as it is drawn. Again
for every screen after the first answer on a new connection. A display that never took a picture is not waited for. A picture of more than 768 KiB is not sent. Nothing on the thread
that feeds a display waits for it. The daemon keeps the last one of each screen for as long as that output is connected. A `picture`
without a `screen` or a `png` gets an `error`, as any message that is no message of this contract.

## A layout being edited, from the daemon

```json
{"v": 1, "type": "draw_layout", "layout": "full", "id": "5d1e…", "scene": {"slide": {"width": 1920, "height": 1080, "safe": 0.05, "boxes": […]}}}
```

The editor's picture (LAY-08): a scene as in *Scenes*, of a layout that is on no screen. The output draws it to memory with the same
painter as the screens (LAY-10), never on a display and never on a thread that feeds one, and answers with `layout_picture`. Of several
that come while one is drawn only the newest is drawn; the pictures come in the order asked. Sent once, when asked, and not again on a
new connection. It changes nothing the output says in its answer.

## The picture of a layout, from the output

```json
{"v": 1, "type": "layout_picture", "layout": "full", "id": "5d1e…", "png": "iVBORw0KGgo…"}
```

`layout` and `id` as in `draw_layout`. `png`: the scene at its real proportion, as large as fits in 1920 × 1080 (a 3840 × 1080 layout is
1920 × 540; each side at least 1 pixel, rounded), as an RGB PNG in base64. A picture of more than 768 KiB is not sent. A `layout_picture`
without a `layout`, `id` or `png` gets an `error`.

## Slides to draw small, from the daemon

```json
{"v": 1, "type": "draw_slides", "slides": [{"id": "5d1e…", "scene": {"slide": {"width": 1920, "height": 1080, "safe": 0.05, "boxes": […]}}}]}
```

The pictures of slides that are not on (UI-08, SNG-05): scenes as in *Scenes*, of all apps that asked. The output draws them one by one in
this order to memory, with the same painter as the screens (LAY-10), never on a display and never on a thread that feeds one. A newer
message takes the place of what is not drawn yet; `[]` ends it. A `draw_layout` goes first. Sent again to an output that connects,
after its first answer, for what is still asked. It changes nothing the output says in its answer.

## The picture of a slide, from the output

```json
{"v": 1, "type": "slide_picture", "id": "5d1e…", "png": "iVBORw0KGgo…"}
```

`png`: the scene (its `view` when it has one) at its real proportion, as large as fits in 480 × 270 (each side at least 1 pixel, rounded),
as an RGB PNG in base64; `null` when it cannot be drawn, so that nobody waits for it. Without an `id` or a `png` it gets an `error`.

## Identify, from the daemon

```json
{"v": 1, "type": "identify", "display": "0610-a050-00000001-1"}
```

The operator asked which display this is (OUT-02): the output puts the display's number (its place in its own `displays`, from 1), name,
size and rate in the middle third of it for 5 s, over what it shows, and takes it away by itself. A second one within the 5 s counts them
again. Sent once, when asked, and not again on a new connection. A display that is not there, or that mirrors another, is a line in
`failed` for a moment.

## Quit, from the daemon

```json
{"v": 1, "type": "quit"}
```

The operator quits CMVERSE (ENG-05): the output ends at once with exit code 0, and does not start the daemon again (VSA-01h).

## The watch (ENG-05, 06, 07)
- **The daemon comes back.** After a start that found a live slide, the screens are black (ENG-08) until the first answer of an output.
  When every screen in its `on` shows what the saved state shows, or what the Go after it shows (a crash can come before the save),
  that is what is on: `black` goes, a Go that was not saved is taken as done, and the first `scenes` changes nothing on screen. An `on`
  that is empty, as after a power cut, or that names anything else leaves the screens black. Later answers decide nothing.
- **The output comes back.** With `--output <program>`, and `--output-arg <word>` as often as needed, the daemon starts
  `<program> live --port <its port> <words…> --daemon <itself> --daemon-arg <word>…`, one `--daemon-arg` for each word of its own command
  line, when no output has been connected for a second and none that it started runs, and logs
  `the output runs as process <pid>` on stderr. So an output that kept the picture through a restart of the daemon connects again
  and is not started twice. One that stops is started again at once, then after 1, 2, 4 … 30 s while it keeps stopping; one that
  ran 30 s starts the count over. Without `--output` the daemon starts no output.
  - It runs in a process group of its own, so it outlives the daemon; its words go to `output.log` in the data folder.
  - The operator reads, in `messages`: `The output stopped and was started again.` until a live command works;
    `The output keeps stopping: it is started again less often, at most every 30 s.` from the third stop in a row until one runs
    30 s; `The output cannot be started: …`, naming the program, until a start works.
- **The output starts the daemon.** An output with `--daemon <program>` that has had no daemon for a second starts
  `<program> <its --daemon-arg words…> --port <its port>`, without the `--port` those words had, and logs `the daemon runs as process <pid>`
  on stderr. So a daemon that the app or anyone else starts again within that second is not started twice; and two at once cannot both
  run, since the port is the lock.
  While no daemon answers it tries again after 1, 2, 4 … 30 s; a connection starts the count over. The daemon runs in a process group of
  its own, so it outlives the output, and its words go where the output's own go: to `output.log` when the daemon started the output.
  The output never waits for it on the thread that draws. Without `--daemon` the output starts no daemon.
- **Quit.** The command `quit` sends `quit` to every output and starts no output any more. An output that the daemon started and that
  is still there after a second is stopped. The daemon's log says which of the two it was:
  `the output stopped: <status>` or `the output did not leave within a second and was stopped`. Then the daemon writes what was saved to
  the library, for 3 s at most (UI-14), and ends with exit code 0.

# The daemon itself

## What is saved (ENG-08)
After every change the open service, the live state and the copy the screens are drawn from go to `live.json`, written to
`live.json.tmp` first and then renamed. `--data <folder>` says where; without it that is CMVERSE's own folder for this user:
`~/Library/Application Support/CMVERSE` on a Mac, `%APPDATA%\CMVERSE` on Windows. A daemon that is only tried, or run by a test, gets a folder of its own, or it
goes on where the last one was. A file that is damaged is kept as `live.json.damaged` and said in `messages`.

## Routes (OUT-01)
`routes.json` in the data folder, `{"outputs": […]}` as in *Scenes*, says which screen goes to which output of this computer. It is read at
the start; no file means no routes. A file that cannot be read or is damaged is one line in `messages` and the daemon runs without routes.
The command `routes` writes it, as `live.json` is written: to `routes.json.tmp` first, then renamed, on a thread of its own, within a second
(OUT-13). A write that fails leaves the file before it whole, and is one line in `messages` until a write works; it is tried again every second.

## The library (ENG-09)
`library.sqlite` in the data folder (SQLite) holds the library: tables `songs`, `services`, `layouts` and `looks`, each `(id, body)`
with the thing whole as JSON (as in `--file`), `gone` the ids removed, never used again (SNG-01), and `meta` with `open`, the id of
the open service. It is read at the start. An edit of the service (`add`, `move`, `remove`) and the commands `layout` and
`remove_layout` go to it in one transaction each, from a thread of its own, within a second; a write that fails is tried again as
`live.json` is and is one line in `messages` until a write works. A library that cannot be opened for another reason than damage
is one line, and the daemon runs from `--file` without keeping changes.
- **The open service** is the one `live.json` saved (ENG-08); without it the library's `open`, else the file's.
- **`--file`** only fills an empty library. Then CMVERSE's own layouts and looks are added where the library lacks the id and
  it is not gone (LAY-09).
- **`layouts.json`**, from before the library, is taken in once: its layouts over the library's, its removed ids gone; then it
  is kept as `layouts.json.taken`. One that cannot be used is kept as `layouts.json.damaged`, with a line naming “layouts.json”.
- **A copy a day** goes to `Backups`, `library YYYY-MM-DD.sqlite` (UTC), made whole with `VACUUM INTO` on a thread and connection of
  their own (FIX-62), at the start and when the date changes; 30 are kept, other files there are left alone. `Backups` is `~/Documents/CMVERSE/Backups` (on Windows in the
  user's *Documents*), or `<data>/Backups` with `--data`. A copy that cannot be made is one line until one can.
- **A damaged library** (SQLite says it is damaged or no database, or its check fails) is kept as
  `library damaged YYYY-MM-DD HHMM.sqlite` in the data folder; the newest good copy is opened, a damaged copy passed for an
  older one, and one line names both. Without a good copy the library starts again, filled by `--file`.

## Edits as files (LIB-03, LIB-04)
Each saved edit of a song, service, layout or look (also the start's, and a first one for every thing that has none yet) is a new
file that is never written again: `<time>-<random>.json`, `{"v": 1, "kind": "song"|"service"|"layout"|"look", "id": …, "after":
<the name of the edit it builds on, or null>, "time": <ms since 1970>, "by": <the system's user>, "computer": <its name>, "body":
<the thing whole, as in the library>}`; an edit that removes a thing has `"gone": true` and no `body`. The library keeps the names
of its edits (`edits`) and the edit each thing is at (`heads`).
- **The folder** is `Library/Edits` in the data folder until one is chosen (LIB-01). The start makes `Library` when it is missing;
  nothing else does.
- **Written before its transaction:** the file goes into `Outbox` in the data folder, synced, and only then is the edit committed.
  While a transaction keeps failing no new file is written for the same edit; one never committed is removed once a later one is.
- **To the folder** on a thread of its own: committed edits are copied whole into the folder (a temporary file, renamed) and
  removed from `Outbox`. While that fails they wait; after a second one line in `messages` names the folder, until it works again.
- **At the start** the edits the library lacks are taken in, from `Outbox` and from the folder (read on a thread, waited for at
  most 500 ms; a late folder is read again at the next start). One is used when the thing has none, builds on the one there, or is
  newer; two edits of one thing are joined in VSA-04k. A file that is no edit, or half one, is passed by.

## The test file
`--file <path>` fills an empty library with songs, layouts, looks and a service from one file: `{"library": …, "service": …}`, as in
`cmverse-daemon/tests/service.json`. A look gives each screen a layout id, or `{"layout": …, "kinds": {"slides": …}, "layers": ["slide", …]}`:
a layout per kind of item (`song`, `slides`, `media`, `countdown`, `blank`), `layout` for the rest, and the layers that screen shows
(`background`, `slide`, `overlay`, `message`; all when left out) (LAY-05).
A look may name `second_language`, the language it shows as the second (empty: the first a part has). A slide box in a layout has
`languages` (`first`, `second`, `line_by_line`, `under_each_other`; `first` when left out) and `second`, the type of the second language (the box's `style` when left out) (LAY-04).
A part has `translations`: language name to its text in that language (SNG-02). A song may have `kept`: language name to a list of
`[label, text]`, the translations under a label that has no part; left out when there are none (SNG-02).
A song needs `id` and `title`; it may have `other_titles`, `authors` (lists), `copyright`, `ccli`, `language`, `key`, `tempo` (beats per
minute), `tags` (a list), `notes`, `layout` (its default layout's id), `parts` and `arrangements`; what is empty is left out (SNG-01).
A layout box's `content` is `slide`, `title`, `{"text": "…"}`, `{"shape": [r, g, b, a]}`, or for a stage (LAY-06) `next_slide` (what Go
brings, also the first slide of the next item; empty at the end of the service), `next_title` (the next slide's item's title, empty while
that is the live item), `part` (the live part's label), `arrangement` (the live song's labels in Go order, the place marked) or `note`.
A layout may have `zones` (`name`, `x`, `y`, `w`, `h` in canvas units, names unique; left out when none) and a layout box a `zone` (a zone's name; its `x`, `y` are then counted from that zone's top left corner, from the canvas's without one) (LAY-07).
An item may have a `note` for the stage (SVC-04); left out when empty.
Without `--file`, or with a file that cannot be used (`messages` then names it), an empty library has no songs.
Either way it gets the five layouts (`full-text`, `lower-third`, `title`, `two-languages`, `stage`) and the two looks (`service`, `two-languages`) it begins with, each only where the file has no layout or look with that id: the file's own wins (LAY-09).
A library that is not empty never reads the file. A
daemon that cannot have its port says so on stderr and stops with exit code 1.
