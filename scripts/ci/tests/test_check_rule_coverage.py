"""Tests of the check `rule-coverage` (TST-1.1, CFS-1.3, CIN-1.4).

Rows 1, 9, 11 and 12 of the test cases of testing-and-ci.md, and the cases of issue #32. The
issue is a recorded answer and the two trees of a pull request are two invented folders: no
network, no `git` history.
"""
import unittest

from scripts.ci.tests.support import SCRIPTS, TemporaryRepository

import check_rule_coverage
import rule_citations
from approved_issues import ApprovedList
from github_issue import IssueRecord

ROOT = SCRIPTS.parent.parent
INDEX_HEADER = "# Index\n\n## Rules\n\n| Section | Title | File | Rules |\n|---|---|---|---|\n"
INDEX_ROWS = {
    "CON-1": "CON-1.1, CON-1.2, CON-1.3, CON-1.4, CON-1.19",
    "CON-2": "CON-2.1",
    "CON-5": "CON-5.7",
    "ENG-4": "ENG-4.2",
    "ERR-1": "ERR-1.4, ERR-1.8",
}
CREATED = "2026-12-01T09:00:00Z"
APPROVED = "2026-12-02T10:00:00Z"
EDITED_LATER = "2026-12-03T11:00:00Z"
LISTED = ApprovedList.from_history([(APPROVED, "# Approved.\n7\n")])
NOTHING_LISTED = ApprovedList.from_history([])


def index_text():
    rows = "".join(
        f"| {section} | Title | [`a.md`](a.md) | {rules} |\n"
        for section, rules in INDEX_ROWS.items()
    )
    return INDEX_HEADER + rows + "\n## Next\n\n| Section | Rules |\n|---|---|\n| X-1 | CON-9.9 |\n"


def repository(test_case):
    found = TemporaryRepository(test_case)
    found.write("spec/INDEX.md", index_text())
    return found


def body_of(rule_ids):
    return f"## Version\n\nCON-9.1\n\n## Rule IDs\n\n- {rule_ids}\n\n## Read\n\n- CON-1.1\n"


def issue(rule_ids, labels=("impl",), approvals=(), edits=()):
    """Return the issue #7 with `rule_ids` in its body, and the `edits`, each a time and its rules
    (None for a revision GitHub no longer gives)."""
    return IssueRecord(
        number=7,
        labels=list(labels),
        approvals=list(approvals),
        created_at=CREATED,
        body=body_of(rule_ids),
        edits=[(time, rules and body_of(rules)) for time, rules in edits],
    )


