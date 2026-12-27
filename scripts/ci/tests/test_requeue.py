"""Tests of the workflow `requeue`, which re-runs the runs of `ci` and of `release` the queue
dropped (CIN-3.19; testing-and-ci.md test cases 35 to 37). Every run, job and pull request is invented; no network.
"""
import os
import tempfile
import unittest
from unittest import mock

import scripts.ci.tests.support  # Puts scripts/ci on the import path.

import requeue

MAIN_HEAD = "a" * 40
HEAD_A = "b" * 40
HEAD_B = "c" * 40
PUSHED_OVER = "d" * 40
TOKEN = "invented-token-of-the-run"
STARTED_JOB = {"name": "lint", "runner_name": "runner 1", "steps": [{"name": "Set up job"}]}
WAITING_JOB = {"name": "lint", "runner_name": None, "steps": []}


def run(identifier, head, created, status="completed", conclusion="cancelled",
        branch="issue-7-invented", workflow=requeue.CI):
    event = "push" if head == MAIN_HEAD else "pull_request"
    return {"id": identifier, "head_sha": head, "created_at": created, "status": status,
            "conclusion": conclusion, "run_attempt": 1, "event": event,
            "path": f".github/workflows/{workflow}",
            "head_branch": "main" if head == MAIN_HEAD else branch,
            "html_url": f"https://github.invalid/runs/{identifier}"}


def pull_request(number, head):
    return {"number": number, "head": {"sha": head}}


def dropped_jobs(*runs):
    """Return the jobs of runs dropped from the wait: none of them got a runner."""
    return {each["id"]: [WAITING_JOB] for each in runs}


