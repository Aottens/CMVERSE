#!/usr/bin/env python3
"""Tests for the tracking tools (specs/modules/tracking.md). Run: scripts/test_tracking.py"""
import importlib.util
import os
import re
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent


def load_dashboard():
    spec = importlib.util.spec_from_file_location("dashboard", ROOT / "scripts/dashboard.py")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def check_with(state_edit, backlog_edit=lambda b: b, env=None, prepare=None):
    """Run check-tracking.py on a copy of the repo's tracking files with STATE.md edited; return its output.
    `prepare` gets the copy's folder before the check runs."""
    with tempfile.TemporaryDirectory() as tmp:
        tmp = Path(tmp)
        (tmp / "scripts").mkdir()
        for name in ("check-tracking.py", "risk-gate.py"):
            shutil.copy(ROOT / "scripts" / name, tmp / "scripts")
        for name in ("BACKLOG.md", "IDEAS.md", "README.md"):
            shutil.copy(ROOT / name, tmp)
        shutil.copytree(ROOT / "tests/hardware", tmp / "tests/hardware", ignore=shutil.ignore_patterns("runs"))
        shutil.copytree(ROOT / "docs/research", tmp / "docs/research")
        (tmp / "BACKLOG.md").write_text(backlog_edit((ROOT / "BACKLOG.md").read_text()))
        (tmp / "STATE.md").write_text(state_edit((ROOT / "STATE.md").read_text()))
        if prepare:
            prepare(tmp)
        env = {**os.environ, "PR_TITLE": "", "PR_BODY": "", **(env or {})}
        done = subprocess.run(
            [sys.executable, tmp / "scripts/check-tracking.py"], capture_output=True, text=True, env=env
        )
        return done.stdout


def trk_01_repo_state_passes():
    assert "tracking ok" in check_with(lambda s: s)


def trk_01_missing_section_fails():
    assert "sections" in check_with(lambda s: s.replace("## Good to know", "## Notes"))


def trk_01_too_many_lines_fail():
    assert "lines" in check_with(lambda s: s + "- filler\n" * 80)


def trk_01_long_line_fails():
    assert "characters" in check_with(lambda s: s + "x" * 121 + "\n")


def trk_01_version_number_fails():
    assert "version" in check_with(lambda s: s + "- out as v9.9.9\n")


def trk_02_done_task_fails():
    assert "HAR-01" in check_with(lambda s: s + "- HAR-01 is done\n")


def trk_02_done_task_in_path_fails():
    assert "HAR-01" in check_with(lambda s: s + "- see `tests/manual/runs/2026-11-16-HAR-01.md`\n")


def trk_02_next_without_open_task_fails():
    edit = lambda s: re.sub(r"## Next\n.*?(?=## Waiting)", "## Next\nNothing.\n\n", s, flags=re.S)
    assert "## Next names no open" in check_with(edit)


def trk_03_gate3_missing_from_waiting_fails():
    row = "| TST-98 | Run it | X | S | gate3: `tests/hardware/service.md` |\n"
    assert "TST-98" in check_with(lambda s: s, lambda b: b + row)


def trk_03_blocked_missing_fails():
    row = "| TST-99 | Waits | X | S | blocked: waits for someone |\n"
    assert "TST-99 is blocked in BACKLOG but not under ## Blocked" in check_with(lambda s: s, lambda b: b + row)


def trk_03_open_task_under_blocked_fails():
    assert "SPK-01" in check_with(lambda s: s.replace("## Blocked\n", "## Blocked\n- SPK-01 waits\n"))


def trk_09_duplicate_id_fails():
    row = "| SPK-01 | Again | X | S | done |\n"
    assert "SPK-01 is used by 2 rows" in check_with(lambda s: s, lambda b: b + row)


def trk_07_backlog_rows_carry_their_section():
    tasks = load_dashboard().parse_backlog(
        "## Phase\n### Batch\n| Id | Task | Spec | Size | Status |\n|---|---|---|---|---|\n"
        "| A-1 | Do it | X-1 | S | done (2026-11-05, #1) |\n| A-2 | Run it | X-2 | M | gate3: `t.md` |\n")
    assert [(t["id"], t["status"], t["section"]) for t in tasks] == [("A-1", "done", "Batch"), ("A-2", "gate3", "Batch")]


def trk_07_state_splits_into_sections():
    assert load_dashboard().parse_sections("# T\nintro\n## Now\n- a\n## Next\n1. b\n") == {"Now": "- a", "Next": "1. b"}


