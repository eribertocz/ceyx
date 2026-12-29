#!/usr/bin/env python3
"""The nightly runs on the shared runners (CIN-3.16).

`--previous` (the first job of a nightly workflow): on a scheduled run, reads the previous
scheduled run of the same workflow on `main`. When it ran on the same commit and passed, this
run reports that result in its summary and writes the output `passed=true`, so that its other
jobs do not run; in any other case, and on any other event, it writes `passed=false`. It also
writes the output `week`, the ISO week of the creation of the run, which the keys of the caches
of a nightly workflow carry, so that its runs start from empty caches once a week (CIN-3.14).

`--macos` (the same job of `full-matrix`): writes `macos_passed=true` when a push of this commit to
`main` already passed `platforms` on its two macOS targets, so that it does not run them again; a
push whose tree passed in a pull request ran none (CIN-3.17).

`--watch` (a job of a scheduled run, beside its checks): while another job of the run waits for
a runner, it looks again every minute; when one has waited 60 minutes, it is an outage, not a
failure, and the run is cancelled. It ends when no other job waits.

`--outage` (the workflow `outage`, when a scheduled run ends cancelled): when its first attempt
cancelled jobs that never got a runner after waiting 60 minutes, and no job failed, it runs
those jobs again, once. A second attempt is never run again.

Every time comes from GitHub, never from the clock of the machine. Nothing else is retried
(CIN-3.3).

Usage: python3 scripts/ci/nightly.py --previous | --macos | --watch | --outage (in a run of GitHub
Actions; `--outage` reads the run from `OUTAGE_RUN_ID`)
"""
import os
import sys
import time

import changed_paths
import github_api
from github_issue import instant

SCHEDULE = "schedule"
MAIN = "main"
SUCCESS = "success"
FAILURE = "failure"
CANCELLED = "cancelled"
COMPLETED = "completed"
WAITING = ("queued", "waiting", "pending", "requested")
OUTAGE_SECONDS = 60 * 60
POLL_SECONDS = 60
WATCH_JOB = "runners"


def previous_result(run, earlier_runs):
    """Return the earlier scheduled run whose result `run` reports, or None when it runs.

    `earlier_runs` are the completed scheduled runs of the same workflow on `main`, newest
    first. `run` reports the result of the newest one created before it, when that one ran on
    the same commit and passed.
    """
    if run["event"] != SCHEDULE:
        return None
    before = [earlier for earlier in earlier_runs if earlier["id"] != run["id"]
              and instant(earlier["created_at"]) < instant(run["created_at"])]
    if not before:
        return None
    newest = max(before, key=lambda earlier: instant(earlier["created_at"]))
    if newest["head_sha"] == run["head_sha"] and newest["conclusion"] == SUCCESS:
        return newest
    return None


def waited_too_long(jobs, now):
    """Return the names of the jobs, the watch left out, waiting for a runner 60 minutes."""
    return [job["name"] for job in jobs if job["name"] != WATCH_JOB
            and job["status"] in WAITING
            and (now - instant(job["created_at"])).total_seconds() >= OUTAGE_SECONDS]


def still_waiting(jobs):
    """Tell whether a job of the run, the watch left out, still waits for a runner."""
    return any(job["name"] != WATCH_JOB and job["status"] in WAITING for job in jobs)


def never_started(job):
    """Tell whether a job ended cancelled without getting a runner, after 60 minutes."""
    if job.get("conclusion") != CANCELLED or job.get("runner_name") or job.get("steps"):
        return False
    if not job.get("completed_at"):
        return False
    waited = instant(job["completed_at"]) - instant(job["created_at"])
    return waited.total_seconds() >= OUTAGE_SECONDS


def is_outage(run, jobs):
    """Tell whether a run ended in an outage to run again: its first scheduled attempt was
    cancelled, a job never got a runner in 60 minutes, and no job failed."""
    if run["event"] != SCHEDULE or run["run_attempt"] != 1 or run["conclusion"] != CANCELLED:
        return False
    if any(job.get("conclusion") == FAILURE for job in jobs):
        return False
    return any(never_started(job) for job in jobs)


def jobs_of(client, actions, run_id, attempt):
    """Return every job of one attempt of a run."""
    found = []
    page = 1
    while True:
        answer = client.rest(f"{actions}/runs/{run_id}/attempts/{attempt}/jobs"
                             f"?per_page={github_api.PAGE_SIZE}&page={page}")
        found.extend(answer["jobs"])
        if len(answer["jobs"]) < github_api.PAGE_SIZE:
            return found
        page += 1


