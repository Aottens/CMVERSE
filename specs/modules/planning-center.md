# Module spec: Planning Center (PCO)

Owner: `cmverse-import` (a plan to a service, pure), `cmverse-daemon` and `subprojects/editor` (the connection).
Status: **approved** 2026-12-16 (SPC-01, #1). Phase 2. Research: `docs/research/sharing-and-planning.md`.

## Purpose
The plan is made once, in Planning Center, and is the service in CMVERSE. Also when the plans are not tidy.

## Criteria
- **PCO-01** **Connecting** is signing in at Planning Center in the browser. The key is kept in the Mac's Keychain or
  Windows' own store, never in the library folder. *Disconnect* removes it. CMVERSE works complete without it.
- **PCO-02** **Reading only.** CMVERSE changes nothing in Planning Center and asks for nothing about people.
- **PCO-03** **A plan becomes a service** (SVC-01): the items in their order with title, key, length and notes; songs, headings,
  media and the rest each as their kind. *Borrowed:* ProPresenter. Tests `pco_03_…` on recorded, made-up plans.
- **PCO-04** **The right song** is found by an earlier choice, then the CCLI number, then title and author. When it is not
  sure, CMVERSE asks once with the candidates and remembers the answer for everybody (it is part of the song).
  Tests `pco_04_…`.
- **PCO-05** **The library's text wins.** A song that is in the library is never changed by a plan. A song that is not can be
  made from the words in Planning Center, when they are there, and is marked to be looked at. Tests `pco_05_…`.
- **PCO-06** **The order of the parts** comes from the item, else from its arrangement, as an arrangement for this service
  (SNG-03). Labels are understood in English and Dutch; one that the song does not have is named. Without an order the
  song's *Standard* is used. Tests `pco_06_…`.
- **PCO-07** **Changes** are looked for when the service is opened, every 5 minutes, and with a button. CMVERSE shows what
  differs and the user takes it over, all or per item. What was added or set here stays. Once live, nothing is taken over
  without a click (LIB-11). Tests `pco_07_…`.
- **PCO-08** **Untidy plans.** No plan stops the import. A song typed as plain text is offered as a song, a double one or an
  item without a title is named, and rules of the church fill in the rest: *an item with "sermon" in its title gets the
  look Sermon*. Rules are made from an example, with one click. Tests `pco_08_…`.
- **PCO-09** **Without internet,** or when Planning Center does not answer, the last plan stays, with its time. A service never
  waits for it. CMVERSE keeps to the limit on requests that the answers name. Tests `pco_09_…`.

## Not now
Writing back (what was sung, new songs), teams and schedules, its live and timing pages.