def trk_08_failing_source_keeps_last_good_data():
    dashboard = load_dashboard()
    snapshot = {"sources": {}}
    dashboard.update(snapshot, "prs", lambda: ["good"], now=100)

    def fails():
        raise OSError("offline")

    dashboard.update(snapshot, "prs", fails, now=200)
    assert snapshot["prs"] == ["good"]
    assert snapshot["sources"]["prs"] == {"at": 100, "error": "offline"}


NO_CHOICES = "## Choices\nnone needed: a defect fix\n\n"
NO_RESEARCH = "## Research\nnone needed: intake only, no criteria\n\n" + NO_CHOICES


def a_todo_task():
    return next(r[0] for r in re.findall(r"^\| ([A-Z][A-Z0-9]*-\d+) \|.*\| (todo)[^|]*\|$", (ROOT / "BACKLOG.md").read_text(), re.M))


def trk_10_todo_task_in_title_fails():
    task = a_todo_task()
    out = check_with(lambda s: s, env={"PR_TITLE": f"core: build it ({task})", "PR_BODY": "## Tracking"})
    assert f"{task} is in the PR title" in out, out


def trk_10_specs_title_skips_task_ids():
    task = a_todo_task()
    out = check_with(lambda s: s, env={"PR_TITLE": f"specs: amend {task}", "PR_BODY": NO_RESEARCH + "## Tracking"})
    assert "tracking ok" in out, out


def trk_10_specs_title_still_needs_tracking_section():
    out = check_with(lambda s: s, env={"PR_TITLE": "specs: amend", "PR_BODY": NO_RESEARCH})
    assert "## Tracking" in out, out


def specs_pr(body, title="specs: a new thing"):
    """The check's output for a PR with this title whose description is body and then ## Tracking."""
    return check_with(lambda s: s, env={"PR_TITLE": title, "PR_BODY": body + "\n" + NO_CHOICES + "## Tracking\n- none\n"})


def rsc_09_specs_pr_without_research_section_fails():
    for body in ("Text.\n", "### Research\n`docs/research/presentation-apps.md`\n", "see `docs/research/presentation-apps.md`, none needed: x\n"):
        out = specs_pr(body)
        # The message says what to add.
        assert "## Research" in out and "docs/research/" in out and "none needed: <why>" in out, out


def rsc_09_existing_research_file_passes():
    for body in (
        "## Research\n`docs/research/presentation-apps.md`: ProPresenter, read 2026-12-16.\n",
        "## Research\r\n\r\n`docs/research/presentation-apps.md`\r\n",  # edited on github.com
        "## Research\nNew: `docs/research/not-there.md`, next to `docs/research/presentation-apps.md`.\n",
    ):
        out = specs_pr(body)
        assert "tracking ok" in out, out


def rsc_09_missing_research_file_fails():
    for path in ("docs/research/not-there.md", "docs/research/", "docs/research/../../README.md", "specs/modules/research.md"):
        out = specs_pr(f"## Research\n`{path}`\n")
        assert "## Research" in out, f"{path}: {out}"


def rsc_09_none_needed_with_a_reason_passes():
    out = specs_pr("## Research\nnone needed: a defect fix\n")
    assert "tracking ok" in out, out


def rsc_09_none_needed_without_a_reason_fails():
    # The footer below an empty reason is not a reason, nor is the placeholder copied from the message.
    for said in ("none needed", "none needed:", "none needed: \r\n\r\nGenerated with Claude", "`none needed:`", "none needed: <why>"):
        out = specs_pr(f"## Research\n{said}\n")
        assert "## Research" in out, f"{said!r}: {out}"


def rsc_09_only_the_research_section_counts():
    out = specs_pr("## Research\nLater.\n\n## Summary\n`docs/research/presentation-apps.md`, none needed: x\n")
    assert "## Research" in out, out


def rsc_09_other_titles_need_no_research_section():
    out = specs_pr("Text.\n", title="core: build it")
    assert "tracking ok" in out, out


ANSWERED = "- What does the old look do? → it stays until Go (owner, 2026-12-29)\n"
SPEC = "# Spec\n\n- **TST-01** It fades in 2 s.\n- **TST-02** Go starts it.\n"


def choices_pr(section, title="specs: a new thing", prepare=None):
    """The check's output for a PR with this title whose description holds this `## Choices` section."""
    body = "## Research\nnone needed: a rule for the harness\n\n## Tracking\n- none\n\n" + section
    return check_with(lambda s: s, env={"PR_TITLE": title, "PR_BODY": body}, prepare=prepare)


