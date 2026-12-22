#!/usr/bin/env python3
"""ARV-20: starts the CI jobs again that GitHub cancelled because it had no machine for them. `--dry-run` only says so.

Needs `gh` with GH_TOKEN and GITHUB_REPOSITORY. Runs in `.github/workflows/rerun-lost.yml`."""
import json
import os
import subprocess
import sys

# What GitHub notes on a job that no runner took within 15 minutes. A job that a person cancelled has another note.
NOTE = "not acquired by Runner"
ATTEMPTS = 5


def candidates(runs, heads):
    """The runs worth a look: of `runs`, the newest first, those of `heads` (open PRs) and the last one of main."""
    main = next((r for r in runs if r["event"] == "push" and r["head_branch"] == "main"), None)
    return [r for r in runs
            if (r is main or (r["event"] == "pull_request" and r["head_sha"] in heads))
            and r["status"] == "completed" and r["conclusion"] != "success" and r["run_attempt"] < ATTEMPTS]


def only_lost(jobs):
    """Whether jobs were lost, and nothing else went wrong. A job is its `conclusion` and its `notes`."""
    bad = [j for j in jobs if j["conclusion"] not in ("success", "skipped", "neutral")]
    return bool(bad) and all(j["conclusion"] == "cancelled" and any(NOTE in n for n in j["notes"]) for j in bad)


def gh(path, *more):
    out = subprocess.run(["gh", "api", f"repos/{os.environ['GITHUB_REPOSITORY']}/{path}", *more],
                         check=True, capture_output=True, text=True).stdout
    return json.loads(out) if out.strip() else None


def main(dry):
    heads = {p["head"]["sha"] for p in gh("pulls?state=open&per_page=100")}
    failed = False
    for run in candidates(gh("actions/workflows/ci.yml/runs?per_page=100")["workflow_runs"], heads):
        jobs = gh(f"actions/runs/{run['id']}/jobs?per_page=100")["jobs"]
        for job in jobs:
            job["notes"] = ([a["message"] for a in gh(f"check-runs/{job['id']}/annotations")]
                            if job["conclusion"] == "cancelled" else [])
        again = only_lost(jobs)
        print(f"run {run['id']} on {run['head_branch']}, attempt {run['run_attempt']}: "
              + ("no machine, started again" if again else "left alone"))
        if again and not dry:
            try:
                gh(f"actions/runs/{run['id']}/rerun-failed-jobs", "-X", "POST")
            except subprocess.CalledProcessError as error:
                print(f"::warning::run {run['id']} could not be started again: {error.stderr.strip()}")
                failed = True
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main("--dry-run" in sys.argv[1:]))
