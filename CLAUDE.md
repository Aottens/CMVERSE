# CLAUDE.md — how to work in this repo

CMVERSE is a live presentation program for Mac and Windows, the Mac first: songs, slides, video and messages on every screen. It belongs to the
CMDMX family, looks like it, and runs complete without it.
Read `PROJECT.md`, `STATE.md`, `ARCHITECTURE.md` and `DECISIONS.md` before doing anything. A checkout can lag: the
session start prints `STATE.md` from `main`, and that one counts.
Talk to the owner in **Dutch**; write code, comments, specs and commits in **English**. The repo is public: no names,
addresses, song texts under copyright or details of a venue's network in it.

The harness is ported from CMDMX (`../ColourmotionDMX`). Where this file is silent, CMDMX's `CLAUDE.md` is the reference.

## The loop: spec → test → code → review

1. **Spec first.** Every feature has a spec in `specs/modules/<module>.md` with numbered acceptance criteria (`SNG-01`,
   `OUT-03`, …). No code for a criterion that has no number. If the spec is missing or unclear, write or extend it. The
   owner answers choices and does not approve whole specs (gate 1, `specs/modules/choices.md`): the `spec-reader` agent
   reads the text, you mend it, then put at most three questions in plain Dutch; only what depends on an answer waits for it
   (CHO-12). No card only when neither an operator nor, in how we work together, the owner notices anything (CHO-01).
   A PR that changes a criterion has `## Choices` (checked). Before writing criteria, judge whether field research is needed
   (`specs/modules/research.md`); a `specs:` PR names its research file, or says why none was needed, under `## Research`.
2. **Test second.** Each criterion gets a test carrying its id in the test name (`fn sng_04_search_…`), or a scenario
   file `tests/scenarios/<id>-*.json`. Write the failing test before the implementation. Drawing is tested on pictures
   the output renders to memory, against measured pixels, not on a person's eye alone.
3. **Code third, by a Sonnet subagent.** The main session writes spec and failing tests; a Sonnet subagent
   (`model: sonnet`) writes the smallest change that turns them green; the main session reviews the diff before it goes
   to the owner. Run the gates below.
   **Then the hand check, driven by Claude.** What the tests cannot do (dragging with the mouse, menus, keys, a window
   or sheet opening, how slow or clear it feels) is checked by hand in the same build, before the PR. Claude drives the
   app itself with computer use, started with `scripts/try.sh window` (never full screen without asking the owner),
   through a checklist in `tests/manual/`, and writes the run to `tests/manual/runs/<date>-<build>.md`: each step ticked
   with what was seen, numbered *Stap n/total*. Its open points end in `→` a `FIX-nn` row or an IDEA, as in step 5. The
   last build of a block also runs a hand check of the whole block. Only what needs a second display, projectors, SDI
   or a venue is left to the owner (gate 3).
   **Then show it.** A build that carries out a choice shows the owner each situation of that card as it now works, in
   pictures in chat; its PR is a draft until the owner has said that it is right (CHO-09).
   Shortly before every release or trial version an independent operator tries it: the skill `operator`
   (`specs/modules/operator-run.md`). Its findings are fixed before the tag (ARV-14); the owner says what goes first.
4. **Review.** One branch and one PR per build. Claude reviews it on GitHub and the risk gate gives it a lane
   (`specs/modules/autoreview.md`): a green PR merges by itself once the required checks pass, when the repository
   variable `AUTOMERGE` is `on` (the owner's switch; off until ARV-16's five shadow PRs); otherwise the owner reviews
   and merges (gate 2). What needs projectors, SDI or a venue ships with a checklist in `tests/hardware/` that only the
   owner can tick (gate 3).
5. **Close the loop.** Update root `STATE.md`, `BACKLOG.md` and `README.md` in the same PR. The README stays one screen,
   at most 100 lines; `## Status` is rewritten, never appended to: at most 8 lines of at most 120 characters, no version
   numbers, and it names BACKLOG ids that are still open. A decision made along the way goes in `DECISIONS.md` (and an ADR
   if it is structural). **Merged = done:** the PR sets its own `BACKLOG.md` row to `done (date, #PR)`, or
   `gate3: <checklist path>` when only the owner's run is left. Open points found in a run go under `## Open points` in
   the run file, each ending in `→` its backlog row, IDEA or checklist. Root `STATE.md` is the handoff, not a log:
   rewrite it, never append (`specs/modules/tracking.md`). `scripts/check-tracking.py` checks this in CI; the owner sees
   the state live with `scripts/dashboard.py`.
   **Every PR description has a `## Tracking` section** with the output of
   `scripts/check-tracking.py --summary origin/main`. Before `gh pr create`, run it with the planned title and body:
   `PR_TITLE="…" PR_BODY="$(cat body.md)" scripts/check-tracking.py`.
6. **Clean up after the merge.** In the checkout on `main`:
   `git fetch --prune && git branch -vv | awk '/: gone]/ && $1 != "+" {print $1}' | xargs git branch -D`.

Use the `project-orchestrator` agent in `.claude/agents/` for pre-flight and post-flight checks.

## Gates (run before every PR)
- `scripts/test_tracking.py`, `scripts/test_risk_gate.py`, `scripts/check-tracking.py`.
- Once there is code: `cargo test`, `cargo clippy --all-targets -- -D warnings`, `cargo fmt --check` in
  `subprojects/engine`; the same three in `subprojects/output`; `swift build` and `swift test` in `subprojects/app`.

## Builds: what goes together

