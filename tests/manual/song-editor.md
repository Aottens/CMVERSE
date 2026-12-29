# Checklist: the song editor by hand (SNG-01, 02, 03, 05, 07, 15, LIV-09)

What the tests cannot: typing, dragging, the alerts, how quickly the slides follow, and that the screens stay as they are.
On one display: `scripts/try.sh window`. The try's songs are made up; *Morning Over Water* has a Dutch translation, *The Long
Way Home* has blank lines and a `/`.

## 1. The song
- [ ] *Songs* (⌘2), click *The Long Way Home*: the list goes to the left, the song opens with its fields, its text and its
      slides. The service, the screens and the GO block stay.
- [ ] Type a verse line by line: the slides follow every key, without a wait you can see.
- [ ] The slides have their pictures. Type fast: the slide that changes has its words at once, and its picture when the keys rest.
- [ ] A blank line breaks, `/` alone on a line breaks only when needed, `V4:` and `[Refrein]` start a part.
- [ ] Space, ← →, `v`, `1` and Return in the text type; nothing goes live and Go is not pressed.
- [ ] Empty the title: *Save* is off and says why. *Revert* brings everything back.

## 2. Arrangements
- [ ] Type a line with `V9` in it: it is named, and *Save* works. Leave a part out: it is named.
- [ ] Drag a part into the order, a part along it, and take one out. Empty the line: the order is that of the text.
- [ ] *Standard* empty and `[Chorus]` twice in the text: the order has two C. Click a part, drag one, take one out: both C stay.
- [ ] The same, with other words in the second `[Chorus]`: no note while the line is empty. Click a part: the line is there, and the note says
      that a later C is not sung and to label it `Chorus 2`. *Save* stays on. Give it that label and put `C2` in the line: no note.
- [ ] *New arrangement…*, a name, drag parts in; *Remove* takes it away, never *Standard*.

## 3. Languages
- [ ] The tab *Dutch* of *Morning Over Water*: the same labels, its lines under each slide.
- [ ] Add a language: it begins with the song's labels, and the keys are in the text. A label the song lacks is named.

- [ ] Rename a label with a translation under it, *Save*: its tab is amber and says that it is kept. Stop and start again
      (`CMVERSE_KEEP=1 scripts/try.sh window`): it is still there, on no slide. Give it the new label: it is under its slide.
- [ ] `[Chorus]` twice, only the second with a translation: take the second out of the song's text. The translation is named and on no
      slide, also after *Save*.
- [ ] `[Chorus]` twice, both with a translation: take the first out of the text. The second keeps its own; the first one's is named. The same
      after *Save*, after another song and back, and on the slides. Change its first word: it stays. ⌘V the first one back in front, before the
      song was left: both are right. After it was left, the first one's stays named until it is put in its place in the tab.

## 4. While live
- [ ] Make a slide of the song live, change that song and *Save*: the room, the previews and the place's words stay, and the
      service has the new text.
- [ ] Go: the next slide with the new text. An edit that changes the breaks before the live slide: the place moves along.
- [ ] Take the live slide out and *Save*: the line says it is gone and the room keeps it; Go goes on.

## 5. Leaving
- [ ] With a change: another song, ↓ in the search, another page: each asks. *Stay* keeps what was typed, *Leave* drops it.
- [ ] Search for something else with a change: the song stays open.

- [ ] With a change: ⌘Q, *Quit* in the menu and closing the window ask, with *Save*, *Don't Save* and *Cancel*, and say that the screens go
      dark while an output is on. Return and *Cancel* leave everything open, with what was typed.
- [ ] *Don't Save* quits; after a start on the same data (`CMVERSE_KEEP=1 scripts/try.sh window`) the change is not there. *Save* quits; it is there.
- [ ] After *Quit* no engine and no output runs, and `~/Library/Logs/CMVERSE/daemon.log` ends with how the output went: `the output stopped: …`, or that it was
      stopped after a second.
- [ ] No title: *Save* is off in the question, with the reason. A layout with a change while *Lock screens* is on: the same.

## 6. A new song
- [ ] Search for something that is not there, *New song*: that is the title, with the cursor behind it; nothing is live.
- [ ] Paste a whole text with labels: its parts and slides are there. The list does not have the song before *Save*, and has it after.
- [ ] Give it the title of a song that is there: the editor says so and *Save* stays on. No title: *Save* is off and says why.
- [ ] It is in no service. Add it with the `+`, take it live: its slides are on the screen.
- [ ] *New song* and away with nothing typed: no question. With something typed: it asks.

## 7. Done
- [ ] `scripts/try.sh stop`.
