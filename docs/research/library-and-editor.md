# Research: the song library, the song editor, CCLI and keys

Read 2026-12-21 by three research agents (RSC-02..04), for the split of VSA-04: web search and the pages linked, in our own words.
Many vendor pages could not be loaded (ProPresenter's user guide, SongBeamer's wiki, CCLI's Dutch pages, some of Proclaim's and
EasyWorship's), so much rests on search excerpts. **(?)** marks what no page confirmed. Earlier research on the same products:
`presentation-apps.md` (arrangements, fitting text), `looks-and-languages.md` (showing two languages), `sharing-and-planning.md`
(the shared folder).

## How a song is kept and found
- **ProPresenter 7:** one file per presentation, found by reverse-engineering projects, not by the vendor
  ([ProPresenter7-Proto](https://github.com/greyshirtguy/ProPresenter7-Proto)); whether an index database sits beside it: (?).
  Search reads slide text as well as titles, so a lyric search gives many hits; results are by title, with a *Search Rank* sort that
  puts title hits first ([ProPresenter 6 article](https://support.renewedvision.com/hc/en-us/articles/360011610593-Why-do-so-many-songs-show-up-when-I-search);
  the same in 7: (?)). Search by CCLI number or author, accents, speed: (?).
- **OpenLP:** SQLite; search by title (other titles count), lyrics, author, song book, theme ([library](https://manual.openlp.org/library.html)).
  A damaged database kept it from starting; the advice was to rename the file and import again ([forum](https://discuss.openlp.org/d/2374-corrupt-song)).
- **Quelea:** title, lyrics and, since 2020, author. **Proclaim:** one search over own songs, SongSelect and public-domain hymns.
  **EasyWorship:** a backup tool for the whole profile, with mixed reports after upgrades. **FreeShow, SongBeamer:** nothing found (?).
- **Nobody** documents ignoring accents and punctuation, word order, ranking beyond *title first*, or speed with a large library.

## The editor
- **One text field with labels** is what everyone does: OpenLP (types Verse, Chorus, Bridge, … with a number, a fixed English list,
  [songs](https://manual.openlp.org/songs.html)), SongBeamer (headings such as *Vers 1*, *Refrain* coloured and not shown), FreeShow's
  text mode (a group name in brackets, slides apart by an empty line, [editing](https://freeshow.app/docs/editing)), Quelea, EasyWorship
  (a label above each block; own labels can be added). ProPresenter's *Reflow* edits all slides as one flow, with breaks by a button or
  ⌥↩; its groups are named from a menu, not typed ([Reflow](https://support.renewedvision.com/hc/en-us/articles/34513457866899-How-to-Use-Reflow-Editor-in-ProPresenter)).
- **Breaks by hand:** SongBeamer `---` (and `--`), OpenLP an *optional split*, FreeShow an empty line or ⌥↩, ProPresenter ⌥↩.
  **Breaks by what fits:** OpenLP splits at the end of the screen without saying how (?); nobody documents how it is measured, and
  SongBeamer users ask for a warning when text does not fit, so there is none (?).
- **Arrangements:** ProPresenter's *Master* holds every group, others are made by dragging groups, and an *Arrangement Manager*
  renames and copies them ([groups and arrangements](https://support.renewedvision.com/hc/en-us/articles/360041809973-Using-Groups-and-Arrangements-for-Presentation-Organization)).
  OpenLP types the order (`V1 C1 V2`) and warns for unused or unknown parts; an empty order is the order of the text. Proclaim keeps
  arrangements apart from the lyrics. EasyWorship has none (?): users paste the chorus between verses.

## A new song
Read 2026-12-28 for SNG-15. The pages of EasyWorship and ProPresenter could not be opened: those two rest on search excerpts.
- **OpenLP:** *Add a new Song* in the library opens the song editor empty; parts are added one at a time, *Edit All* shows them as one
  text. An author is asked for, a blank one will do; whether a title or a part is needed, and what a title that is there does: (?)
  ([songs](https://manual.openlp.org/songs.html)).
- **Quelea:** a button opens a dialog with the title, the author and the lyrics in one field, the rest in tabs. *Check duplicates* is
  there for an import only ([adding songs](https://quelea-projection.github.io/docs/Adding_songs_to_your_database)).
- **EasyWorship:** a + under the song list, a title, then the words typed or pasted (?). Titles need not be unique, by an answer on its
  forum about version 6 ([duplicate songs](https://support.easyworship.com/support/discussions/topics/24000013053)) (?).
- **ProPresenter:** a new presentation, or *Import text from clipboard*, which cuts the text into slides at blank lines
  ([text files](https://support.renewedvision.com/hc/en-us/articles/360011789393-How-do-I-import-plain-text-files-into-ProPresenter)) (?).
- **Nobody** documents a word about a title that is there already, or a title taken from the search.

## A second language
- **ProPresenter:** no feature of its own; users put the translated line under the original, or generate files with a script (?).
- **SongBeamer:** the number of languages is set in the editor and the lines of each are placed for the user (`#LangCount=2` in its
  file), stored in blocks per language (?); a break `--A` only when all languages show.
- **Quelea:** a tab per language in the song editor, the song's own text on the left, a language added with + and its name; live the
  translated lines alternate with the first, smaller and in italic ([translations](https://quelea-projection.github.io/docs/Translations)).
- **FreeShow:** a language id per text box (`[#3:en]`), so a box per language (?). **Proclaim, EasyWorship, OpenLP:** none found.

## History and safety
- **Undo:** EasyWorship added it in version 7; FreeShow has an open issue about undo with several text fields; ProPresenter documents
  none (?). CMDMX, our own reference for handling, has one history of named steps, *Undo* names the step it takes back (its `undo.md`).
- **Earlier versions of a song:** nobody. Proclaim can restore a deleted *presentation* from its website, without the versions between.
- **Delete:** OpenLP deletes a verse without asking; Proclaim removes a song from *My Songs* with no word about the services that use
  it (?). Nobody names the services a song is in before deleting it.

## CCLI: what is shown and reported
- **On screen:** the licence's terms, as a UK diocese relays them, ask for ©, the writers, the copyright owner, the year and the
  church's licence number with every song reproduced; no size or time is set, small text that can be read is enough, at least one
  slide per song ([fact file](https://exeter.anglican.org/wp-content/uploads/2020/02/10-Fact_File_Reproducing_Projecting.pdf); CCLI's own
  page and the Dutch terms not read (?)). ProPresenter turns it on in its settings: the licence number, the slide it goes on and a row of
  tokens (title, authors, copyright, …); an empty token shows nothing ([copyright](https://support.renewedvision.com/hc/en-us/articles/53940538326419-How-to-Display-Copyright-Information-in-ProPresenter)).
- **Reporting:** for the church licence a sample: every six months a fifth of the churches report by hand; software connected to CCLI
  reports all the time ([how often](https://support-ccli-us.helpscoutdocs.com/article/411-how-often-do-i-need-to-report), a US page).
  ProPresenter reports a song once a day when one of its slides goes live while signed in; Planning Center counts a song once a day;
  EasyWorship once per schedule. FreeShow logs use to a file (title, author, copyright, CCLI number) for the user to enter by hand
  ([ccli reporting](https://freeshow.app/docs/advanced/ccli-reporting)).
- **Reporting straight to CCLI** goes through SongSelect's partner programme, which takes no new partners (a third party's page,
  [Postman](https://documenter.gw.postman.com/view/metadata/TzseGkmA)), as `songs.md` already says. So a log and an export it is.
- **Streaming** needs CCLI's streaming licence beside the church licence; the stream may show the lyrics
  ([streaming](https://support-ccli-us.helpscoutdocs.com/article/945-can-we-display-lyrics-on-screen-or-in-the-background-when-we-stream-or-post-recordings-of-our-services-online)).
  Whether the notice must then be on the stream too: (?).

## Chords in another key
- **ChordPro** `{transpose}`: up gives sharps, down gives flats, unless the song's key is followed or forced; keys with more than five
  accidentals take the simpler name (D# becomes Eb), F# stays F# ([keys and transpositions](https://www.chordpro.org/chordpro/keys_and_transpositions/)).
  A chord is root, kind, extension and bass; whether the bass moves too is not said (?), and is what every chart expects.
- **OnSong** spells by the key it moves to, and can be told to prefer Db or C# ([enharmonic](https://onsongapp.com/docs/enharmonic)).
  **MobileSheets** spelled F#m as Gbm in A until it followed the key's own signature; a minor key needed flats where its signature has
  them ([forum](https://zubersoft.com/mobilesheets/forum/thread-4773.html)).
- **FreeShow** moves chords a semitone at a time, in the show or on the stage only ([chords](https://freeshow.app/docs/chords)); Quelea
  has a button on the stage view; ProPresenter can move chords of content bought through it (?). What is not a chord (N.C., a remark):
  nobody says (?); moving only what reads as a chord is the safe way.
- **Keys** are written `G`, `Bb`, `F#m`; Planning Center offers Ab, A, Bb, B, C, Db, D, Eb, E, F, F#, G. A capo is a key of its own
  there; in ChordPro the printed key and the sounding key differ by the capo.

## What we take, and what is our own
| Idea | From | Where |
| --- | --- | --- |
| The whole song as one text field with labelled parts; own names for the parts | OpenLP, SongBeamer, EasyWorship | SNG-05 |
| A typed order of labels, an empty one the text's order, warnings | OpenLP, ProPresenter | SNG-03 |
| Arrangements also dragged from the parts | ProPresenter | SNG-03 |
| A new song opens in the same editor, its words pasted in one field | OpenLP, Quelea, EasyWorship | SNG-15 |
| A tab per language in the editor, its parts lined up with the first by their labels | Quelea | SNG-02 |
| Title hits before text hits | ProPresenter | SNG-04 |
| Copyright tokens on a slide the church chooses, empty ones left out | ProPresenter | SNG-08 |
| A song counted once per service, logged for the church to report | ProPresenter, Planning Center, FreeShow | SNG-09 |
| Chords spelled by the key they move to; what is no chord left as typed | OnSong, ChordPro, MobileSheets | SNG-13 |
| One history of named steps for undo | CMDMX | ENG-10 |

Our own, found nowhere: a new song that takes its title from the search and names one that is there (SNG-15), search that ignores accents and word order with a time limit (SNG-04), earlier versions of a song
(SNG-12), a delete that names the coming services and can be undone (SNG-14), a damaged library opened from its last good copy (ENG-09).
