# Research: editing the service, also while it runs

Read 2026-12-18 by three research agents (web search, vendor pages, and the source of the open programs), for VSA-03c
(SVC-01, SVC-03, SVC-13, SVC-14). In our own words. **(?)** marks what no page or code confirmed. No product documents what
happens to the live item or to *next* when the list changes during a service: what is said about that comes from source code
or is inferred.

## ProPresenter 7: the reference
- **Kinds:** header, placeholder and presentation in a playlist ([templates](https://support.renewedvision.com/hc/en-us/articles/40377194830995-Creating-and-Using-Playlist-Templates-in-ProPresenter));
  release notes speak of standalone media items ([changelog](https://www.softpedia.com/progChangelog/ProPresenter-Changelog-223030.html)).
  Countdown and blank items: not found (?).
- **Adding:** the + of the playlist adds a header, a placeholder or a presentation; from the library by right-click or by
  dragging onto the playlist (at the end), or by dropping at a place, also from ⌘F search
  ([adding](https://support.renewedvision.com/hc/en-us/articles/360041344234)). A fix in 7.16.1 put scripture *below* the
  selection again, so that is the rule (?) ([changelog](https://mac.softpedia.com/progChangelog/ProPresenter-Changelog-7228.html)).
- **Moving:** by dragging. No key or menu found.
- **Removing:** select and Delete, per a church's own guide ([guide](https://hovingadesign.github.io/LFCDocumentation/content/live-stream/02-build-propresenter-playlists)).
  Confirmation and undo: not found (?).
- **While live:** nothing found. 7.16 fixed *Go to next* stopping at a header or media item, so headers are part of the walk (?).

## EasyWorship, Proclaim, MediaShout
- **EasyWorship 7/8:** songs, scripture, PowerPoint, media, camera, web ([quick start](https://support.easyworship.com/support/solutions/articles/24000020385-quick-start-guide)).
  Added by dragging or *Add item*; moved by dragging, and users move by right-click when dragging misses
  ([forum](https://support.easyworship.com/support/discussions/topics/24000013032)); dragging drops an item one place off
  or inside another, a known complaint ([forum](https://support.easyworship.com/support/discussions/topics/24000023465)).
  *Remove from schedule* by right-click, which asks first (search snippet only). Live: nothing found.
- **Proclaim:** eleven kinds (song, Bible, content, announcement, video, slide show, web page …); a countdown is an option of
  an item, not a kind (snippet). An *Edit* mode beside *On air*: adding a song while on air does not change the screen
  ([blog](https://www.logos.com/grow/master-proclaim-3-tools-for-the-unexpected/)). Removing by right-click or Delete
  (snippet). Users presented a slide by accident while editing (snippet).
- **MediaShout 7:** cues of lyrics, Bible, text and media, added from the ribbon, moved by dragging
  ([guide](https://mediashout.com/docs/mediashout-7-user-guide/scripts-and-cues/creating-your-first-script/)). Removing and
  live edits: not documented.

## Open source: FreeShow, OpenLP, Quelea (from their code)
- **FreeShow:** many kinds, among them a *section* (a heading with notes) and a placeholder
  ([types](https://github.com/ChurchApps/FreeShow/blob/HEAD/src/types/Show.ts)). A new section or placeholder goes right
  below the selected item, at the end when nothing is selected; ⌘F and Enter add the first hit; drops land where dropped.
  Delete and Backspace remove without asking, with undo (?). The list is apart from the output: nothing on screen changes
  when an item moves or goes.
- **OpenLP:** *Move to top, up, down, to bottom* in a toolbar, and dragging
  ([servicemanager.py](https://gitlab.com/openlp/openlp/-/raw/master/openlp/core/ui/servicemanager.py)). Delete removes;
  a confirmation exists but is off by default; no undo seen. The live controller keeps its own copy, so a move or a removal
  changes nothing on screen, also of the live item. *Next item* follows the selected row, not the live one.
- **Quelea:** up and down buttons beside the list, dragging, Delete or ×, no confirmation
  ([docs](https://quelea-projection.github.io/docs/Adding_items_to_Order_of_Service)). Removing the live item empties the
  screen by default; the developers note that this would stop a playing video.

## What CMVERSE takes
| Idea | From | Where |
| --- | --- | --- |
| Editing the list never changes the screen; the live part keeps its own copy | OpenLP, FreeShow, Proclaim | SVC-03, ENG-02 (already) |
| The live item cannot be removed (Quelea empties the screen instead, which ENG-02 forbids) | none; against Quelea | SVC-03 (already) |
| A new item lands below the chosen one, at the end when nothing is chosen | FreeShow, ProPresenter (?) | SVC-13 |
| A + for the kinds that need no library: heading, blank | ProPresenter, FreeShow | SVC-13 |
| Moving by dragging, and one place up or down from a menu, for when dragging misses | all; OpenLP, Quelea, EasyWorship | SVC-14 |
| Removing from the item's menu, without a question | OpenLP, FreeShow | SVC-14 |
| *Next* follows the live slide in the new order, not a selection | none: OpenLP and FreeShow follow the selection | SVC-03 (already) |

Not taken yet: the Delete key, which every program has, waits for undo (ENG-10), because without it a key pressed by
mistake costs an item for good.

# Adding a song when the library is large

Read 2027-01-02 by three research agents, for IDEA-12 (SVC-02, SVC-13, SVC-15). **(code)** was read in the source as it is now, perhaps newer
than the release; **(page)** on a page that was opened; **(excerpt)** only in a search result; the rest is marked *not found*. Nothing was tried in the programs.

| | Ways | Enter | ⌘Enter | Double click | Lands |
| --- | --- | --- | --- | --- | --- |
| ProPresenter 7 | right click, drag, drag from ⌘F (page) | not found | **adds** (page) | not found | menu: end; drag: where dropped (page); ⌘Enter: not found |
| EasyWorship 7 | drag, a + in the list (page) | not found | none listed | **live** (page) | not found |
| Proclaim | *Add Item*, search, one click (excerpt) | not found | not found | on a slide: **live** (excerpt) | not found |
| FreeShow | Enter in the search (code) | adds the first or the chosen | **live**, not added | **live** (code) | below the current item, else the end (code) |
| OpenLP | button, right click, `+` key, drag (code) | previews; ⇧Enter live | none | previews; a setting: live (code) | end; drag: where dropped (code) |
| Quelea | Enter, double click, right click, drag (code) | on a result: adds | not found | adds (code) | end; drag: where dropped (code) |
| Planning Center (plans only) | *Add*, drag, a typed row, key `s` (page) | adds the chosen | not found | not found | where the typed row stands, the end at first (page) |

## Per program
- **ProPresenter 7:** *Add to* in the right-click menu, dragging onto a playlist or to a place in it ([playlist](https://support.renewedvision.com/hc/en-us/articles/360041344234)).
  The search opens with ⌘F, shows a result's slides beside it, lists by title, and ⌘Return adds to the chosen playlist
  ([Quick Search](https://support.renewedvision.com/hc/en-us/articles/9808905773715-How-to-Use-Quick-Search-within-ProPresenter)). Good: looking before adding. Bad: by title, a song can be far down.
  In show mode a click on a slide is live ([volunteer guide](https://www.renewedvision.com/blog/volunteer-operators-guide-to-propresenter-7)). Not found: whether the search stays
  open and empties, a lock, complaints of showing for adding, a + that picks a song.
- **EasyWorship 7:** a double click on a song is live ([songs](https://support.easyworship.com/support/solutions/articles/24000020402-adding-and-editing-songs)); in one view + adds and ▶ is live
  ([compose](https://support.easyworship.com/support/solutions/articles/24000020393-compose)). Users tell of too many results, a slow choice and a search that hangs
  ([1](https://support.easyworship.com/support/discussions/topics/24000014463), [2](https://support.easyworship.com/support/discussions/topics/24000021205),
  [3](https://support.easyworship.com/support/discussions/topics/24000015797), excerpts), and of a double click in the wrong pane ([forum](https://support.easyworship.com/support/discussions/topics/24000013030), excerpt).
- **Proclaim:** own songs and SongSelect apart in the results ([songs](https://support.proclaim.logos.com/hc/en-us/articles/19864381330829), excerpt). A double click on a new item while editing on
  air made it live ([forum](https://community.logos.com/discussion/133692), 2016, excerpt).
- **FreeShow:** searches from 2 letters, waits 100 ms above 300 songs, draws only the rows in sight, and empties the field after Enter
  ([Drawer](https://github.com/ChurchApps/FreeShow/blob/HEAD/src/frontend/components/drawer/Drawer.svelte),
  [Shows](https://github.com/ChurchApps/FreeShow/blob/HEAD/src/frontend/components/drawer/pages/Shows.svelte)). A lock of the output stops the double click; on ⌘Enter no check was seen. No *add* in the
  library's right-click menu.
- **OpenLP:** preview, live and add are three buttons and three keys ([mediamanageritem](https://gitlab.com/openlp/openlp/-/blob/master/openlp/core/lib/mediamanageritem.py)). Enter in the search
  only searches; the text stays after adding. Slow with large libraries: emptying the search took 4.6 s with 844 songs, mended in 2025
  ([merge request](https://gitlab.com/openlp/openlp/-/merge_requests/865)); a user's [report](https://discuss.openlp.org/d/7187-openlp-slow-song-search).
- **Quelea:** adding from the library empties the search ([list](https://github.com/quelea-projection/Quelea/blob/HEAD/Quelea/src/main/java/org/quelea/windows/library/LibrarySongList.java)). A newer
  search window (⌘K) adds with Enter and closes; an Enter before the results are there waits for them; 15 results at most, 50 of songs only
  ([window](https://github.com/quelea-projection/Quelea/blob/HEAD/Quelea/src/main/java/org/quelea/windows/search/UniversalSearchWindow.java)).
- **Planning Center:** a row under the order: `s`, a space and letters, Enter; the row can be dragged to another place first
  ([quick add](https://www.planningcenter.com/blog/2021/11/quick-add-items-to-your-service-order)). It drives no screen.
- **MediaShout 7:** a window to search or browse, with a button that adds ([script](https://mediashout.com/docs/mediashout-7-user-guide/scripts-and-cues/creating-your-first-script/), page).
- **Nowhere found:** what happens to the live item or *next* when a song is added in a service; a + on the list with a search behind it in a
  program that drives screens (Planning Center's row is the nearest).

## What it says
- Dragging is in all that drive screens (Proclaim's was not found; FreeShow's is in the first part of this file); it is what both the owner and the first operator, a Claude session, did first. Typing is the other, and the only quick one in a long list.
- *Add* and *show* are close together everywhere, with opposite keys: ⌘Enter adds in ProPresenter and shows in FreeShow; a double click
  adds in Quelea and shows in EasyWorship and FreeShow. So a user brings a habit that can put a song on a screen here. The two mistakes are
  not alike: a song added by mistake is seen and removed, one shown by mistake is seen by the room.
- A large library is slow in several of them, in drawing or emptying the list rather than in the search.

## CMVERSE with a large library, measured
2027-01-02, an M2 Pro, `main` at 7400316, made-up songs of four parts; no window on a display, and nothing of CMVERSE's own settings or library.
The engine as a release build over its socket, 10 to 30 commands, the median until the whole state had come. The app in the memory window of its tests, a release
build, one run: how long the main thread was busy.

| Songs | State | Engine: search | Engine: Go | *Songs* page opens | list after a key | a Go with that page open | a Go with *Service* open |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 4 or 11 | 14 kB | 2 ms | 4 ms | 79 ms | 15 to 20 ms | 19 ms | 20 ms |
| 1000 | 76 kB | 6 ms | 8 ms | 0.3 s | 140 to 170 ms | 56 ms | 19 ms |
| 10 000 | 634 kB | 27 ms | 29 ms | **4.5 s** | **1.6 to 6.2 s** | **0.4 s** | 44 ms |

- **The search is fast, the page is not:** it makes a row for every song at once (`SongsPage.swift`, a `VStack`). With a `LazyVStack`, tried in a copy, 10 000 songs take 50 ms to
  open and 27 to 31 ms after a key. SNG-04's 50 ms is missed from 1000 songs on (FIX-152).
- **Every message carries the library:** `songs` and `found` go to the app again at each Go (FIX-153). Key to list is then still about 55 to 60 ms with 10 000.
- **After VSA-12a** (the same day, `tests/manual/runs/2027-01-02-VSA-12a.md`, measured until drawn): ⌘F's list 29 ms after a key with 10 000 songs, the *Songs* page 73 ms, its opening 50 ms.
- **Not measured:** the + menu with that many entries (a menu cannot be opened without the screen), scrolling, dragging, a slower Mac, and the time from Go to the picture with such a library.

What a second search field needs: an answer of its own. `search` and `found` are one for all apps and are what the *Songs* page shows, so the field asks
with a command that gives the matches for its own text, by the 50 as the list scrolls and how many there are, to the app that asked, outside the state.
Then `songs` need not be in the state for the + any more.

| Idea | From | Where |
| --- | --- | --- |
| Enter adds and empties the field; the same field behind the + | FreeShow; Planning Center (typing at the place) | SVC-02, SVC-13 |
| Enter waits for the results of what is typed | Quelea | SVC-16 |
| Dragging to a place, with a line that shows it, since EasyWorship's drops miss by one | ProPresenter, OpenLP, Quelea | SVC-15 |
| What is added in a row stands in that order | our own | SVC-02 |
| A double click adds once; the clicker goes on working while one types | our own | SVC-16 |
| Nothing in the adding field shows on a screen | against FreeShow; as OpenLP's three separate actions | SVC-16 |
