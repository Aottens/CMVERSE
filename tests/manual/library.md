# Checklist: the own copy and its edits by hand (ENG-09, SNG-01, LIB-03, LIB-04)

The tests start the engine on a library and damage it, but not through the app the operator sees. This run does, on this Mac
alone: no second display is needed. About 10 minutes. Claude may run it in a session of its own.

**You need:** this Mac and Terminal. The try keeps its data in `${TMPDIR}cmverse-try` (`$TMPDIR` ends in `/`); its copies go to
`Backups` in there, never to your own `~/Documents/CMVERSE/Backups`.

**To stop** at any time: `scripts/try.sh stop`.

## 1. A library is made
    scripts/try.sh window

- [ ] The app shows the made-up service and its songs, and no line in the messages.
- [ ] `ls "${TMPDIR}cmverse-try" "${TMPDIR}cmverse-try/Backups"` shows `library.sqlite` and a copy named `library <today>.sqlite`
  (the date in UTC).

## 2. What is edited is there after a restart
- [ ] Add a heading to the service (it lands where the app puts it) and, on the *Layouts* page (⌘4), move a box of *Full text*
  and *Save*.
- [ ] `scripts/try.sh stop`, then `CMVERSE_KEEP=1 scripts/try.sh window`: the songs, the service with the heading and the moved
  box are there; no line in the messages.

## 3. A damaged library
- [ ] `scripts/try.sh stop`, then `echo damaged > "${TMPDIR}cmverse-try/library.sqlite"`, then `CMVERSE_KEEP=1 scripts/try.sh window`.
- [ ] One line in the app says the library was damaged, names the file it is kept as (`library damaged <date> <time>.sqlite`)
  and the date of the copy opened. The songs are there; the service is where it was (`live.json`); the moved box is as in the
  copy of the day, made before the move.
- [ ] That file is in the data folder and holds the word `damaged`.
- [ ] `scripts/try.sh stop`, `CMVERSE_KEEP=1 scripts/try.sh window`: the line is gone and the songs are there.

## 4. Edits as files (LIB-03, LIB-04)
Until a folder is chosen (LIB-01) the folder is `Library/Edits` in the data folder; an edit that cannot go there yet waits in
`Outbox`. The files name who made them and on which computer: do not copy their contents into a run that is committed.
- [ ] `scripts/try.sh stop`, then `scripts/try.sh window` (a new library): `ls "${TMPDIR}cmverse-try/Library/Edits"` shows a file
  per song, layout, look and the service, named `<time>-<random>.json`.
- [ ] On the *Layouts* page move a box of *Full text* and *Save*: one new file appears, with `"kind": "layout"`, the whole layout,
  `after` naming the edit before it, and the earlier files unchanged.
- [ ] `scripts/try.sh stop`. Copy the newest file of a song to a new name that sorts last (a time one higher), change its `title`
  and its `time` (one higher), and set its `after` to the name of the file it was copied from. `CMVERSE_KEEP=1 scripts/try.sh
  window`: the song has the new title.
- [ ] While the try runs: rename `Library` to `Library away`. *Save* a layout and press GO: the app answers at once, GO
  works, and after a second one line says the library folder cannot be reached. The edit is in `Outbox` and in the library.
- [ ] Rename it back: within a few seconds the edits are in `Library/Edits`, `Outbox` is empty and the line is gone.

## 5. Done
    scripts/try.sh stop
