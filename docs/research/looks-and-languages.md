# Research: looks and two languages

Read 2026-12-19 by three research agents (web search and the pages linked), for LAY-04, LAY-05, LAY-09 and LAY-11. In our own
words. **(?)** marks what no page confirmed. The support sites of EasyWorship and Proclaim refused to be read: what is said of
them comes from search results and the EasyWorship blog. ProPresenter's pages were read through a tool that summarises them.
Resolume Arena, MadMapper and Millumin are left out: they show no song text in two languages and have no looks of this kind.

## Two languages
- **ProPresenter 7:** no translation of a song. A Bible can be shown in several translations, each in a box of the theme
  ([multi-translation](https://webflow.renewedvision.com/blog/using-bibles-and-multi-translation-scripture-in-propresenter-7)).
  For songs churches put a second box on every slide, by hand or with tools of others
  ([example](https://github.com/dimjer/propresenter-bilingual-songs)); a look can give a screen a theme that shows one of the two (?).
  Line by line: only typed by hand (?). Two boxes fit each by itself, so the languages may get different sizes (?).
- **EasyWorship 7:** no second language; staff say to type it into the same song and format it by hand
  ([forum](https://support.easyworship.com/support/discussions/topics/24000004440)). The second output cannot be given the other
  language (?).
- **Proclaim:** not supported; both languages are typed into one item, told apart by colour or by boxes side by side
  ([article](https://support.proclaim.logos.com/hc/en-us/articles/19864610222733-How-Do-I-Use-Proclaim-In-Another-Language)). Users
  call it too much work for songs, and one church says it would leave for it ([forum](https://community.logos.com/discussion/257010/two-bible-versions-on-1-slide)).
- **FreeShow:** blocks marked with a language in the song text, put in boxes or on outputs of their own; it needs setting up and
  locking a language to a box did not work for one user ([issue 2767](https://github.com/ChurchApps/FreeShow/issues/2767)).
- **OpenLP:** none; a wish since 2013 ([bug](https://bugs.launchpad.net/openlp/+bug/1153566)), with ideas: combined slides, a key
  that steps through the languages, a region per language.
- **Quelea:** translations in the song, one tab per language; per item one is chosen. Shown line by line only, the translation
  smaller and slanted, styled in the theme ([docs](https://quelea-projection.github.io/docs/Translations)). The complaint: it
  cannot be shown as a second block under the first ([forum](https://quelea.discourse.group/t/translation-in-separate-paragraph/256)).
- **Holyrics:** a translation per slide; for each output the original, the translation or both; both as two blocks or line by
  line, the translation with a style of its own ([tips](https://holyrics.com.br/tips/multiple_languages.html)).
- **VideoPsalm:** two songs linked in the service; the first song's font for both (?).
- **OpenLyrics** (the format CMVERSE imports): a verse is repeated with the same name and another `lang`, so the translation is
  per part and its lines may be more or fewer ([format](https://docs.openlyrics.org/en/latest/dataformat.html)).
- **Not found anywhere:** what happens when the two have a different number of lines, and whether both languages keep one size.

## Looks and a layout per kind
- **ProPresenter 7:** a look is a grid, the layers as rows and the screens as columns; each screen shows or hides each layer and
  may get another theme for the slide ([looks](https://support.renewedvision.com/hc/en-us/articles/360041407174),
  [blog](https://renewedvision.com/blog/using-looks-with-multiple-screens-in-propresenter-7)). A look is made live from its window,
  the menu, a macro, the API or a slide's action, and stays until another one is made live; *Default* is one too. Since 7.15 a
  look change fades with a time per look, 0 is a cut ([look transitions](https://support.renewedvision.com/hc/en-us/articles/23571612793619-Using-Look-Transitions)).
  No theme per kind of item (?). The lower third on the stream beside full text in the room is one look with another theme for
  the stream's screen.
- **EasyWorship 7.3:** one second output with its own default theme per kind: song, scripture, presentation
  ([blog](https://easyworship.com/blog/easyworship-7-3-alternate-output)). Changing it live: not found (?).
- **Proclaim:** virtual screens (slides, confidence, notes, other content), each with a default template per kind of item, and an
  item may bring its own ([smart media](https://support.proclaim.logos.com/hc/en-us/articles/19864271009805-Smart-Media),
  [confidence](https://support.proclaim.logos.com/hc/en-us/articles/19864203176845-Custom-Confidence-Templates)).
- **FreeShow:** a style per output: background, at most so many lines (2 for a stream), each layer on or off, another template
  ([styles](https://freeshow.app/docs/styles), [output](https://freeshow.app/docs/output)). Defaults per kind: not found (?).
- **OpenLP, Quelea:** a theme for the whole, per service and per song; Quelea has a default for songs and one for the Bible
  ([themes](https://quelea-projection.github.io/docs/Themes)). Nothing per screen (?).
- **What comes with a new install:** ProPresenter has a *Default* look; what is in it, and which themes any of them bring, was not
  found (?).

## Our reading
- Nobody has two languages well: the ones that have it (Quelea, Holyrics, FreeShow) store the translation per part or slide, and
  a screen chooses what it shows. Holyrics alone offers both ways of showing them; Quelea's users ask for the one it lacks.
- Keeping both languages at one size, and a rule for unequal lines, is ours: found nowhere.
- A layout per kind of item is EasyWorship's and Proclaim's; a look per moment that stays until another is ProPresenter's.

## Borrowed
| Idea | From | Where |
| --- | --- | --- |
| A translation per part and language, as OpenLyrics stores it | Quelea, OpenLyrics | SNG-02, LAY-04 |
| Each box: first, second or both; both line by line or as two blocks, each with its own type | Holyrics, Quelea | LAY-04 |
| A layout per kind of item for each screen | EasyWorship, Proclaim | LAY-05 |
| Layers on or off per screen in a look; the look stays until another; a fade per look, 0 a cut | ProPresenter, FreeShow | LAY-05 |
