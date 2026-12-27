"""Tests of `traceability.py` (TST-1.4): rows 3 to 5 of the tests of issue #210.

Rows 3 and 4 use an invented repository in a temporary folder; row 5 reads this repository.
"""
import contextlib
import io
import os
import pathlib
import re
import tempfile
import unittest
from unittest import mock

from scripts.release import traceability

ROOT = pathlib.Path(__file__).resolve().parent.parent.parent.parent
TESTING = """# Testing

- **TST-1.7.** The rules of these prefixes have no named test.

| Prefix | Enforced by |
|---|---|
| ENG | `lint`, `size` |
| TST, CFS | `rule-coverage` |

## Next
"""
SECTIONS = """# Sections

| Section | Version | Covered by |
|---|---|---|
| CON-1 | 0.9.0 |
| CON-1.3 | exempt | contracts |
"""
RUST_TEST = """#[test]
fn err_1_4_a_code_is_typed() {}
"""
CASE = '{"id": "err-1-4-typed", "rules": ["ERR-1.4"]}\n'


def coverage(rules):
    return (
        "# Coverage scope of 9.9.9\n\n| File | Rules |\n|---|---|\n"
        f"| [`a.md`](a.md) | {', '.join(rules)} |\n"
    )


class TraceabilityTest(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.root = pathlib.Path(folder.name)
        self.write("spec/engineering/testing-and-ci.md", TESTING)
        self.write("spec/coverage/sections.md", SECTIONS)
        self.write("crates/example/src/lib.rs", RUST_TEST)
        self.write("conformance/cases/err-1-4-typed.json", CASE)
        self.output = self.root / "out" / "traceability-9.9.9.md"

    def write(self, relative, text):
        path = self.root / relative
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text, encoding="utf-8")

    def run_script(self, root, version, output, **options):
        printed = io.StringIO()
        with contextlib.redirect_stdout(printed):
            status = traceability.run(root, version, output, **options)
        return status, printed.getvalue()

    def test_tst_1_4_tested_and_exempt_rules_in_the_order_of_the_version(self):
        self.write("spec/coverage/9.9.9.md", coverage(["ERR-1.4", "ENG-3.2", "CON-1.3"]))
        status, printed = self.run_script(self.root, "9.9.9", self.output)
        self.assertEqual((status, printed), (0, ""))
        self.assertEqual(
            self.output.read_text(encoding="utf-8"),
            "# Traceability of 9.9.9\n\n"
            "| Rule | Covered by |\n"
            "|---|---|\n"
            "| ERR-1.4 | conformance/cases/err-1-4-typed.json<br>"
            "crates/example/src/lib.rs::err_1_4_a_code_is_typed |\n"
            "| ENG-3.2 | exempt: `lint`, `size` |\n"
            "| CON-1.3 | exempt: contracts |\n",
        )

    def test_tst_1_4_a_rule_nothing_covers_fails_without_writing(self):
        rules = ["ERR-1.4", "ENG-3.2", "CON-1.3", "CON-2.1"]
        self.write("spec/coverage/9.9.9.md", coverage(rules))
        status, printed = self.run_script(self.root, "9.9.9", self.output)
        self.assertEqual(status, 1)
        self.assertEqual(printed, "TST-1.4: CON-2.1 has no test, case or check\n")
        self.assertFalse(self.output.exists())

    def test_tst_1_4_a_rehearsal_lists_the_rules_nothing_covers_and_goes_on(self):
        self.write("spec/coverage/9.9.9.md", coverage(["ERR-1.4", "CON-2.1", "CON-2.2"]))
        summary = self.root / "summary.md"
        with mock.patch.dict(os.environ, {"GITHUB_STEP_SUMMARY": str(summary)}):
            status, _ = self.run_script(self.root, "9.9.9", self.output, rehearsal=True)
        self.assertEqual(status, 0)
        self.assertEqual(
            summary.read_text(encoding="utf-8"),
            "- TST-1.4: CON-2.1 has no test, case or check; a tag stops here until it has one\n"
            "- TST-1.4: CON-2.2 has no test, case or check; a tag stops here until it has one\n",
        )
        table = self.output.read_text(encoding="utf-8")
        self.assertIn("err_1_4_a_code_is_typed |\n| CON-2.1 | none yet |\n| CON-2.2 | none yet |\n",
                      table)

    def test_tst_1_4_the_table_of_0_1_0_has_one_row_per_rule(self):
        output = self.root / "traceability-0.1.0.md"
        status, printed = self.run_script(ROOT, "0.1.0", output)
        self.assertEqual((status, printed), (0, ""))
        rows = output.read_text(encoding="utf-8").split("\n")[4:-1]
        scope = (ROOT / "spec" / "coverage" / "0.1.0.md").read_text(encoding="utf-8")
        stated = re.search(r"enter version 0\.1\.0 \(RDM-2\.1\): ([0-9]+)\.", scope)
        self.assertEqual(len(rows), int(stated[1]))


if __name__ == "__main__":
    unittest.main()
