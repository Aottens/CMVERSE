# Black, clears, restore, an edit of what is live, and a song beside the service

Read 2026-12-29 by two research agents, for LIV-03 and LIV-06 to LIV-09 (VSA-06a). In our own words. (?) is what no source said.
Read in source: FreeShow and OpenLP. Fetched pages: ProPresenter's shortcuts, interface and search articles, EasyWorship's shortcuts, OpenLP's
manual, Companion's help. A search summary only: the rest of EasyWorship and all of Proclaim (their sites refuse automated reading).

## Black, clears and restore
- **ProPresenter 7:** F1 clears all, F2 the slide, F3 media, F4 props, F5 audio, F6 messages
  ([shortcuts](https://support.renewedvision.com/hc/en-us/articles/360042123293-Keyboard-Shortcuts-in-ProPresenter)). No key for black or restore in
  that list; whether a second F1 does anything (?). Audience and stage screens are switched off apart from each other. After *Clear all* Next gives
  the following slide on the Mac; some Windows versions lose the place
  ([Companion](https://github.com/bitfocus/companion-module-renewedvision-propresenter/blob/master/companion/HELP.md)). The stage after a clear (?).
- **EasyWorship 7:** black, logo and clear text are switches: Ctrl+B, Ctrl+L, Ctrl+C
  ([shortcuts](https://support.easyworship.com/support/solutions/articles/24000020383-shortcut-keys)). They touch the main output only; the stage
  keeps its text, say users ([thread](https://support.easyworship.com/support/discussions/topics/24000023717), summary). Next under black (?).
- **Proclaim:** *Blank*, *Logo*, *No text*, and *Last shown* to go back
  ([shortcuts](https://support.proclaim.logos.com/hc/en-us/articles/19863491758733-Keyboard-Shortcuts), summary). The rest (?).
- **FreeShow** ([clear.ts](https://github.com/ChurchApps/FreeShow/blob/main/src/frontend/components/output/clear.ts),
  [Stagebox](https://github.com/ChurchApps/FreeShow/blob/main/src/frontend/components/stage/Stagebox.svelte)): a clear is no switch. After a clear
  of the slide Next gives the following one, and the stage loses the current text and keeps the next. *Restore output* is a button that comes with
  *Clear all*, works after 1 s, and is gone once anything else is sent. Black lies over one output, also over what comes later, and the preview
  gets a mark.
- **OpenLP** ([slidecontroller](https://gitlab.com/openlp/openlp/-/blob/master/openlp/core/ui/slidecontroller.py)): `.` is a switch for black. It stays on
  while slides change under it, unless one of two options is set. No restore. A warning at the start when the screen was left blank.

## An edit of what is live
- **ProPresenter:** *Quick Edit* during a service; when the screen follows (?). **EasyWorship:** *Go Live* again (forum, summary).
  **Proclaim:** at once (summary). **FreeShow:** *Update output* or the slide again, with its transition; users complained of a flash
  ([4053](https://github.com/ChurchApps/FreeShow/issues/4053)). **OpenLP:** an option, off by default, puts the edit on at the same slide number, so
  after another break other words can come; a blanked song once came back on the screen by an edit
  ([bug](https://bugs.launchpad.net/openlp/+bug/1531691)).

## A song that is not in the service
- **ProPresenter:** a slide clicked in the library is live and not added; ⌘Enter in its search *adds* to a playlist
  ([search](https://support.renewedvision.com/hc/en-us/articles/9808905773715-How-to-Use-Quick-Search-within-ProPresenter)). Next after its last slide (?).
- **EasyWorship, OpenLP:** live from the library without adding. In OpenLP the next item is the one after the last selected in the service.
- **FreeShow:** Enter in the search adds, ⌘Enter shows without adding
  ([Drawer](https://github.com/ChurchApps/FreeShow/blob/main/src/frontend/components/drawer/Drawer.svelte)). After its last slide Next brings the
  first slide of the item that was selected, not the place in it (read in the code, not tried). **Proclaim:** adding is the documented way.
- Nobody documents a way back to the exact place in the service.

## Taken over
| What | From | Criterion |
| --- | --- | --- |
| Black is a switch, Go goes on under it and does not lift it | OpenLP | LIV-08 |
| Black leaves the stage on | EasyWorship | LIV-08 |
| After a clear Go brings the following slide; the stage loses the live words and keeps the next | FreeShow, ProPresenter (Go) | LIV-06 |
| A Restore, not within a moment of the clear | FreeShow | LIV-07 |
| A command of its own puts an edit on; it never lifts a clear | FreeShow, OpenLP's bug | LIV-09 |
| ⌘Enter in the search shows without adding | FreeShow | LIV-03 |

Different from ProPresenter: ⌘Enter there adds to the playlist; here it shows, as LIV-03 said from the start.
