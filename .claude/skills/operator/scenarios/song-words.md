# The words of the songs

## The venue
The same church, on Thursday evening. The service of Sunday is ready, and the worship leader has sent you a message.

## The job
The message says:

> Hi! Four things for Sunday, could you do them tonight?
> 1. Somebody complained about a mistake in one of our songs. I don't remember which one, something with soup in it. It says "no one here is
>    send away" and that must be "sent away".
> 2. *Harbour Lights* lacks its last verse. After the second chorus comes:
>    *And when the fog has hid the houses / and every rope is wet and cold / we count the seconds with the lantern / until the harbour takes its hold.*
>    After that the chorus once more.
> 3. In *Bells Across the Valley* we sing the first verse again at the very end, after the last chorus.
> 4. We have a new song, please put it in: *Little Boat*, by I. Madeup, in D. A verse, a chorus, and then both once more.
>    Verse: *Little boat upon the evening / carry what I cannot hold.*
>    Chorus: *Over the water, over the water / home before the night is cold.*

All of it has to be right on Sunday, also in the service that is ready. The new song need not be in that service. When you are done, make
sure of it: look at what the room will see.

## The time
45 minutes of work and at most 250 actions with the tools.

---
## Orchestrator only
**Tests:** finding a song by a word in it, a small correction, a part more, the order, a new song, and trusting that it is saved.
**Check:** `sqlite3 <folder>/data/library.sqlite "select body from songs"`: *table* V2 says "sent away" and nothing else in it changed; *harbour* has a
third verse of those four lines and the order V1 C V2 C V3 C; *bells* has the order V1 C V2 C C V1; *Little Boat* is there once, with its author,
its key, V1 and C, and is sung V1 C V1 C. The other songs are as in `service.json`. The service is unchanged, and on a screenshot *Bells
Across the Valley* has 6 slides.