class ChooseTest(unittest.TestCase):
    def test_cin_3_19_case_35_the_first_dropped_head_then_the_next(self):
        """Test case 35: A then B dropped, nothing waits; A is re-run, then, when A ends, B."""
        run_a = run(1, HEAD_A, "2026-12-20T10:00:00Z")
        run_b = run(2, HEAD_B, "2026-12-20T10:05:00Z")
        passed_main = run(3, MAIN_HEAD, "2026-12-20T09:00:00Z", conclusion="success")
        pulls = [pull_request(8, HEAD_B), pull_request(7, HEAD_A)]
        jobs = dropped_jobs(run_a, run_b)
        chosen = requeue.choose([passed_main, run_b, run_a], jobs, pulls, MAIN_HEAD)
        self.assertEqual(chosen, run_a)
        ended_a = dict(run_a, conclusion="success", run_attempt=2)
        jobs[ended_a["id"]] = [STARTED_JOB]
        chosen = requeue.choose([passed_main, run_b, ended_a], jobs, pulls, MAIN_HEAD)
        self.assertEqual(chosen, run_b)

    def test_cin_3_19_case_36_nothing_is_re_run_while_a_run_waits(self):
        """Test case 36: a run of `ci` waits; nothing is re-run."""
        run_a = run(1, HEAD_A, "2026-12-20T10:00:00Z")
        waiting = run(2, HEAD_B, "2026-12-20T10:05:00Z", status="pending", conclusion=None)
        pulls = [pull_request(7, HEAD_A), pull_request(8, HEAD_B)]
        self.assertIsNone(requeue.choose([waiting, run_a], dropped_jobs(run_a), pulls,
                                         MAIN_HEAD))

    def test_cin_3_19_cin_3_17_a_run_that_waits_holds_only_the_dropped_runs_of_its_group(self):
        """A run waiting for a branch `spec/` lets an implementation go, and the other way."""
        passed_main = run(3, MAIN_HEAD, "2026-12-20T09:00:00Z", conclusion="success")
        pulls = [pull_request(7, HEAD_A), pull_request(8, HEAD_B)]
        for dropped_branch, waiting_branch, runs_again in (
                ("issue-7-invented", "spec/invented", True),
                ("spec/invented", "issue-7-invented", True),
                ("spec/invented", "spec/other", False),
                ("issue-7-invented", "issue-8-invented", False)):
            with self.subTest(dropped=dropped_branch, waiting=waiting_branch):
                dropped = run(1, HEAD_A, "2026-12-20T10:00:00Z", branch=dropped_branch)
                waiting = run(2, HEAD_B, "2026-12-20T10:05:00Z", status="pending",
                              conclusion=None, branch=waiting_branch)
                chosen = requeue.choose([waiting, dropped, passed_main], dropped_jobs(dropped),
                                        pulls, MAIN_HEAD)
                self.assertEqual(chosen, dropped if runs_again else None)

    def test_cin_3_19_cin_3_17_main_waits_in_the_group_of_the_repository(self):
        """While an implementation waits, `main` is not re-run and a specification is."""
        dropped_main = run(1, MAIN_HEAD, "2026-12-20T09:00:00Z")
        waiting = run(2, HEAD_B, "2026-12-20T10:05:00Z", status="queued", conclusion=None)
        specification = run(3, HEAD_A, "2026-12-20T10:00:00Z", branch="spec/invented")
        pulls = [pull_request(7, HEAD_A), pull_request(8, HEAD_B)]
        jobs = dropped_jobs(dropped_main, specification)
        self.assertIsNone(requeue.choose([dropped_main, waiting], jobs, pulls, MAIN_HEAD))
        self.assertEqual(requeue.choose([dropped_main, waiting, specification], jobs, pulls,
                                        MAIN_HEAD), specification)

    def test_cin_3_19_case_36_a_head_pushed_over_is_never_re_run(self):
        """Test case 36: a dropped head that is no longer the head of its pull request."""
        old_head = run(1, PUSHED_OVER, "2026-12-20T10:00:00Z")
        passed_main = run(2, MAIN_HEAD, "2026-12-20T09:00:00Z", conclusion="success")
        pulls = [pull_request(7, HEAD_A)]
        self.assertIsNone(requeue.choose([old_head, passed_main], dropped_jobs(old_head), pulls,
                                         MAIN_HEAD))

    def test_cin_3_19_case_37_the_run_of_main_first(self):
        """Test case 37: the last commit of `main` and a pull request head were both dropped."""
        run_a = run(1, HEAD_A, "2026-12-20T09:00:00Z")
        run_main = run(2, MAIN_HEAD, "2026-12-20T10:00:00Z")
        pulls = [pull_request(7, HEAD_A)]
        chosen = requeue.choose([run_main, run_a], dropped_jobs(run_a, run_main), pulls,
                                MAIN_HEAD)
        self.assertEqual(chosen, run_main)

    def test_cin_3_19_main_in_progress_lets_a_pull_request_go(self):
        run_a = run(1, HEAD_A, "2026-12-20T09:00:00Z")
        running = run(2, MAIN_HEAD, "2026-12-20T10:00:00Z", status="in_progress",
                      conclusion=None)
        chosen = requeue.choose([running, run_a], dropped_jobs(run_a),
                                [pull_request(7, HEAD_A)], MAIN_HEAD)
        self.assertEqual(chosen, run_a)

    def test_cin_3_19_a_run_that_failed_is_never_re_run(self):
        failed = run(1, HEAD_A, "2026-12-20T10:00:00Z", conclusion="failure")
        failed_main = run(2, MAIN_HEAD, "2026-12-20T09:00:00Z", conclusion="failure")
        jobs = {1: [STARTED_JOB], 2: [STARTED_JOB]}
        self.assertIsNone(requeue.choose([failed, failed_main], jobs,
                                         [pull_request(7, HEAD_A)], MAIN_HEAD))

    def test_cin_3_19_a_run_cancelled_after_its_jobs_started_is_not_dropped(self):
        cancelled = run(1, HEAD_A, "2026-12-20T10:00:00Z")
        passed_main = run(2, MAIN_HEAD, "2026-12-20T09:00:00Z", conclusion="success")
        self.assertIsNone(requeue.choose([cancelled, passed_main], {1: [STARTED_JOB]},
                                         [pull_request(7, HEAD_A)], MAIN_HEAD))

    def test_cin_3_19_a_head_with_another_run_is_not_re_run(self):
        dropped = run(1, HEAD_A, "2026-12-20T10:00:00Z")
        passed = run(2, HEAD_A, "2026-12-20T10:01:00Z", conclusion="success")
        passed_main = run(3, MAIN_HEAD, "2026-12-20T09:00:00Z", conclusion="success")
        self.assertIsNone(requeue.choose([dropped, passed, passed_main], dropped_jobs(dropped),
                                         [pull_request(7, HEAD_A)], MAIN_HEAD))

    def test_cin_3_19_a_run_without_jobs_is_dropped(self):
        dropped = run(1, HEAD_A, "2026-12-20T10:00:00Z")
        passed_main = run(2, MAIN_HEAD, "2026-12-20T09:00:00Z", conclusion="success")
        self.assertEqual(requeue.choose([dropped, passed_main], {1: []},
                                        [pull_request(7, HEAD_A)], MAIN_HEAD), dropped)


