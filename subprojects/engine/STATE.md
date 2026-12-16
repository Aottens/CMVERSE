# engine — State

What is true now, for the next build. History is in git.

## Now
- `cmverse-core` only: `model.rs` (song, service, look, layout), `scene.rs` (`scene()`, the live state), `show.rs` (`Show`: the
  running service, its commands). No I/O, no clock: time comes in as milliseconds.
- `Show` computes scenes from a copy taken at the last live command (`DECISIONS.md`, 2026-12-16). Only live commands write it.
- `tests/scenarios/*.json` at the root of the repo are replayed by `cmverse-core/tests/scenarios.rs`.

## For VSA-01c (the daemon)
- One `Show`; every command goes through `Show::apply(now, command)`. An `Err` is a sentence for the operator and changed
  nothing; an ignored second Go is `Ok`.
- `now` must come from a monotonic clock. One that starts again with the daemon is fine.
- `Show::next()` says what Go will bring, or why it brings nothing. A look that is gone is said by Go itself.
- `Command` has no serde yet: the contract with the app decides its form.
- `INTERFACE.md` is written there.

## Not in the model yet
Breaking a part by what fits (VSA-04: now a part is one slide), type and the other boxes (VSA-02, VSA-05), a layout per item
kind (VSA-05), media, countdown and blank items (VSA-03, VSA-07), the other layers (VSA-06).

## Checks
`cargo test`, `cargo clippy --all-targets -- -D warnings`, `cargo fmt --check`.
