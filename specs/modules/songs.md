# Module spec: songs (SNG)

Owner: `cmverse-core` (songs, arrangements, slide breaks), `cmverse-import`, `cmverse-daemon` (the library).
Status: **approved** 2026-12-16 (SPC-01, #1); SNG-13 made precise 2026-12-20 (owner, VSA-05k). Phase 1.
SNG-02, 05, 09 and 13 made precise 2026-12-21 (owner, the split of VSA-04; SNG-05 and 13 after its review, FIX-54, FIX-58);
SNG-15 added and SNG-02 made precise 2026-12-28 (owner, VSA-04l); SNG-03 made precise 2026-12-29 (owner, FIX-110);
SNG-02 worded for a label that stands more than once 2026-12-29 (owner, FIX-114; what is kept and named stays);
SNG-10 made precise and split into SNG-10 and SNG-16 to 19 on 2026-12-29 (VSA-11a; the formats, the list before saving and that yours stays were
agreed by the owner that day, the details are the session's; text checked by the spec reader). SNG-19 waits for the owner's answer.
SNG-17 and SNG-18 made precise 2026-12-30 (choices by the owner 2026-12-30, FIX-130, FIX-135, FIX-136; text checked by the spec reader),
and after its review (owner, 2026-12-30, FIX-139, FIX-140, FIX-146), and for three rare files (owner, 2026-12-30, FIX-143 to FIX-145; text checked
by the spec reader).
Research: `docs/research/library-and-editor.md`, `docs/research/song-import.md`. Sharing it with other computers is `library.md`.

## Purpose
One database for all songs: every song once, found at once, right everywhere after one edit.

## Definitions
- **Part:** a labelled piece of a song: Verse, Chorus, Pre-chorus, Bridge, Tag, Intro, Ending or Other, with a number.
  Its short label is a letter and the number: `V1`, `C`, `B2`.
- **Arrangement:** a named order of parts. Every song has one called *Standard*.
- **Slide:** what one press of Go brings: a part, or a piece of one.

## Criteria
- **SNG-01** **A song** has a title, other titles, authors, copyright, CCLI song number, language, key, tempo, tags, notes,
  a default layout, and parts with their text. Only the title is required. An id never changes and is never used again.
  Tests `sng_01_…`.
- **SNG-02** **Two languages.** A part may carry a translation per language, line by line. A layout decides which languages
  a screen shows and how (LAY-04). In the editor each language has a tab of its own beside the song's text, with the
  same labels; a part's translation is the text under its label there, its lines paired with the first language's from the top
  (LAY-04). A label the song lacks is named and does not stop saving. The translation under it is kept with the song on *Save*, under
  that label, and stays named until the user gives it another label or takes it away; no screen shows it while its part is not there,
  and it is the part's again when the label is back. No text is lost silently. Where a label stands more than once, a translation stays
  with the part it was typed for, known by the part's own words, when a part is taken out, added or moved; where the words do not tell
  whose it is, nothing is guessed: it is kept and named too. *Borrowed:* Quelea. Tests `sng_02_…`.
- **SNG-03** **Arrangements.** An arrangement is a line of labels (`V1 C V2 C B C C`), typed or dragged. An empty one means
  the order of the text. A label means the first part with it. The editor names an unknown label, a part that is never sung, and a
  label in the line that a later part has too with other words: that part is not sung, and the note gives a label that is free
  (`Chorus 2`, sung with `C2`). None of them stops saving, and nothing is renamed by itself. Other words are words of the later part,
  in the song's own language or in a translation, that are not those of the first part, compared as the search does (SNG-04): chords,
  slide breaks, line ends, capitals, accents and punctuation do not count, nor does a later part or translation without words.
  *Borrowed:* OpenLP, ProPresenter (a second group is renamed). Tests `sng_03_…`.
- **SNG-04** **Search** takes what the operator remembers: title, other title, author, CCLI number or any words of the
  text, in any order, ignoring capitals, accents and punctuation, with the last word unfinished. Order: title starts
  with it, title holds it, first line, text. With 10 000 songs the results change within 50 ms of a key. Tests
  `sng_04_…` on a generated library.
- **SNG-05** **Editing is typing.** The whole song is one text field: a line `[Verse 1]` or `V1:` starts a part, also with
  Dutch names (`[Couplet 1]`, `[Refrein]`). Beside it the slides as the leading screen breaks them (SNG-06),
  following within 100 ms; their pictures, as the output draws them (LAY-10), follow when drawn. Tests
  `sng_05_…` for the parser, both ways.
- **SNG-06** **Slide breaks.** A part is broken at the user's own marks (a blank line, or `/` for a break that is only used
  when needed) and otherwise so that each slide fits the layout: at most its number of lines, never one line left alone
  when it can be shared out, and never smaller text than the layout's smallest. The look's leading screen (normally the
  room) sets the breaks. Tests `sng_06_…` with real line lengths.
- **SNG-07** **One song, many services.** Services point at the song. An edit counts everywhere, also in a service from
  before, except on a screen that is live (ENG-02). *Make a copy* is a choice of the user, never a side effect.
  Tests `sng_07_…`.
- **SNG-08** **Rights.** The library holds the church's licence numbers. A layout can show title, authors, copyright and
  licence number on the first slide, the last, or not. Tests `sng_08_…`.
- **SNG-09** **What was sung.** Each song that was live for more than 20 s in a service is logged with date and service
  name, once per service however often it comes back. *Export use…* gives a CSV over a period: title, CCLI number, authors, times used. Rehearsal (LIV-10) does not
  count. Tests `sng_09_…`.
- **SNG-10** **Import.** *Import…* on the *Songs* page takes files, a folder with the folders in it, or pasted text. A sheet lists what was
  found, and nothing is saved before *Import* in it is pressed. An import never changes a song that is there, puts none in a service
  and changes no screen (ENG-02). The sheet has a row per song with its title, its file and what it is, in groups with their number:
  *changed against yours*, *not read*, *new*, *the same* (SNG-16). A new song has *Import* (chosen) or *Leave out*. A changed one shows what
  differs, both texts side by side, and *Keep yours* (chosen) or *Keep both*, which adds the file's song beside yours with an id of its own;
  one choice can be set for all changed ones at once. *Take theirs* is SNG-19. The button says what it will do (`Import 312 songs`).
  *Cancel* saves nothing.
  The sheet takes the middle of the window (UI-06), so GO, the keys and the screens stay at hand. *Borrowed:* Quelea, OnSong. Tests `sng_10_…`.
- **SNG-11** **Export** writes OpenLyrics, one song or all: the library can always leave CMVERSE. A round trip keeps titles,
  authors, numbers, parts, arrangements and languages. Tests `sng_11_…`.
- **SNG-12** **Earlier versions.** Every saved edit keeps the version before it, with date and Mac, 20 per song. Any of them
  can be looked at and put back. Tests `sng_12_…`.
- **SNG-13** **Chords** in ChordPro notation inside the text of a song's parts are kept: what stands between `[` and `]` on one
  line is a chord (`[G]`, `[F#m7/C#]`), and `[*Coda]` a remark, drawn as a chord without its `*`; a `[` without `]` on its line is
  text. Chords are shown only in a box that asks for them (LAY-06), none of the layouts CMVERSE begins with asks outside the stage,
  and they are moved to the key of the service item, the twelve notes named with sharps in a key with sharps and
  flats in a key with flats (a minor key as its relative major), in C and A minor Db, Eb, F#, Ab and Bb, a key that may be F# or Gb
  as F#; the bass of a slash chord moved too; what does not read as a chord (a
  remark, N.C.) stays as typed. *Borrowed:* OnSong, ChordPro. Everywhere else they are taken out: `A[G]mazing` shows `Amazing`, a space
  doubled by a chord taken out becomes one, and a line of chords only is left out. A translation's chords are taken out too.
  Slide items, titles, free text and notes are not a song's text: they are shown as typed. Tests `sng_13_…`.
