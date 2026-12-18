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
