# Checklist: the own copy by hand (ENG-09, SNG-01)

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

## 4. Done
    scripts/try.sh stop