def spec_change(new):
    """A repo whose main has SPEC and whose working branch makes it `new` (None: takes the file away)."""
    def prepare(folder):
        def git(*args):
            subprocess.run(["git", "-c", "user.name=t", "-c", "user.email=t@example.com", *args], cwd=folder, check=True, capture_output=True)
        spec = folder / "specs/modules/test.md"
        spec.parent.mkdir(parents=True)
        spec.write_text(SPEC)
        git("init", "-q")
        git("add", ".")
        git("commit", "-qm", "main")
        git("update-ref", "refs/remotes/origin/main", "HEAD")
        spec.write_text(new) if new else spec.unlink()
        git("add", ".")
        git("commit", "-q", "--allow-empty", "-m", "work")
    return prepare


def cho_11_specs_pr_without_choices_section_fails():
    for section in ("", "### Choices\nnone needed: x\n"):
        out = choices_pr(section)
        # The message says what to add.
        assert "## Choices" in out and "none needed: <why>" in out and "(owner, <YYYY-MM-DD>)" in out, out


def cho_10_answered_questions_and_settled_lines_pass():
    for lines in (ANSWERED, ANSWERED * 3, ANSWERED + "- settled: **Go** stays grey\n" * 5,
                  ANSWERED.replace("\n", "\r\n"),  # edited on github.com
                  ANSWERED + "\n---\nGenerated with Claude\n", ANSWERED + "\n🤖 Generated with Claude\n"):
        out = choices_pr("## Choices\n" + lines)
        assert "tracking ok" in out, out


def cho_11_none_needed_wants_a_reason():
    assert "tracking ok" in choices_pr(NO_CHOICES)
    for said in ("none needed", "none needed:", "none needed: <why>", "- settled: the button stays grey"):
        out = choices_pr(f"## Choices\n{said}\n")
        assert "## Choices" in out, f"{said!r}: {out}"


def cho_11_open_question_fails():
    for line in ("- What does it do? → open", "- What does it do?", "- It fades → yes (Claude, 2026-12-29)", "- It fades → yes (owner)",
                 "- settled: <what>", "* Open one?", "Open one?"):
        for before in (ANSWERED, "none needed: x\n"):
            out = choices_pr(f"## Choices\n{before}{line}\n")
            assert "not answered by the owner" in out, f"{line!r}: {out}"


def cho_11_more_than_three_questions_fail():
    out = choices_pr("## Choices\n" + ANSWERED * 4)
    assert "at most 3" in out, out


def cho_10_a_changed_criterion_needs_choices_whatever_the_title():
    for new in (SPEC.replace("2 s", "3 s"), SPEC + "- **TST-03** New.\n", SPEC.replace("- **TST-02** Go starts it.\n", ""), None):
        out = choices_pr("", title="core: build it", prepare=spec_change(new))
        assert "specs/modules/test.md" in out and "## Choices" in out, out
        out = choices_pr("## Choices\n" + ANSWERED, title="core: build it", prepare=spec_change(new))
        assert "tracking ok" in out, out


def cho_10_other_prs_need_no_choices():
    for new in (SPEC, SPEC.replace("# Spec", "# Spec\nStatus: built.")):
        out = choices_pr("", title="core: build it", prepare=spec_change(new))
        assert "tracking ok" in out, out


OPR_SECTIONS = ["Build", "Scenarios", "What the operator tried", "Where it got stuck", "What it could not find",
                "Manual and app disagree", "Tried by the owner", "Safety", "Open points"]


def run_file(sections, name="2026-12-30-OPR-5274f60.md"):
    """The check's output with a run file of this name that has these sections."""
    def prepare(folder):
        runs = folder / "tests/manual/runs"
        runs.mkdir(parents=True)
        (runs / name).write_text("# Run\n\n" + "".join(f"## {s}\n- none\n\n" for s in sections))
    return check_with(lambda s: s, prepare=prepare)


def opr_16_run_with_all_sections_passes():
    out = run_file(OPR_SECTIONS)
    assert "tracking ok" in out, out


def opr_16_every_missing_section_is_named():
    for missing in OPR_SECTIONS:
        out = run_file([s for s in OPR_SECTIONS if s != missing])
        assert "2026-12-30-OPR-5274f60.md" in out and f"## {missing}" in out, (missing, out)


def opr_16_other_run_files_need_no_operator_sections():
    out = run_file(["Open points"], "2026-12-30-VSA-99.md")
    assert "tracking ok" in out, out


if __name__ == "__main__":
    tests = [(n, f) for n, f in list(globals().items()) if n.startswith(("trk_", "rsc_", "cho_", "opr_"))]
    failed = 0
    for name, test in tests:
        try:
            test()
        except AssertionError as error:
            failed += 1
            print(f"FAILED {name} {error}")
    print(f"{len(tests) - failed}/{len(tests)} passed")
    sys.exit(1 if failed else 0)
