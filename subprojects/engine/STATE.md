# engine — State

What is true now, for the next build. History is in git.

## Now
- `cmverse-core`: `model.rs` (song, service, look, layout), `scene.rs` (`scene()`, the live state), `show.rs` (`Show`: the
  running service, its commands). No I/O, no clock: time comes in as milliseconds.
- `Air` (`show.rs`) is that copy: `Show::air()` is what is on, `Show::ahead()` what the next Go will make of it.
- `Show` computes scenes from a copy taken at the last live command (`DECISIONS.md`, 2026-12-16). Only live commands write it.
- `cmverse-daemon`: one `Show` behind the contract of `INTERFACE.md`. `main.rs` (arguments, the file, the main loop), `server.rs`
  (connections), `state.rs` (the app's JSON), `output.rs` (the output's JSON), `save.rs` (`live.json`, on a thread of its own).
- Every event ends in one place of the main loop: the saver, then the outputs, then the apps each get what changed for them.
- After a start `LiveState::black` is set and every screen is empty until a live command works (ENG-08), unless the first answer of an
  output shows the saved place or the Go after it: then `Show::keep()` or that Go, and nothing changes on screen (ENG-06, `found()`).
- `watch.rs` has a thread of its own: with `--output` it starts the output, again when it stops, and stops it on `quit` (INTERFACE.md,
  *The watch*). The main loop tells it how many outputs are connected; it tells the main loop its lines and `Done`.
- `examples/fake_output.rs` is a fake output program for `tests/watch.rs`; all of `cargo test` builds it.
- The main loop owns everything and never waits: each app has a thread that reads, one that writes and a queue of 64 messages. An app
  whose queue is full is let go.
- `tests/scenarios/*.json` at the root of the repo are replayed by `cmverse-core/tests/scenarios.rs`; the daemon's tests run the
  real program on `cmverse-daemon/tests/service.json`. CI runs all of it on Linux, macOS and Windows.
- Try it: `cargo run -p cmverse-daemon -- --data target/try --file cmverse-daemon/tests/service.json`. Without `--data` it saves
  in the place of the real CMVERSE.

## For the next builds
- Write log lines with `log()`: `eprintln!` panics when the process that started the daemon is gone.
- Nothing in the main loop may wait for a disk or a socket. What does, gets a thread of its own and comes back as an `Event`.
- After a start the clock begins at 0 again; the core allows that. A new failure is a line in `state()`'s `messages` for as long
  as it is true.
- VSA-01h: the output must stop on `{"type": "quit"}` and not start the daemon again; today it calls that a message it cannot read. Two outputs
  on one display are possible when an old one connects later than a second after a daemon's start; a lock in the output ends that.
- VSA-14: the bundle gets the output, and then a place the daemon knows without `--output`.
- The types of the contract with the output are in `cmverse-core/src/contract.rs`, used by both programs. The real output is tried with this daemon in
  `../output/cmverse-output/tests/live.rs`; the fake one in `cmverse-daemon/tests/common/mod.rs` is for what a real one never does.
- VSA-06: *Restore* (LIV-07) after a start: a live command that takes `black` away and leaves the slide. Until then a click on the live
  slide does it, or Go for the next one. *Black* and *Logo* (LIV-08) are per screen, so `black` becomes that.
- VSA-03c: no command that edits is in the contract yet. With the first one, `live.index` counts in the copy that is on air
  and no longer in the items the app sees; the core finds the place back in `Show::here()`.
- VSA-13: messages are English sentences, and the app speaks Dutch too (UI-16). `messages` has objects so that a code can be added.

## Not in the model yet
Breaking a part by what fits (VSA-04: now a part is one slide), the boxes that wait for their content (VSA-02d), a layout per item
kind (VSA-05), media, countdown and blank items (VSA-03, VSA-07), the other layers (VSA-06).

## Checks
`cargo test`, `cargo clippy --all-targets -- -D warnings`, `cargo fmt --check`.
