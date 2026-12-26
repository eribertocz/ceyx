"""Tests of the time budget of CI (CIN-3.10): the summary of a run, the medians of the last 7
days, the sorting of commits into kinds and the issue. Every run is invented; no network.
"""
import json
import unittest

import scripts.ci.tests.support  # Puts scripts/ci on the import path.

import github_api
from ci_time import (
    FULL,
    ISSUE_TITLE,
    TEXT,
    budget_report,
    commit_times,
    medians,
    publish,
    run_summary,
)

START = "2026-12-10T08:00:00Z"


def at(minutes, seconds=0):
    """Return the time `minutes` and `seconds` after START, as GitHub writes it."""
    total = minutes * 60 + seconds
    return f"2026-12-10T{8 + total // 3600:02d}:{total // 60 % 60:02d}:{total % 60:02d}Z"


def job(name, created, started, completed, conclusion="success"):
    return {"name": name, "status": "completed", "conclusion": conclusion,
            "created_at": created, "started_at": started, "completed_at": completed}


def commit(sha, minutes, test_conclusion, run_id):
    """One commit of a pull request: a run `ci` and a run `guards`, ending after `minutes`."""
    runs = [
        {"id": run_id, "name": "ci", "head_sha": sha, "created_at": at(0),
         "status": "completed", "conclusion": "success"},
        {"id": run_id + 1, "name": "guards", "head_sha": sha, "created_at": at(0, 5),
         "status": "completed", "conclusion": "success"},
    ]
    jobs = {
        run_id: [
            job("changes", at(0), at(0, 10), at(0, 30)),
            job("test", at(0, 30), at(1), at(minutes - 1), test_conclusion),
            job("lint", at(0, 30), at(2), at(minutes)),
            job("timing", at(minutes), at(minutes), at(minutes + 5)),
        ],
        run_id + 1: [job("scope", at(0, 5), at(0, 20), at(1))],
    }
    return runs, jobs


def history(kind_and_minutes):
    runs, jobs = [], {}
    for index, (conclusion, minutes) in enumerate(kind_and_minutes):
        more_runs, more_jobs = commit(f"sha{index}", minutes, conclusion, 10 * (index + 1))
        runs.extend(more_runs)
        jobs.update(more_jobs)
    return runs, jobs


class FakeGitHub:
    """Answers the requests of `publish` from recorded issues and keeps what was sent."""

    def __init__(self, open_issues):
        self.open_issues = open_issues
        self.sent = []

    def __call__(self, request, timeout):
        document = None if request.data is None else json.loads(request.data.decode("utf-8"))
        self.sent.append((request.get_method(), request.full_url, document))
        answer = self.open_issues if request.get_method() == "GET" else {"number": 1}
        return Answer(answer)


class Answer:
    def __init__(self, document):
        self.text = json.dumps(document).encode("utf-8")

    def __enter__(self):
        return self

    def __exit__(self, *details):
        return False

    def read(self):
        return self.text


