# Research: presentation programs

Read 2026-12-16 by two research agents (web search and the pages linked). In our own words. **(?)** marks what no page
confirmed: several vendor manuals could not be read, ProPresenter's user guide among them. Check a (?) in the program
itself before a criterion leans on it.

## ProPresenter 7 (Renewed Vision): the reference
- **Library, playlist, arrangement.** [Libraries](https://renewedvision.com/blog/?p=1687) hold presentations; a playlist
  per service holds items from any library. Slides carry group names (verse, chorus); an arrangement is another order of
  the same groups, so a song is not copied to sing it differently (?).
- **Running.** Arrow keys for next and previous; F1 clears all, F2 the slide, F3 media, F4 props, F5 audio, F6 messages,
  F7 announcements ([keys](https://support.renewedvision.com/hc/en-us/articles/360042123293-Keyboard-Shortcuts-in-ProPresenter)).
- **Layers** are cleared one by one or in [groups](https://support.renewedvision.com/hc/en-us/articles/4408681880211-Using-Clear-Groups-in-ProPresenter)
  the user makes.
- **Looks** say which layers and which version of a slide each screen shows, can be fired by a slide, and stay until
  another one replaces them ([looks](https://support.renewedvision.com/hc/en-us/articles/23571612793619-Using-Look-Transitions)).
- **Screens and outputs.** Single, mirrored, grouped and edge blend; stage displays with their own layouts; SDI through
  DeckLink and UltraStudio; NDI ([features](https://renewedvision.com/propresenter/all-features)). Corner pin (?).
- **Links.** MIDI, timecode, Stream Deck, a public API, a phone remote, Planning Center.
- **Several computers.** Songs through a shared folder; cloud folders are [not supported](https://support.renewedvision.com/hc/en-us/articles/360041588774).
  A separate [network link](https://support.renewedvision.com/hc/en-us/articles/4412193892627-Network-Link) makes them step together.
- **Price:** $289 a year per seat. Mac and Windows. Complaints in [reviews](https://www.capterra.com/p/170172/ProPresenter/reviews/):
  crashes and slowness, mostly on Windows, and the cost for small churches.

## EasyWorship, Proclaim, MediaShout
- **EasyWorship 8:** a schedule beside a resource area; a double-click in the preview sends an item live; NDI out; remote
  apps ([software](https://easyworship.com/software)). Weak on live video according to [reviews](https://www.capterra.com/p/101489/EasyWorship/).
- **Proclaim:** made together by a team in the cloud; a [confidence monitor](https://support.proclaim.logos.com/hc/en-us/articles/19864188689037-Confidence-Monitor)
  with high-contrast text; MIDI in. Users [report](https://community.logos.com/discussion/235395) that an edited lyric
  is lost when the next plan imports the same song.
- **MediaShout 7:** sold once ($499 to $599) with optional plans ([pricing](https://mediashout.com/pricing)).

## Open source: FreeShow, OpenLP, Quelea, OpenSong
- **FreeShow** (GPL-3.0, alive): normal and stage outputs; layers cleared one by one, *Clear all* and *Restore output*;
  a lock per output and status colours ([output](https://freeshow.app/docs/output)); text-only transparent
  [NDI](https://freeshow.app/docs/ndi); imports ProPresenter 4–7, EasyWorship, OpenLyrics, OpenSong, ChordPro. Its most
  discussed [issue](https://github.com/ChurchApps/FreeShow/issues) is about transitions; another is video that does not
  come back on an output after a restart. No Blackmagic, edge blend or corner pin on its site.
- **OpenLP** (GPL-3.0): the clearest [song model](https://manual.openlp.org/songs.html). Parts have labels (V1, C1), the
  order is a line of labels, an empty order means the order of the text, and the editor warns for unused or unknown ones.
  SQLite; OpenLyrics in and out. Its stage view gets complaints: not updating, text over text.
- **Quelea** (GPL-3.0, alive): a schedule file that can hold its media. Open [issues](https://github.com/quelea-projection/Quelea/issues):
  no NDI, the song database cannot be shared, editing a song from the schedule makes a duplicate.
- **OpenSong:** its [XML](https://opensong.org/development/file-formats/) is read by the others.
- Their code is GPL: reading it into this repo would decide our licence. Ideas only.

## What operators expect everywhere
Songs in labelled parts with an order per service; arrow keys; type-ahead search; a clear per layer and one for all;
current and next on the stage with a clock and a countdown; NDI out; MIDI in; a phone as remote.

## What nobody fills well (our reading)
- **One song database on several computers** that keeps edits: shared folders, or nothing.
- **What Black, Logo and Clear do on each screen** is explained nowhere we could read.
- **Safe editing while live** and undoing a mistake are not described.
- **Light and screens as one:** only loose MIDI cues.

## Borrowed
| Idea | From | Where |
| --- | --- | --- |
| Arrangements as an order of labelled parts, empty means text order, warnings | OpenLP, ProPresenter | SNG-03 |
| A look per moment: each screen its own layout and layers | ProPresenter | LAY-05 |
| Clear per layer, clear all, and restore | FreeShow, ProPresenter | LIV-06, 07 |
| A lock and a status colour per output | FreeShow | OUT-09 |
| Transparent text-only NDI | FreeShow | OUT-06 |
| A service file that can hold its media | Quelea | SVC-07 |
