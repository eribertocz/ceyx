"""Tests of reading the paired pull requests and comparing contents with a paired branch (CIN-3.11).

The branches are an invented repository made in a temporary folder: no network.
"""
import subprocess
import unittest

import scripts.ci.tests.support  # Puts scripts/ci on the import path.

from paired_branches import LIST_PATH, PairedList, PairedRevisions, read_paired_list
from scripts.ci.tests.support import TemporaryRepository

DATE = "2026-12-02T10:00:00+00:00"


class PairedListTest(unittest.TestCase):
    def test_cin_3_11_pairs_comments_and_blank_lines(self):
        paired = PairedList.from_text("# Paired.\n\n7 spec/a\n  12   spec/plan-0-2-0  \n")
        self.assertEqual(paired.problems, [])
        self.assertEqual(paired.branch_of(7), "spec/a")
        self.assertEqual(paired.branch_of(12), "spec/plan-0-2-0")
        self.assertIsNone(paired.branch_of(8))

    def test_cin_3_11_line_that_is_neither_is_an_error_naming_the_line(self):
        for line in ("7", "7 issue-7-text", "spec/a 7", "7 spec/a extra"):
            with self.subTest(line=line):
                paired = PairedList.from_text(f"# Paired.\n{line}\n")
                self.assertEqual(paired.problems, [
                    f"CIN-3.11: line 2 of {LIST_PATH} of main is neither"
                    f" <issue number> spec/<topic>, a comment nor blank: {line}"
                ])

    def test_cin_3_11_issue_paired_twice_is_an_error(self):
        paired = PairedList.from_text("7 spec/a\n7 spec/b\n")
        self.assertEqual(paired.problems, [
            f"CIN-3.11: line 2 of {LIST_PATH} of main pairs issue #7 a second time"
        ])
        self.assertEqual(paired.branch_of(7), "spec/a")


class PairedRevisionsTest(unittest.TestCase):
    """Row 24 and row 25 of the test cases, against real branches of an invented repository."""

    def setUp(self):
        self.repository = TemporaryRepository(self)
        self.git("init", "--quiet", "--initial-branch=main")
        self.repository.write("spec/x.md", "Before.\n")
        self.repository.write("spec/y.md", "Untouched.\n")
        self.commit("Start.")
        self.git("switch", "--quiet", "-c", "spec/a")
        self.repository.write("spec/x.md", "After.\n")
        self.commit("Specification change.")
        self.git("update-ref", "refs/remotes/origin/spec/a", "spec/a")
        self.git("switch", "--quiet", "-c", "issue-7-text-fold", "main")
        self.git("merge", "--quiet", "--no-ff", "-m", "Merge spec/a.", "spec/a")

    def git(self, *arguments):
        environment = {
            "GIT_AUTHOR_NAME": "Invented",
            "GIT_AUTHOR_EMAIL": "invented@example.invalid",
            "GIT_COMMITTER_NAME": "Invented",
            "GIT_COMMITTER_EMAIL": "invented@example.invalid",
            "GIT_AUTHOR_DATE": DATE,
            "GIT_COMMITTER_DATE": DATE,
            "GIT_CONFIG_GLOBAL": "/dev/null",
            "GIT_CONFIG_NOSYSTEM": "1",
        }
        return subprocess.run(
            ["git", *arguments], cwd=self.repository.root, env=environment, check=True,
            capture_output=True, text=True,
        ).stdout

    def commit(self, message):
        self.git("add", "--all")
        self.git("commit", "--quiet", "--allow-empty", "-m", message)

    def revisions(self):
        head = self.git("rev-parse", "HEAD").strip()
        return PairedRevisions(root=str(self.repository.root), head=head)

    def test_cin_3_11_carried_change_is_the_same_content(self):
        revisions = self.revisions()
        self.assertTrue(revisions.branch_exists("spec/a"))
        self.assertTrue(revisions.same_content("spec/a", "spec/x.md"))

    def test_cin_3_11_changed_differently_or_not_changed_by_the_branch_differs(self):
        self.repository.write("spec/x.md", "Changed again.\n")
        self.repository.write("spec/y.md", "Changed by the issue.\n")
        self.commit("Implementer change.")
        revisions = self.revisions()
        self.assertFalse(revisions.same_content("spec/a", "spec/x.md"))
        self.assertFalse(revisions.same_content("spec/a", "spec/y.md"))

    def test_cin_3_11_path_absent_from_one_side_differs_and_from_both_is_the_same(self):
        self.git("rm", "--quiet", "spec/x.md")
        self.commit("Deleted.")
        revisions = self.revisions()
        self.assertFalse(revisions.same_content("spec/a", "spec/x.md"))
        self.assertTrue(revisions.same_content("spec/a", "spec/z.md"))

    def test_cin_3_11_branch_not_fetched_cannot_be_read(self):
        self.assertFalse(self.revisions().branch_exists("spec/b"))

    def test_cin_3_11_list_read_from_a_revision(self):
        self.assertEqual(read_paired_list("main", self.repository.root).branches, {})
        self.repository.write(LIST_PATH, "# Paired.\n7 spec/a\n")
        self.commit("Paired.")
        paired = read_paired_list("HEAD", self.repository.root)
        self.assertEqual(paired.problems, [])
        self.assertEqual(paired.branch_of(7), "spec/a")


if __name__ == "__main__":
    unittest.main()