class CiTimeTest(unittest.TestCase):
    def test_cin_3_10_a_commit_is_text_when_test_is_skipped_and_full_otherwise(self):
        runs, jobs = history([("skipped", 4), ("success", 25)])
        found = {time.sha: time for time in commit_times(runs, jobs)}
        self.assertEqual(found["sha0"].kind, TEXT)
        self.assertEqual(found["sha1"].kind, FULL)

    def test_cin_3_10_a_commit_lasts_from_its_first_run_to_its_last_check(self):
        runs, jobs = history([("success", 25)])
        [time] = commit_times(runs, jobs)
        self.assertEqual(time.seconds, 25 * 60)
        self.assertEqual(time.checks["lint"], (90, 23 * 60))
        self.assertNotIn("timing", time.checks)

    def test_cin_3_10_a_commit_with_a_cancelled_run_is_left_out(self):
        runs, jobs = history([("success", 25), ("success", 40)])
        runs[0]["conclusion"] = "cancelled"
        self.assertEqual([time.sha for time in commit_times(runs, jobs)], ["sha1"])

    def test_cin_3_10_case_8_text_runs_within_the_budget_open_nothing(self):
        runs, jobs = history([("skipped", 4), ("skipped", 6), ("skipped", 12)])
        times = commit_times(runs, jobs)
        self.assertEqual(medians(times), {TEXT: 6 * 60})
        self.assertIsNone(budget_report(times, "2026-12-13"))

    def test_cin_3_10_case_9_full_runs_over_the_budget_name_the_slowest_checks(self):
        runs, jobs = history([("success", 25), ("success", 35), ("success", 40)])
        times = commit_times(runs, jobs)
        self.assertEqual(medians(times), {FULL: 35 * 60})
        report = budget_report(times, "2026-12-13")
        self.assertIn("CIN-3.10", report)
        self.assertIn("full: median 35.0 minutes over 3 commits, budget 30 minutes", report)
        self.assertIn("| lint | 90 | 1980 |", report)
        self.assertIn("| test | 30 | 1980 |", report)
        self.assertLess(report.index("| lint |"), report.index("| test |"))
        self.assertLess(report.index("| test |"), report.index("| scope |"))
        self.assertNotIn("text:", report)

    def test_cin_3_10_case_9_publish_opens_an_issue_labeled_spec_defect(self):
        fake = FakeGitHub([])
        client = github_api.GitHubClient("token", "https://api.example", "unused", fake)
        publish(client, "owner", "name", "report")
        method, url, document = fake.sent[-1]
        self.assertEqual((method, url), ("POST", "https://api.example/repos/owner/name/issues"))
        self.assertEqual(document, {"title": ISSUE_TITLE, "body": "report",
                                    "labels": ["spec-defect"]})

    def test_cin_3_10_case_10_publish_adds_to_the_open_issue(self):
        open_issues = [
            {"number": 4, "title": "Another defect"},
            {"number": 9, "title": ISSUE_TITLE},
        ]
        fake = FakeGitHub(open_issues)
        client = github_api.GitHubClient("token", "https://api.example", "unused", fake)
        publish(client, "owner", "name", "report")
        self.assertEqual(len([sent for sent in fake.sent if sent[0] == "POST"]), 1)
        method, url, document = fake.sent[-1]
        self.assertEqual(
            (method, url), ("POST", "https://api.example/repos/owner/name/issues/9/comments")
        )
        self.assertEqual(document, {"body": "report"})

    def test_cin_3_10_the_summary_of_a_run_gives_wait_and_run_of_each_check(self):
        _, jobs = commit("sha", 25, "skipped", 10)
        summary = run_summary(jobs[10])
        self.assertIn("| Check | Wait (s) | Run (s) |", summary)
        self.assertIn("| changes | 10 | 20 |", summary)
        self.assertIn("| lint | 90 | 1380 |", summary)
        self.assertIn("| test | skipped | skipped |", summary)
        self.assertNotIn("timing", summary)

    def test_cin_3_10_cin_3_9_the_summary_of_a_text_run_gives_the_time_of_each_step(self):
        """The job `changes` writes it while it runs: no other job of the run exists yet."""
        def step(name, started, completed):
            return {"name": name, "started_at": started, "completed_at": completed}
        changes = dict(job("changes", at(0), at(1), None, None), status="in_progress", steps=[
            step("Set up job", at(1), at(1, 2)), step("scope", at(1, 2), at(1, 9)),
            step("error-registry", at(1, 9), at(1, 30)),
            step("The time of each check", at(1, 30), None)])
        rows = [line for line in run_summary([changes]).split("\n") if line.startswith("| ")]
        self.assertEqual(rows, ["| Check | Wait (s) | Run (s) |", "| scope | 60 | 7 |",
                                "| error-registry | 60 | 21 |"])

    def test_cin_3_12_cin_3_10_the_full_matrix_is_outside_the_budget(self):
        runs, jobs = history([("success", 25)])
        jobs[10].append(job("full-matrix end-to-end", at(25), at(26), at(60)))
        jobs[10].append(job("full-matrix conformance", at(25), at(26), at(50)))
        [time] = commit_times(runs, jobs)
        self.assertEqual(time.seconds, 25 * 60)
        self.assertNotIn("full-matrix end-to-end", time.checks)
        summary = run_summary(jobs[10])
        self.assertNotIn("full-matrix", summary)
        self.assertIn("| lint |", summary)


if __name__ == "__main__":
    unittest.main()
