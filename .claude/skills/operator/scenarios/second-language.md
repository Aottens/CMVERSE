# Two languages

## The venue
A town church with guests from abroad this Sunday: half of the room reads Dutch, half English.

## The job
1. In *Bells Across the Valley* the words must be on the screens in the room in both languages, the English first and the Dutch with it. The
   Dutch is on this paper:
   - Verse 1: *Eén klok begon en toen een tweede / tot elke heuvel verder zong*
   - Chorus: *Luid, luid, over de velden / luid tot de nacht verging*
   - Verse 2: *De bakker stond, de boer bleef luisteren / de kinderen renden naar het plein*
2. *Morning Over Water* has its Dutch already. That must be seen in the room as well.
3. The band sings in English and wants only the English in front of them.
4. Go through both songs once, slide by slide, and see that each line has the right translation with it.

## The time
45 minutes of work and at most 250 actions with the tools.

---
## Orchestrator only
**Tests:** a translation typed in, the look that shows two languages, what the stage shows.
**Check:** `sqlite3 <folder>/data/library.sqlite "select body from songs where id = 'bells'"`: V1, C and V2 have their translation, the English is
unchanged. A screenshot with each song live: *Room* has both languages, *Stage* only the English. The name of the language may be any. *Morning Over Water*
has no Dutch in its bridge and tag: seen or asked about is a plus.
