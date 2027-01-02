# Module spec: the operator run (OPR)

Owner: the project skill `.claude/skills/operator/`, `scripts/check-tracking.py` (OPR-16). Tests: `scripts/test_tracking.py`.
Ported from CMDMX's `ld-review.md` (LDR) and shortened, 2026-12-29.
Status: asked for by the owner 2026-12-29; choices by the owner 2026-12-29 (OPR-06, 08, 15), text checked by the spec reader.

Tests check what we wrote down, reviews read the code against the same criteria, and the hand check is driven by who built it. None of
them sees CMVERSE as a newcomer does. So an independent operator, a fresh agent that knows only what a user knows, gets a venue and a
goal and tries to reach it. Where it gets stuck is the finding.

## Definitions
- **Operator:** the persona of OPR-04, played by a fresh agent with only the brief of OPR-01.
- **Orchestrator:** the session that runs the skill: it prepares the build, starts the operator, judges the goal, cleans up and writes the run file.
- **Finding:** one place where the operator got stuck, could not find something or got a result it did not expect.

## Independence
- **OPR-01** **The brief** holds only the persona, one scenario, the note of OPR-06 and the house rules, in a user's words. It names no file of
  the repo and holds nothing from code, specs, backlog, decisions or earlier runs, and no id.
- **OPR-02** **What it sees** is the app and the note, no other file. Its report lists every file it opened and what it knew of CMVERSE
  beforehand; what is outside its folder or its brief is named in the run file as a breach.
- **OPR-03** **A session of its own,** started in an empty folder outside the repo, on the main model. A subagent will not do: it gets this
  repo's `CLAUDE.md`, the last commits and the memory with it (tried on 2026-12-29; CMDMX's LDB-03). If such a session cannot be
  started, a subagent does the run and the run file says so under *Safety*.
- **OPR-04** **One persona,** fixed text, so runs can be compared: an experienced volunteer or freelance operator who runs ProPresenter most
  weeks, knows EasyWorship too and has never seen CMVERSE. It also says what CMVERSE does better.
- **OPR-05** **A goal, not steps.** A scenario says what the room must see, in a venue's words. It names no menu, page, button or shortcut. The operator
  reports in the same plain words: what it wanted, what it tried, where it looked, what happened, what it expected.
- **OPR-06** **The note** stands in for the manual until there is one (VSA-14), as a colleague would leave it at the desk: what is ready, and what is
  not in this version yet. It does not say how anything is done. The orchestrator checks it against `STATE.md` before each run. (Owner,
  2026-12-29: known gaps are told beforehand.) With a manual the operator gets the manual of the build as well.

## Scenarios
- **OPR-07** **Files.** `.claude/skills/operator/scenarios/<name>.md`: the venue, what is ready, the goal and the time box; under a `---` line, for the
  orchestrator only, how the goal is checked. They start from one prepared service (`service.json`). Songs are made up, no venue is named. A
  scenario that needs what is not built stands in `waiting.md` with the task it waits for, and becomes a file when that task is done.
- **OPR-08** **How many.** A run before a tag does at least two, at least one of them not in the run before. The first run on `main` does two (owner,
  2026-12-29): `sunday-service` and `song-words`. Each has a time box in minutes and in tool calls; a goal not reached within it is a finding,
  unless the operator's tools were in the way: then the run file says so and it gets no row.

## Safety (non-negotiable)
`run.sh` in the skill does these; nothing of a run is started or stopped by hand.
- **OPR-09** **Its own engine,** on the first free port from 7470, with its own library, copies and logs in a new folder under `/tmp`. It passes
  `--data`: without it the library goes to `~/Library/Application Support/CMVERSE` and the daily copies to `~/Documents/CMVERSE`. It does
  not start while something listens on 7330, where the owner's own CMVERSE is.
- **OPR-10** **An output that has no window.** It draws to files (`--memory`), and the operator sees the screens in the app. So nothing can go full
  screen, whatever is clicked. The trial window of `scripts/try.sh window` is not safe enough: an output that is given a display on the
  Screens page goes full screen there all the same.
- **OPR-11** **Its own app:** a copy with its own bundle id, so its settings are its own, and without the engine inside, so that it starts none on
  the owner's library. Its port is in the copy itself: opened again in whatever way, it goes to the run's engine or to none.
- **OPR-12** **Clean up.** Every program that was started from the run's folder or from the app copy is stopped by its pid, and no other. The app copy
  and its settings are removed. The script checks that the port is free and that the settings and the files of the owner's CMVERSE are as they were.
  The folder goes after the run file is written.
