# Checklist: the song editor by hand (SNG-01, 02, 03, 05, 07, LIV-09)

What the tests cannot: typing, dragging, the alerts, how quickly the slides follow, and that the screens stay as they are.
On one display: `scripts/try.sh window`. The try's songs are made up; *Morning Over Water* has a Dutch translation, *The Long
Way Home* has blank lines and a `/`.

## 1. The song
- [ ] *Songs* (⌘2), click *The Long Way Home*: the list goes to the left, the song opens with its fields, its text and its
      slides. The service, the screens and the GO block stay.
- [ ] Type a verse line by line: the slides follow every key, without a wait you can see.
- [ ] A blank line breaks, `/` alone on a line breaks only when needed, `V4:` and `[Refrein]` start a part.
- [ ] Space, ← →, `v`, `1` and Return in the text type; nothing goes live and Go is not pressed.
- [ ] Empty the title: *Save* is off and says why. *Revert* brings everything back.

## 2. Arrangements
- [ ] Type a line with `V9` in it: it is named, and *Save* works. Leave a part out: it is named.
- [ ] Drag a part into the order, a part along it, and take one out. Empty the line: the order is that of the text.
- [ ] *New arrangement…*, a name, drag parts in; *Remove* takes it away, never *Standard*.

## 3. Languages
- [ ] The tab *Dutch* of *Morning Over Water*: the same labels, its lines under each slide.
- [ ] Add a language: it begins with the song's labels, and the keys are in the text. A label the song lacks is named.

## 4. While live
- [ ] Make a slide of the song live, change that song and *Save*: the room, the previews and the place's words stay, and the
      service has the new text.
- [ ] Go: the next slide with the new text. An edit that changes the breaks before the live slide: the place moves along.
- [ ] Take the live slide out and *Save*: the line says it is gone and the room keeps it; Go goes on.

## 5. Leaving
- [ ] With a change: another song, ↓ in the search, another page: each asks. *Stay* keeps what was typed, *Leave* drops it.
- [ ] Search for something else with a change: the song stays open.

## 6. Done
- [ ] `scripts/try.sh stop`.
