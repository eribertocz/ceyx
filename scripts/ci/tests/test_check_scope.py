"""Tests of the check `scope` (FLU-3.3, FLU-3.5, FLU-4.9, FLU-5.1, CIN-3.5).

Rows 1, 4, 5 and 6 of the test cases of development-workflow.md, rows 14 and 21 to 26 of
testing-and-ci.md, and the issue's test cases 1 and 4 to 9. The issue's edit history is a recorded answer, and
the contents of the paired branch are an invented table: no network.
"""
import unittest

import scripts.ci.tests.support  # Puts scripts/ci on the import path.

import check_scope
from approved_issues import ApprovedList
from github_issue import IssueRecord
from issue_files import read_scope_entries
from paired_branches import PairedList

SCOPE = read_scope_entries("# Scope.\nspec/\nAGENTS.md\n.github/CODEOWNERS\n")

APPROVED_BODY = """## Read

- `spec/engineering/standards.md`

## Files

- `crates/text/src/lib.rs` (new)
- `crates/text/src/fold.rs`, `crates/text/tests/` (new)
* scripts/ci/

## Reference images

- `reference/not-a-file.png`
"""

LATER_BODY = APPROVED_BODY.replace("* scripts/ci/", "* scripts/ci/\n- `justfile`")
CREATED = "2026-12-01T09:00:00Z"
APPROVED = "2026-12-02T10:00:00Z"
EDITED_LATER = "2026-12-03T11:00:00Z"
APPROVED_AGAIN = "2026-12-04T12:00:00Z"


def issue(labels=("impl", "approved"), approvals=(APPROVED,), edits=(), body=APPROVED_BODY):
    return IssueRecord(
        number=7,
        labels=list(labels),
        approvals=list(approvals),
        created_at=CREATED,
        body=body,
        edits=list(edits),
    )


NOTHING_LISTED = ApprovedList.from_history([])
LISTED = ApprovedList.from_history([(APPROVED, "# Approved.\n7\n")])
LISTED_LATER = ApprovedList.from_history(
    [(APPROVED, "# Approved.\n6\n"), (APPROVED_AGAIN, "# Approved.\n6\n7\n")]
)

NOTHING_PAIRED = PairedList.from_text("")
PAIRED = PairedList.from_text("# Paired.\n7 spec/a\n")


class InventedRevisions:
    """The heads of the paired branches: each branch maps a path to whether it matches the head."""

    def __init__(self, branches):
        self.branches = branches

    def branch_exists(self, branch):
        return branch in self.branches

    def same_content(self, branch, path):
        return self.branches[branch].get(path, False)


SPEC_A = InventedRevisions({"spec/a": {"spec/x.md": True}})


EDITED_AFTER_APPROVAL = issue(
    edits=[(CREATED, APPROVED_BODY), (EDITED_LATER, LATER_BODY)], body=LATER_BODY
)


