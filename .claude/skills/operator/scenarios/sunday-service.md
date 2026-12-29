# Sunday service

## The venue
A church of about 300 people, a band of five and a speaker. Two screens beside the stage, a monitor for the band, a stream for who is at
home. It is five to ten; at ten you begin. Whoever prepared the service is ill, so you run it as it stands.

## The job
Run the whole service, from the first announcement to the blessing. The room must see the right words at the right moment, or nothing, and
never something that is not meant for it. This happens on the way, and you hear each thing only when it comes:
1. The announcements, one after another.
2. *Morning Over Water*, as it is in the list. After the last chorus the leader does not stop: verse 2 once more, and the chorus after it.
3. *Lanterns on the Hill*. During the second verse the leader turns round: after this song not *A Place at the Table* but *Harbour Lights*.
   *A Place at the Table* is not sung today at all. Finish *Lanterns on the Hill* and go on with *Harbour Lights*.
4. The sermon. At *What it costs* the speaker says "let me go back to who carries it", talks on, and then goes on to *Where it goes*.
5. *The Long Way Home*: after the second chorus the leader stops. On to the close.
6. The close as it is in the list. During the blessing the room sees no words.

## The time
45 minutes of work and at most 250 actions with the tools.

---
## Orchestrator only
**Tests:** running, a jump back to a part, a late change while live, the end. Harder with the background tools: adding needs the `+` or a
right-click menu.
**Check:** `live.log` in the run's folder has, in this order, every slide of *news*; *s1* to its end, then its V2 and C again; *s2* to its end,
then the item with *Harbour Lights* and never *s3*; *sermon* 3, then 2, then 4 (counted from 0); *s4* no further than the second chorus; *s5*,
*bye*, *blessing* last. It holds what was live at each second, so a slide that was on for less than a second can be missing.
`sqlite3 <folder>/data/library.sqlite "select body from services"`: *table* is gone from the items, *harbour* stands after *s2*, the rest is as in
`service.json`. A screenshot at the end: *Room* is empty.
