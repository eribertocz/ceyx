#!/usr/bin/env python3
"""The time budget of CI (CIN-3.10).

`--summary` (the job `timing` of `ci`, or the job `changes` for the kind `text`): writes to the summary of the run, for each of its
checks, how long it waited in the queue (from its creation to its start) and how long it ran
(from its start to its end), in seconds. The legs of `full-matrix`, outside the budget
(CIN-3.12) and run after the others (CIN-3.13), are left out.

`--nightly` (the workflow `ci-time`): reads the pull-request runs of `ci` of the 7 days before
the nightly run, and of the workflows whose checks it took over (CIN-3.17), and groups them by
commit. A commit takes from the creation of its first run to the end of its last check, the
job `timing` and the legs of `full-matrix` left out. A commit is `text` when
its job `test` was skipped (CIN-3.9) and `full` when it ran; a commit with a run cancelled or
not finished, or without a job `test`, is left out, since it has no time of its own. When the
median of a kind is over its budget, 10 minutes for `text` and 30 for `full`, it opens an issue
with the label `spec-defect`, or adds a comment to the open one, naming the five slowest checks
of that kind with their median wait and run time.

The time of the nightly run comes from GitHub (the creation of the run), never from the clock
of the machine. Nothing is retried (CIN-3.3).

Usage: python3 scripts/ci/ci_time.py --summary | --nightly (in a run of GitHub Actions)
"""
import os
import statistics
import sys
import urllib.parse
from dataclasses import dataclass
from datetime import timedelta

import github_api
from github_issue import instant

TEXT = "text"
FULL = "full"
KINDS = (TEXT, FULL)
BUDGET_SECONDS = {TEXT: 10 * 60, FULL: 30 * 60}
WORKFLOWS = {"ci", "conformance", "contracts", "guards", "security"}
TIMING_JOB = "timing"
FULL_MATRIX = "full-matrix"
TEST_JOB = "test"
SKIPPED = "skipped"
CANCELLED = "cancelled"
COMPLETED = "completed"
IN_PROGRESS = "in_progress"
# The checks of the kind `text`, each a step of the job `changes` (CIN-3.9).
TEXT_CHECKS = ("scope", "co-author", "issue-label", "language", "rule-coverage-issue",
               "spec-structure", "rule-coverage", "error-registry")
SLOWEST = 5
DAYS = 7
LABEL = "spec-defect"
ISSUE_TITLE = "CI time over its budget (CIN-3.10)"
TABLE_HEADER = "| Check | Wait (s) | Run (s) |\n|---|---|---|"


@dataclass(frozen=True)
class CommitTime:
    """The time of CI for one commit: its kind, its seconds and (wait, run) of each check."""

    sha: str
    kind: str
    seconds: int
    checks: dict


def seconds_between(start, end):
    """Return the whole seconds from the time `start` to the time `end` of GitHub."""
    return int((instant(end) - instant(start)).total_seconds())


def job_times(job):
    """Return (wait, run) of a job in seconds, or None when it did not run."""
    if job.get("conclusion") == SKIPPED or not job.get("started_at") or not job.get("completed_at"):
        return None
    return (seconds_between(job["created_at"], job["started_at"]),
            seconds_between(job["started_at"], job["completed_at"]))


def measured(job):
    """Tell whether a job counts in the time of CI: not `timing`, not a leg of `full-matrix`."""
    return job["name"] != TIMING_JOB and not job["name"].startswith(FULL_MATRIX)


def check_steps(job):
    """Return (name, seconds) of each step of `job` that ended and is a check of the kind `text`."""
    return [(step["name"], seconds_between(step["started_at"], step["completed_at"]))
            for step in job.get("steps") or []
            if step["name"] in TEXT_CHECKS and step.get("started_at") and step.get("completed_at")]


def run_summary(jobs):
    """Return the summary of one run: the wait and run time of each measured job. The checks that
    ran as steps of the job that writes it, those of the kind `text` (CIN-3.9), each have the wait
    of that job and their own time."""
    running = [(job, check_steps(job)) for job in jobs if job.get("status") == IN_PROGRESS]
    running = [(job, steps) for job, steps in running if steps]
    if running:
        [(job, steps)] = running
        wait = seconds_between(job["created_at"], job["started_at"])
        return summary_of([f"| {name} | {wait} | {seconds} |" for name, seconds in steps])
    rows = []
    for job in jobs:
        if not measured(job):
            continue
        times = job_times(job)
        if times is None:
            rows.append(f"| {job['name']} | {SKIPPED} | {SKIPPED} |")
        else:
            rows.append(f"| {job['name']} | {times[0]} | {times[1]} |")
    return summary_of(rows)


def summary_of(rows):
    """Return the summary that holds `rows`, one for each check."""
    return "\n".join(["## Time of each check (CIN-3.10)", "", TABLE_HEADER, *rows, ""])


def commit_times(runs, jobs_of_run):
    """Return the CommitTime of every commit of `runs`; `jobs_of_run[id]` lists a run's jobs."""
    by_commit = {}
    for run in runs:
        if run["name"] in WORKFLOWS:
            by_commit.setdefault(run["head_sha"], []).append(run)
    found = []
    for sha, group in by_commit.items():
        time = commit_time(sha, group, jobs_of_run)
        if time is not None:
            found.append(time)
    return found


