# app — State

What is true now, for the next build. History is in git.

## Now
- The window shows what the daemon's state gives, and commands nothing. *Day* / *Night* is the only control that works; every other one
  is there, off, with *Not built yet* in its help tag.
- `Theme.swift` (colours, type, `off()`, `FlatButton`), `Words.swift` (every word on screen), `EngineState.swift` (the contract, and what the
  window shows of it as pure functions), `EngineClient.swift` (the connection), `DaemonLauncher.swift`, `MainScreen.swift` (`Zones`, status
  bar, rail), then a file per zone: `ServiceZone`, `SlidesZone`, `ScreensZone`, `BottomBar` (with the GO block). `Controls.swift`: the small parts.
- The daemon is started when the connection is refused and at no other moment. No pid file and no adopting, unlike CMDMX: one that runs
  is simply connected to, and it lives on when the app goes.

## Try it
- `scripts/try.sh` builds the app and the daemon and opens them on the engine's test service; `scripts/try.sh stop` stops both. What follows
  goes to the app: `--port 7461`, `-dayTheme YES`.
- `CMVERSE_PICTURES=<folder> swift test --filter WindowTests` writes what the tests saw as PNGs.

## For the next builds
- `LookTests` reads the sources: colours, fonts, `.opacity`, `.disabled` only in `Theme.swift`, literal words only in `Words.swift`, no `.plain`
  button (SwiftUI dims its label by itself, on top of UI-13's 30 %), no shadow, gradient or animation.
- URLSession drops a web socket that is silent for `timeoutInterval` and refuses messages over 1 MiB; both are set in `EngineClient`.
- The GO block's word is 24 points, as CMDMX's; UI-02 names 10, 12 and 16.
- VSA-03b needs from the contract: whether the service is saved (a failure is in `messages`), the state of each output (`output` is one for
  all, and the window does not show it yet), the song's key, which screen is the room (now the one called `room`), and what a part beside
  the arrangement says (now only its name is known).
- `black` (ENG-08): nothing is green or marked live, and the GO block and the screens say it. The GO block's top line keeps the place.
- VSA-03b: the live slide does not scroll into view yet, and past items are not dim (UI-07, UI-08).
- VSA-03d: the screens are text at its place, in a size that fits; the real pictures replace `ScreensZone.Picture`.
- VSA-13: VoiceOver names are there, but nobody has listened to them.

## Checks
`swift build`, `swift test` (about a minute: it draws some forty windows in memory), `scripts/bundle-app.sh debug`.
