# engine — State

What is true now, for the next build. History is in git.

## Now
- `cmverse-core`: `model.rs` (song, service, look, layout), `scene.rs` (`scene()`, the live state), `show.rs` (`Show`: the
  running service, its commands). No I/O, no clock: time comes in as milliseconds.
- `Show` computes scenes from a copy taken at the last live command (`DECISIONS.md`, 2026-12-16). Only live commands write it.
- `cmverse-daemon`: one `Show` behind the contract of `INTERFACE.md`. `main.rs` (arguments, the file, the main loop), `server.rs`
  (connections), `state.rs` (the JSON out and in).
- The main loop owns everything and never waits: each app has a thread that reads, one that writes and a queue of 64 messages. An app
  whose queue is full is let go.
- `tests/scenarios/*.json` at the root of the repo are replayed by `cmverse-core/tests/scenarios.rs`; the daemon's tests run the
  real program on `cmverse-daemon/tests/service.json`. CI runs all of it on Linux, macOS and Windows.
- Try it: `cargo run -p cmverse-daemon -- --file cmverse-daemon/tests/service.json`.

## For the next builds
- Write log lines with `log()`: `eprintln!` panics when the process that started the daemon is gone.
- Nothing in the main loop may wait for a disk or a socket. Saving (VSA-01e) goes to a thread of its own, its failure
  back as an `Event`.
- VSA-01e, 01g: after a start the clock begins at 0 again; the core allows that. A new failure is a line in `state()`'s `messages`
  for as long as it is true.
- VSA-01f: `Show::screens()` and `Show::scene()` are what the output gets. `--file` and the output's contract are not
  in each other's way: the output may use the same server or its own.
- VSA-01g: there is no *Quit* command yet; the daemon stops when it is stopped from outside.
- VSA-03: no command that edits is in the contract yet. With the first one, `live.index` counts in the copy that is on air
  and no longer in the items the app sees; the core finds the place back in `Show::here()`.
- VSA-13: messages are English sentences, and the app speaks Dutch too (UI-16). `messages` has objects so that a code can be added.

## Not in the model yet
Breaking a part by what fits (VSA-04: now a part is one slide), the boxes that wait for their content (VSA-02d), a layout per item
kind (VSA-05), media, countdown and blank items (VSA-03, VSA-07), the other layers (VSA-06).

## Checks
`cargo test`, `cargo clippy --all-targets -- -D warnings`, `cargo fmt --check`.