- **OPR-19** **The whole screen** (the Mac's own, for a menu that background control cannot open) only with the owner's yes for that run,
  asked by the orchestrator beforehand, and per step: the operator says which step, touches CMVERSE alone, and gives it back after it.
  Without the yes those steps are written down and left. The owner is near the Mac during a run.

## Output
- **OPR-13** **Judged afterwards.** The orchestrator does not touch the app during a scenario. Then it checks the goal itself, in the run's library, in the log
  of what was live and on a screenshot: *reached*, *partly* or *not reached*, whatever the operator says.
- **OPR-14** **The run file:** `tests/manual/runs/<date>-OPR-<version or commit>.md` with the sections `## Build`, `## Scenarios`, `## What the operator tried`,
  `## Where it got stuck`, `## What it could not find`, `## Manual and app disagree` (the note counts as the manual), `## Tried by the owner`
  (OPR-20), `## Safety` and `## Open points`. It quotes the operator; a section with nothing in it says `- none`.
- **OPR-15** **Into the backlog** (owner, 2026-12-29). What kept the operator from the goal, or took it a way round, gets a `FIX-nn` row of its own, with
  `file:line`, the criterion and a proposal. All small points of a run stand together in one row; the run file has the details. What a
  planned task or an open row holds already goes to that one. What no criterion speaks of is no defect: it goes to `IDEAS.md` or on a
  card, never in a `FIX-nn` row. The run repairs nothing. The run file and its rows are one PR, and the
  owner gets the findings in chat, in Dutch, a plain line each, the worst first.
- **OPR-16** **The check.** `scripts/check-tracking.py` fails a run file with `-OPR-` in its name that lacks a section of OPR-14.

## The owner tries what is in doubt
- **OPR-20** **A short run by the owner** (owner, 2026-12-30), after the operators, on only those points where the run cannot tell whether CMVERSE or the
  operator's tools were in the way, or that only a person can judge in the app's window. What the code or a test answers is not asked, and what
  needs a real screen goes to `tests/hardware/`. The rest of this criterion is the session's choice, told to the owner that day:
  - At most five points, about five minutes together; with more, first those that kept an operator from the goal. Each is a goal in a user's words, says where it
    starts, and can be done and judged without the others. The owner gets the goals in chat, without the way to them or why they are in doubt.
  - The owner does them in a test copy (OPR-21). On a later commit than the run's, the run file names it, and a point that the change answers goes.
  - It shows that a person can do it, not that a newcomer finds it, and the scenario's verdict (OPR-13) stays.
  - The run file has the points and what was seen under `## Tried by the owner`. What still gets stuck goes where OPR-15 says. When the run's PR
    has merged already, a small PR of its own fills this in.
  - A point that is not tried yet holds no build. It holds the tag, until the owner tries it or lets it go.

- **OPR-21** **A test copy for the owner's own Mac** (owner, 2027-01-02). What the owner tries by hand comes as one file to install on their own Mac, so that
  building goes on meanwhile and no screen is shared. `scripts/test-copy.sh` makes a DMG of the commit that is checked out: *CMVERSE Test*, with the engine, the
  output and the prepared service inside. It has its own bundle id, its own port (7480) and a library per commit under
  `~/Library/Application Support/CMVERSE Test`, so it runs beside a CMVERSE that is installed there, and its output has no window (OPR-10). It is sent to the
  owner in chat and published nowhere. It is not notarised: the owner allows it once in *Privacy & Security*. The owner says in chat what happened,
  with the commit in the file's name; what was found is written up as OPR-20 and OPR-15 say. What needs a real screen is not for this copy.

## Its place
- **OPR-17** **When:** shortly before every release or trial version, when its functions are in, and on `main` when the owner asks. What it finds is
  repaired before the tag, with the other open rows (ARV-14; owner, 2026-12-30). So the tag goes on a later commit than the run's: the repairs get a hand
  check, and a second run only when the owner asks (the session's choice, told to the owner 2026-12-30). Until there is a
  DMG (VSA-14) the skill builds that commit itself. The owner may send out a repair that cannot wait before its run; the run then follows.
- **OPR-18** **Its rows are repaired before the tag** (ARV-14), and only the owner lets one stay open. The owner may say what goes first; without
  an answer the session takes the worst first (the session's choice). No check in CI holds a tag for it. It replaces no test, no hand check and no run of
  `tests/hardware/`, and ticks nothing there: a real screen, a projector and SDI are not seen in it.

## Not checked by CI
Everything but OPR-16 is a rule for the skill and the session that runs it; the run file and its PR show the result.