class ScopeCheckTest(unittest.TestCase):
    def problems(self, branch, paths, record=None, body="Closes #7", listed=NOTHING_LISTED,
                 paired=NOTHING_PAIRED, revisions=SPEC_A):
        record = record or issue()

        def read_issue(number):
            self.assertEqual(number, 7)
            return record

        return check_scope.find_problems(branch, body, paths, SCOPE, read_issue, lambda: listed,
                                         lambda: paired, revisions)

    def test_flu_3_3_branch_feature_x_fails(self):
        problems = self.problems("feature/x", ["crates/text/src/lib.rs"])
        self.assertEqual(len(problems), 1)
        self.assertTrue(problems[0].startswith("FLU-3.3: "))

    def test_flu_3_3_issue_and_spec_branches_pass(self):
        self.assertEqual(self.problems("issue-7-text-fold", ["crates/text/src/lib.rs"]), [])
        self.assertEqual(self.problems("spec/text", ["spec/README.md"]), [])

    def test_flu_3_3_names_with_capitals_or_no_short_name_fail(self):
        for branch in ("issue-7", "issue-7-Text", "spec/Text", "spec/a/b", "issue-x-text"):
            with self.subTest(branch=branch):
                self.assertTrue(self.problems(branch, [])[0].startswith("FLU-3.3: "))

    def test_flu_5_1_issue_branch_changing_spec_fails(self):
        problems = self.problems("issue-7-text-fold", ["spec/README.md"])
        self.assertIn("FLU-5.1: spec/README.md is in the specification scope;"
                      " an issue- branch never changes it", problems)

    def test_flu_5_1_spec_branch_changing_code_fails(self):
        problems = self.problems("spec/text", ["spec/README.md", "crates/text/src/lib.rs"])
        self.assertEqual(problems, ["FLU-5.1: crates/text/src/lib.rs is outside the"
                                    " specification scope; a spec/ branch changes only it"])

    def test_flu_5_1_scope_file_entries_cover_exact_files(self):
        problems = self.problems("spec/text", [".github/CODEOWNERS", ".github/CODEOWNERS.bak"])
        self.assertEqual(len(problems), 1)

    def test_flu_3_5_cin_3_5_path_not_under_files_fails(self):
        problems = self.problems("issue-7-text-fold", ["crates/text/src/other.rs"])
        self.assertEqual(problems, [
            "CIN-3.5: crates/text/src/other.rs is not under the Files of issue #7"
            f" (approved revision of {CREATED})"
        ])

    def test_flu_3_5_paths_under_every_kind_of_entry_pass(self):
        paths = [
            "crates/text/src/lib.rs",
            "crates/text/src/fold.rs",
            "crates/text/tests/fold.rs",
            "scripts/ci/check_scope.py",
        ]
        self.assertEqual(self.problems("issue-7-text-fold", paths), [])

    def test_flu_3_5_entries_of_other_sections_are_not_files(self):
        problems = self.problems("issue-7-text-fold", ["spec/engineering/standards.md",
                                                       "reference/not-a-file.png"])
        self.assertIn("CIN-3.5: reference/not-a-file.png is not under the Files of issue #7"
                      f" (approved revision of {CREATED})", problems)

    def test_flu_4_9_path_added_after_approval_still_fails(self):
        problems = self.problems("issue-7-text-fold", ["justfile"], EDITED_AFTER_APPROVAL)
        self.assertEqual(problems, [
            "CIN-3.5: justfile is not under the Files of issue #7"
            f" (approved revision of {CREATED})"
        ])

    def test_flu_4_9_path_added_and_approved_again_passes(self):
        record = issue(
            approvals=[APPROVED, APPROVED_AGAIN],
            edits=[(CREATED, APPROVED_BODY), (EDITED_LATER, LATER_BODY)],
            body=LATER_BODY,
        )
        self.assertEqual(self.problems("issue-7-text-fold", ["justfile"], record), [])

    def test_flu_4_9_never_edited_body_is_the_current_body(self):
        record = issue(body=LATER_BODY)
        self.assertEqual(self.problems("issue-7-text-fold", ["justfile"], record), [])

    def test_cin_3_5_issue_without_approved_fails(self):
        problems = self.problems("issue-7-text-fold", ["crates/text/src/lib.rs"],
                                 issue(labels=("impl",)))
        self.assertEqual(problems, [
            "CIN-3.5: issue #7 is not in .github/approved-issues.txt of main"
            " and does not carry the label approved"
        ])

    def test_cin_3_5_issue_labeled_approved_but_never_labeled_fails(self):
        problems = self.problems("issue-7-text-fold", ["crates/text/src/lib.rs"],
                                 issue(approvals=()))
        self.assertEqual(problems, ["CIN-3.5: issue #7 was never labeled approved"])

    def test_cin_3_5_flu_4_9_listed_issue_without_label_reads_files_at_the_listing(self):
        record = issue(labels=("impl",), approvals=(),
                       edits=[(CREATED, APPROVED_BODY), (EDITED_LATER, LATER_BODY)],
                       body=LATER_BODY)
        self.assertEqual(self.problems("issue-7-text-fold", ["crates/text/src/lib.rs"], record,
                                       listed=LISTED), [])
        self.assertEqual(self.problems("issue-7-text-fold", ["crates/text/src/other.rs"], record,
                                       listed=LISTED), [
            "CIN-3.5: crates/text/src/other.rs is not under the Files of issue #7"
            f" (approved revision of {CREATED})"
        ])

    def test_cin_3_5_flu_4_9_path_added_after_the_listing_fails(self):
        record = issue(labels=("impl",), approvals=(),
                       edits=[(CREATED, APPROVED_BODY), (EDITED_LATER, LATER_BODY)],
                       body=LATER_BODY)
        problems = self.problems("issue-7-text-fold", ["justfile"], record, listed=LISTED)
        self.assertEqual(problems, [
            "CIN-3.5: justfile is not under the Files of issue #7"
            f" (approved revision of {CREATED})"
        ])

    def test_flu_4_9_listing_wins_over_an_earlier_label(self):
        record = issue(approvals=(APPROVED,),
                       edits=[(CREATED, APPROVED_BODY), (EDITED_LATER, LATER_BODY)],
                       body=LATER_BODY)
        problems = self.problems("issue-7-text-fold", ["justfile"], record, listed=LISTED_LATER)
        self.assertEqual(problems, [])

    def test_cin_3_5_issue_neither_listed_nor_labeled_fails(self):
        problems = self.problems("issue-7-text-fold", ["crates/text/src/lib.rs"],
                                 issue(labels=("impl",), approvals=()))
        self.assertEqual(problems, [
            "CIN-3.5: issue #7 is not in .github/approved-issues.txt of main"
            " and does not carry the label approved"
        ])

    def test_flu_4_9_bad_line_of_the_list_fails_the_check(self):
        listed = ApprovedList.from_history([(APPROVED, "7\nseven\n")])
        problems = self.problems("issue-7-text-fold", ["crates/text/src/lib.rs"], listed=listed)
        self.assertEqual(problems, [
            "FLU-4.9: line 2 of .github/approved-issues.txt of main is neither a number,"
            " a comment nor blank: seven"
        ])

    def test_flu_4_9_spec_branch_does_not_read_the_list(self):
        def unread():
            raise AssertionError("the list is read")

        problems = check_scope.find_problems("spec/text", "", ["spec/a.md"], SCOPE,
                                             lambda number: issue(), unread, unread, SPEC_A)
        self.assertEqual(problems, [])

    def test_cin_3_5_two_closed_issues_fail(self):
        problems = self.problems("issue-7-text-fold", ["crates/text/src/lib.rs"],
                                 body="Closes #3\nCloses #4")
        self.assertEqual(problems, ["CIN-3.5: the description names 2 issues with"
                                    " Closes #<number>; it names at most one"])

    def test_cin_3_5_issue_branch_naming_no_issue_fails(self):
        problems = self.problems("issue-7-text-fold", ["crates/text/src/lib.rs"],
                                 body="No issue.")
        self.assertEqual(problems, ["CIN-3.5: the description names no issue with"
                                    " Closes #<number>; an issue- branch names exactly one"])

    def test_cin_3_5_spec_branch_naming_one_or_no_issue_passes(self):
        self.assertEqual(self.problems("spec/text", ["spec/a.md"], body="No issue."), [])
        self.assertEqual(self.problems("spec/text", ["spec/a.md"], body="Closes #7"), [])

    def test_cin_3_11_paired_branch_carrying_the_spec_change_passes(self):
        problems = self.problems("issue-7-text-fold", ["crates/text/src/lib.rs", "spec/x.md"],
                                 paired=PAIRED)
        self.assertEqual(problems, [])

    def test_cin_3_11_path_differing_from_the_paired_branch_fails_naming_it(self):
        for path in ("spec/x.md", "spec/y.md"):
            with self.subTest(path=path):
                revisions = InventedRevisions({"spec/a": {"spec/x.md": False}})
                problems = self.problems("issue-7-text-fold", [path], paired=PAIRED,
                                         revisions=revisions)
                self.assertEqual(problems[0], (
                    f"CIN-3.11: {path} at the head of the pull request differs from its content"
                    " at the head of spec/a, paired with issue #7"
                ))
                self.assertIn(f"CIN-3.5: {path} is not under the Files of issue #7"
                              f" (approved revision of {CREATED})", problems)

    def test_cin_3_11_flu_5_1_issue_not_paired_changing_the_scope_fails(self):
        paired = PairedList.from_text("8 spec/a\n")
        problems = self.problems("issue-7-text-fold", ["spec/x.md"], paired=paired)
        self.assertEqual(problems[0], "FLU-5.1: spec/x.md is in the specification scope;"
                                      " an issue- branch never changes it")

    def test_cin_3_11_paired_branch_that_cannot_be_read_fails(self):
        problems = self.problems("issue-7-text-fold", ["spec/x.md"], paired=PAIRED,
                                 revisions=InventedRevisions({}))
        self.assertEqual(problems[0], (
            "CIN-3.11: the branch spec/a, paired with issue #7 in .github/paired-branches.txt"
            " of main, cannot be read"
        ))

    def test_cin_3_11_bad_line_of_the_paired_list_fails_the_check(self):
        paired = PairedList.from_text("7 spec/a\nseven spec/b\n")
        problems = self.problems("issue-7-text-fold", ["crates/text/src/lib.rs"], paired=paired)
        self.assertEqual(problems, [
            "CIN-3.11: line 2 of .github/paired-branches.txt of main is neither"
            " <issue number> spec/<topic>, a comment nor blank: seven spec/b"
        ])

    def test_cin_3_11_spec_branch_is_not_paired(self):
        problems = self.problems("spec/text", ["crates/text/src/lib.rs"], paired=PAIRED)
        self.assertEqual(problems, ["FLU-5.1: crates/text/src/lib.rs is outside the"
                                    " specification scope; a spec/ branch changes only it"])


if __name__ == "__main__":
    unittest.main()
