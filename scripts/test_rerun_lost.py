#!/usr/bin/env python3
"""Tests for starting lost checks again (specs/modules/autoreview.md, ARV-20). Run: scripts/test_rerun_lost.py"""
import importlib.util
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent

spec = importlib.util.spec_from_file_location("rerun_lost", ROOT / "scripts/rerun-lost.py")
lost = importlib.util.module_from_spec(spec)
spec.loader.exec_module(lost)

# As GitHub writes them.
NO_MACHINE = "The job was not acquired by Runner of type hosted even after multiple attempts"
BUSY = "Due to capacity constraints, jobs targeting macOS arm64 runners may experience longer queue times."
PERSON = "The run was canceled by @someone."


def job(conclusion, *notes):
    return {"conclusion": conclusion, "notes": list(notes)}


def ci(id, sha="a", event="pull_request", branch="work", status="completed", conclusion="failure", attempt=1):
    return {"id": id, "head_sha": sha, "event": event, "head_branch": branch, "status": status,
            "conclusion": conclusion, "run_attempt": attempt}


def ids(runs, heads=("a",)):
    return [r["id"] for r in lost.candidates(runs, set(heads))]


def test_arv_20_jobs_without_a_machine_are_started_again():
    assert lost.only_lost([job("success"), job("skipped"), job("cancelled", NO_MACHINE, BUSY)])
    assert lost.only_lost([job("cancelled", BUSY, NO_MACHINE), job("cancelled", NO_MACHINE)])


def test_arv_20_a_real_failure_or_a_person_who_cancels_is_left_alone():
    assert not lost.only_lost([job("cancelled", NO_MACHINE), job("failure", "Process completed with exit code 1.")])
    assert not lost.only_lost([job("cancelled", NO_MACHINE), job("cancelled", PERSON, BUSY)])
    assert not lost.only_lost([job("timed_out")])
    assert not lost.only_lost([job("cancelled")])
    # A failure that only quotes the note is still a failure.
    assert not lost.only_lost([job("failure", NO_MACHINE)])


def test_arv_20_a_run_without_a_lost_job_is_left_alone():
    assert not lost.only_lost([job("success")])
    assert not lost.only_lost([])


def test_arv_20_only_the_last_commit_of_an_open_pr_and_of_main():
    assert ids([ci(3), ci(2, sha="old"), ci(1, sha="closed")]) == [3]
    main = [ci(9, "m2", "push", "main"), ci(8, "m1", "push", "main")]
    assert ids(main) == [9]
    # The last on main is good or still runs: the one before it is of no use to anyone.
    assert ids([ci(9, "m2", "push", "main", conclusion="success"), main[1]]) == []
    assert ids([ci(9, "m2", "push", "main", status="in_progress", conclusion=None), main[1]]) == []
    # A PR from a branch that is called main is not main.
    assert ids([ci(7, "x", "pull_request", "main")]) == []


def test_arv_20_a_run_that_is_good_or_still_runs_is_left_alone():
    assert ids([ci(1, conclusion="success")]) == []
    assert ids([ci(1, status="queued", conclusion=None)]) == []
    assert ids([ci(1, conclusion="cancelled")]) == [1]


def test_arv_20_it_stops_at_the_fifth_attempt():
    assert ids([ci(1, attempt=4)]) == [1]
    assert ids([ci(1, attempt=5)]) == []


def test_arv_20_the_workflow_runs_mains_script_with_no_more_rights_than_it_needs():
    text = (ROOT / ".github/workflows/rerun-lost.yml").read_text()
    assert "workflows: [CI]" in text and "schedule:" in text
    assert "scripts/rerun-lost.py" in text and "secrets." not in text and "ref:" not in text
    rights = text.split("permissions:")[1].split("steps:")[0]
    assert "actions: write" in rights and rights.count("write") == 1


if __name__ == "__main__":
    tests = [(n, t) for n, t in list(globals().items()) if n.startswith("test_arv_")]
    failed = 0
    for name, test in tests:
        try:
            test()
        except (AssertionError, AttributeError, TypeError, OSError, ValueError, KeyError) as error:
            failed += 1
            print(f"FAILED {name} {error!r}")
    print(f"{len(tests) - failed}/{len(tests)} passed")
    sys.exit(1 if failed else 0)
