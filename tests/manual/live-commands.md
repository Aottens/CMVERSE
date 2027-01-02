# Checklist: *Black*, the clears, *Restore*, *Update live* and a song off the list by hand (LIV-03, 06, 07, 08, 09)

What the tests cannot: the real keys, how quickly and clearly it answers, and whether an operator sees at a glance what is on.
On one display: `scripts/try.sh window`. The small window shows the leading screen, *room*; the stage is in the app's own preview.
F1 and F2 may need `fn` on this keyboard. The songs are made up: *Morning Over Water*, *Lanterns on the Hill*, *The River Knows the Way*.
In step 1 the service is opened and GO brings the first slides; keep the app's window in front, so that the keys go to it.

## 1. *Black* with the stage still on (LIV-08)
- [ ] GO until a verse of the first song is on. Press `.`: the small window is black at once. The previews of *room* and *stream* are black
      and say *Black* in red; *stage* shows its slide and says nothing. The key *Black* in the bottom bar is red.
- [ ] GO: the small window stays black, the stage and the GO block go on. The place in the service moves.
- [ ] `.` again: the small window has the slide that is on now, not the one from before.
- [ ] *Black* with the mouse, and off with *Restore*. Press `.` twice as fast as you can: it stays black.
- [ ] Hold `.` for two seconds: it changes once.

## 2. The clears (LIV-06)
- [ ] F2: the small window is empty. The live cell and the GO block say *Cleared* in red. The stage keeps its next slide.
- [ ] GO: the next slide, as if nothing had happened; *Cleared* is gone.
- [ ] F1, wait a second, F1 again: gone and back. F1 twice quickly: it stays away.
- [ ] *Background*, *Overlay*, *Message* and *Logo* are dim, and say why when the pointer rests on them.
- [ ] ⌘2, type in the search field, press F2 there: the slide goes and nothing is typed. Type `.`: a full stop, no *Black*.

## 3. *Restore* (LIV-07)
- [ ] F2, then `.`, then *Restore* twice: first the previews are uncovered and still cleared, then the slide is back. *Restore* is dim after it.
- [ ] A start: with a slide on, `scripts/try.sh stop`, then `CMVERSE_KEEP=1 scripts/try.sh window`: every screen is black and the app says so.
      *Restore*: the same slide is on again.
- [ ] A crash with *Black* on: `.`, then `pkill -9 -f "$PWD/subprojects/app/.build/CMVERSE.app/Contents/MacOS/cmverse-daemon"`: within 3 s the app is
      connected again, the small window was black the whole time, never the desktop or a slide, and *Black* is still red.

## 4. *Update live* (LIV-09)
- [ ] With a verse of the first song on: ⌘2, open that song, change a word of that verse, *Save*. The small window keeps the old word;
      *Update live* shows in amber above the keys, also on ⌘1.
- [ ] Click it: the new word is there at once, on the same slide, and the button is gone.
- [ ] The same while the slide is cleared (F2): *Update live* brings nothing back; *Restore* brings the new word.
- [ ] Take that whole verse out and save: the button is dim and says why, GO brings the next slide.

## 5. A song off the list (LIV-03)
- [ ] With a slide of the first song on: ⌘2, type `river`, ↓, ⇧⌘Return: its first slide is on. The service list does not have it.
- [ ] ⌘1: the middle shows its slides and says in amber that it is not in the service; the list keeps its place.
- [ ] GO through it: after its last slide the first song goes on where it was.
- [ ] Again, and Back from its first slide: the slide of the service that was on.
- [ ] Again, and a click on a slide of the service: that slide.
- [ ] *Show now* is dim with no song chosen, and ⌘Return without ⇧ shows nothing: it adds (`adding-songs.md`).

## 6. Done
- [ ] Nowhere did the small window show the desktop or flash. `scripts/try.sh stop`.