class ReleaseTest(unittest.TestCase):
    """The runs of `release`, which wait in the group of the repository beside those of `ci`."""

    def setUp(self):
        self.passed_main = run(1, MAIN_HEAD, "2026-12-20T08:00:00Z", conclusion="success")
        self.passed = run(2, HEAD_A, "2026-12-20T10:00:00Z", conclusion="success")
        self.release = run(3, HEAD_A, "2026-12-20T10:00:01Z", workflow=requeue.RELEASE)
        self.pulls = [pull_request(7, HEAD_A), pull_request(8, HEAD_B)]

    def choose(self, *runs, dropped):
        return requeue.choose(list(runs), dropped_jobs(*dropped), self.pulls, MAIN_HEAD)

    def test_cin_3_19_case_35a_the_dropped_release_of_a_pull_request_whose_ci_passed(self):
        """Test case 35a: the `ci` passed, its `release` was dropped and `main` passed."""
        self.assertEqual(self.choose(self.passed_main, self.passed, self.release,
                                     dropped=[self.release]), self.release)

    def test_cin_3_19_for_one_commit_ci_is_re_run_before_release(self):
        dropped = dict(self.passed, conclusion="cancelled")
        self.assertEqual(self.choose(self.release, dropped, self.passed_main,
                                     dropped=[self.release, dropped]), dropped)

    def test_cin_3_19_a_release_that_failed_or_that_has_another_run_is_not_re_run(self):
        failed = dict(self.release, conclusion="failure")
        self.assertIsNone(self.choose(self.passed_main, self.passed, failed, dropped=[]))
        again = dict(self.release, id=4, conclusion="success")
        self.assertIsNone(self.choose(self.passed_main, self.passed, self.release, again,
                                      dropped=[self.release]))

    def test_cin_3_19_the_dropped_release_of_the_last_commit_of_main_after_its_ci(self):
        """The run of a tag on the last commit of `main`."""
        tag = run(5, MAIN_HEAD, "2026-12-20T09:00:00Z", workflow=requeue.RELEASE)
        self.assertEqual(self.choose(self.release, tag, self.passed_main, self.passed,
                                     dropped=[self.release, tag]), tag)
        dropped_main = dict(self.passed_main, conclusion="cancelled")
        self.assertEqual(self.choose(self.release, tag, dropped_main, self.passed,
                                     dropped=[self.release, tag, dropped_main]), dropped_main)

    def test_cin_3_19_cin_3_17_ci_of_main_and_release_never_drop_each_other(self):
        """While either waits in the group of the repository, the other is not re-run into it."""
        dropped_main = dict(self.passed_main, conclusion="cancelled")
        for status in ("queued", "pending", "waiting", "requested"):
            with self.subTest(status=status):
                waiting_release = dict(self.release, status=status, conclusion=None)
                self.assertIsNone(self.choose(dropped_main, self.passed, waiting_release,
                                              dropped=[dropped_main]))
                waiting_main = dict(self.passed_main, status=status, conclusion=None)
                self.assertIsNone(self.choose(waiting_main, self.passed, self.release,
                                              dropped=[self.release]))

    def test_cin_3_19_cin_3_17_a_release_never_waits_in_the_group_of_the_specification(self):
        release = dict(self.release, head_branch="spec/invented")
        self.assertEqual(requeue.group_of(release), requeue.REPOSITORY)
        self.assertEqual(requeue.group_of(dict(release, path=".github/workflows/ci.yml")),
                         requeue.SPECIFICATION)


