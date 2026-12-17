# engine — Interface

The contract with the app (`cmverse-daemon`, VSA-01c). The one with the output comes with VSA-01f.

## The connection
- WebSocket on `ws://127.0.0.1:7330`, text messages in JSON. `--port <n>` takes another port, 0 a free one. The daemon
  prints `listening on 127.0.0.1:<port>` on stdout once it listens.
- It listens on this computer alone and refuses a request with `Origin`, which every browser sends (ENG-11).
- Several apps may be connected. One that leaves, breaks off or stops reading loses its own connection and nothing else
  changes (ENG-05). It connects again and has the state at once. So does one that sends more than 1 MiB in one message.
- `v` is 1. It goes up only when an older reader would misread a message: a key removed or renamed, or a changed meaning. A new
  key, message or command does not raise it, so skip what you do not know. *As CMDMX, IPC-41.*

## State, from the daemon
The whole state, first thing on every connection and then after every change, never in parts: the app keeps the last one and
draws that.

```json
{"v": 1, "type": "state",
 "service": {"id": "sunday", "name": "Sunday", "look": "service", "items": [
   {"id": "welcome", "kind": "slides", "title": "Welcome", "slides": [{"label": null, "text": "Good morning"}]},
   {"id": "song1", "kind": "song", "title": "Morning Over Water", "slides": [{"label": "V1", "text": "The morning …"}]}]},
 "live": {"item": "song1", "index": 0, "aside": null},
 "black": false,
 "next": {"item": "song1", "index": 1, "aside": null},
 "why": null,
 "screens": {"room": {"slide": {"width": 1920, "height": 1080, "boxes": [{"x": 160, "y": 140, "w": 1600, "h": 800, "text": "The morning …"}]}}},
 "messages": [{"text": "The screen stage has no layout: “notes” does not exist any more."}]}
```

- `service`: the open one, its items in order. `kind` is `song`, `slides` or `heading`. `slides` are in the order Go takes them.
  A song that the library does not have has an empty `title` and no slides; Go passes it by.
- `live`: the slide that is on, `null` before the first Go. `index` counts in the `slides` of its item. `aside` names a part that
  is shown although the arrangement leaves it out; `index` is then the place Go goes on from (LIV-02).
- `black`: `true` after a start that found a live slide (ENG-08): `live` says where the service was and every screen is black,
  until a live command works. Go then brings `next`; `live` itself comes back with the command `slide`, until *Restore* is there (VSA-06).
- `next`: what Go will bring. `null` when it brings nothing; `why` then says why, in words for the operator.
- `screens`: what each screen of the live look shows, by name; `null` when it cannot be drawn. `slide` is `null` when empty.
- `messages`: what is wrong now, one line each in words for the operator (ENG-12). A line is there once, however often the same thing
  fails, and goes when it is solved: that of a screen when it can be drawn again, that of a refused command when a command
  works (a later refusal takes its place), that of a file that could not be used when the daemon starts again, that of a failure to
  save when saving works again. An app that comes
  back finds what is still wrong. A line that is new in the list is new to the operator.

## Commands, from the app

| Command | What it does |
| --- | --- |
| `{"v": 1, "cmd": "go"}` | The next slide (LIV-01). A second one within 150 ms is ignored (LIV-05). |
| `{"v": 1, "cmd": "back"}` | The slide before (LIV-04). |
| `{"v": 1, "cmd": "slide", "item": "song1", "index": 2}` | Any slide of the service (LIV-02). |
| `{"v": 1, "cmd": "part", "part": "V2"}` | A part of the live song (LIV-02). |

A command that changes something is answered by the new state, to every app; one that changes nothing is not answered. One that is
refused changes no screen and gives a line in `messages`, so a refusal that is there already is not answered either. A
message that is no command of this contract is a fault of the app and not for the operator: its sender alone gets
`{"v": 1, "type": "error", "message": "…"}`, and the connection stays. Commands for editing come with the rows that need them (VSA-03, VSA-04).

## What is saved (ENG-08)
After every change the open service, the live state and the copy the screens are drawn from go to `live.json`, written to
`live.json.tmp` first and then renamed. `--data <folder>` says where; without it that is CMVERSE's own folder for this user:
`~/Library/Application Support/CMVERSE` on a Mac, `%APPDATA%\CMVERSE` on Windows. A daemon that is only tried, or run by a test, gets a folder of its own, or it
goes on where the last one was. A file that is damaged is kept as `live.json.damaged` and said in `messages`.

## Until the library is there (VSA-04)
`--file <path>` reads songs, layouts, looks and the service from one file: `{"library": …, "service": …}`, as in
`cmverse-daemon/tests/service.json`. Without it, or with a file that cannot be used (`messages` then names it), the library is empty.
What was saved goes before the service in the file; a file with another service, by its `id`, opens that one at its start. A daemon that cannot have its port says so on stderr and stops with exit
code 1.
