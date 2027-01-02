# Checklist: adding songs with a large library by hand (SVC-02, 13, 15, 16, 17; LIV-03, SNG-04)

What the tests cannot: real keys, dragging, a menu, how quickly it follows, and whether an operator finds it without being told.
Run it with the made-up service of `scripts/try.sh window`, then with 1000 and 10 000 made-up songs in a data folder of its own.
Write the run to `runs/<date>-<build>.md`, each step ticked with what was seen.

## 1. Typing (SVC-02, SVC-16)
- [ ] Step 1/16. GO until a verse is on. ⌘F, type part of a title, Enter: the song stands at the end of the service and the service shows it.
      The field is empty and the list is still there. The screens did not change.
- [ ] Step 2/16. Type words from the middle of a text, ↓ ↓, Enter: the second one is added, below the one before.
- [ ] Step 3/16. Click a song in the list, then double-click one: each is added once.
- [ ] Step 4/16. With the list open press space, the arrows, `.` and a letter: nothing happens on a screen. Page Down brings the next slide.
- [ ] Step 5/16. ⇧⌘Return with the list open does nothing, on ⌘2 too.
- [ ] Step 6/16. Esc empties the field, Esc again closes the list, and space is Go again.
- [ ] Step 7/16. Open it and click a slide: the list closes and that slide is on.

## 2. Where it lands (SVC-02, SVC-13)
- [ ] Step 8/16. Click an item in the middle, ⌘F: the field says below which one. Add two: they stand below it in that order. The × sets it to the end.
- [ ] Step 9/16. The + above the service: the same list there, with *Heading…* and *Blank*. Add one of each and a song: in that order.
- [ ] Step 10/16. Right-click an item, *Add below*: the list opens beside it and says so. Add two: each is seen to come, and the list does not move. No menu lists the library.

## 3. The *Songs* page (SVC-15, SVC-17, LIV-03)
- [ ] Step 11/16. ⌘2, choose a song, ⌘Return: it is in the service and nothing is on a screen. Hold ⌘Return: once. *Add to service* does the same.
      With nothing chosen, type some words and press ⌘Return: the first one found is added.
- [ ] Step 12/16. ⇧⌘Return: the song is on, and not in the service.
- [ ] Step 13/16. Drag a song into the service, above, between and below items: a line shows the place and it lands there. Drop it on the
      search or a slide: nothing happens.
- [ ] Step 14/16. Drag an item of the service to another place, also below the last one: the same line shows where, and none at its own place.

## 4. A large library (SNG-04, FIX-152)
- [ ] Step 15/16. 1000 songs: ⌘2 opens at once, typing keeps up, the list of ⌘F scrolls to its end, GO answers as before.
- [ ] Step 16/16. 10 000 songs: the same, with the measured times.
