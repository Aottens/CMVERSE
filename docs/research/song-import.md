# Research: importing songs from open formats

Read 2026-12-29 by one research agent, for VSA-11a (SNG-10): web search and the pages linked, in our own words. No source code of other
programs was read. EasyWorship's forum, ProPresenter's support pages and Proclaim's help could not be opened, so what is said of them
rests on search excerpts and one older page. **(?)** marks what no page confirmed. Earlier research: `screens-and-formats.md` (which
formats exist), `library-and-editor.md` (the editor, CCLI), `presentation-apps.md`.

## ChordPro
- **The file** is text: words with chords in brackets before their letter, directives in braces, lines with `#` that are skipped. The
  extension is free; `.cho` is advised, and `.crd`, `.chopro`, `.chord` and `.pro` are common
  ([introduction](https://www.chordpro.org/chordpro/chordpro-introduction/)). ProPresenter 7 uses `.pro` too, so a name does not tell what a file is.
- **About the song:** title, subtitle, artist, composer, lyricist, copyright, album, year, key, time, tempo, capo, tag, and `meta` with any
  name; one that comes twice is two values ([directives](https://www.chordpro.org/chordpro/chordpro-directives/),
  [meta](https://www.chordpro.org/chordpro/directives-meta/)). The standard has no CCLI number; OnSong and SongBook Pro read `{ccli: …}`
  ([OnSong](https://onsongapp.com/docs/features/formats/chordpro), [SongBook Pro](https://songbook-pro.com/docs/manual/chordpro)).
- **Sections** run from `start_of_x` to `end_of_x`, short `soc`, `sov`, `sob`, with a label if one likes (`label="Verse 1"`, or just the words).
  Any name is allowed, and an unknown section counts as words of the song ([sections](https://www.chordpro.org/chordpro/directives-env/)).
  Tablature, grids, ABC, Lilypond and SVG are no words.
- **`{chorus}`** says that the chorus comes again: the last one before it. It may have a label; how that is matched is not said
  ([chorus](https://www.chordpro.org/chordpro/directives-env_chorus/)).
- **Headings as comments:** the standard has `{comment}` for instructions ([comment](https://www.chordpro.org/chordpro/directives-comment/)), but
  `{comment: Verse 1}` is widely used as a heading: SongBook Pro advises it, and OnSong can recognise it (search excerpt).
- **More:** `new_song` starts another song in the same file; a backslash at the end joins two lines; ASCII, ISO 8859-1, UTF-8, UTF-16 and
  UTF-32 are read ([cheat sheet](https://chordpro.org/beta/chordpro-cheat_sheet/)). `x_…` is an extension of a program, to be passed by without a
  warning. A key is that of the chords as written; a capo makes it sound higher ([key](https://www.chordpro.org/chordpro/directives-key/)).
- **Chords above the words** is an older kind of text file that ChordPro tries to detect and turns into its own
  ([chords over lyrics](https://chordpro.org/beta/chords-over-lyrics/)); by which rule: (?).
- **What SongSelect's own ChordPro files hold:** (?).

## OpenLyrics
- **XML** with a `version`. The last release is 0.8 (2012); 0.9 stands in the documentation and the repository but is called unreleased
  ([site](https://docs.openlyrics.org/en/latest/), [release notes](https://raw.githubusercontent.com/openlyrics/openlyrics/master/RELEASE.txt)).
- **About the song** ([format](https://docs.openlyrics.org/en/latest/dataformat.html)): one or more titles, each with a language, whether it
  is the original and a transliteration; authors with what they did (words, music, translation, arrangement); copyright, `ccliNo`,
  released, transposition, tempo (a number or a word), key, version, keywords, `verseOrder`, songbooks with a number, themes, comments.
- **Verses** have a name: `v1`, `c`, `p`, `b`, `e`, in 0.9 also `i`, `o`, `s` (solo) and `m` (middle), with a number and a letter after it
  (`v1a`); 0.8 takes any other single word too ([schema 0.8](https://raw.githubusercontent.com/openlyrics/openlyrics/master/openlyrics-0.8.rng)).
  A translation is a verse with the same name and another `lang`, a transliteration has `translit` beside it.
- **Lines:** blocks `lines` with `<br/>` in them (0.7 and before: an element per line), `break="optional"` where a slide may be split,
  `part` for who sings, in 0.9 `repeat`. Comments and formatting tags may stand between the words.
- **Chords:** in 0.8 an empty element with a `name` before its letter, in 0.9 `root`, `structure` and `bass`, also around the words.
  0.9 has instrumental parts without words.

## OpenSong
- **XML** without an extension; its page shows only the names of the fields: title, author, copyright, presentation, hymn number, capo,
  tempo, time, `ccli`, theme, alttheme, three of the user, key, aka, lyrics. Any encoding, UTF-8 advised
  ([file formats](https://opensong.org/development/file-formats/)). A user manual gives their meaning: `presentation` is the order of the
  sections, `aka` another name ([OpenSongApp](https://sites.google.com/site/opensongtabletmusicviewer/user-manual/songs/create-new-song)).
- **The words** are one text in which the first character of a line says what it is: a space for words, a period for chords, a semicolon for
  a comment, a bracket for a section: V, C, B, P, T, a number for a verse, or a name of one's own. `||` begins a new slide, `|` a new line
  ([getting started](https://opensong.org/documentation/getting-started/), [editing](https://sites.google.com/site/opensongtabletmusicviewer/user-manual/songs/edit-song)).
- **Numbered lines:** under one `[V]` a line may begin with the number of its verse, so that the verses stand under one row of chords. Only
  seen in a report on OpenLP, which read them wrong at first ([bug](https://bugs.launchpad.net/bugs/1096450)); the rule itself, the underscore
  that stretches a word under its chords, and `---`: (?).

## Plain text
- **SongSelect's text file:** a title, then blocks with a heading (*Verse 1*, *Chorus*), then a footer. The footer has the song number
  (`CCLI Song #`, before `CCLI Song No.`), the authors with a bar between them, the copyright, a line on the terms of use, and the church's
  licence number. The order of authors and copyright has changed once, and the © was not always there
  ([OpenLP bug](https://bugs.launchpad.net/bugs/929825)). No page of CCLI describes it (?), and what it looks like today was not seen (?).
- **Others:** Proclaim takes the title, the headings and the copyright from a text file and several files at once
  ([Logos](https://www.logos.com/grow/tired-of-typing-worship-song-lyrics-for-slides-heres-the-easy-way/)); EasyWorship reads one song per file, best in
  SongSelect's form (search excerpt); ProPresenter cuts at blank lines (`library-and-editor.md`).

## A song that is there already
- **OpenLP:** an import does not look for songs that are there; the wish of 2012 for it is still open
  ([bug](https://bugs.launchpad.net/bugs/1015517)). A separate tool finds double songs afterwards: it compares the words of every two
  songs, small typing differences aside, and calls them double when a long run of them is the same, or more than two thirds of the shorter
  song. It shows them beside each other with a *Remove* on each ([proposal](https://archive.lists.launchpad.net/openlp-core/msg19669.html); as it is today: (?)).
- **Quelea:** *Check duplicates* before the import, then a list with a tick per song
  ([docs](https://quelea-projection.github.io/docs/Adding_songs_to_your_database)). A double one is left out or taken in beside the other;
  overwriting is not possible, and a user asked for it ([forum](https://quelea.discourse.group/t/import-song-and-overwrite/257)). What is compared: (?).
- **EasyWorship:** no choice described. Songs come in *without erasing the existing songs*
  ([merging](https://support.easyworship.com/support/solutions/articles/24000022022-merging-songs-from-one-database-into-another)), and since each gets a number of
  its own, one that is brought in again stands there twice; users complain that it says *add* and never *update* (search excerpts).
- **FreeShow:** its page on [importing](https://freeshow.app/docs/importing) names more than twenty formats and says nothing of songs that are there;
  a later version got a tool that removes double ones (search excerpt).
- **ProPresenter 7:** asks for the library a file goes to; what it does with a name that is there: (?). **Proclaim:** a page to confirm before the
  import; double songs: (?).
- **OnSong** (a songbook app) knows a song by the name of the file it came from and asks *Update*, *Duplicate*, *Skip* or *Cancel*
  ([docs](https://onsongapp.com/docs/duplicate-file/)). **MobileSheets** has two switches, *avoid duplicates* and *update when files match*; users
  do not understand what the four combinations do ([forum](https://zubersoft.com/mobilesheets/forum/thread-11495.html)).
- **Nobody** shows both texts before saving, says what an update throws away, or recognises a song by its CCLI number, as far as a page says.

## Our reading
- Programs that never ask fill the library with double songs, and those that overwrite lose the user's own work. So: a list first, the
  library's version as the default, and what would be lost named before the choice.
- *Keep both* is needed: OnSong and Quelea have it, and two songs with one title, or an own version beside the official one, are real.
- A song's file name says nothing (OnSong needs it, SongSelect's downloads and exports do not keep it). The CCLI number is the surest, then the title
  with the words. The title alone is not enough: many songs share one.
- The same words cut into lines, or with other capitals, are no reason to ask, or an import of hundreds asks hundreds of times.

## What we take, and what is our own
| Idea | From | Where |
| --- | --- | --- |
| A list to go through before anything is saved, with a choice per song | Quelea, Proclaim | SNG-10 |
| Update, keep, or have both | OnSong; Quelea has the last two | SNG-10, SNG-19 |
| The two beside each other | OpenLP's tool for double songs | SNG-10 |
| Words that run on the same tell that it is one song | OpenLP's tool | SNG-16 |
| Headings that stand in a comment | OnSong, SongBook Pro | SNG-17, ChordPro |
| Chords above the words put into them | ChordPro, OpenSong | SNG-17, text and OpenSong |

Our own, found nowhere: the CCLI number as the first sign that it is the same song; capitals, accents, punctuation and breaks that make no
difference; what *take theirs* would take away, named before the choice; own orders, notes, tags and translations that stay; an import that
does not hold up a service; what was not understood, named per song.
