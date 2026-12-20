# Research: the stage

Read 2026-12-19 by three research agents (web search and the pages linked), for LAY-06 and the stage's half of SNG-13. In our
own words. **(?)** marks what no page confirmed. Proclaim's support site and forum refused to be read: what is said of it comes
from search results. EasyWorship has little public about its stage screen.

## What each shows
- **ProPresenter 7:** stage layouts are made in an editor of their own, from boxes: the current and the next slide (as text, a
  picture or its notes), the group name with its colour for the current or the next slide, a chord chart, clocks and timers, a
  video countdown, a stage message, and text linked to the current or next item's name, the slide count and the operator's
  notes ([stage](https://support.renewedvision.com/hc/en-us/articles/360041407794),
  [examples](https://tech.life.church/a/879930-stage-display-layouts)). Any number of layouts, one per stage screen, also changed
  by an action on a slide, which stays until another; churches put such an action on every song by hand. A box with the
  whole order of the parts: not found (?). What the next box shows after a song's last slide: not found (?).
- **EasyWorship 7:** *Foldback*, a fixed screen with few options: the next slide (more than one line since 7), a clock, a
  countdown and messages for the foldback only ([confidence](https://easyworship.com/blog/confidence-on-stage),
  [alerts](https://easyworship.com/blog/using-nursery-and-message-alerts)). No editor, no labels, no order, no notes (?). Users ask
  for chords on it ([forum](https://support.easyworship.com/support/discussions/topics/24000014046)) and complain that it freezes or
  lags behind the room ([forum](https://support.easyworship.com/support/discussions/topics/24000022371)).
- **Proclaim:** confidence templates made in an editor: current slide, clock, the next slide's first line (or two, or all) and a
  timer ([templates](https://support.proclaim.logos.com/hc/en-us/articles/19864203176845-Custom-Confidence-Templates), ?). At the end
  of a song the next box shows nothing useful; users put a blank slide at the start of every song as a workaround and ask for the
  next song instead (?). A stage message sits at the top and can flash
  ([directions](https://support.proclaim.logos.com/hc/en-us/articles/19864180144525-How-Do-I-Send-Stage-Directions-Or-Messages), ?).
  Notes per item on a monitor of their own (?). Chords on it exist; how: not read (?).
- **FreeShow:** stage layouts with boxes for the current and the next slide and a picture of an output; each device or output
  picks a layout ([stage](https://freeshow.app/docs/stage)). Each text box has a *Chords* switch; the audience has its own, so
  chords can reach the room ([chords](https://freeshow.app/docs/chords)). A musician transposes on the stage alone. Its issues:
  a skipped slide still shown as next, a box that cannot be added, lag.
- **OpenLP 3:** a stage view in a browser, changed only by writing a web page: the current slide, a clock, the service item's note
  under it, and the verse labels in a row with the live one marked; for media the item's title and the next item's
  ([stage view](https://manual.openlp.org/stage_view.html)). The next slide's first line is a long-standing wish
  ([bug](https://bugs.launchpad.net/openlp/+bug/965031)); a change in the service's order did not reach the stage
  ([bug](https://bugs.qastaging.launchpad.net/bugs/1038694)). Chords in a view of their own.
- **Quelea:** a stage view with the text, chords if asked and a clock, its own colours for chords
  ([stage view](https://quelea-projection.github.io/docs/Stage_View)).
- **Planning Center Music Stand, OnSong:** chord charts for one reader, not a stage output. A key change is only for the reader;
  a capo lowers the chords shown ([transpose](https://help.planningcenter.com/en/138512-transpose-charts-in-music-stand.html),
  [OnSong](https://www.onsongapp.com/docs/console/palettes/chords/)).
- **ChordPro:** `[G]` inside the text, drawn over the syllable after it; `[*Coda]` is a remark, not a chord; transposing changes
  the root only ([chords](https://www.chordpro.org/chordpro/chordpro-chords/)).
- **Resolume Arena, MadMapper, Millumin:** no stage screen with song text.

## Our reading
- Everybody has the current and the next slide, a clock, a timer and a message; the layout is chosen per screen.
- The next box at the end of a song is solved by nobody: Proclaim's users ask for the next song, OpenLP shows the next item's
  title. We show the slide Go brings, also from the next item, with that item's title in a box of its own.
- The order of the parts with the live one marked is OpenLP's alone, and weak there; the label of the live part is
  ProPresenter's. Both are cheap for us, because the core knows the arrangement.
- Chords belong on the stage only, per box (FreeShow), from `[G]` in the text (ChordPro). How they sit over the text is drawn
  nowhere we could read: ours to decide and to measure.
- What the stage shows changes with a live command only, as every screen (ENG-02); OpenLP's stale order is the bug to avoid,
  so an edit of the service reaches the stage at the next live command.
- No page gives a smallest size or a rule on overlapping boxes: ours.

## Chords over the text (read 2026-12-20, for VSA-05k)
Three research agents, web search, the pages linked and FreeShow's source. Few products say how a chord is laid out; most of what
follows is ChordPro's settings and FreeShow's code. **(?)** marks what no page confirmed.
- **ChordPro:** a chord stands right before the syllable it belongs to and is drawn on a row of its own above the line, its start
  at that syllable ([format](https://www.chordpro.org/chordpro46.html)). The reference program's chord type is set apart from the
  text, by default a little smaller (10 against 12) and in another face; the chord row adds 1.2 times its size; a line without
  chords gets no chord row ([settings](https://www.chordpro.org/chordpro/chordpro-configuration-pdf/)). A chord wider than its piece
  of text pushes the text apart with a mark between (a changelog seen in a search result only, ?). A chord with nothing after it,
  wrapping and translations: not described (?).
- **OnSong, SongbookPro:** chords above the line by default, inline as a choice; chord type, colour and size set apart from the text
  ([OnSong](https://onsongapp.com/docs/features/formats/onsong/chords),
  [SongbookPro](https://songbook-pro.com/docs/manual/settings/song-display)). A line of chords only is a case of its own in both.
  Chart readers note chords drifting from their syllable when chord and text sizes differ a lot
  ([MobileSheets forum](https://www.zubersoft.com/mobilesheets/forum/showthread.php?tid=3350)).
- **ProPresenter 7:** chords over the text come with a paid chart import and a stage layout made for it, with chords on the current
  and the next slide; colour and notation are settings of the stage box
  ([chords](https://webflow.renewedvision.com/blog/how-to-use-multitracks-com-search-chords-in-propresenter-7)). Placement, size, wide
  chords, wrapping: not documented (?). The audience never sees them, because they live in the stage layout only.
- **Proclaim:** `[G]` typed in the text, shown on the confidence monitor only, never on the slides (search results only, ?). Users
  reported the next slide's chords missing on the monitor ([forum](https://community.logos.com/discussion/comment/1189273), ?).
- **EasyWorship:** no chords on its foldback found (?).
- **FreeShow** (source `TextboxLines.svelte`, `autosize.ts`, read 2026-12-20): a chord's left edge is on the letter after it, on a row
  above the line about as tall as the chord; size a part of the text's (50 % by default), bold, orange by default, both set per box,
  also per stage box. A chord wider than the room before the next pushes the next chord right, not the text apart, so a chord can
  end up off its syllable. Chords left at the end of a line follow the last letter with a small space. The chords shrink with the
  text and their rows count when the text is fitted. Chords that stayed where they were when a line wrapped were a bug
  ([#3836](https://github.com/ChurchApps/FreeShow/issues/3836)); misplaced stage chords another
  ([#3670](https://github.com/ChurchApps/FreeShow/issues/3670)).
- **OpenLP 3:** chords on the stage through a page of its own and formatting tags set up by hand; not documented
  ([bug](https://bugs.launchpad.net/bugs/1828594)). Placement not read (?).
- **Quelea:** chords on its stage view with a colour of their own, at a fixed size; wrapping of lines with chords not done
  ([#607](https://github.com/quelea-projection/Quelea/issues/607)).
- **Resolume Arena, MadMapper, Millumin:** no chords, no song text.

### Our reading of chords
- Everybody anchors a chord on the letter after it, left aligned, on a row above the line: ours too.
- Chord type apart from the text, smaller, with its own colour, set per box (FreeShow, ProPresenter, ChordPro); shrinking with the
  text and counted in the fit (FreeShow).
- A wide chord: FreeShow moves the next chord and loses the syllable; ChordPro pushes the text apart. A singer and a guitarist both
  read the syllable, so we push the text apart.
- Wrapping, translations and the end of a line are drawn by nobody we could read well: ours to decide and to measure. FreeShow's
  bug says the chord must follow its letter onto the next line.
- The next slide's chords count as much as the current's (ProPresenter's layout; Proclaim's complaint).

## Borrowed
| Idea | From | Where |
| --- | --- | --- |
| Current and next slide, each a box of its own size; several layouts, one per stage screen | ProPresenter, FreeShow, Proclaim | LAY-06 |
| The next item's title beside its first slide | OpenLP; asked for in Proclaim | LAY-06 |
| The label of the live part | ProPresenter | LAY-06 |
| The order of the parts with the live one marked | OpenLP | LAY-06 |
| The item's note on the stage | OpenLP, ProPresenter | LAY-06, SVC-04 |
| Chords per box, never to the audience, from `[G]` in the text | FreeShow, ChordPro | LAY-06, SNG-13 |
| A message for the stage alone | EasyWorship, Proclaim, ProPresenter | LAY-06, LIV-12 |
| A chord on the letter after it, on a row above the line | ChordPro, FreeShow | LAY-06 |
| Chord type set per box, smaller, shrinking with the text | FreeShow, ChordPro, ProPresenter | LAY-06 |
| A wide chord pushes the text apart | ChordPro | LAY-06 |
| Chords on the next slide too | ProPresenter; missed in Proclaim | LAY-06 |
