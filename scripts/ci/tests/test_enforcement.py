"""Tests of the map of the checks, `scripts/ci/enforcement.toml`, read by `spec-structure`
(TST-1.8; row F-04 of the audit of 2026-12-14).

Each fixture is an invented repository: workflow files, a test file and a map; the rule texts
are invented too, in the form of the specification.
"""
import unittest

from scripts import build_index
from scripts.ci.tests.support import TemporaryRepository

CHECKS_TABLE = """- **CIN-1.4.** The checks are these:

| Check | What it does | Blocks |
|---|---|---|
| `format`, `lint` | Format and lints | Yes |
"""
SCHEDULED_TABLE = """- **CIN-2.1.** These checks run on a schedule, against `main`:

| Check | When | Does |
|---|---|---|
| `garbage` | Nightly | Every fuzz target |
"""
PULL_REQUEST_WORKFLOW = """name: ci
on:
  pull_request:
jobs:
  format:
    name: format
    steps:
      - run: cargo fmt --check
  lint:
    name: lint
"""
NIGHTLY_WORKFLOW = """name: garbage
on:
  schedule:
    - cron: "0 2 * * *"
jobs:
  garbage:
    name: garbage
"""
TEST_FILE = """class LintTest(unittest.TestCase):
    def test_eng_3_8_three_booleans_fail(self):
        pass
"""
COMPLETE_MAP = """[format]
workflow = ".github/workflows/ci.yml"
job = "format"
test = "scripts/ci/tests/test_lint.py::LintTest::test_eng_3_8_three_booleans_fail"

[lint]
workflow = ".github/workflows/ci.yml"
job = "lint"
test = "scripts/ci/tests/test_lint.py::LintTest::test_eng_3_8_three_booleans_fail"

[garbage]
workflow = ".github/workflows/garbage.yml"
job = "garbage"
test = "scripts/ci/tests/test_lint.py::LintTest::test_eng_3_8_three_booleans_fail"
"""
GARBAGE_ENTRY = COMPLETE_MAP[COMPLETE_MAP.index("[garbage]"):]
WITHOUT_GARBAGE = COMPLETE_MAP[:COMPLETE_MAP.index("[garbage]")]


