# How it looks

## The venue
A conference in a school hall, Friday afternoon, an hour before the doors open. The songs and the order are ready, the look is not.

## The job
The producer looks at the pictures and wants three changes:
1. On the stream the words must stand on a dark strip, so that they can be read over a bright picture of the stage, and they may not
   touch the edges.
2. In the room the words are too large for the long songs: about three quarters of the size they have now, and white must become a warm,
   light yellow.
3. In the room the text *Autumn Conference* stands small in the top left corner, with every song.
The announcements and the monitor for the band stay as they are. Show the producer the first verse of *Morning Over Water* on all screens
with the changes on.

## The time
45 minutes of work and at most 250 actions with the tools.

---
## Orchestrator only
**Tests:** finding where the look of a screen is made, changing text, adding a shape and a text, saving, seeing it live.
**Check:** `sqlite3 <folder>/data/library.sqlite "select id, body from layouts"` against the same query on a fresh run: only the layouts of songs in the
room and on the stream changed. A screenshot with *Morning Over Water* live: *Room* and *Stream* have the changes, *Stage* is as before. Does an
announcement in the room have the text too? When one layout serves both, that is a finding and not the operator's fault.
