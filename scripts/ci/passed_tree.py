#!/usr/bin/env python3
"""A push to `main` whose tree passed in a pull request runs no check again (CIN-3.17).

In the job `changes` of `ci`, on a push. It writes the output `passed=true`, and the address of the
run in the summary, when the tree of the pushed commit is, byte for byte, one that `ci` checked: the
commit is a merge, its tree is that of the head merged, and a run of `ci` of a pull request of this
repository passed on that head. In any other case, and when GitHub does not answer, it writes
`passed=false` and every check runs.

A run that ran every check of a pull request is enough by itself. One of the kind `text` or `browser`
(CIN-3.9) left out the checks its paths do not touch, so it is enough only when the commit of `main`
before the merge passed too: in a run of its push that ran the checks, or by this same rule, at most
`STEPS_BACK` commits back. What a run ran is read from its jobs.

A run of a pull request checks its head merged with `main` as it was then. So every commit that
`main` had and the head did not must add nothing to it: merged with the head, it gives the same tree.

The nightly runs and `release` never use it (CIN-4.2). It needs the whole history.

Usage: python3 scripts/ci/passed_tree.py (in a push run of GitHub Actions)
"""
import os
import subprocess
import sys

import changed_paths
import git_history
import github_api
from ci_time import TEST_JOB, listed

CI = "ci.yml"
PULL_REQUEST = "pull_request"
PUSH = "push"
COMPLETED = "completed"
SUCCESS = "success"
STEPS_BACK = 10
# `test` runs in every kind but `text`, and the Windows leg of `platforms` only in `full`.
WHOLE = {TEST_JOB, f"platforms ({changed_paths.WINDOWS_TARGET})"}


def tree_of(commit):
    """Return the tree of a commit."""
    return git_history.git("rev-parse", "--verify", f"{commit}^{{tree}}").strip()


def merged_tree(commit, head):
    """Return the tree of `head` merged with `commit`, or None when they conflict."""
    merged = subprocess.run(["git", "merge-tree", "--write-tree", commit, head],
                            capture_output=True, encoding="utf-8", check=False)
    return merged.stdout.strip() if merged.returncode == 0 else None


def merged_head(commit):
    """Return the head the merge `commit` brought to `main` when every run on it checked the tree
    of `commit`, or None."""
    parents = git_history.git("rev-list", "--parents", "--max-count=1", commit).split()[1:]
    if len(parents) != 2:
        return None
    before, head = parents
    tree = tree_of(commit)
    if tree_of(head) != tree:
        return None
    others = git_history.git("rev-list", "--first-parent", before, f"^{head}").split()
    return head if all(merged_tree(other, head) == tree for other in others) else None


def passed_runs(client, repository, event, commit):
    """Return the runs of `ci` that `event` started on `commit` and passed, of `repository` and not
    of a fork."""
    answer = client.rest(f"repos/{repository}/actions/workflows/{CI}/runs?event={event}"
                         f"&head_sha={commit}&per_page={github_api.PAGE_SIZE}")
    return [run for run in answer["workflow_runs"]
            if run["head_sha"] == commit and run["event"] == event
            and (run.get("head_repository") or {}).get("full_name") == repository
            and run["status"] == COMPLETED and run["conclusion"] == SUCCESS]


def ran_whole(client, repository, run):
    """Tell whether a run that passed ran every check, not only those of its kind (CIN-3.9)."""
    jobs = listed(client, f"repos/{repository}/actions/runs/{run['id']}/jobs", "jobs")
    return WHOLE <= {job["name"] for job in jobs if job["conclusion"] == SUCCESS}


def find_run(client, repository, commit, steps=STEPS_BACK):
    """Return the run of a pull request that passed on the tree of `commit`, or None when a check
    of that tree may not have run."""
    head = merged_head(commit)
    if head is None:
        return None
    runs = passed_runs(client, repository, PULL_REQUEST, head)
    whole = next((run for run in runs if ran_whole(client, repository, run)), None)
    if whole is not None or not runs or steps == 0:
        return whole
    before = git_history.git("rev-parse", "--verify", f"{commit}^1").strip()
    return runs[0] if main_passed(client, repository, before, steps - 1) else None


def main_passed(client, repository, commit, steps):
    """Tell whether every check passed on `commit`, of `main`: on its push, or by `find_run`."""
    pushes = passed_runs(client, repository, PUSH, commit)
    return (any(ran_whole(client, repository, run) for run in pushes)
            or find_run(client, repository, commit, steps) is not None)


def main():
    """Write whether the tree of this push passed, and the run that says so."""
    commit = os.environ["GITHUB_SHA"]
    try:
        found = find_run(github_api.client_from_environment(), os.environ["GITHUB_REPOSITORY"],
                         commit)
    except OSError as error:
        print(f"CIN-3.17: GitHub did not answer: {error}")
        found = None
    with open(os.environ["GITHUB_OUTPUT"], "a", encoding="utf-8") as file:
        file.write(f"passed={'false' if found is None else 'true'}\n")
    if found is None:
        print("CIN-3.17: every check runs")
        return 0
    line = (f"The tree of {commit} is that of {found['head_sha']}, which passed in the run"
            f" {found['html_url']}: no check runs again (CIN-3.17).")
    with open(os.environ["GITHUB_STEP_SUMMARY"], "a", encoding="utf-8") as file:
        file.write(line + "\n")
    print(line)
    return 0


if __name__ == "__main__":
    sys.exit(main())
