#!/usr/bin/env python3
"""Re-run one run of `ci` that the queue dropped (CIN-3.19), in the workflow `requeue`.

A run of `ci` waits in its group of CIN-3.17: `specification` for a branch `spec/`, that of the
repository for any other. While one runs, only the newest waiting run of the group is kept, and
GitHub drops the others: they report cancelled and none of their jobs started. When a run of `ci`
ends, this script reads the runs of `ci` and the open pull requests and re-runs at most one
dropped run, never one whose group has a run of `ci` that waits, which the re-run would drop:

- that of the last commit of `main`, when that commit has no run that passed or is in progress;
- else that of the head of the open pull request pushed first (its first run of `ci` was created
  first), among the heads whose every run was dropped.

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

WORKFLOW = "ci.yml"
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


def group_of(run):
    """Return the group of CIN-3.17 a run of `ci` waits in, as `ci.yml` names it."""
    of_specification = (run["event"] == PULL_REQUEST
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


def main_run(runs, jobs_by_run, main_head):
    """Return the dropped run of the last commit of `main` to re-run, or None when that commit
    has a run that passed or is in progress, or no dropped run."""
    of_main = [run for run in runs if run["head_sha"] == main_head]
    if any(run["conclusion"] == SUCCESS or run["status"] == IN_PROGRESS for run in of_main):
        return None
    return newest_dropped(of_main, jobs_by_run)


def pull_request_run(runs, jobs_by_run, pull_requests, waiting):
    """Return the dropped run of the head pushed first among the heads of the open pull
    requests whose every run was dropped, in a group not in `waiting`, or None."""
    candidates = []
    for pull in pull_requests:
        head = pull["head"]["sha"]
        of_head = [run for run in runs if run["head_sha"] == head]
        if of_head and all(is_dropped(run, jobs_by_run.get(run["id"], [])) for run in of_head):
            pushed = min(instant(run["created_at"]) for run in of_head)
            dropped = newest_dropped(of_head, jobs_by_run)
            if group_of(dropped) not in waiting:
                candidates.append((pushed, pull["number"], dropped))
    if not candidates:
        return None
    return min(candidates, key=lambda candidate: candidate[:2])[2]


def choose(runs, jobs_by_run, pull_requests, main_head):
    """Return the one run of `ci` to re-run, or None.

    `runs` are the runs of `ci` that were read, `jobs_by_run` the jobs of each cancelled run
    by its id, `pull_requests` the open pull requests and `main_head` the last commit of `main`.
    """
    unique = list({run["id"]: run for run in runs}.values())
    waiting = {group_of(run) for run in unique if run["status"] in WAITING}
    chosen = main_run(unique, jobs_by_run, main_head)
    if chosen is not None and group_of(chosen) not in waiting:
        return chosen
    return pull_request_run(unique, jobs_by_run, pull_requests, waiting)


def runs_of(client, actions, query):
    """Return the runs of `ci` that match `query`, newest first, up to one page."""
    return client.rest(f"{actions}/workflows/{WORKFLOW}/runs?{query}"
                       f"&per_page={github_api.PAGE_SIZE}")["workflow_runs"]


def read_state(client, repository):
    """Read the runs of `ci`, the jobs of the cancelled ones, the open pull requests and the
    last commit of `main`."""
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
    """Re-run at most one dropped run of `ci` and write it, or `none`, in the summary."""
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