class EnforcementMapTest(unittest.TestCase):
    def setUp(self):
        self.repository = TemporaryRepository(self)
        self.repository.write(".github/workflows/ci.yml", PULL_REQUEST_WORKFLOW)
        self.repository.write(".github/workflows/garbage.yml", NIGHTLY_WORKFLOW)
        self.repository.write("scripts/ci/tests/test_lint.py", TEST_FILE)
        self.texts = {"CIN-1.4": CHECKS_TABLE, "CIN-2.1": SCHEDULED_TABLE}
        self.exempt = {"CIN-1.4", "CIN-2.1"}
        self.reasons = {}

    def problems(self, map_text):
        self.repository.write("scripts/ci/enforcement.toml", map_text)
        known = build_index.known_checks(self.texts, self.reasons)
        named = build_index.named_checks(self.texts, self.exempt, self.reasons, known)
        scheduled = build_index.table_checks(self.texts.get("CIN-2.1", ""), 0)
        errors = []
        build_index.check_enforcement(self.repository.root, named, scheduled, errors)
        return errors

    def test_tst_1_8_a_complete_map_passes(self):
        self.assertEqual(self.problems(COMPLETE_MAP), [])

    def test_tst_1_8_a_map_without_the_job_of_garbage_fails(self):
        problems = self.problems(WITHOUT_GARBAGE)
        self.assertEqual(len(problems), 1)
        self.assertIn("`garbage`", problems[0])
        self.assertIn("CIN-2.1", problems[0])

    def test_tst_1_8_an_entry_naming_a_job_that_does_not_exist_fails(self):
        problems = self.problems(COMPLETE_MAP.replace('job = "garbage"', 'job = "fuzz"'))
        self.assertEqual(len(problems), 1)
        self.assertIn("job fuzz", problems[0])

    def test_tst_1_8_an_entry_naming_a_workflow_that_does_not_exist_fails(self):
        problems = self.problems(COMPLETE_MAP.replace("garbage.yml", "fuzz.yml"))
        self.assertEqual(len(problems), 1)
        self.assertIn(".github/workflows/fuzz.yml", problems[0])

    def test_tst_1_8_an_entry_whose_test_file_does_not_exist_fails(self):
        problems = self.problems(GARBAGE_ENTRY.replace("test_lint.py", "test_garbage.py") + WITHOUT_GARBAGE)
        self.assertEqual(len(problems), 1)
        self.assertIn("scripts/ci/tests/test_garbage.py", problems[0])

    def test_tst_1_8_an_entry_whose_test_is_not_in_its_file_fails(self):
        problems = self.problems(COMPLETE_MAP.replace("booleans_fail\"\n\n[lint]", "booleans_pass\"\n\n[lint]"))
        self.assertEqual(len(problems), 1)
        self.assertIn("test_eng_3_8_three_booleans_pass", problems[0])

    def test_tst_1_8_a_scheduled_check_without_a_schedule_trigger_does_not_exist(self):
        self.repository.write(".github/workflows/garbage.yml", NIGHTLY_WORKFLOW.replace(
            '  schedule:\n    - cron: "0 2 * * *"\n', "  pull_request:\n"))
        problems = self.problems(COMPLETE_MAP)
        self.assertEqual(len(problems), 1)
        self.assertIn("schedule", problems[0])

    def test_tst_1_8_a_check_of_a_later_version_says_so_with_the_version(self):
        self.repository.write(".github/workflows/garbage.yml", "name: other\n")
        self.assertEqual(self.problems(WITHOUT_GARBAGE + '[garbage]\nversion = "0.2.0"\nissue = 365\n'), [])

    def test_tst_1_8_a_check_whose_test_comes_later_names_its_workflow_job_and_issue(self):
        lint = '[lint]\nworkflow = ".github/workflows/ci.yml"\njob = "lint"\nissue = 362\n'
        map_text = COMPLETE_MAP.replace(COMPLETE_MAP[COMPLETE_MAP.index("[lint]"):COMPLETE_MAP.index("[garbage]")], lint + "\n")
        self.assertEqual(self.problems(map_text), [])

    def test_tst_1_8_an_entry_lacking_a_part_and_saying_nothing_of_when_fails(self):
        problems = self.problems(WITHOUT_GARBAGE + '[garbage]\nworkflow = ".github/workflows/garbage.yml"\n')
        self.assertEqual(len(problems), 1)
        self.assertIn("`garbage`", problems[0])

    def test_tst_1_8_a_version_or_an_issue_of_another_form_fails(self):
        problems = self.problems(WITHOUT_GARBAGE + '[garbage]\nversion = "next"\nissue = "AU-7"\n')
        self.assertEqual(len(problems), 2)

    def test_tst_1_8_an_unknown_field_fails(self):
        problems = self.problems(COMPLETE_MAP + 'jobs = "garbage"\n')
        self.assertEqual(len(problems), 1)
        self.assertIn("jobs", problems[0])

    def test_tst_1_8_a_map_that_is_not_toml_fails(self):
        problems = self.problems("[garbage\n")
        self.assertEqual(len(problems), 1)
        self.assertIn("scripts/ci/enforcement.toml", problems[0])

    def test_tst_1_8_a_check_named_in_the_text_of_an_exempt_rule_needs_an_entry(self):
        self.texts["ENG-3.3"] = "- **ENG-3.3.** Code is formatted; `lint` refuses the rest.\n"
        self.exempt.add("ENG-3.3")
        problems = self.problems(COMPLETE_MAP.replace("[lint]", "[unused]"))
        self.assertTrue(any("`lint`" in problem and "ENG-3.3" in problem for problem in problems))

    def test_tst_1_8_a_check_named_by_a_rule_that_is_not_exempt_needs_no_entry(self):
        self.texts["CON-1.3"] = "- **CON-1.3.** Checked by `lint`.\n"
        self.texts["CIN-1.4"] = CHECKS_TABLE.replace("`format`, `lint`", "`format`")
        self.assertEqual(self.problems(COMPLETE_MAP.replace("[lint]", "[unused]")), [])

    def test_tst_1_8_the_check_of_an_exempt_row_of_the_coverage_needs_an_entry(self):
        self.reasons["CIN"] = "`ci-meta`, the check of the CI definition itself (CIN-1.4)"
        problems = self.problems(COMPLETE_MAP)
        self.assertEqual(len(problems), 1)
        self.assertIn("`ci-meta`", problems[0])

    def test_tst_1_8_a_word_in_backticks_that_is_no_check_is_not_a_check(self):
        self.texts["ENG-3.2"] = "- **ENG-3.2.** No `unwrap` or `expect` outside tests.\n"
        self.exempt.add("ENG-3.2")
        self.assertEqual(self.problems(COMPLETE_MAP), [])

    def test_tst_1_8_the_checks_of_tst_1_7_are_named(self):
        self.texts["TST-1.7"] = ("- **TST-1.7.** Each is enforced by:\n\n| Prefix | Enforced by |\n|---|---|\n"
                                 "| CNV | `spec-structure` |\n")
        self.exempt.add("TST-1.7")
        problems = self.problems(COMPLETE_MAP)
        self.assertEqual(len(problems), 1)
        self.assertIn("`spec-structure`", problems[0])


class RuleTextTest(unittest.TestCase):
    def test_tst_1_8_a_rule_text_holds_its_continuation_and_its_table(self):
        lines = (CHECKS_TABLE + "- **CIN-1.5.** Next.\n\n## CIN-2 Scheduled\n\nProse `lint`.\n").split("\n")
        texts = build_index.rule_texts([("engineering/x.md", lines)], {"CIN-1.4", "CIN-1.5"})
        self.assertIn("`format`, `lint`", texts["CIN-1.4"])
        self.assertNotIn("Next", texts["CIN-1.4"])
        self.assertNotIn("Prose", texts["CIN-1.5"])

    def test_tst_1_8_a_rule_of_a_table_row_is_its_row(self):
        lines = ["| ID | Rule |", "|---|---|", "| ENG-5.1 | One `lint` |", "| ENG-5.2 | Two `size` |", ""]
        texts = build_index.rule_texts([("engineering/x.md", lines)], {"ENG-5.1", "ENG-5.2"})
        self.assertEqual(texts["ENG-5.1"], "| ENG-5.1 | One `lint` |")


class RepositoryMapTest(unittest.TestCase):
    def test_tst_1_8_the_map_of_the_repository_passes(self):
        errors = []
        build_index.check_repository_enforcement(errors)
        self.assertEqual(errors, [])


if __name__ == "__main__":
    unittest.main()
