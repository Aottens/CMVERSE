# Module spec: autoreview (ARV)

Owner: `.github/workflows/review.yml` (the review), `scripts/risk-gate.py` (the decision), the PR steps of a build
session in `CLAUDE.md`. Tests: `scripts/test_risk_gate.py`; `scripts/test_rerun_lost.py` for ARV-20.
Ported from CMDMX 2026-12-16 (owner: the same engineering harness). PR numbers, dates and IDEA ids before that day are CMDMX's.
Status: asked for by the owner 2026-11-13 (IDEA-57: "zoveel mogelijk handwerk automatiseren", then "ik wil het
gewoon zo gaan doen, ook voor dit project"). **ARV-01..17 approved by the owner 2026-11-13**, with the recommended
answer to every question under *Owner questions*. ARV-04, ARV-09, ARV-11..14 amended and ARV-18 added 2026-11-14 (owner: "bij oranje en
rood de problemen teruggeven aan het project, zodat het harnas ze bij een volgende stap meeneemt"), **approved by
the owner 2026-11-14**. ARV-01, ARV-03, ARV-05 and ARV-07 amended 2026-11-15 after eight PRs that were all red, some
for the wrong reasons (owner: "ja, alle vier"), **approved by the owner 2026-11-15**. ARV-03 and ARV-04 amended and ARV-19
added 2026-11-15 after #317, whose reviewers had not reported when the review returned (owner: "ja, bouwen"), **approved by the
owner 2026-11-15**. ARV-20 added 2026-12-22, after Mac jobs that found no machine made green PRs red (owner: "Ja, maak die PR").
ARV-14 amended and ARV-21 added 2026-12-29, asked for by the owner; text checked by the spec reader.
ARV-14 amended again 2026-12-30 (owner: "We moeten fixes ook niet doorschuiven!").

The owner reviews and merges every PR (gate 2) but cannot catch a defect by reading a diff (DECISIONS 2026-10-24).
A reviewer on GitHub that did not write the code, and a fixed rule that decides from its findings and the paths,
take over the PRs where a mistake is cheap, and keep the owner for those where it is not. This follows the practice
of November 2026: an agent may stop a merge but never decide one; the decision is code with tests, not a model's
judgement; sensitive paths never merge by themselves; the decision is made again at every push; every decision
stays readable afterwards (sources in IDEA-57).

## Definitions
- **Finding:** one defect the review reports: file, line, severity (`blocker`, `major`, `minor`), verdict
  (`confirmed` when checked against the code, `plausible` when not) and one sentence.
- **Impact:** how much a defect in a changed file can cost, `low`, `medium` or `high` (ARV-05).
- **Lane:** what happens to the PR: `green` (merges by itself), `amber` (the harness fixes or records it first) or `red` (the
  owner decides).
- **Shadow:** the gate decides and says so, but nothing merges by itself.

## Review on GitHub
- **ARV-01** Every PR from a branch of this repo gets a review by Claude on GitHub when it opens, at every push and
  when it leaves draft; a draft gets none. `anthropics/claude-code-action`, pinned to a commit SHA, follows
  `.github/review-prompt.md`: the steps of the code-review plugin's command (claude-plugins-official 9780cf4, v1.0.1,
  Apache 2.0) with `--comment`, so findings are inline comments on the lines concerned. The copy drops the plugin's
  first step, an agent that stops the review for a PR that is "automated", "trivial" or already commented on by
  Claude: here every PR is written by Claude and reviewed at every push, and that stop left #305..#307 not reviewed
  (amended 2026-11-15). It authenticates with the owner's `CLAUDE_CODE_OAUTH_TOKEN` secret.
- **ARV-02** The review looks for correctness against `CLAUDE.md` (show-proof rules, architecture constraints) and
  the criteria the PR names, not for style, and gives every finding a severity and a verdict.
- **ARV-03** The review job writes its findings as `findings.json` (a list of finding objects) to the job's artifacts
  and a table of them to the job summary. Without the secret, or when the review fails, it writes no file and the
  summary says why; the gate then reads *not reviewed*. A review has failed too, whatever it returned, when fewer
  agents reported back to it than the prompt's steps name (two to prepare, four to review), or when any agent it
  launched had not reported by the time it returned: an empty list from a review that did not hear its reviewers
  must not read as a clean review (owner, 2026-11-13, found on #298). An agent reports when its result comes back to
  the review; one launched in the background reports only when its task completes. The prompt launches every agent
  in the foreground and returns only after all of them have reported (amended 2026-11-15: from #309 to #317, nine of
  the ten reviews still kept launched their reviewers in the background and returned before four of them had
  reported; #317's first round returned a placeholder finding, the others `[]`). The review's execution
  file is kept as the artifact `review-execution` for 7 days, so a review that stopped early can be read afterwards
  (amended 2026-11-15).
- **ARV-04** A push that changes only `low` files keeps the earlier review: no new review runs, and the gate reads the
  last `findings.json` of the PR. So rewriting `STATE.md` or adding backlog rows does not start another round. A push
  that changes a file a finding of the last review names, other than `BACKLOG.md` and `STATE.md`, is reviewed again,
  whatever its impact, so a fixed finding does not stay on the PR. A finding in those two files that the PR fixes is
  recorded as a `FIX-nn` row that is already `done`, so recording never starts a round. A review with a finding outside
  the diff (ARV-19) is never kept: the next push is reviewed again.

## The gate
- **ARV-05** `scripts/risk-gate.py` gives each changed file an impact from one table at the top of the script; the
  highest impact of any changed file counts:
  - `high`: `subprojects/engine/cmverse-core/`, `subprojects/engine/cmverse-daemon/`, `subprojects/output/` (what the
    room sees), `Cargo.lock`, `subprojects/app/scripts/`, `.github/`, `scripts/risk-gate.py` and its test, `CLAUDE.md`,
    `tests/hardware/` (gate 3 is the owner's), any path the table does not name, and a file in `specs/` when the PR adds,
    removes or changes a criterion line (a line that starts `- **XYZ-nn**`): gate 1 is the owner's.
  - `medium`: `subprojects/app/Sources/`, `subprojects/engine/cmverse-control/`, `subprojects/engine/cmverse-import/`,
    the other files in `scripts/`, `DECISIONS.md`, a subproject's `INTERFACE.md`, and a file in `specs/` whose
    criterion lines the PR leaves as they are (a status line, an owner decision).
  - `low`: `README.md`, `STATE.md`, `BACKLOG.md`, `IDEAS.md`, a subproject's `STATE.md`, `subprojects/website/`,
    `docs/`, `tests/` other than `tests/hardware/` (manual runs, fixtures, scenarios).
- **ARV-06** The lane follows from the worst finding that is `confirmed` and the impact; a `plausible` finding counts
  one severity lower:

  | worst finding \ impact | low | medium | high |
  | --- | --- | --- | --- |
  | none | green | green | red |
  | minor | green | amber | red |
  | major | amber | amber | red |
  | blocker | red | red | red |

- **ARV-07** The lane is red, whatever the table says, when: a required check fails; the PR is *not reviewed*; it
  changes more than 600 lines of code; the fix rounds are used up (ARV-11); or its title names a sub-release (a
  version `x.y.0` or the word). Not counted as code: tests (a path with a `tests` directory, a file `tests.rs` or
  `*_tests.rs`), `.md` files, `Cargo.lock` and `touchosc/` output. Amended 2026-11-15: tests and docs made every build
  of two or three tasks red (#307: 1300 lines, about 700 of them tests), and a body that merely mentioned the next
  sub-release made #304 red.
- **ARV-08** The gate is Python standard library only, with no model and no network: the same paths, line count,
  findings, checks and round always give the same lane. It prints the lane and one line per reason. Every rule above
  has a test in `scripts/test_risk_gate.py` that carries its id.
- **ARV-09** The gate runs as the check `risk-gate` after every review and after every push that keeps one (ARV-04).
  Green passes; amber fails (a fix or a record is due); red passes, turns auto-merge off on the PR and labels it `risk: owner`,
  so the owner merges as today. It keeps one comment on the PR up to date with the table, the PR's cell, the lane and
  the reasons, and sets one label of `risk: green`, `risk: amber`, `risk: owner`.
- **ARV-18** The gate names every finding of the last review whose `file:line` the PR's own changes to `BACKLOG.md`
  and `STATE.md` do not contain, as the reason `not recorded: <file:line>`. A green PR with such a finding is amber,
  so the harness records it (ARV-13) before it merges; on red the comment shows what is still to be recorded.
- **ARV-19** A finding with no place in the PR's diff, a line below 1 or a file the PR does not change, is no defect
  but a review that did not finish (on #317 it was `N/A:0`, "review incomplete, re-run the review"). The PR is *not
  reviewed* and red, with the reason `not reviewed: finding outside the diff (<file:line>), re-run the review`; such a
  finding is never `not recorded` (ARV-18) and is not recorded (ARV-13). The harness re-runs the review
  (`gh run rerun`) instead of recording it.

## Acting on the lane
- **ARV-10** Green: when the repository variable `AUTOMERGE` is `on`, auto-merge is switched on and GitHub merges once
  the required checks pass: every job of `ci.yml`, `tracking.yml` and `visualiser.yml` (the app build too; the last
  added by owner 2026-12-11, `visualiser.md` VIS-02) and `risk-gate`. The merge
  is made by an identity whose merge starts the workflows on `main`, not by the default `GITHUB_TOKEN`. With any
  other value of `AUTOMERGE`, and when it is not set, the gate runs in shadow and the comment says *would merge*.
- **ARV-11** Amber: the build session, with Auto-fix on, fixes the confirmed findings in the same PR, each fix with a
  test that carries the id of the criterion it broke, and pushes; review and gate run again. At most two fix rounds:
  a third review that still has findings makes the PR red. A fix that needs a criterion changed is not made; the PR
  goes red with that question for the owner. An amber whose only reasons are `not recorded` (ARV-18) is cleared by
  recording (ARV-13), not by a fix round.
- **ARV-12** Red: the session first records the findings the PR leaves (ARV-13), then says so in chat with the gate's
  reasons, and the owner reviews and merges as today. With a confirmed blocker the owner either has it fixed in the PR
  (review and gate run again) or merges it as it is, recorded.
- **ARV-13** Every finding of the PR's last review that the PR does not fix is recorded in that PR before it merges,
  whatever its lane, so nothing a review found is left only in a closed PR (ARV-04 keeps that push from starting a
  new round):
  - a defect as a row under *Fixes from reviews* in `BACKLOG.md`: `FIX-nn`, the finding, its `file:line`, the
    criterion it breaks, the PR, and `plausible` when that is its verdict;
  - a finding whose fix needs a criterion changed (ARV-11) as an item under *Owner to decide* in `STATE.md`, with
    its `file:line` and the criterion;
  - a blocker too, marked `blocker`, so one the owner merges as it is stays known (ARV-12).

  A row whose finding a later review of the same PR no longer reports is removed again in that PR.
- **ARV-14** A fix block: the harness may build open `FIX-nn` rows without asking the owner, since they repair
  criteria that exist and need no spec. At most three rows per build, in its own session, branch and PR, through the
  same review and gate. It starts none while another fix block's PR is open. A `plausible` row is first checked
  against the code; one that is no defect is closed `done (<date>, not a defect)` without a change.
  Amended (owner, 2026-12-29): new functions go before small fixes. A row is built at once only when its defect, in
  normal use, puts something wrong on a screen or loses a picture or text, when it blocks the version that can be used
  at the desk, or when the owner is troubled by it. Every other row waits for the fixes before the release or
  trial version. Amended (owner, 2026-12-30): **no fix moves on to a next version.** The order before a tag is: the functions of that
  version are in; the operator run (OPR-17), the hand check of the whole version and the checklists of `tests/hardware/` that the owner
  chooses for it are done; every open row is built, those from the tests and from the reviews of these fixes too, in as many builds of at
  most three rows as it takes, one after another; then the tag. A row is still open at the tag only when the owner said so for that
  row, with the date and the reason in it. That goes also for a row that belongs to a later function or waits for something to happen
  again. A row that waits for a choice (ARV-21) is put to the owner before these builds begin. A `gate3` row is built; it is named
  to the owner at the tag. An urgent repair may go out alone on the owner's word (OPR-17); the other rows then stay due at the next ordinary
  tag. FIX-104 with FIX-102 falls under this too, begins with the choice of ARV-21, and is in any case done before the first service.
  This is about rows: what the
  review of a PR finds in that same PR is still fixed there (ARV-11).
- **ARV-21** The same place twice. When a second finding or fix lands on the same function or the same behaviour, patching
  stops there. The same behaviour is the same sentence of a criterion; a file or a page is no place. A place is counted over
  PRs: a `FIX-nn` row that is done, or a fix round of this PR, is the first, when the second is a case it missed or made.
  The session does not build the second fix but writes down what the design has to guess there, and which design would
  need no guess, with its cost. It brings that to the owner as a choice (`choices.md`), and nothing at that place is
  patched before the answer. With ARV-11: the two rounds are for findings at different places; a finding at the same
  place gets no second round. It is recorded (ARV-13) with `**design**` in its row, the other findings are still
  fixed, and an open row with that word among the PR's added lines makes the lane red, so the owner decides (ARV-12). When
  the first fix made normal use worse than `main`, that fix is taken back in the PR. Only what ARV-14 repairs at once may
  still be patched before the answer, with the owner's yes.
- **ARV-15** *(withdrawn 2026-11-14, owner: releases go by milestone, REL-26)* An auto-merge pushes no tag. A release,
  patch or sub-release, goes out only on the owner's word (REL-26). *(Was: Claude pushes the patch tag within the hour
  after an auto-merged PR that changes the app or the engine.)*

## Checks that never ran
- **ARV-20** A check that failed only because GitHub had no machine for it is started again by itself. GitHub gives up on a job
  after 15 minutes without a runner, cancels it, and notes `not acquired by Runner` on it; that note is the only
  ground. `.github/workflows/rerun-lost.yml` looks after every run of *CI*, and every 20 minutes, at the last commit of each open
  PR and of `main`, and starts the lost jobs again (`scripts/rerun-lost.py`), until the fifth attempt of a run. A run with a job
  that really failed, or that a person cancelled, is left alone, as is a commit that is no longer the last. It changes no
  check, no lane and no merge. Tests `test_arv_20_…` in `scripts/test_rerun_lost.py`.

## Calibration
- **ARV-16** `AUTOMERGE` stays off until five PRs have gone through the gate in shadow. A run file lists for each the
  lane, what the owner did, and whether a fix to that PR followed within a week. The owner turns `AUTOMERGE` on after
  reading it, or not.
- **ARV-17** The `## Tracking` section of every PR names its lane, so the owner sees what merged by itself next to
  what it records.

## Not now
- Claude's managed Code Review: Team and Enterprise plans only. The workflow of ARV-01 runs the same plugin's steps.
- A reviewer that approves: GitHub can let Copilot's approval count toward a merge; here the review never approves,
  the gate decides.
- PRs from forks get no secrets on a public repo, so they are *not reviewed* and red.
- The reviewer reads `CLAUDE.md` from the PR's own checkout. A PR that changes it is `high`, so it never merges by
  itself.

## Owner questions
Answered by the owner 2026-11-13: every recommendation accepted ("ja, alle vijf").
1. **Do medium PRs (app, control, profiles) with no findings merge by themselves?** Recommended: yes. Most PRs are
   there, and the core, protocols and daemon stay with the owner. Otherwise: only `low` PRs.
2. **How many fix rounds before the owner?** Recommended: two. Each round is a full review on the owner's plan.
3. **Size limit?** Recommended: 600 changed lines. Larger diffs are where a review misses most.
4. **A patch tag without asking after an auto-merge?** Recommended: yes (ARV-15). A sub-release stays the owner's.
   *Withdrawn 2026-11-14: no tag without the owner's word (REL-26).*
5. **Which token?** Recommended: the owner's subscription (`claude setup-token`), not an API key: no separate bill,
   but every review counts against the plan's usage.
