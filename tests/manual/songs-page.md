# Checklist: the *Songs* page and search by hand (SNG-04, UI-06)

What the tests cannot: typing in the field, the keys, how quickly the list follows, and that the screens stay as they are.
On one display: `scripts/try.sh window`. The try's songs are made up: *Morning Over Water* (A. Maker, 7000001), *Lanterns on
the Hill* (B. Writer, Zoë Ångström, 7000002) and *The River Knows the Way* (7000003).

## 1. The page
- [ ] ⌘2 (or *Songs* on the rail) puts the page in the middle: a field on top, with the cursor in it, and every song by title
      below. The service, the screens and the GO block stay.

## 2. Searching
- [ ] Type `lant`: the list follows each key, without waiting, and ends as *Lanterns on the Hill* alone.
- [ ] Type a line of text, such as `carried our lanterns`: the song with that line.
- [ ] Type `7000003`: *The River Knows the Way*. Type `angstrom` (without its marks): *Lanterns on the Hill*.
- [ ] Type `zzz`: the list is empty and says that no song has “zzz”.
- [ ] Empty the field: every song again.

## 3. The keys
- [ ] In the field, ↓ chooses the first song (a blue edge), ↓ again the next, ↑ back; at the ends the choice stays.
- [ ] Esc empties the field: every song again.
- [ ] Space and ← → in the field type and move the cursor; they are no Go or Back while the field has the keys.

## 4. The screens stay
- [ ] Make a slide live with GO (click outside the field first), go back to *Songs* and search: the room's screen and the
      previews do not change, and the GO block still says the same.

## 5. Done
- [ ] `scripts/try.sh stop`.

## 6. A large library (in VSA-04k's hand check of the whole block)
- [ ] With 10 000 made-up songs: ⌘2 gives the field the keys at once, and the list follows each key without a wait, also
      with the field empty (every song).
