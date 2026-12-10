"""Tests of the validation and selection of conformance cases by `conformance/run`.

Each test copies the runner and its schema into a temporary folder shaped like the
repository, writes its cases there and runs the runner as a separate process.
"""

import copy
import json
import os
import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

CONFORMANCE = Path(__file__).resolve().parent.parent
FIXTURES = Path(__file__).resolve().parent / "fixtures"
EXAMPLE_CASE = FIXTURES / "con_13_4_01.json"
REGISTRY_ROWS = (
    "| Code | Category |\n"
    "|---|---|\n"
    "| `CYX_LIB_NOT_FOUND` | `not_found` |\n"
)


def example_case():
    """Returns the example case of CFS-1.4 as a dictionary."""
    return json.loads(EXAMPLE_CASE.read_text(encoding="utf-8"))


class RunnerTestCase(unittest.TestCase):
    """Builds a temporary repository holding the runner, its schema and the error registry."""

    def setUp(self):
        self.root = Path(tempfile.mkdtemp())
        self.addCleanup(shutil.rmtree, self.root)
        target = self.root / "conformance"
        target.mkdir()
        shutil.copy2(CONFORMANCE / "run", target / "run")
        shutil.copy2(CONFORMANCE / "case.schema.json", target / "case.schema.json")
        (target / "smoke.txt").write_text("# Smoke list.\n", encoding="utf-8")
        registry = self.root / "spec" / "reference"
        registry.mkdir(parents=True)
        (registry / "error-codes.md").write_text(REGISTRY_ROWS, encoding="utf-8")

    def write_case(self, case, folder="con", name=None):
        """Writes a case (a dictionary or raw text) and returns its path."""
        if name is None:
            name = case["id"]
        path = self.root / "conformance" / "cases" / folder / f"{name}.json"
        path.parent.mkdir(parents=True, exist_ok=True)
        text = case if isinstance(case, str) else json.dumps(case, indent=2)
        path.write_text(text, encoding="utf-8")
        return path

    def write_smoke(self, *identifiers):
        """Writes the smoke list with the given case identifiers."""
        lines = ["# Smoke list.", "", *identifiers]
        (self.root / "conformance" / "smoke.txt").write_text(
            "\n".join(lines) + "\n", encoding="utf-8"
        )

    def run_runner(self, *arguments):
        """Runs the copied runner from the temporary repository."""
        environment = dict(os.environ, PYTHONDONTWRITEBYTECODE="1")
        return subprocess.run(
            [sys.executable, "conformance/run", *arguments],
            cwd=self.root,
            capture_output=True,
            text=True,
            env=environment,
            check=False,
        )

    def assert_fails_before_running(self, result):
        """Asserts that validation failed and that no case ran."""
        self.assertEqual(result.returncode, 1, result.stdout + result.stderr)
        self.assertIn("FAIL conformance/cases/", result.stdout)
        self.assertNotIn("no runner for kind", result.stdout)


class ValidationTests(RunnerTestCase):
    """Rows 1 to 9 of the test cases of the issue: validation before anything runs."""

    def test_cfs_1_1_cfs_1_4_example_case_is_valid(self):
        self.write_case(example_case())
        result = self.run_runner("--check")
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        self.assertEqual(result.stdout, "ok    1 cases valid\n")

    def test_cfs_1_1_case_without_rules_fails_before_running(self):
        case = example_case()
        del case["rules"]
        self.write_case(case)
        self.assert_fails_before_running(self.run_runner("con_13_4_01"))

    def test_cfs_1_1_cfs_1_4_id_differs_from_file_name_fails(self):
        self.write_case(example_case(), name="con_13_4_02")
        result = self.run_runner("--check")
        self.assert_fails_before_running(result)
        self.assertIn("con_13_4_02.json", result.stdout)

    def test_cfs_1_4_case_in_wrong_folder_fails(self):
        self.write_case(example_case(), folder="sto")
        self.assert_fails_before_running(self.run_runner("--check"))

    def test_cfs_1_1_id_not_starting_with_first_rule_fails(self):
        case = example_case()
        case["id"] = "con_13_5_01"
        self.write_case(case)
        self.assert_fails_before_running(self.run_runner("--check"))

    def test_cfs_1_1_extra_top_level_field_fails_schema(self):
        case = example_case()
        case["note"] = "Not a field of a case."
        self.write_case(case)
        self.assert_fails_before_running(self.run_runner("--check"))

    def test_cfs_1_1_error_not_in_registry_fails(self):
        case = example_case()
        case["then"]["error"] = "CYX_LIB_NOT_A_CODE"
        self.write_case(case)
        result = self.run_runner("--check")
        self.assert_fails_before_running(result)
        self.assertIn("CYX_LIB_NOT_A_CODE", result.stdout)

    def test_cfs_1_1_repeated_property_name_fails(self):
        text = EXAMPLE_CASE.read_text(encoding="utf-8").replace(
            '"kind": "server",',
            '"kind": "server",\n  "title": "A second title",',
        )
        self.write_case(text, name="con_13_4_01")
        self.assert_fails_before_running(self.run_runner("--check"))

    def test_cfs_1_1_then_with_document_and_error_fails_schema(self):
        case = example_case()
        case["then"]["document"] = {"entry": "0193e2a0-7c1e-7b7a-9f3e-5a1d2c3b4e5f"}
        self.write_case(case)
        self.assert_fails_before_running(self.run_runner("--check"))

    def test_cfs_1_1_case_that_is_not_an_object_fails(self):
        self.write_case("[]", name="con_13_4_01")
        self.assert_fails_before_running(self.run_runner("--check"))


class SelectionTests(RunnerTestCase):
    """Rows 10 to 13 of the test cases of the issue: selecting and running cases."""

    def test_cfs_1_1_rule_selects_case_without_runner_for_its_kind(self):
        self.write_case(example_case())
        result = self.run_runner("CON-13.4")
        self.assertEqual(result.returncode, 1, result.stdout + result.stderr)
        self.assertIn("FAIL con_13_4_01: no runner for kind server yet", result.stdout)

    def test_cfs_1_1_rule_without_case_passes_with_notice(self):
        result = self.run_runner("CON-99.9")
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        self.assertEqual(result.stdout, "No conformance case for CON-99.9.\n")

    def test_cin_1_2_smoke_listed_identifier_without_case_fails(self):
        self.write_smoke("con_13_4_09")
        result = self.run_runner("--smoke")
        self.assertEqual(result.returncode, 1, result.stdout + result.stderr)

    def test_cin_1_2_empty_smoke_list_passes(self):
        result = self.run_runner("--smoke")
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)

    def test_cfs_1_1_one_invalid_case_stops_every_case(self):
        self.write_case(example_case())
        invalid = copy.deepcopy(example_case())
        invalid["id"] = "con_13_4_02"
        del invalid["title"]
        self.write_case(invalid)
        result = self.run_runner("con_13_4_01")
        self.assert_fails_before_running(result)
        self.assertNotIn("con_13_4_01", result.stdout)

    def test_cfs_1_1_unknown_form_prints_usage(self):
        result = self.run_runner("--everything")
        self.assertEqual(result.returncode, 2, result.stdout + result.stderr)


if __name__ == "__main__":
    unittest.main()
