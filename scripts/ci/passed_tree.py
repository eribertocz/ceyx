#!/usr/bin/env python3
"""A push to `main` whose tree passed in a pull request runs no check again (CIN-3.17).

In the job `changes` of `ci`, on a push. It writes the output `passed=true`, and the address of the
run in the summary, when the tree of the pushed commit is, byte for byte, one that a run of `ci`
checked whole: the commit is a merge, its tree is that of the head merged, and a run of `ci` of a
pull request of this repository passed on that head. In any other case, and when GitHub does not
answer, it writes `passed=false` and every check runs.

A run of a pull request checks its head merged with `main` as it was then. So every commit that
`main` had and the head did not must add nothing to it: merged with the head, it gives the same tree.

The nightly runs and `release` never use it (CIN-4.2). It needs the whole history.

Usage: python3 scripts/ci/passed_tree.py (in a push run of GitHub Actions)
"""
import os
import subprocess
import sys

import git_history
import github_api

CI = "ci.yml"
PULL_REQUEST = "pull_request"
COMPLETED = "completed"
SUCCESS = "success"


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


def passed_run(runs, head, repository):
    """Return the run of `ci` that passed on `head`, a commit of a pull request of `repository`
    and not of a fork, or None."""
    for run in runs:
        origin = (run.get("head_repository") or {}).get("full_name")
        if (run["head_sha"] == head and run["event"] == PULL_REQUEST and origin == repository
                and run["status"] == COMPLETED and run["conclusion"] == SUCCESS):
            return run
    return None


def find_run(client, repository, commit):
    """Return the run that checked the tree of `commit` whole and passed, or None."""
    head = merged_head(commit)
    if head is None:
        return None
    answer = client.rest(f"repos/{repository}/actions/workflows/{CI}/runs?event={PULL_REQUEST}"
                         f"&head_sha={head}&per_page={github_api.PAGE_SIZE}")
    return passed_run(answer["workflow_runs"], head, repository)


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