def week_of(run):
    """Return the ISO week of the creation of a run, such as `2026-W51`."""
    year, week, _ = instant(run["created_at"]).isocalendar()
    return f"{year}-W{week:02d}"


def write_output(line):
    """Append one `name=value` line to the outputs of the step."""
    with open(os.environ["GITHUB_OUTPUT"], "a", encoding="utf-8") as file:
        file.write(line + "\n")


def report_previous(client, actions):
    """Write `passed=true` and the summary when this run reports last night's result."""
    run = client.rest(f"{actions}/runs/{os.environ['GITHUB_RUN_ID']}")
    earlier = []
    if run["event"] == SCHEDULE:
        earlier = client.rest(
            f"{actions}/workflows/{run['workflow_id']}/runs?event={SCHEDULE}&branch={MAIN}"
            f"&status={COMPLETED}&per_page={github_api.PAGE_SIZE}")["workflow_runs"]
    found = previous_result(run, earlier)
    write_output(f"week={week_of(run)}")
    if found is None:
        write_output("passed=false")
        print("CIN-3.16: every job runs")
        return
    with open(os.environ["GITHUB_STEP_SUMMARY"], "a", encoding="utf-8") as file:
        file.write(f"The commit {run['head_sha']} passed in full in the run {found['html_url']};"
                   " this run reports that result and runs no job (CIN-3.16).\n")
    write_output("passed=true")
    print(f"CIN-3.16: {run['head_sha']} passed in full in {found['html_url']}")


def report_macos(client, actions):
    """Write whether a push of this commit already passed `platforms` on macOS."""
    runs = client.rest(f"{actions}/workflows/ci.yml/runs?event=push&branch={MAIN}"
                       f"&head_sha={os.environ['GITHUB_SHA']}"
                       f"&per_page={github_api.PAGE_SIZE}")["workflow_runs"]
    expected = {f"platforms ({target})" for target in changed_paths.MACOS_TARGETS}
    found = any(expected <= {job["name"] for job in
                             jobs_of(client, actions, run["id"], run["run_attempt"])
                             if job["conclusion"] == SUCCESS} for run in runs)
    write_output(f"macos_passed={'true' if found else 'false'}")
    print(f"CIN-3.16: macOS {'passed on the push of this commit' if found else 'runs'}")


def watch(client, actions):
    """Look every minute at the jobs of this run; cancel it when one waited 60 minutes."""
    run_id = os.environ["GITHUB_RUN_ID"]
    attempt = os.environ.get("GITHUB_RUN_ATTEMPT", "1")
    while True:
        jobs = jobs_of(client, actions, run_id, attempt)
        late = waited_too_long(jobs, client.now())
        if late:
            print(f"CIN-3.16: no runner in 60 minutes for {', '.join(late)}; an outage")
            client.send(f"{client.api_url}/{actions}/runs/{run_id}/cancel", {})
            return
        if not still_waiting(jobs):
            print("CIN-3.16: every job has its runner")
            return
        time.sleep(POLL_SECONDS)


def run_again(client, actions):
    """Run again, once, the jobs of an outage of the run `OUTAGE_RUN_ID`."""
    run = client.rest(f"{actions}/runs/{os.environ['OUTAGE_RUN_ID']}")
    if not is_outage(run, jobs_of(client, actions, run["id"], run["run_attempt"])):
        print("CIN-3.16: not an outage; nothing runs again")
        return
    client.send(f"{client.api_url}/{actions}/runs/{run['id']}/rerun-failed-jobs", {})
    print(f"CIN-3.16: an outage; the jobs without a runner of {run['html_url']} run again once")


def main(arguments):
    """Run `--previous`, `--macos`, `--watch` or `--outage`; any other argument is a usage error."""
    commands = {"--previous": report_previous, "--macos": report_macos, "--watch": watch,
                "--outage": run_again}
    if len(arguments) != 1 or arguments[0] not in commands:
        print("usage: nightly.py --previous | --macos | --watch | --outage")
        return 2
    client = github_api.client_from_environment()
    owner, name = github_api.repository_from_environment()
    commands[arguments[0]](client, f"repos/{owner}/{name}/actions")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
