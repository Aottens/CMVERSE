# ADR-002 — The shared library is a folder of edits, with a database on each computer

Status: **proposed** 2026-12-16; approved with the first specs.

## Context
The owner wants one song database that volunteers reach from home, in OneDrive or Google Drive. Those programs copy whole
files; when two computers change the same one they keep two. Media stay at the venue.

## Decision
Every saved edit is a new file that never changes after, in a folder the sync program keeps the same. Each computer builds
its own SQLite database from it and works from that (`specs/modules/library.md`).

## Alternatives considered
- **The database file in the cloud folder.** Least work. Not chosen: two computers overwrite each other, and a copy made
  during a write is damaged.
- **One file per song, overwritten.** Easy to read for a person. Not chosen: two edits of one song give a second file
  with a computer's name in it, and somebody has to notice.
- **The Mac at the venue as a server** (the first proposal, LNK-08). Not chosen: it has to be on and reachable from every
  home.
- **The services' own APIs, or a server of ours.** Faster, with rights per person. Not chosen: an account, a bill and a
  login, and it stops when we stop.

## Consequences
- Works with any sync program, also one that comes later, and gives earlier versions without extra work.
- Many small files; a person cannot read the folder as a songbook. *Export* (SNG-11) is for that.
- Whoever can write in the folder can change everything.

## Reversal trigger
SPK-04 shows that OneDrive or Drive takes minutes for a small file, or chokes on their number.
