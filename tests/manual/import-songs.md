# Checklist: importing songs by hand (SNG-10, SNG-16 to 18, UI-14)

What the tests cannot: the panel that chooses files, reading a folder the system guards, how clear the list is, and that the screens stay.
On one display: `scripts/try.sh window`. The songs in `subprojects/engine/cmverse-import/tests/songs` are made up; use a copy of that folder.

## 1. Files and folders
- [ ] *Songs* (⌘2), *Import…*: the middle of the window changes; GO, the service and the screens stay where they are.
- [ ] *Choose files or a folder…*, choose the copied folder: a list with *New* and *Not read*, each with a number and a reason.
- [ ] The same with a folder on the Desktop, in Documents and in iCloud Drive: the system may ask once; the songs are read, or the row says why not.
- [ ] *Leave out* one new song: the button counts one less. *Import*: the number is said, *Done* goes to *Songs*, and the songs are found there.
- [ ] The same folder again: all are *The same*, and the button is off and says why.
- [ ] A folder with OpenSong files named as the song, one with a dot in its title (`1. Amazing Lamp`): each is in the list, none is passed by.
  One without a space after its dot (`St.Patrick`) is counted as passed by; chosen as a file it is read.
- [ ] An OpenSong song whose order leaves out a part: its row names that part.
- [ ] An OpenSong song whose order names only a part without words: every part is in the song, and nothing is named as left out.
- [ ] An OpenLyrics song with an empty `v1` beside `v1a` and `v1b`, order `v1 c1 v1`: after *Import* the order is `V1 C V1`.
- [ ] `Psalm 119.1`, `Psalm 119.2` and `Amen.`, OpenSong files without a `<title>`: they are listed by those whole names.
- [ ] An OpenSong song with the tag `[C]` and `C1` in its order: after *Import* the chorus is in the order, each time.
- [ ] An OpenLyrics song with a translation of `v1b` only, on a screen with two languages: the translation stands under its own words.

## 2. Changed against yours
- [ ] Change a word in one file and import again: one row under *Changed against yours*, *Keep yours* chosen; it names what differs.
- [ ] The same changed file twice in one folder: one is *Changed*, its copy is under *The same* and names the other.
- [ ] Click the row: both texts side by side, yours left, the lines that differ marked by more than a colour.
- [ ] *Keep both* and *Import*: two songs of that title; yours is as it was. The control above the group sets all changed ones at once.

## 3. Pasted text
- [ ] Paste a song with `[Verse 1]` and `[Chorus]`: one new song. Paste one without headings: a verse per block.
- [ ] A text file downloaded from SongSelect: title, authors, copyright and number in their fields, the parts named.
- [ ] Type in the field: space, `1`, `v` and Return type, and nothing goes live.

## 4. While live
- [ ] A slide is live; import: the room, the previews and the place stay. Go and Back work while the list is open and while it saves.
- [ ] Another page of the rail and back: the list is still there. *Cancel*: nothing was saved.
- [ ] *Lock screens* on: an import works all the same.

## 5. Interrupted
- [ ] Stop the engine while the list is there (`pkill -9 cmverse-daemon`): the line says so, and *Read again* gives the list.
- [ ] The disk full (a small disk image as data folder): the songs that are not saved are named and the list scrolls. *Done*, then *Quit*: it
  says why, and *Quit* or *Cancel* is chosen. *Import…* shows the sheet again.
- [ ] ⌘Q right after *Import* of many songs: it says that it is saving, then quits. After a new start with `CMVERSE_KEEP=1` the songs are there.

## 6. Large
- [ ] A folder of a thousand files: progress is seen, *Cancel* works at once, and the list scrolls without a hitch.
