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
COMMON_SCHEMA = "contracts/schemas/common.schema.json"
SCHEMA_BASE = "https://ceyx.invalid/contracts/"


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
        self.assertNotIn("Traceback", result.stdout + result.stderr)
        return result

    def break_error_schema(self):
        """Gives `ceyx.error` a reference that does not resolve."""
        schema = self.read_json(ERROR_SCHEMA)
        schema["properties"]["request_id"] = {"$ref": "common.schema.json#/$defs/missing"}
        self.write_json(ERROR_SCHEMA, schema)

    def write_sample(self, contract, properties, example):
        """Writes a test schema `<contract>.schema.json` with these properties, and one example."""
        file_name = f"{contract}.schema.json"
        schema = {
            "$schema": "https://json-schema.org/draft/2020-12/schema",
            "$id": SCHEMA_BASE + file_name,
            "type": "object",
            "additionalProperties": False,
            "properties": properties,
        }
        self.write_json(f"contracts/schemas/{file_name}", schema)
        self.write_json(f"contracts/examples/{contract}/example.json", example)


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

    def test_con_13_9_the_real_schema_has_exactly_the_fields_of_the_table(self):
        schema = json.loads((REPOSITORY / ERROR_SCHEMA).read_text(encoding="utf-8"))
        fields = {
            "accepted",
            "available_in",
            "class",
            "code",
            "contract",
            "contract_version",
            "findings",
            "findings_omitted",
            "limit",
            "location",
            "message",
            "request_id",
            "retried",
            "retry_after_seconds",
            "source",
            "upstream",
        }
        required = {
            "contract",
            "contract_version",
            "code",
            "class",
            "source",
            "message",
            "request_id",
        }
        self.assertEqual(set(schema["properties"]), fields)
        self.assertEqual(len(schema["required"]), len(required))
        self.assertEqual(set(schema["required"]), required)

    def test_con_13_9_a_field_of_the_table_missing_from_the_schema_fails(self):
        schema = self.read_json(ERROR_SCHEMA)
        del schema["properties"]["upstream"]
        self.write_json(ERROR_SCHEMA, schema)
        self.assert_fails("CON-1.11")


class ReferenceTest(CheckTestCase):
    """Row 10: CON-1.11, a `$ref` that does not resolve."""

    def test_con_1_11_reference_to_missing_definition_fails(self):
        self.break_error_schema()
        result = self.assert_fails("CON-1.11")
        self.assertIn(f"CON-1.11: {ERROR_SCHEMA}: the reference", result.stdout)

    def test_con_1_11_schema_that_is_not_json_fails(self):
        (self.root / ERROR_SCHEMA).write_text("{", encoding="utf-8")
        self.assert_fails("CON-1.11")



class UnusableReferenceTest(CheckTestCase):
    """CON-1.11 and CIN-1.4: a schema that refers to a schema that is not usable."""

    def test_con_1_11_a_schema_that_refers_to_an_unusable_schema_is_reported(self):
        error = self.read_json(INTERNAL_EXAMPLE)
        self.write_sample("ceyx.sample", {"field": {"$ref": "ceyx.error.schema.json"}}, {"field": error})
        self.break_error_schema()
        result = self.assert_fails("CON-1.11")
        self.assertIn(
            "CON-1.11: contracts/schemas/ceyx.sample.schema.json: it refers to "
            "ceyx.error.schema.json, which is not usable",
            result.stdout.splitlines(),
        )

    def test_con_1_11_an_unusable_schema_two_files_away_is_reported(self):
        self.write_sample("ceyx.sample_a", {"next": {"$ref": "ceyx.sample_b.schema.json"}}, {})
        self.write_sample("ceyx.sample_b", {"error": {"$ref": "ceyx.error.schema.json"}}, {})
        self.break_error_schema()
        lines = self.assert_fails("CON-1.11").stdout.splitlines()
        self.assertIn(
            "CON-1.11: contracts/schemas/ceyx.sample_a.schema.json: it refers to "
            "ceyx.sample_b.schema.json, which is not usable",
            lines,
        )
        self.assertIn(
            "CON-1.11: contracts/schemas/ceyx.sample_b.schema.json: it refers to "
            "ceyx.error.schema.json, which is not usable",
            lines,
        )

    def test_con_1_11_two_schemas_that_refer_to_each_other_are_usable(self):
        self.write_sample("ceyx.sample_a", {"next": {"$ref": "ceyx.sample_b.schema.json"}}, {"next": {}})
        self.write_sample("ceyx.sample_b", {"back": {"$ref": "ceyx.sample_a.schema.json"}}, {"back": {}})
        result = run_check(self.root)
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        self.assertEqual(result.stdout, "contracts: ok\n")

    def test_cin_1_4_the_check_never_crashes_on_a_broken_reference(self):
        common = self.read_json(COMMON_SCHEMA)
        del common["$defs"]["id"]
        self.write_json(COMMON_SCHEMA, common)
        result = self.assert_fails("CON-1.11")
        self.assertEqual(result.stderr, "")
        for line in result.stdout.splitlines():
            self.assertTrue(line.startswith("CON-"), line)


if __name__ == "__main__":
    unittest.main()
