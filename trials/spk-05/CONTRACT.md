# The line between the window and the fake engine

`src/fake.rs` stands in for the daemon; `ui/` is the window. The window holds no presentation logic: it draws `state` and
sends commands. The global `window.__TAURI__` is on (no npm, no bundler).

## Calls: `window.__TAURI__.core.invoke(name, args)`
- `state` → the view below.
- `cmd` with `{cmd: {...}}` → nothing, or it rejects with one sentence for the operator. After a command that went well the
  event `state` goes to every window (`window.__TAURI__.event.listen("state", e => e.payload)`).
  - `{"cmd":"go"}`, `{"cmd":"back"}`, `{"cmd":"to_slide","item":id,"index":n}`, `{"cmd":"to_part","label":"V2"}`
  - `{"cmd":"clear","layer":"all|slide|background|overlay|message"}`: `all` while all four are cleared restores (F1 again)
  - `{"cmd":"restore"}`, `{"cmd":"cover","what":"black|logo"}` (the same one again takes it off)
  - `{"cmd":"add_song","song":id,"before":itemId|null}`, `{"cmd":"move_item","item":id,"before":itemId|null}` (null = at the end)
- `search` with `{q}` → `[{id,title,author,key}]`, all songs for an empty `q` (about 5000).
- `picture` with `{screen}` → an ArrayBuffer of RGBA pixels: `room` 640 × 200, `stream` and `stage` 640 × 360. Backgrounds only, a
  stand-in for the output's real pictures; the window draws the text over it.
- `open_screen` with `{screen}` → opens (or fronts) a window of its own on `index.html?screen=room`.
- `painted` with `{at}`: epoch milliseconds of a finished paint; only for measuring.

## The view
```json
{"revision": 3, "service": "Sunday 10:00",
 "items": [{"id": "i1", "kind": "SNG|SLD|VID|CNT|BLK|HEAD", "title": "", "key": "G|null", "detail": "", "signals": 5,
            "background": "plain|still|moving", "slides": [{"label": "V1|null", "text": ""}], "parts": ["V1", "C"]}],
 "live": {"item": "i1", "index": 0, "aside": "E|null", "title": "", "label": "V1|null", "text": ""},
 "next": {"item": "i1", "index": 1, "title": "", "label": "V2|null", "text": ""},
 "cleared": ["slide"], "cover": "black|logo|null", "can_restore": true, "background": "plain|still|moving|null"}
```
`live` and `next` can be null. `revision` goes up when `items` changes, not on live commands. `parts` are the labels the song has, each
once, also those its arrangement leaves out; empty for other kinds. `background` is the one on the screens now, null when cleared.

## Measuring (flags of the program)
`--log FILE` appends lines `painted <epoch ms>`; `--at "Title"` makes that item's first slide live at the start; `--keys N --every MS` presses
Space N times through the system's own event queue on the Mac (elsewhere the event `measure-key` asks the window to make one) and logs
`key <ms from press to paint>`.
