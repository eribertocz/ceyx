#!/usr/bin/env python3
"""Re-run one run of `ci` or of `release` that the queue dropped (CIN-3.19), in `requeue`.

A run waits in its group of CIN-3.17: `specification` for a run of `ci` of a branch `spec/`, that
of the repository for any other, those of `release` included. While one runs, only the newest
waiting run of the group is kept, and GitHub drops the others: they report cancelled and none of
their jobs started. When a run of `ci` or of `release` ends, this script reads the runs of both
and the open pull requests and re-runs at most one dropped run, never one whose group has a run of
either that waits, which the re-run would drop. The runs of one workflow on one commit are looked
at together, `ci` before `release`:

- first those of the last commit of `main`, when none of them passed or is in progress;
- else those of the head of the open pull request pushed first (its first run was created first),
  among those that were all dropped.

A head that is no longer the head of its pull request is never re-run, and a run that failed is
never re-run (CIN-3.3). It writes one line in the summary of its run: the address of the run
re-run, or `none`. It reads no secret but the token of the run, and prints no token.

Usage: python3 scripts/ci/requeue.py (in a run of GitHub Actions)
"""
import os
import sys

import github_api
from github_issue import instant
from nightly import WAITING, jobs_of

CI = "ci.yml"
RELEASE = "release.yml"
# For one commit, `ci` first (CIN-3.19).
WORKFLOWS = (CI, RELEASE)
MAIN = "main"
SUCCESS = "success"
CANCELLED = "cancelled"
COMPLETED = "completed"
IN_PROGRESS = "in_progress"
NONE = "none"
PULL_REQUEST = "pull_request"
SPECIFICATION_BRANCH = "spec/"
SPECIFICATION = "specification"
REPOSITORY = "repository"


def workflow_of(run):
    """Return the file of the workflow of a run."""
    return run["path"].split("@", 1)[0].rsplit("/", 1)[-1]


def group_of(run):
    """Return the group of CIN-3.17 a run waits in, as `ci.yml` and `release.yml` name it."""
    of_specification = (workflow_of(run) == CI and run["event"] == PULL_REQUEST
                        and run["head_branch"].startswith(SPECIFICATION_BRANCH))
    return SPECIFICATION if of_specification else REPOSITORY


def is_dropped(run, jobs):
    """Tell whether a run was dropped from the wait: it reports cancelled and none of its
    `jobs` got a runner."""
    if run["status"] != COMPLETED or run["conclusion"] != CANCELLED:
        return False
    return not any(job.get("runner_name") or job.get("steps") for job in jobs)


def newest_dropped(runs, jobs_by_run):
    """Return the newest dropped run of `runs`, or None."""
    dropped = [run for run in runs if is_dropped(run, jobs_by_run.get(run["id"], []))]
    return max(dropped, key=lambda run: instant(run["created_at"]), default=None)


def main_runs(runs, jobs_by_run, main_head):
    """Return the dropped runs of the last commit of `main` to re-run, at most one for each
    workflow, in their order: none for a workflow that has a run of that commit that passed or is
    in progress."""
    found = []
    for workflow in WORKFLOWS:
        of_main = [run for run in runs
                   if run["head_sha"] == main_head and workflow_of(run) == workflow]
        if any(run["conclusion"] == SUCCESS or run["status"] == IN_PROGRESS for run in of_main):
            continue
        dropped = newest_dropped(of_main, jobs_by_run)
        if dropped is not None:
            found.append(dropped)
    return found


def pull_request_runs(runs, jobs_by_run, pull_requests):
    """Return the dropped runs of the heads of the open pull requests to re-run, the head pushed
    first before the others and `ci` before `release`: one for each workflow whose every run of
    that head was dropped."""
    candidates = []
    for pull in pull_requests:
        of_head = [run for run in runs if run["head_sha"] == pull["head"]["sha"]]
        for order, workflow in enumerate(WORKFLOWS):
            of_workflow = [run for run in of_head if workflow_of(run) == workflow]
            if of_workflow and all(is_dropped(run, jobs_by_run.get(run["id"], []))
                                   for run in of_workflow):
                pushed = min(instant(run["created_at"]) for run in of_head)
                candidates.append((pushed, pull["number"], order,
                                   newest_dropped(of_workflow, jobs_by_run)))
    return [candidate[-1] for candidate in sorted(candidates, key=lambda found: found[:3])]


def choose(runs, jobs_by_run, pull_requests, main_head):
    """Return the one run of `ci` or of `release` to re-run, or None.

    `runs` are the runs of both that were read, `jobs_by_run` the jobs of each cancelled run by
    its id, `pull_requests` the open pull requests and `main_head` the last commit of `main`.
    """
    unique = list({run["id"]: run for run in runs}.values())
    waiting = {group_of(run) for run in unique if run["status"] in WAITING}
    candidates = (main_runs(unique, jobs_by_run, main_head)
                  + pull_request_runs(unique, jobs_by_run, pull_requests))
    return next((run for run in candidates if group_of(run) not in waiting), None)


def runs_of(client, actions, query):
    """Return the runs of `ci` and of `release` that match `query`, newest first, up to one page
    of each."""
    return [run for workflow in WORKFLOWS
            for run in client.rest(f"{actions}/workflows/{workflow}/runs?{query}"
                                   f"&per_page={github_api.PAGE_SIZE}")["workflow_runs"]]


def read_state(client, repository):
    """Read the runs of `ci` and of `release`, the jobs of the cancelled ones, the open pull
    requests and the last commit of `main`."""
    actions = f"{repository}/actions"
    main_head = client.rest(f"{repository}/branches/{MAIN}")["commit"]["sha"]
    pull_requests = client.rest_pages(f"{repository}/pulls")
    runs = []
    for status in WAITING:
        runs.extend(runs_of(client, actions, f"status={status}"))
    for head in [main_head] + [pull["head"]["sha"] for pull in pull_requests]:
        runs.extend(runs_of(client, actions, f"head_sha={head}"))
    jobs_by_run = {run["id"]: jobs_of(client, actions, run["id"], run["run_attempt"])
                   for run in runs if run["conclusion"] == CANCELLED}
    return runs, jobs_by_run, pull_requests, main_head


def requeue(client, owner, name):
    """Re-run at most one dropped run and write it, or `none`, in the summary."""
    repository = f"repos/{owner}/{name}"
    chosen = choose(*read_state(client, repository))
    line = NONE
    if chosen is not None:
        client.send(f"{client.api_url}/{repository}/actions/runs/{chosen['id']}/rerun", {})
        line = chosen["html_url"]
    with open(os.environ["GITHUB_STEP_SUMMARY"], "a", encoding="utf-8") as file:
        file.write(line + "\n")
    print(f"CIN-3.19: {line}")


def main(arguments):
    """Run the re-run; any argument is a usage error."""
    if arguments:
        print("usage: requeue.py")
        return 2
    client = github_api.client_from_environment()
    owner, name = github_api.repository_from_environment()
    requeue(client, owner, name)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