class RuleCoverageTest(unittest.TestCase):
    def setUp(self):
        self.repository = repository(self)
        self.tree = rule_citations.WorkingTree(self.repository.root)

    def check_tests(self):
        return check_rule_coverage.tests_problems(self.tree)

    def check_version(self, rules="CON-5.7"):
        self.repository.write(
            "spec/coverage/0.1.0.md",
            f"# Coverage\n\n| File | Rules |\n|---|---|\n| [`a.md`](a.md) | {rules} |\n",
        )
        return check_rule_coverage.version_problems(self.tree, "0.1.0")

    def cited(self):
        return [citation.rules for citation in rule_citations.citations(self.tree)]

    def test_tst_1_1_a_test_citing_a_rule_passes_both_modes(self):
        self.repository.write("crates/x/src/lib.rs", "#[test]\nfn con_5_7_refuses() {}\n")
        self.assertEqual(self.check_tests(), [])
        self.assertEqual(self.check_version(), [])

    def test_tst_1_1_cfs_1_3_a_rule_without_test_fails_the_version(self):
        self.assertEqual(self.check_version(), ["TST-1.1: CON-5.7 has no test and no case"])

    def test_tst_1_1_exempt_rules_of_a_version_need_no_test(self):
        self.assertEqual(self.check_version("ENG-4.2"), [])

    def test_tst_1_1_a_version_without_coverage_file_fails(self):
        problems = check_rule_coverage.version_problems(self.tree, "9.9.9")
        self.assertEqual(len(problems), 1)
        self.assertTrue(problems[0].startswith("TST-1.1: spec/coverage/9.9.9.md"))

    def test_tst_1_1_a_test_citing_no_rule_fails(self):
        self.repository.write("crates/x/src/lib.rs", "#[test]\nfn round_trip() {}\n")
        self.assertEqual(
            self.check_tests(), ["TST-1.1: crates/x/src/lib.rs: test round_trip cites no rule"]
        )

    def test_cfs_1_3_a_test_and_a_case_citing_a_missing_rule_fail(self):
        self.repository.write("crates/x/src/lib.rs", "#[test]\nfn con_99_1_x() {}\n")
        self.repository.write(
            "conformance/cases/con/con_99_1_01.json",
            '{"id": "con_99_1_01", "rules": ["CON-99.1"]}',
        )
        self.assertEqual(
            self.check_tests(),
            [
                "CFS-1.3: crates/x/src/lib.rs: test con_99_1_x cites CON-99.1, which does not exist",
                "CFS-1.3: conformance/cases/con/con_99_1_01.json: case con_99_1_01 cites CON-99.1,"
                " which does not exist",
            ],
        )

    def test_tst_1_1_cfs_1_3_a_case_counts_for_its_rules(self):
        self.repository.write(
            "conformance/cases/con/con_5_7_01.json", '{"id": "con_5_7_01", "rules": ["CON-5.7"]}'
        )
        self.assertEqual(self.check_tests(), [])
        self.assertEqual(self.check_version(), [])

    def test_tst_1_1_an_ignored_test_does_not_count(self):
        self.repository.write("crates/x/src/lib.rs", "#[test]\n#[ignore]\nfn con_5_7_x() {}\n")
        self.assertEqual(self.check_version(), ["TST-1.1: CON-5.7 has no test and no case"])

    def test_tst_1_1_a_skipped_python_test_does_not_count(self):
        self.repository.write(
            "scripts/tests/test_x.py",
            "import unittest\n\n\nclass X(unittest.TestCase):\n"
            '    @unittest.skip("x")\n    def test_con_5_7_x(self):\n        pass\n\n'
            "    @unittest.skipIf(True, 'x')\n    def test_con_5_7_y(self):\n        pass\n",
        )
        self.assertEqual(self.cited(), [])
        self.assertEqual(self.check_version(), ["TST-1.1: CON-5.7 has no test and no case"])

    def test_tst_1_1_a_python_test_counts(self):
        self.repository.write(
            "conformance/tests/test_x.py",
            "import unittest\n\n\nclass X(unittest.TestCase):\n"
            "    def test_con_5_7_x(self):\n        pass\n\n    def helper(self):\n        pass\n",
        )
        self.assertEqual(self.cited(), [["CON-5.7"]])

    def test_tst_1_1_a_browser_test_counts(self):
        self.repository.write(
            "browser/tests/x/a.test.ts",
            'import { describe, expect, it, test } from "vitest";\n\n'
            'describe("a group", () => {\n'
            '  test("con_5_7_refuses", () => {\n    expect(1).toBe(1);\n  });\n'
            "  it('err_1_8_err_1_4_answers', async () => {});\n"
            '  test("round trip", () => {});\n'
            "});\n",
        )
        self.assertEqual(self.cited(), [["CON-5.7"], ["ERR-1.8", "ERR-1.4"], []])
        self.assertEqual(self.check_version(), [])

    def test_tst_1_1_only_named_browser_tests_of_browser_tests_count(self):
        self.repository.write(
            "browser/tests/x/a.test.ts",
            "// test(\"con_5_7_a\", () => {});\n"
            "/* it(\"con_5_7_b\", () => {}); */\n"
            'const text = "test(\\"con_5_7_c\\")";\n'
            "const pattern = /test\\(\"con_5_7_d\"/;\n"
            "const template = `${it(\"con_5_7_e\".length)} test(\"con_5_7_f\")`;\n"
            'test(`con_5_7_g`, () => {});\n'
            'test(NAME, () => {});\n'
            'helper.test("con_5_7_h", () => {});\n'
            'test.each([["con_5_7_i"]])("%s", () => {});\n',
        )
        self.repository.write("browser/tests/x/b.ts", 'test("con_5_7_j", () => {});\n')
        self.repository.write("browser/src/c.test.ts", 'test("con_5_7_k", () => {});\n')
        self.assertEqual(self.cited(), [["CON-5.7"]])
        self.assertEqual(
            [citation.name for citation in rule_citations.citations(self.tree)], ["con_5_7_e"]
        )

    def test_tst_1_1_a_skipped_browser_test_does_not_count(self):
        self.repository.write(
            "browser/tests/x/a.test.ts",
            'test.skip("con_5_7_a", () => {});\n'
            'it.skip("con_5_7_b", () => {});\n'
            'test.todo("con_5_7_c");\n'
            'it.todo("con_5_7_d");\n'
            'xtest("con_5_7_e", () => {});\n'
            'xit("con_5_7_f", () => {});\n'
            'describe.skip("a group", () => {\n  test("con_5_7_g", () => {});\n'
            '  describe("inner", () => {\n    it("con_5_7_h", () => {});\n  });\n});\n'
            'xdescribe("another group", () => {\n  test("con_5_7_i", () => {});\n});\n'
            'describe("a group that runs", () => {\n  test("eng_4_2_x", () => {});\n});\n',
        )
        self.assertEqual(self.cited(), [["ENG-4.2"]])
        self.assertEqual(self.check_version(), ["TST-1.1: CON-5.7 has no test and no case"])

    def test_tst_1_1_tst_1_4_an_end_to_end_test_counts(self):
        self.repository.write(
            "browser/tests/end-to-end/x/a.end-to-end.ts",
            'import { expect, test } from "@playwright/test";\n\n'
            'test.describe("a group", () => {\n'
            '  test("con_5_7_shows", async ({ page }) => {\n    await expect(page).toBeTruthy();\n  });\n'
            "  test('err_1_8_err_1_4_answers', async () => {});\n"
            '  test("draws the frame", async () => {});\n'
            "});\n",
        )
        self.repository.write("browser/tests/end-to-end/x/b.ts", 'test("eng_4_2_x", () => {});\n')
        self.repository.write("browser/src/c.end-to-end.ts", 'test("eng_4_2_y", () => {});\n')
        self.assertEqual(self.cited(), [["CON-5.7"], ["ERR-1.8", "ERR-1.4"], []])
        self.assertEqual(self.check_version(), [])

    def test_tst_1_1_tst_1_4_a_skipped_end_to_end_test_does_not_count(self):
        self.repository.write(
            "browser/tests/end-to-end/x/a.end-to-end.ts",
            'test.skip("con_5_7_a", async () => {});\n'
            'test.fixme("con_5_7_b", async () => {});\n'
            "// test(\"con_5_7_c\", async () => {});\n"
            'test.describe.skip("a group", () => {\n  test("con_5_7_d", async () => {});\n});\n'
            'test.describe.fixme("a group", () => {\n  test("con_5_7_e", async () => {});\n});\n'
            'test.describe("a group that runs", () => {\n  test("eng_4_2_x", async () => {});\n});\n',
        )
        self.assertEqual(self.cited(), [["ENG-4.2"]])
        self.assertEqual(self.check_version(), ["TST-1.1: CON-5.7 has no test and no case"])

    def test_tst_1_1_a_function_without_test_or_a_commented_test_does_not_count(self):
        self.repository.write(
            "crates/x/src/lib.rs", "fn con_5_7_x() {}\n// #[test] fn con_5_7_y() {}\n"
        )
        self.assertEqual(self.cited(), [])
        self.assertEqual(self.check_version(), ["TST-1.1: CON-5.7 has no test and no case"])

    def test_tst_1_1_a_tokio_test_counts(self):
        self.repository.write(
            "crates/x/src/lib.rs",
            '#[tokio::test(flavor = "current_thread")]\nasync fn con_5_7_x() {}\n',
        )
        self.assertEqual(self.check_version(), [])

    def test_cfs_1_3_numbers_are_taken_whole(self):
        self.repository.write("crates/x/src/lib.rs", "#[test]\nfn con_1_19_x() {}\n")
        self.assertEqual(self.cited(), [["CON-1.19"]])

    def test_cfs_1_3_a_name_cites_every_leading_identifier(self):
        self.repository.write("crates/x/src/lib.rs", "#[test]\nfn err_1_8_err_1_4_x() {}\n")
        self.assertEqual(self.cited(), [["ERR-1.8", "ERR-1.4"]])

    def test_cfs_1_3_an_identifier_after_the_start_cites_nothing(self):
        self.assertEqual(rule_citations.cited_rules("test_round_trip_con_5_7_x"), [])
        self.assertEqual(
            rule_citations.cited_rules("test_cin_1_4_cin_1_5_x"), ["CIN-1.4", "CIN-1.5"]
        )

    def test_cin_1_4_ranges_of_an_issue(self):
        sections = rule_citations.index_sections(index_text())
        required, unknown = rule_citations.issue_rules(issue("CON-1.2 to CON-1.4, ENG-4.2").body,
                                                       sections)
        self.assertEqual(required, ["CON-1.2", "CON-1.3", "CON-1.4", "ENG-4.2"])
        self.assertEqual(unknown, [])
        self.assertEqual([rule for rule in required if not rule_citations.is_exempt(rule)],
                         ["CON-1.2", "CON-1.3", "CON-1.4"])

    def test_tst_1_1_an_issue_naming_a_missing_rule_fails(self):
        problems = self.pull_request_problems("CON-99.1")
        self.assertEqual(problems, ["TST-1.1: the issue names CON-99.1, which does not exist"])

    def pull_request_problems(self, rule_ids, branch="issue-7-x", base=None, body="Closes #7",
                              record=None, listed=LISTED):
        base_tree = rule_citations.WorkingTree((base or repository(self)).root)

        def read_issue(number):
            self.assertEqual(number, 7)
            return record or issue(rule_ids)

        return check_rule_coverage.pull_request_problems(
            branch, body, read_issue, lambda: listed, base_tree, self.tree
        )

    def test_cin_1_4_flu_4_9_a_listed_issue_with_a_rule_without_a_test_fails(self):
        self.assertEqual(
            self.pull_request_problems("CON-5.7", record=issue("CON-5.7", labels=["impl"])),
            ["CIN-1.4: CON-5.7 is named by the issue and has no test or case"],
        )

    def test_cin_1_4_flu_4_9_an_issue_edited_after_it_was_listed_is_read_as_it_was_listed(self):
        self.repository.write("crates/x/src/lib.rs", "#[test]\nfn con_2_1_x() {}\n")
        for listed, now in (("CON-5.7", "CON-2.1"), ("CON-2.1", "CON-5.7")):
            with self.subTest(listed=listed):
                record = issue(now, edits=[(CREATED, listed), (EDITED_LATER, now)])
                problems = self.pull_request_problems(now, record=record)
                expected = [] if listed == "CON-2.1" else [
                    "CIN-1.4: CON-5.7 is named by the issue and has no test or case"]
                self.assertEqual(problems, expected)

    def test_cin_1_4_flu_4_9_an_issue_not_listed_is_read_as_it_was_labeled(self):
        record = issue("CON-2.1", labels=["impl", "approved"], approvals=[APPROVED],
                       edits=[(CREATED, "CON-5.7"), (EDITED_LATER, "CON-2.1")])
        self.assertEqual(
            self.pull_request_problems("CON-2.1", record=record, listed=NOTHING_LISTED),
            ["CIN-1.4: CON-5.7 is named by the issue and has no test or case"],
        )

    def test_cin_1_4_cin_3_5_an_issue_with_no_approval_fails(self):
        self.repository.write("crates/x/src/lib.rs", "#[test]\nfn con_5_7_x() {}\n")
        not_approved = ("CIN-3.5: issue #7 is not in .github/approved-issues.txt of main"
                        " and does not carry the label approved")
        never = "CIN-3.5: issue #7 was never labeled approved"
        for record, problem in (
            (issue("CON-5.7"), not_approved),
            (issue("CON-5.7", approvals=[APPROVED]), not_approved),
            (issue("CON-5.7", labels=["impl", "approved"]), never),
        ):
            with self.subTest(problem=problem):
                self.assertEqual(
                    self.pull_request_problems("CON-5.7", record=record, listed=NOTHING_LISTED),
                    [problem],
                )

    def test_cin_1_4_cin_3_5_an_issue_with_no_readable_revision_fails(self):
        self.repository.write("crates/x/src/lib.rs", "#[test]\nfn con_5_7_x() {}\n")
        for edits in ([(EDITED_LATER, "CON-5.7")], [(CREATED, None), (EDITED_LATER, "CON-5.7")]):
            with self.subTest(edits=edits):
                self.assertEqual(
                    self.pull_request_problems("CON-5.7", record=issue("CON-5.7", edits=edits)),
                    ["CIN-3.5: issue #7 has no readable revision of its body from before it was"
                     " listed in .github/approved-issues.txt"],
                )

    def test_cin_1_4_an_issue_rule_without_test_fails(self):
        self.assertEqual(
            self.pull_request_problems("CON-5.7"),
            ["CIN-1.4: CON-5.7 is named by the issue and has no test or case"],
        )

    def test_cin_1_4_an_issue_rule_with_a_test_passes(self):
        self.repository.write("crates/x/src/lib.rs", "#[test]\nfn con_5_7_refuses() {}\n")
        self.assertEqual(self.pull_request_problems("CON-5.7, ENG-4.2"), [])

    def test_cin_1_4_removing_the_only_test_of_a_rule_fails(self):
        base = repository(self)
        base.write(
            "crates/x/src/lib.rs", "#[test]\nfn con_2_1_x() {}\n#[test]\nfn eng_4_2_x() {}\n"
        )
        self.assertEqual(
            self.pull_request_problems("ENG-4.2", base=base),
            ["CIN-1.4: CON-2.1 had a test on main and has none now"],
        )

    def test_cin_1_4_a_specification_pull_request_passes_at_once(self):
        self.assertEqual(self.pull_request_problems("CON-5.7", branch="spec/x", body=""), [])
        self.assertEqual(
            check_rule_coverage.SPECIFICATION_LINE,
            "rule-coverage: specification pull request, nothing to check",
        )

    def test_tst_1_1_cfs_1_3_the_repository_itself(self):
        self.assertEqual(check_rule_coverage.tests_problems(rule_citations.WorkingTree(ROOT)), [])


if __name__ == "__main__":
    unittest.main()
