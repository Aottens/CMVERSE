# CMVERSE — Ideas inbox

The owner drops ideas in chat, in any form. Claude records each one here with an id, proposes a phase and the module it
belongs to, says what it touches now, and asks the owner to confirm the phase. An idea is **not** a commitment and gets no
acceptance criteria until its phase is planned. Status: new, triaged, specced, backlog, done or rejected (with the reason).

Every `### IDEA-nn` section has a row in the table (`scripts/check-tracking.py`). The idea this project comes from is
IDEA-87 in CMDMX's `IDEAS.md`.

## Ideas

| Id | Idea | Status | Phase | Module |
| --- | --- | --- | --- | --- |
| IDEA-01 | Music during a service: playlists, from Spotify or of our own | new | 2 (proposed) | MED, SVC |

### IDEA-01 — Music during a service (2026-12-17)
**Owner's words:** "idee, spotify integratie voor in service muziek afspelen, of specifieke playlists binnenhalen".
**Research (2026-12-17):**
- Spotify's [developer policy](https://developer.spotify.com/policy) (the text effective 7 January 2027) forbids what playing it inside
  CMVERSE needs: no sound synchronised with a slideshow or video, no mixing or overlapping with other sound, no link
  with another service's lyrics, no products aimed at businesses. It names no churches: (?). Spotify itself is for
  [personal use](https://support.spotify.com/us/article/spotify-public-commercial-use/) only and points to Soundtrack for the rest.
- The same policy does let a user take the metadata of their own playlists, so the list of titles, to another service.
  Without Spotify's approval such an app has at most
  [five users](https://developer.spotify.com/documentation/web-api/tutorials/february-2026-migration-guide).
- ProPresenter plays [playlists of its own](https://renewedvision.com/blog/how-to-trigger-an-audio-playlist-in-propresenter-7) from audio
  files, started by a slide or an action. A link with Spotify was not found; its maker
  [advises against](https://renewedvision.com/blog/live-stream-music-what-music-streaming-app-should-i-use) such apps for an audience.
- [Soundtrack](https://api.soundtrackyourbrand.com/v2/docs) (paid, made for public places) can be controlled by another program,
  and [takes over](https://encoresupportcenter.freshdesk.com/support/solutions/articles/158000426894) public Spotify playlists. Price, and whether a
  church can subscribe: (?).

**Triage:** three parts, the first worth having without the others.
1. **Playlists of our own,** from audio files: an item in the service that plays in order or shuffled, in a loop, fades out on Go
   or at a time, and goes to the chosen sound device. Module MED and SVC, on top of VSA-07's sound.
2. **Soundtrack** as a source: start, stop and choose a playlist from the service. Module LNK.
3. **Titles from a Spotify playlist,** matched to our own files. Little gain while five users is the limit.

Playing Spotify inside CMVERSE: advised against, for the reasons above.
**Touches now:** MED-01 names images and video only; VSA-07 should not make audio files hard to add. Nothing else.
**Open questions:** is it for before and after the service, or under moments in it too? Where does that music come from
now? Does the venue's licence cover recorded music (Buma and Sena in the Netherlands)?
