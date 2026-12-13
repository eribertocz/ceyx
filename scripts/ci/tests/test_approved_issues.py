"""Tests of reading the list of approved issues and when each number entered it (FLU-4.9).

The history is an invented repository made in a temporary folder: no network.
"""
import subprocess
import unittest

import scripts.ci.tests.support  # Puts scripts/ci on the import path.

from approved_issues import LIST_PATH, ApprovedList, read_approved_list
from github_issue import instant
from scripts.ci.tests.support import TemporaryRepository

FIRST = "2026-12-02T10:00:00+00:00"
SECOND = "2026-12-04T12:00:00+00:00"
THIRD = "2026-12-06T08:00:00+00:00"


class ApprovedListTest(unittest.TestCase):
    def test_flu_4_9_numbers_comments_and_blank_lines(self):
        listed = ApprovedList.from_history([(FIRST, "# Approved.\n\n7\n  12  \n")])
        self.assertEqual(listed.problems, [])
        self.assertEqual(listed.listed_at(7), FIRST)
        self.assertEqual(listed.listed_at(12), FIRST)
        self.assertIsNone(listed.listed_at(8))

    def test_flu_4_9_line_that_is_neither_is_an_error_naming_the_line(self):
        listed = ApprovedList.from_history([(FIRST, "# Approved.\n7\n#8 is next\nissue 9\n")])
        self.assertEqual(listed.problems, [
            f"FLU-4.9: line 4 of {LIST_PATH} of main is neither a number, a comment"
            " nor blank: issue 9"
        ])
        self.assertEqual(listed.listed_at(7), FIRST)

    def test_flu_4_9_time_is_that_of_the_first_revision_that_listed_the_number(self):
        listed = ApprovedList.from_history(
            [(FIRST, "7\n"), (SECOND, "7\n8\n"), (THIRD, "7\n8\n9\n")]
        )
        self.assertEqual(listed.listed_at(7), FIRST)
        self.assertEqual(listed.listed_at(8), SECOND)
        self.assertEqual(listed.listed_at(9), THIRD)

    def test_flu_4_9_number_no_longer_listed_is_not_approved(self):
        listed = ApprovedList.from_history([(FIRST, "7\n8\n"), (SECOND, "8\n")])
        self.assertIsNone(listed.listed_at(7))
        self.assertEqual(listed.listed_at(8), FIRST)

    def test_flu_4_9_no_list_on_main_approves_nothing(self):
        listed = ApprovedList.from_history([])
        self.assertEqual(listed.problems, [])
        self.assertIsNone(listed.listed_at(7))


class ReadApprovedListTest(unittest.TestCase):
    """The list is read from the first-parent history of a branch: the merge that listed it."""

    def setUp(self):
        self.repository = TemporaryRepository(self)
        self.git("init", "--quiet", "--initial-branch=main")
        self.commit("Start.", FIRST)

    def git(self, *arguments, date=FIRST):
        environment = {
            "GIT_AUTHOR_NAME": "Invented",
            "GIT_AUTHOR_EMAIL": "invented@example.invalid",
            "GIT_COMMITTER_NAME": "Invented",
            "GIT_COMMITTER_EMAIL": "invented@example.invalid",
            "GIT_AUTHOR_DATE": date,
            "GIT_COMMITTER_DATE": date,
            "GIT_CONFIG_GLOBAL": "/dev/null",
            "GIT_CONFIG_NOSYSTEM": "1",
        }
        return subprocess.run(
            ["git", *arguments], cwd=self.repository.root, env=environment, check=True,
            capture_output=True, text=True,
        ).stdout

    def commit(self, message, date):
        self.git("add", "--all", date=date)
        self.git("commit", "--quiet", "--allow-empty", "-m", message, date=date)

    def test_flu_4_9_time_is_that_of_the_merge_commit_on_main(self):
        self.git("switch", "--quiet", "-c", "spec/plan")
        self.repository.write(LIST_PATH, "# Approved.\n7\n")
        self.commit("Listed on the branch.", FIRST)
        self.git("switch", "--quiet", "main")
        self.git("merge", "--quiet", "--no-ff", "-m", "Merge.", "spec/plan", date=SECOND)
        self.repository.write(LIST_PATH, "# Approved.\n7\n8\n")
        self.commit("Listed directly.", THIRD)
        listed = read_approved_list("main", self.repository.root)
        self.assertEqual(listed.problems, [])
        self.assertEqual(instant(listed.listed_at(7)), instant(SECOND))
        self.assertEqual(instant(listed.listed_at(8)), instant(THIRD))

    def test_flu_4_9_branch_without_the_list(self):
        listed = read_approved_list("main", self.repository.root)
        self.assertEqual(listed.problems, [])
        self.assertIsNone(listed.listed_at(7))


if __name__ == "__main__":
    unittest.main()