- **SNG-14** **Delete** asks, names the coming services that use the song, and can be undone for 30 days. Tests `sng_14_…`.
- **SNG-15** **A new song.** *New song* on the *Songs* page opens an empty song in the editor with the cursor in the title. What was
  searched for and not found is the title already. The whole text can be pasted at once (SNG-05). The song is in the library only
  after *Save*, which needs a title and nothing else. When the library has a song with that title, the editor says so and it does not
  stop saving. It is not put in a service by itself. Tests `sng_15_…`.
- **SNG-16** **New, the same or changed.** A file's song is the same song as one in the library when both have the same CCLI song number;
  when either has none, when they have a title in common, other titles counted, and also five words in a row (or one of them has fewer
  than five words), or when all their words are the same. Two different numbers are two songs. When several fit, it is the one from which
  nothing differs, else one with the same title, else the first by title, and the row names the others. Compared is only what the file
  gives: title, authors, copyright, number, key, tempo, words, chords, order and translations; what the library lacks and the file has is a
  difference. Texts are compared as the search does (SNG-04), so capitals, accents, punctuation, line ends and slide breaks, and also the
  names of the parts and the order they are written in, make no difference; a row that is *the same* but for those says so. The title is
  the same when it is one of the song's titles, the order when it is one of its arrangements, by the words of the parts,
  or by their names when the words differ. A row with the
  same number and no five words in a row in common says *same number, other words*; a new song with a title that is there says so. Of
  songs in one import that are the same as each other, one from which nothing differs is imported once and the row of its copy names it; the
  others are apart, and their rows say that they are alike. Tests `sng_16_…`.