def commit_time(sha, runs, jobs_of_run):
    """Return the CommitTime of the commit `sha` from its runs, or None when it has none."""
    if any(run["status"] != COMPLETED or run["conclusion"] == CANCELLED for run in runs):
        return None
    jobs = [job for run in runs for job in jobs_of_run.get(run["id"], []) if measured(job)]
    tests = [job for job in jobs if job["name"] == TEST_JOB]
    ends = [job["completed_at"] for job in jobs if job.get("completed_at")]
    if not tests or not ends:
        return None
    start = min((run["created_at"] for run in runs), key=instant)
    checks = {}
    for job in jobs:
        times = job_times(job)
        if times is not None:
            checks[job["name"]] = times
    return CommitTime(
        sha=sha,
        kind=TEXT if tests[0]["conclusion"] == SKIPPED else FULL,
        seconds=seconds_between(start, max(ends, key=instant)),
        checks=checks,
    )


def medians(times):
    """Return the median seconds of each kind that has at least one commit."""
    found = {}
    for kind in KINDS:
        seconds = [time.seconds for time in times if time.kind == kind]
        if seconds:
            found[kind] = statistics.median(seconds)
    return found


def slowest_checks(times, kind):
    """Return (name, median wait, median run) of the five slowest checks of a kind's commits.

    The slowest are those of the longest median wait plus median run; equal ones by name.
    """
    waits, runs = {}, {}
    for time in times:
        if time.kind != kind:
            continue
        for name, (wait, run) in time.checks.items():
            waits.setdefault(name, []).append(wait)
            runs.setdefault(name, []).append(run)
    rows = [(name, round(statistics.median(waits[name])), round(statistics.median(runs[name])))
            for name in waits]
    rows.sort(key=lambda row: (-(row[1] + row[2]), row[0]))
    return rows[:SLOWEST]


def budget_report(times, until):
    """Return the text of the issue for the kinds over their budget, or None when none is."""
    found = medians(times)
    over = [kind for kind in KINDS if kind in found and found[kind] > BUDGET_SECONDS[kind]]
    if not over:
        return None
    lines = [
        f"The median time of CI of the pull-request commits of the {DAYS} days to {until} is"
        " over its budget (CIN-3.10), from the first run of a commit to its last check,"
        " waiting in the queue included.",
        "",
    ]
    for kind in over:
        count = len([time for time in times if time.kind == kind])
        lines.append(f"- {kind}: median {found[kind] / 60:.1f} minutes over {count} commits,"
                     f" budget {BUDGET_SECONDS[kind] // 60} minutes")
    for kind in over:
        lines.extend(["", f"The {SLOWEST} slowest checks of the {kind} commits, median wait"
                      " and run time:", "", TABLE_HEADER])
        lines.extend(f"| {name} | {wait} | {run} |" for name, wait, run in
                     slowest_checks(times, kind))
    return "\n".join(lines) + "\n"


def publish(client, owner, name, text):
    """Add `text` to the open issue of CIN-3.10 labeled `spec-defect`, or open it."""
    repository = f"{client.api_url}/repos/{owner}/{name}"
    open_issues = client.rest(f"repos/{owner}/{name}/issues?state=open&labels={LABEL}"
                              f"&per_page={github_api.PAGE_SIZE}")
    matching = [issue for issue in open_issues
                if issue["title"] == ISSUE_TITLE and "pull_request" not in issue]
    if matching:
        client.send(f"{repository}/issues/{matching[0]['number']}/comments", {"body": text})
    else:
        client.send(f"{repository}/issues",
                    {"title": ISSUE_TITLE, "body": text, "labels": [LABEL]})


def listed(client, path, key):
    """Return every item under `key` of a listed resource of Actions, page after page."""
    items = []
    page = 1
    separator = "&" if "?" in path else "?"
    while True:
        answer = client.rest(f"{path}{separator}per_page={github_api.PAGE_SIZE}&page={page}")
        items.extend(answer[key])
        if len(answer[key]) < github_api.PAGE_SIZE:
            return items
        page += 1


def write_summary(client, owner, name):
    """Write the summary of this run's jobs to the summary file of the step."""
    run_id = os.environ["GITHUB_RUN_ID"]
    attempt = os.environ.get("GITHUB_RUN_ATTEMPT", "1")
    jobs = listed(client, f"repos/{owner}/{name}/actions/runs/{run_id}/attempts/{attempt}/jobs",
                  "jobs")
    with open(os.environ["GITHUB_STEP_SUMMARY"], "a", encoding="utf-8") as file:
        file.write(run_summary(jobs))


def compare_with_budgets(client, owner, name):
    """Measure the commits of the last 7 days and report the kinds over their budget."""
    actions = f"repos/{owner}/{name}/actions/runs"
    until = instant(client.rest(f"{actions}/{os.environ['GITHUB_RUN_ID']}")["created_at"])
    since = (until - timedelta(days=DAYS)).strftime("%Y-%m-%dT%H:%M:%SZ")
    query = urllib.parse.quote(f">={since}")
    runs = [run for run in listed(client, f"{actions}?event=pull_request&created={query}",
                                  "workflow_runs") if run["name"] in WORKFLOWS]
    jobs_of_run = {run["id"]: listed(client, f"{actions}/{run['id']}/jobs", "jobs")
                   for run in runs}
    report = budget_report(commit_times(runs, jobs_of_run), until.date().isoformat())
    if report is None:
        print("CIN-3.10: every kind is within its budget")
        return
    publish(client, owner, name, report)
    print("CIN-3.10: over budget; reported in the issue labeled spec-defect")


def main(arguments):
    """Run `--summary` or `--nightly`; any other argument is a usage error."""
    client = github_api.client_from_environment()
    owner, name = github_api.repository_from_environment()
    if arguments == ["--summary"]:
        write_summary(client, owner, name)
    elif arguments == ["--nightly"]:
        compare_with_budgets(client, owner, name)
    else:
        print("usage: ci_time.py --summary | --nightly")
        return 2
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
