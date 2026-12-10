"""Tests of `scripts/contracts/check_contracts.py`, the rows of the issue's "Test cases" table.

Each test copies the real `contracts/` and the two specification files the check reads into a
temporary folder shaped like the repository, changes one thing and runs the check as a
separate process against that folder.
"""

import json
import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

REPOSITORY = Path(__file__).resolve().parents[3]
CHECK = REPOSITORY / "scripts" / "contracts" / "check_contracts.py"
COPIED = (
    "contracts",
    "spec/contracts/service.md",
    "spec/reference/error-codes.md",
)
ERROR_SCHEMA = "contracts/schemas/ceyx.error.schema.json"
INTERNAL_EXAMPLE = "contracts/examples/ceyx.error/internal.json"


def run_check(root):
    """Runs the check against `root` and returns the finished process."""
    return subprocess.run(
        [sys.executable, str(CHECK), "--root", str(root)],
        capture_output=True,
        text=True,
        check=False,
    )


class CheckTestCase(unittest.TestCase):
    """Builds a temporary repository holding a copy of what the check reads."""

    def setUp(self):
        self.root = Path(tempfile.mkdtemp())
        self.addCleanup(shutil.rmtree, self.root)
        for relative in COPIED:
            source = REPOSITORY / relative
            target = self.root / relative
            target.parent.mkdir(parents=True, exist_ok=True)
            if source.is_dir():
                shutil.copytree(source, target)
            else:
                shutil.copy2(source, target)

    def read_json(self, relative):
        """Reads a JSON file of the temporary repository."""
        return json.loads((self.root / relative).read_text(encoding="utf-8"))

    def write_json(self, relative, value):
        """Writes a JSON file of the temporary repository."""
        path = self.root / relative
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(json.dumps(value, indent=2) + "\n", encoding="utf-8")

    def assert_fails(self, rule):
        """Runs the check and asserts that it fails with a line naming `rule`."""
        result = run_check(self.root)
        self.assertEqual(result.returncode, 1, result.stdout + result.stderr)
        lines = [line for line in result.stdout.splitlines() if line.startswith(rule + ":")]
        self.assertTrue(lines, result.stdout + result.stderr)


class RealContractsTest(unittest.TestCase):
    """Row 1: the real `contracts/` passes."""

    def test_con_1_11_real_contracts_pass(self):
        result = run_check(REPOSITORY)
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)


class NumberAndNameTest(CheckTestCase):
    """Rows 2 and 3: CON-1.9, test case 15 of `contracts/README.md`."""

    def test_con_1_9_schema_with_number_type_fails(self):
        schema = self.read_json(ERROR_SCHEMA)
        schema["properties"]["retry_after_seconds"] = {"type": "number"}
        self.write_json(ERROR_SCHEMA, schema)
        self.assert_fails("CON-1.9")

    def test_con_1_9_number_inside_a_type_list_fails(self):
        schema = self.read_json(ERROR_SCHEMA)
        schema["properties"]["retry_after_seconds"] = {"type": ["integer", "number"]}
        self.write_json(ERROR_SCHEMA, schema)
        self.assert_fails("CON-1.9")

    def test_con_1_9_non_ascii_property_name_fails(self):
        schema = self.read_json(ERROR_SCHEMA)
        schema["properties"]["título"] = {"type": "boolean"}
        self.write_json(ERROR_SCHEMA, schema)
        self.assert_fails("CON-1.9")


class ExampleTest(CheckTestCase):
    """Rows 4 and 5: CON-1.1."""

    def test_con_1_1_example_breaking_its_schema_fails(self):
        example = self.read_json(INTERNAL_EXAMPLE)
        example["class"] = "fatal"
        self.write_json(INTERNAL_EXAMPLE, example)
        self.assert_fails("CON-1.1")

    def test_con_1_1_schema_without_example_fails(self):
        shutil.rmtree(self.root / "contracts/examples/ceyx.error")
        self.assert_fails("CON-1.1")


class TestKitTest(CheckTestCase):
    """Row 6: CON-1.16."""

    def test_con_1_16_test_kit_file_meeting_its_schema_fails(self):
        shutil.copy2(
            self.root / INTERNAL_EXAMPLE,
            self.root / "contracts/test-kit/ceyx.error/unknown_field.json",
        )
        self.assert_fails("CON-1.16")

    def test_con_1_16_test_kit_file_without_entry_fails(self):
        invalid = self.read_json("contracts/test-kit/ceyx.error/unknown_field.json")
        self.write_json("contracts/test-kit/ceyx.error/unlisted.json", invalid)
        self.assert_fails("CON-1.16")

    def test_con_1_16_entry_without_file_fails(self):
        (self.root / "contracts/test-kit/ceyx.error/null_value.json").unlink()
        self.assert_fails("CON-1.16")

    def test_con_1_16_entry_with_code_outside_registry_fails(self):
        expected = self.read_json("contracts/test-kit/ceyx.error/expected.json")
        expected["null_value.json"]["code"] = "CYX_CON_NOT_A_CODE"
        self.write_json("contracts/test-kit/ceyx.error/expected.json", expected)
        self.assert_fails("CON-1.16")


class TableTest(CheckTestCase):
    """Row 7: CON-1.11, the table of CON-13.9 compared with the schema."""

    def test_con_1_11_table_with_one_more_field_fails(self):
        service = self.root / "spec/contracts/service.md"
        text = service.read_text(encoding="utf-8")
        row = "| `retried` | boolean | No |"
        self.assertIn(row, text)
        extra = "| `hint` | string | No | Invented for the test |\n"
        service.write_text(text.replace(row, extra + row, 1), encoding="utf-8")
        self.assert_fails("CON-1.11")

    def test_con_1_11_optional_field_in_required_fails(self):
        schema = self.read_json(ERROR_SCHEMA)
        schema["required"].append("retried")
        self.write_json(ERROR_SCHEMA, schema)
        self.assert_fails("CON-1.11")

    def test_con_1_11_required_field_missing_from_required_fails(self):
        schema = self.read_json(ERROR_SCHEMA)
        schema["required"].remove("message")
        self.write_json(ERROR_SCHEMA, schema)
        self.assert_fails("CON-1.11")


class ReferenceTest(CheckTestCase):
    """Row 10: CON-1.11, a `$ref` that does not resolve."""

    def test_con_1_11_reference_to_missing_definition_fails(self):
        schema = self.read_json(ERROR_SCHEMA)
        schema["properties"]["request_id"] = {"$ref": "common.schema.json#/$defs/missing"}
        self.write_json(ERROR_SCHEMA, schema)
        self.assert_fails("CON-1.11")

    def test_con_1_11_schema_that_is_not_json_fails(self):
        (self.root / ERROR_SCHEMA).write_text("{", encoding="utf-8")
        self.assert_fails("CON-1.11")


if __name__ == "__main__":
    unittest.main()
