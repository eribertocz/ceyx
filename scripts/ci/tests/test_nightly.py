"""Tests of the nightly runs on the shared runners (CIN-3.16, CIN-3.14): the result of the night
before, the watch of the runners and the outage run again once. Every run and job is invented; no
network.
"""
import datetime
import email.utils
import json
import os
import tempfile
import unittest
from unittest import mock

import scripts.ci.tests.support  # Puts scripts/ci on the import path.

import github_api
import nightly

CREATED = "2026-12-20T02:41:00Z"


def job(name, status="queued", conclusion=None, created=CREATED, completed=None, **more):
    return dict({"name": name, "status": status, "conclusion": conclusion,
                 "created_at": created, "completed_at": completed, "runner_name": None,
                 "steps": []}, **more)


def at(minutes):
    """Return the time `minutes` after CREATED, as GitHub writes it."""
    moment = datetime.datetime(2026, 12, 20, 2, 41, tzinfo=datetime.timezone.utc)
    return (moment + datetime.timedelta(minutes=minutes)).strftime("%Y-%m-%dT%H:%M:%SZ")


def moment(minutes):
    return datetime.datetime.fromisoformat(at(minutes))


class Answer:
    def __init__(self, document, date=None):
        self.text = b"" if document is None else json.dumps(document).encode("utf-8")
        self.headers = {"Date": date}

    def __enter__(self):
        return self

    def __exit__(self, *details):
        return False

    def read(self):
        return self.text


class FakeGitHub:
    """Answers GET requests from `answers`, by the end of their address, and keeps the POSTs."""

    def __init__(self, answers, date=None):
        self.answers = answers
        self.date = date
        self.posted = []

    def __call__(self, request, timeout):
        if request.get_method() == "POST":
            self.posted.append(request.full_url)
            return Answer(None)
        for ending, answer in self.answers.items():
            if ending in request.full_url:
                return Answer(answer, self.date)
        return Answer({}, self.date)


def client(fake):
    return github_api.GitHubClient("token", "https://api.example", "unused", fake)


ACTIONS = "repos/owner/name/actions"