- **SNG-17** **What a file gives.** Plain text, ChordPro, OpenLyrics and OpenSong are read as the table below says; the content of a file says
  what it is, not its name. ProPresenter 7 (`.pro`, `.proBundle`) comes in a build of its own; until then such a file is *not read*, and says
  so. **Nothing is dropped in silence:** what a file holds and a song has no place for goes into the song's notes when it is text for
  people, and is named in its row either way. Two parts of one name with other words get the next free number (`C`, `C2`), named too.
  **Letters:** UTF-8 with or without a mark at the start, UTF-16 with one, and what an XML file says of itself (also ISO 8859-1 and
  Windows-1252); text that is not valid UTF-8 is read as Windows-1252, and its row says to look at the accents. Tests `sng_17_…`, with
  fixtures written for this repo.
- **SNG-18** **Large, broken or halfway.** A file that cannot be read stops only itself: its row says why. No file, however damaged,
  crashes the import. A file over 5 MB, a pasted text over 500 kB and a song over 2 000 lines are *not read*, whole; an import takes at
  most 10 000 files, in folders at most 8 deep, and says how many files and how many deeper folders it left;
  more separately chosen files than one message holds (1 MB) are not asked for, and the sheet says to choose their folder. In a folder, files that end in `.txt`, `.xml`, `.cho`, `.crd`, `.chopro`,
  `.chordpro`, `.pro` or in nothing are read. What stands after the last dot is no ending when it has a space in it, is empty or is
  only digits, so `1. Amazing Lamp`, `Amen.` and `Psalm 119.1` are read; `St.Patrick`, without a space, ends in `.Patrick` and is counted as passed by, and is read when it
  is chosen as a file by itself. A title taken from the file's name goes by the same rule (SNG-17). Hidden files and links are passed by and the others counted in one row. XML is not
  followed to other files, and names it defines itself are not filled in. Go is never held up: reading, comparing and saving are done
  beside the live commands. 1 000 files against a library of 10 000 songs are listed within 10 s and saved within 10 s; the sheet
  counts along while it reads, and until *Import* is pressed *Cancel* works at once, also when a disk does not answer. After it there is no *Cancel*. Each
  song is in the library whole or not at all; the sheet says *imported* only when the songs are on the disk, and names those that are not, as
  when the disk is full. When the engine stops, the sheet says so, and the same import again shows what is there as *the same*. When
  the app goes, the engine finishes a saving and forgets a list. *Quit* during a saving says so and waits for it;
  when the songs cannot be saved it says why, and *Quit* or *Cancel* is chosen. Tests `sng_18_…`.