A build is one session, one branch and one PR. It holds one task or a few that belong together. Builds are
written by lighter models, so the aim is a faster flow without a build outgrowing what one brief can carry.
When a batch gets its build tasks, the main session proposes the builds in `BACKLOG.md`, in a `Builds:` line
above the table, and the `spec-reader` checks them with the spec. Look critically: a task standing alone needs a
reason too.

- **Together** when the tasks are one behaviour across layers, one needs the other, or they change the same code.
- **Apart** when one may have to be reverted alone, when they share nothing, or when it holds a gate 3 run
  that would keep the rest from being done.
- **Size:** at most three tasks and at most one of them M. An L or XL is a build of its own.
- **Context:** each task gets its own Sonnet subagent with its own brief: criteria ids, failing tests, the
  files to read and what the task before it left. If a brief cannot stay that short, split the build.
- **Quality:** one commit per task, so a task can be reverted alone. The main session runs the tests and reviews
  each task's diff before the next subagent starts.
- **Stop:** when a task turns out larger than its size or a review finds a real defect in the approach, ship what
  is done and move the rest to the next build, with the `Builds:` line changed in that PR.

## Fixes from reviews

What the session does with the risk gate's lane once its PR is open (`specs/modules/autoreview.md`):
- **Green** merges by itself when `AUTOMERGE` is `on` (ARV-10); with it off, say in chat that it would have, and the
  owner merges. Never turn `AUTOMERGE` on or change repo settings yourself.
- **Amber** (ARV-11): fix the confirmed findings in the same PR, each fix with a test carrying the id of the criterion
  it broke, and push; review and gate run again. At most two fix rounds; a third review with findings is red. A fix
  that needs a criterion changed is not made: the PR goes red with that question for the owner. An amber whose only
  reasons are `not recorded` is cleared by recording, not by a fix.
- **Red** (ARV-12): record the findings first, then tell the owner in chat with the gate's reasons; the owner merges.
- **Not reviewed** because a finding lies outside the diff (ARV-19): re-run the review (`gh run rerun <id>`), never
  record it.
- **Record** (ARV-13) every finding the PR does not fix, whatever its lane, before it merges: a `FIX-nn` row under
  *Fixes from reviews* in `BACKLOG.md` with the finding, its `file:line`, the criterion, the PR, and `plausible` or
  `blocker` when it is one; a finding whose fix needs a criterion changed goes under *Owner to decide* in `STATE.md`.
  A finding the PR fixes in `BACKLOG.md` or `STATE.md` is a `FIX-nn` row already `done`.
- **New functions before small fixes** (ARV-14): a `FIX-nn` row is built at once only when, in normal use, it puts something
  wrong on a screen or loses a picture or text, when it blocks the version for the desk, or when it troubles the owner. The rest is
  built before the next release or trial version: functions in, operator run and tests, every open row fixed, then the tag. None moves
  on to a later version without the owner's word for that row. At most three rows per build, one build after another, without
  asking the owner, each in its own session, branch and PR. A `plausible` row is checked against the code first; one that is no defect closes `done (<date>, not a defect)`.
- **The same place twice** (ARV-21): a second finding or fix on the same function or behaviour, also over PRs, stops the
  patching, before ARV-11's second round. Write down what the design has to guess and which design needs no guess, and
  bring that to the owner as a choice. Its row has `**design**`, which makes the lane red.

## Ideas intake
The owner drops ideas in chat. Record each one in `IDEAS.md` (id, intent, proposed phase, module, what it touches now,
open questions) and ask the owner to confirm the phase. No criteria or code for an idea until its phase is planned.

## Show-proof rules (non-negotiable)
- **The screens never go dark or show the desktop by accident.** On any error the output keeps its last picture, keeps
  running and says so once. Only the operator's *Black*, *Logo* or a clear takes a picture away.
- No `unwrap()`, `expect()`, `panic!`, `todo!` or indexing that can panic in the engine or the output outside tests; the
  clippy lints of CMDMX are set at crate level. In Swift: no force-unwrap, no `try!`, no
  `fatalError`, no unchecked index.
- Errors are values, shown to the operator as one warning in plain words.
- Nothing on the main thread of the output waits for disk, network, NDI or DeckLink.
- The core is deterministic: time comes in as a parameter.
- What is on screen is never changed by editing, searching, importing, syncing or opening a window. Only by a live
  command (`live.md`).
- The library is written in transactions and backed up every day; no import changes an existing song without asking.

## Architecture constraints
- The app contains no presentation logic: slide breaks, arrangements, looks and what is live are the core's.
- In the engine the daemon is the only crate with I/O. Core, import and control are pure.
- CMVERSE runs on Mac and Windows in the end (ADR-004). What only one system has sits behind a small piece of its own; the
  core, the contracts and the files name none of it.
- CMVERSE is built like CMDMX: the same kinds of parts, languages and tools. No platform or toolkit that CMDMX does not have
  without the owner's word (ADR-004).
- The output draws scenes; it does not know songs or services.
- CMVERSE never needs CMDMX, the internet or an account to run a service.
- ProPresenter is the behavioural reference for how an operator works; CMDMX for how it looks and handles. When in doubt,
  compare what other programs do first (`specs/modules/research.md`), before inventing a rule or asking the owner; then
  write the behaviour down as a numbered criterion before implementing it.

## Toolchain notes
- Rust stable, edition 2021. The app is Swift: Swift Package Manager, no `.xcodeproj`; Xcode is on the owner's Mac, so
  `swift test` works here and on CI's macOS runner, unlike in CMDMX.
- NDI and DeckLink SDK files live in `vendor/`, fetched by a script, never committed.

## Commit style
`<area>: <imperative summary>`, e.g. `core: break a part into slides (SNG-06)`. Reference criterion ids in the body. One
commit per task, one build per PR.