class NightlyTest(unittest.TestCase):
    def test_cin_3_16_the_watch_finds_a_job_without_a_runner_for_60_minutes(self):
        jobs = [job("runners", status="in_progress"), job("end-to-end"),
                job("conformance", status="in_progress")]
        self.assertEqual(nightly.waited_too_long(jobs, moment(59)), [])
        self.assertEqual(nightly.waited_too_long(jobs, moment(60)), ["end-to-end"])
        self.assertTrue(nightly.still_waiting(jobs))
        self.assertFalse(nightly.still_waiting([jobs[0], jobs[2]]))

    def test_cin_3_16_the_watch_cancels_the_run_of_an_outage(self):
        fake = FakeGitHub({"/jobs": {"jobs": [job("runners", status="in_progress"),
                                              job("garbage")]}},
                          date=email.utils.format_datetime(moment(61), usegmt=True))
        with mock.patch.dict(os.environ, {"GITHUB_RUN_ID": "7", "GITHUB_RUN_ATTEMPT": "1"}):
            nightly.watch(client(fake), ACTIONS)
        self.assertEqual(fake.posted, [f"https://api.example/{ACTIONS}/runs/7/cancel"])

    def test_cin_3_16_the_watch_ends_when_every_job_has_its_runner(self):
        fake = FakeGitHub({"/jobs": {"jobs": [job("runners", status="in_progress"),
                                              job("garbage", status="in_progress")]}},
                          date=email.utils.format_datetime(moment(90), usegmt=True))
        with mock.patch.dict(os.environ, {"GITHUB_RUN_ID": "7", "GITHUB_RUN_ATTEMPT": "1"}):
            nightly.watch(client(fake), ACTIONS)
        self.assertEqual(fake.posted, [])

    def test_cin_3_16_the_time_of_the_watch_comes_from_github(self):
        fake = FakeGitHub({}, date="Sun, 20 Dec 2026 03:41:00 GMT")
        self.assertEqual(client(fake).now(), moment(60))

    def test_cin_3_16_an_outage_runs_again_once_and_a_failure_never(self):
        run = {"id": 7, "event": "schedule", "run_attempt": 1, "conclusion": "cancelled",
               "html_url": "run-7"}
        stranded = job("end-to-end", status="completed", conclusion="cancelled",
                       completed=at(61))
        started = job("conformance", status="completed", conclusion="cancelled",
                      completed=at(61), runner_name="hosted", steps=[{"name": "checkout"}])
        self.assertTrue(nightly.is_outage(run, [stranded, started]))
        self.assertFalse(nightly.is_outage(dict(run, run_attempt=2), [stranded]))
        self.assertFalse(nightly.is_outage(dict(run, event="workflow_dispatch"), [stranded]))
        self.assertFalse(nightly.is_outage(dict(run, conclusion="failure"), [stranded]))
        self.assertFalse(nightly.is_outage(run, [stranded, dict(started, conclusion="failure")]))
        self.assertFalse(nightly.is_outage(run, [dict(stranded, completed_at=at(59))]))
        self.assertFalse(nightly.is_outage(run, [started]))

    def test_cin_3_16_the_outage_asks_github_to_run_the_cancelled_jobs_again(self):
        run = {"id": 7, "event": "schedule", "run_attempt": 1, "conclusion": "cancelled",
               "html_url": "run-7"}
        stranded = job("garbage", status="completed", conclusion="cancelled", completed=at(70))
        fake = FakeGitHub({"/attempts/1/jobs": {"jobs": [stranded]}, "/runs/7": run})
        with mock.patch.dict(os.environ, {"OUTAGE_RUN_ID": "7"}):
            nightly.run_again(client(fake), ACTIONS)
        self.assertEqual(fake.posted, [f"https://api.example/{ACTIONS}/runs/7/rerun-failed-jobs"])

    def test_cin_3_16_cin_3_14_previous_writes_the_result_and_the_week(self):
        run = {"id": 9, "event": "schedule", "head_sha": "abc", "created_at": CREATED,
               "workflow_id": 3}
        earlier = {"id": 8, "head_sha": "abc", "conclusion": "success",
                   "created_at": "2026-12-19T02:41:00Z", "html_url": "run-8"}
        fake = FakeGitHub({"/workflows/3/runs": {"workflow_runs": [run, earlier]},
                           "/runs/9": run})
        with tempfile.TemporaryDirectory() as folder:
            output = os.path.join(folder, "output")
            summary = os.path.join(folder, "summary")
            with mock.patch.dict(os.environ, {"GITHUB_RUN_ID": "9", "GITHUB_OUTPUT": output,
                                              "GITHUB_STEP_SUMMARY": summary}):
                nightly.report_previous(client(fake), ACTIONS)
            with open(output, encoding="utf-8") as file:
                self.assertEqual(file.read(), "week=2026-W51\npassed=true\n")
            with open(summary, encoding="utf-8") as file:
                self.assertIn("passed in full in the run run-8", file.read())

    def test_cin_3_9_cin_3_16_macos_does_not_run_at_night_on_a_commit_whose_push_passed_it(self):
        push = {"id": 5, "event": "push", "run_attempt": 2, "html_url": "run-5"}
        both = [job("platforms (macos-15-intel)", conclusion="success"),
                job("platforms (macos-15)", conclusion="success"),
                job("platforms (windows-2025)", conclusion="failure")]
        cases = (("both passed", [push], both, "true"),
                 ("one failed", [push], [both[0], dict(both[1], conclusion="failure")], "false"),
                 ("no check ran again (CIN-3.17)", [push],
                  [job("platforms", conclusion="skipped")], "false"),
                 ("one alone", [push], both[:1], "false"),
                 ("no run", [], [], "false"))
        for name, runs, jobs, passed in cases:
            fake = FakeGitHub({"/attempts/2/jobs": {"jobs": jobs},
                               "/workflows/ci.yml/runs?event=push&branch=main&head_sha=abc&":
                               {"workflow_runs": runs}})
            with self.subTest(case=name), tempfile.TemporaryDirectory() as folder:
                output = os.path.join(folder, "output")
                with mock.patch.dict(os.environ, {"GITHUB_SHA": "abc", "GITHUB_OUTPUT": output}):
                    nightly.report_macos(client(fake), ACTIONS)
                with open(output, encoding="utf-8") as file:
                    self.assertEqual(file.read(), f"macos_passed={passed}\n")


if __name__ == "__main__":
    unittest.main()
