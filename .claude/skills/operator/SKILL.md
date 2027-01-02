---
name: operator
description: Run an independent presentation operator on CMVERSE shortly before a release or trial version, or on main when the owner asks. A fresh session with only a user's view gets a venue and a goal; where it gets stuck becomes a finding. Use for an "operator run", "proefoperator", "onafhankelijke test" or "test als operator". Spec: specs/modules/operator-run.md (OPR-01..21).
---

# The operator run (`specs/modules/operator-run.md`)

You are the **orchestrator**. You prepare a safe set-up, hand a fresh operator a brief with nothing from the repo, judge its goal afterwards,
clean up, and write the run file and the backlog rows. You repair nothing, and what the run finds is repaired afterwards, before the tag (ARV-14).

Beside this file: `persona.md` and `brief.md` (fixed texts), `note.md` (the note on the desk), `service.json` (the prepared service), `run.sh` (the
set-up and the clean-up) and `scenarios/`. Above its `---` line a scenario is the operator's, below it only yours.

## What the Mac needs
Beforehand, once, by its owner; do not work around any of it, and stop with a plain word when one is missing.
- The Claude desktop app, signed in, with computer use on and the permissions that macOS asks for it (Accessibility, Screen Recording).
- `git`, Rust (the version in `rust-toolchain.toml` comes by itself), Xcode with its command line tools, `/usr/bin/python3`, and `gh` signed in.
- About 2 GB of free disk, and nothing on port 7330.
- Logged in and the screen unlocked. No display is needed: a Mac mini without one makes a virtual display of 1920 x 1080 by itself, also with nobody connected
  through Screen Sharing. The app was seen and clicked there in the background, and `swift test` passes (2026-12-29). Its lock, screen saver and sleep
  are off; it stayed unlocked in the minutes after Screen Sharing closed, and hours were not watched.
- Not known: a locked screen, control of the whole screen on such a Mac, and a permission dialog with nobody connected.

What asks for a person, and what was seen of it so far, is in `tests/manual/runs/2026-12-29-HAR-06.md`. Each run adds what it saw under *Safety*.
Without a person there, do not start a run: the operator would wait at the first dialog.

## 1. Prepare
- Pick the scenarios (OPR-08). One at a time, each with its own folder and its own operator.
- Hold `note.md` against `STATE.md`: what is built now goes off its list, what is missing goes on it. Never how something is done.
- Ask the owner, in one question: may the operator take over the mouse and the screen for a menu that will not open in the background (OPR-19: the `+` above the
  service, a right click)? That is the Mac's own screen, not a picture full screen. Say too which dialogs may come: the folder of the
  new session, access to the copy *CMVERSE-OP*, and that control.
- `.claude/skills/operator/run.sh start /tmp/cmverse-op-<date>-<scenario>`, on the commit to be tried. It builds, starts the engine, an output
  without a window and the app copy, and prints the pids. The builds take about 2 GB of disk.
- Look yourself, once: access to `nl.colourmotion.verse.op`, `app_screenshot`: the service *Sunday 10:00*, *Engine* green, *Room* says *On*. Then `app_release`,
  or the operator cannot get to the window.

## 2. The brief
`brief.md` with `<<PERSONA>>`, `<<SCENARIO>>` (above its `---`, without the title, headings one level down) and `<<NOTE>>` filled in.
`<<SCREEN>>` becomes, with the owner's yes: *When the job needs one, ask for the screen with `request_full_control`, say for which step, and give it back
after it with `release_full_control`.* Without it: *Leave those: write down what you would have clicked, and go on with the rest.* Write it to
`<folder>/brief.md`, and check it: `grep -ciE "projects/|backlog|specs|state\.md|FIX-|VSA-" <folder>/brief.md` is 0.

## 3. The operator
- `mcp__ccd_session__start_session` with `initiation` "user_asked", `context` "fresh", `cwd` `/private<folder>/desk` (an empty folder; the app refuses `/tmp`, which is a link), `use_worktree` false, your own
  model, `title` "Operator: <scenario>", the brief as `prompt`, and as `background` only: *You are asked in as an operator for one job at a desk that is not
  yours. All you need is in the text; there is no project to look at, no notes to read, nothing to commit and nobody to ask.*
- It starts only on a message that the owner types on this Mac itself (Screen Sharing will do): not over Remote Control, and not in the turn that the first
  operator's report begins. So ask for that message for each scenario, and say that a request for the whole screen waits about five minutes for an answer.
- Its report comes back when it ends. Do not touch the app meanwhile, and do not help. An "interrupt" that the owner did not make: ask the owner, then tell
  it to go on.
- Cannot such a session be started? Then the Agent tool, `general-purpose`, the brief as the whole prompt; write under *Safety* that it had the
  repo's instructions in its context (OPR-03).

## 4. Judge, then clean up
- Check the goal as the scenario's *Check* says, in `<folder>`, before you stop anything. Your verdict counts, not the operator's.
- Take from its report *Files I opened* and *What I knew beforehand*: anything there is a breach for *Safety*.
- `.claude/skills/operator/run.sh stop <folder>` and read what it says. When the run file is written: `rm -rf <folder>`.

## 5. What is in doubt, by the owner (OPR-20)
- List the points where the tools may have been in the way, or that only a person can judge in the window. Look in the code first: what it answers is no doubt. None:
  write `- none` and go on.
- `scripts/test-copy.sh` on the run's commit, and send the DMG in chat (`SendUserFile`) as a zip, as the owner's side refuses a `.dmg`, with how to install it: open it, drag *CMVERSE Test* to Applications, open it, and
  the first time *System Settings > Privacy & Security > Open Anyway*. Give only the goals. Do not help before the owner has said what they saw, and go on
  with other work meanwhile. Judge by what they say: the copy's library is on their Mac.
- After it, remove the build folders (`subprojects/*/target`, `subprojects/app/.build`) that were not there before.

## 6. The run file, the rows and the owner
- `tests/manual/runs/<date>-OPR-<version or short commit>.md` with the sections of OPR-14 (`check-tracking.py` fails without one). Quote the operator, say
  how many actions and minutes it took, and what it found works well under *What the operator tried*. A finding that comes from the tools and not from CMVERSE
  gets no row.
- Rows as OPR-15 says, and what no criterion speaks of as an idea or on a card: a row each for what kept it from the goal or took it a way round; one row for all small points together; what a planned
  task or an open row holds goes to that one. Look in the code first, for `file:line` and the criterion. They are built before the tag, as ARV-14 says.
- One PR, `tests: operator run on <version or commit>`, with `## Tracking`. In chat, in Dutch: per scenario whether the goal was reached, then a plain
  line per finding, the worst first, and one question: which of these goes first?
