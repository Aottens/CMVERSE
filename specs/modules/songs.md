# Module spec: songs (SNG)

Owner: `cmverse-core` (songs, arrangements, slide breaks), `cmverse-import`, `cmverse-daemon` (the library).
Status: **approved** 2026-12-16 (SPC-01, #1); SNG-13 made precise 2026-12-20 (owner, VSA-05k). Phase 1.
SNG-02, 05, 09 and 13 made precise 2026-12-21 (owner, the split of VSA-04; SNG-05 and 13 after its review, FIX-54, FIX-58);
SNG-15 added and SNG-02 made precise 2026-12-28 (owner, VSA-04l); SNG-03 made precise 2026-12-29 (owner, FIX-110);
SNG-02 worded for a label that stands more than once 2026-12-29 (FIX-114; what is kept and named stays as approved).
Research: `docs/research/library-and-editor.md`. Sharing it with other computers is `library.md`.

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
- **SNG-10** **Import** takes pasted text, text files, ChordPro, OpenLyrics, OpenSong and ProPresenter 7 (`.pro`,
  `.proBundle`), one or a whole folder. A sheet lists what was found before anything is saved: new, the same, or
  *changed against yours* with both texts side by side and a choice per song. Unknown content is named, not dropped in
  silence; a broken file stops only itself. No file, however damaged, crashes the import. Tests `sng_10_…`, with fixtures
  written for this repo.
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

## Not now
A link to SongSelect (CCLI takes no new partners), automatic translation, sheet music.