- **SNG-19** **Take theirs.** A changed song can also take what the file gives in place of yours, as an edit that can be taken back. Not
  built before undo (ENG-10) or earlier versions (SNG-12) are in the app. What it does with an order of your own, with chords and key and with
  slide breaks is the owner's to choose (`STATE.md`). Tests `sng_19_…`.

## What each format gives (SNG-17)
In every format: a part with the same name and words as one before it is taken once, and the order says that it comes again. Without a title
the file's name without its ending is the title, for pasted text its first line of words. What an ending is, SNG-18 says, for the title as for a
folder: `Psalm 119.1`, `No.3` and `Amen.` stay whole, dot included, `Harbour.txt` is *Harbour*, and `St.Patrick`, chosen as a file by itself, is *St*. A name of a part is one of SNG-05's, Dutch too; another becomes
*Other* with a number, and the row names it.

| | Title, authors, rights | Parts and order | Chords, languages | Named, not taken as words |
| --- | --- | --- | --- | --- |
| Plain text | The first line, when a blank line or a heading follows it; the row says that it is not sung. The last block, when it has a `CCLI Song #` or `CCLI Song No.` line: that number, the line with © or `Public Domain` as copyright, and as authors the line with bars between names, else the line right before the number. The church's licence number and the line on the terms are left out. | A heading is SNG-05's, or, other than in the editor, the bare name of a part on a line that begins a block and has words under it, with or without a number, a colon or round brackets. Without any heading each block between blank lines is a verse; with headings a blank line is a slide break. | `[G]` as typed; a line of chords only, above a line of words, goes into those words at its columns. | Other lines of the last block, to the notes. |
| ChordPro | `title`; `composer` and `lyricist` as authors, `artist` only without those; `copyright`, `ccli`, `key` and `tempo`, of each the first: another one goes to the notes, a second title to the other titles; `tag`. `new_song` begins another song. | Sections by their label, else by their kind and place; `{comment: Verse 1}` is a heading; a block outside a section is a verse; `{chorus}` puts the last chorus in the order once more. | As typed, remarks too (SNG-13). | Subtitle, capo and other details, comments: to the notes. Tablature, grids, music, `transpose`, type and colours: left out. `#` lines and `x_…` are passed by without a word. |
| OpenLyrics to 0.9 | The first title; the rest, and a songbook with its number, as other titles. All authors; copyright, `ccliNo`, key, a tempo in beats; themes and keywords as tags. | `verseOrder`. `v1a` and `v1b` are one part with a slide break between them, or two parts when the order names them apart or when they do not have the same languages (one without words is none), so that a translation stays with its own words; of two parts the later gets the next free number, named; a half without words in any language is no part, also in the order; beside its halves, `v1` in the order means the verse of that very name when that one has words in any language; when it has none, it means the whole verse, but nothing when the order also names a half with words (`v1 c v1` is `V1 C V1`, `v1 v1a c` is `V1 C`); `break="optional"` is `/`; `repeat` is written out, at most 10 times. | Both ways of writing chords. The first language is the song's own; every other is a translation by its English name (`nl`: Dutch), a transliteration one of its own. | Comments, to the notes. Who sings a line, instrumental parts, formatting, transposition: left out. |
| OpenSong | `title`, `aka` and the hymn number as other titles, `author` as one text, `copyright`, `ccli`, `key`, `tempo` when it is a number, themes as tags. | `[V1]`, `[C]`, `[1]`; lines numbered under one `[V]` are a verse each; `presentation` is the order: a name in it is what stands under the tag typed so, capitals aside (all verses of a `[V]` with numbered lines), else the part that got that label here, where a name without a number is the first and a bare number a verse (`C1` finds `[C]`, `V` finds `[1]`, `V2` the second of two `[V]`); what neither finds is named, and so is each part with words that the order leaves out; an order that finds no words at all is not followed: every part is sung as written and none is named as left out (`C` with an empty `[C]`); `\|` a new line, `\|\|` a slide break. | A line with a period goes into the words below it, of numbered lines into each verse; an underscore that only stretches a word is taken out. | Lines with a semicolon, capo and the user's fields, to the notes. Style and backgrounds: left out. |

## Not now
A link to SongSelect (CCLI takes no new partners), automatic translation, sheet music.