class FakeClient:
    """Answers the requests of `requeue` from invented runs, and records what it sends."""

    api_url = "https://api.github.invalid"

    def __init__(self, runs, jobs, pulls):
        self.runs = runs
        self.jobs = jobs
        self.pulls = pulls
        self.sent = []

    def rest(self, path):
        if path.endswith("/branches/main"):
            return {"commit": {"sha": MAIN_HEAD}}
        if "/jobs?" in path:
            identifier = int(path.split("/runs/")[1].split("/")[0])
            return {"jobs": self.jobs[identifier]}
        address, query = path.split("?", 1)
        runs = [each for each in self.runs
                if address.endswith(f"/workflows/{requeue.workflow_of(each)}/runs")]
        if query.startswith("status="):
            status = query.split("&")[0].split("=")[1]
            return {"workflow_runs": [each for each in runs if each["status"] == status]}
        head = query.split("&")[0].split("=")[1]
        return {"workflow_runs": [each for each in runs if each["head_sha"] == head]}

    def rest_pages(self, path):
        return self.pulls

    def send(self, url, document=None):
        self.sent.append(url)
        return {}


class RequeueTest(unittest.TestCase):
    def run_requeue(self, client):
        with tempfile.TemporaryDirectory() as folder:
            summary = os.path.join(folder, "summary.md")
            with mock.patch.dict(os.environ, {"GITHUB_STEP_SUMMARY": summary,
                                              "GITHUB_TOKEN": TOKEN}):
                with mock.patch("builtins.print") as printed:
                    requeue.requeue(client, "eribertocz", "ceyx")
            with open(summary, encoding="utf-8") as file:
                return file.read(), printed

    def test_cin_3_19_re_runs_one_run_and_writes_it_in_one_line(self):
        run_a = run(1, HEAD_A, "2026-12-20T10:00:00Z")
        run_b = run(2, HEAD_B, "2026-12-20T10:05:00Z")
        run_main = run(3, MAIN_HEAD, "2026-12-20T09:00:00Z", conclusion="success")
        client = FakeClient([run_a, run_b, run_main], {1: [WAITING_JOB], 2: [WAITING_JOB]},
                            [pull_request(7, HEAD_A), pull_request(8, HEAD_B)])
        summary, printed = self.run_requeue(client)
        self.assertEqual(client.sent, [
            f"{client.api_url}/repos/eribertocz/ceyx/actions/runs/1/rerun"])
        self.assertEqual(summary, f"{run_a['html_url']}\n")
        for call in printed.call_args_list:
            self.assertNotIn(TOKEN, str(call))

    def test_cin_3_19_case_35a_reads_the_runs_of_release_too(self):
        passed = run(1, HEAD_A, "2026-12-20T10:00:00Z", conclusion="success")
        release = run(2, HEAD_A, "2026-12-20T10:00:01Z", workflow=requeue.RELEASE)
        run_main = run(3, MAIN_HEAD, "2026-12-20T09:00:00Z", conclusion="success")
        client = FakeClient([passed, release, run_main], {2: [WAITING_JOB]},
                            [pull_request(7, HEAD_A)])
        summary, _ = self.run_requeue(client)
        self.assertEqual(client.sent, [
            f"{client.api_url}/repos/eribertocz/ceyx/actions/runs/2/rerun"])
        self.assertEqual(summary, f"{release['html_url']}\n")

    def test_cin_3_19_writes_none_when_nothing_is_dropped(self):
        run_main = run(3, MAIN_HEAD, "2026-12-20T09:00:00Z", conclusion="success")
        client = FakeClient([run_main], {}, [])
        summary, _ = self.run_requeue(client)
        self.assertEqual(client.sent, [])
        self.assertEqual(summary, "none\n")


if __name__ == "__main__":
    unittest.main()
