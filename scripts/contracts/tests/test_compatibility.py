"""Tests of `scripts/contracts/compatibility.py`: CON-1.15, test case 13 of `contracts/README.md`.

Each test copies the real `contracts/` into a temporary git repository, commits it as the
"release", changes one thing in the working tree and runs the comparison as a separate process
with `--release` naming that commit, or with the commit tagged as a release.
"""

import json
import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

REPOSITORY = Path(__file__).resolve().parents[3]
SCRIPTS = REPOSITORY / "scripts" / "contracts"
COMPARISON = SCRIPTS / "compatibility.py"
ERROR_SCHEMA = "contracts/schemas/ceyx.error.schema.json"
FOLDER_SCHEMA = "contracts/schemas/ceyx.folder.schema.json"
END_SCHEMA = "contracts/schemas/ceyx.end.schema.json"
NAME_CLAIM_SCHEMA = "contracts/schemas/ceyx.name_claim.schema.json"
COMMON_SCHEMA = "contracts/schemas/common.schema.json"
MAJOR_TWO = "^2\\.[0-9]+\\.[0-9]+$"

if str(SCRIPTS) not in sys.path:
    sys.path.insert(0, str(SCRIPTS))

from releases import last_release  # The scripts of the check are not a package.


def git(root, *arguments):
    """Runs git in `root` and returns its output."""
    return subprocess.run(
        ["git", "-C", str(root), *arguments],
        capture_output=True,
        text=True,
        check=True,
    ).stdout.strip()


def run_comparison(root, *arguments):
    """Runs the comparison against `root` and returns the finished process."""
    return subprocess.run(
        [sys.executable, str(COMPARISON), "--root", str(root), *arguments],
        capture_output=True,
        text=True,
        check=False,
    )


class ComparisonTestCase(unittest.TestCase):
    """A temporary repository whose one commit, the release, holds a copy of `contracts/`."""

    def setUp(self):
        self.root = Path(tempfile.mkdtemp())
        self.addCleanup(shutil.rmtree, self.root)
        shutil.copytree(REPOSITORY / "contracts", self.root / "contracts")
        git(self.root, "init", "--quiet")
        git(self.root, "add", "contracts")
        git(
            self.root,
            "-c", "user.name=Test",
            "-c", "user.email=test@example.invalid",
            "-c", "commit.gpgsign=false",
            "commit", "--quiet", "-m", "release",
        )
        self.release = git(self.root, "rev-parse", "HEAD")

    def read_json(self, relative):
        """Reads a JSON file of the working tree."""
        return json.loads((self.root / relative).read_text(encoding="utf-8"))

    def write_json(self, relative, value):
        """Writes a JSON file of the working tree."""
        path = self.root / relative
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(json.dumps(value, indent=2) + "\n", encoding="utf-8")

    def change_schema(self, relative, change):
        """Applies `change` to the parsed schema `relative` and writes it back."""
        schema = self.read_json(relative)
        change(schema)
        self.write_json(relative, schema)

    def assert_passes(self):
        """Runs the comparison and asserts that it passes."""
        result = run_comparison(self.root, "--release", self.release)
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        return result

    def assert_fails(self, *fragments):
        """Runs the comparison and asserts that it fails with a CON-1.15 line holding each fragment."""
        result = run_comparison(self.root, "--release", self.release)
        output = result.stdout + result.stderr
        self.assertEqual(result.returncode, 1, output)
        self.assertNotIn("Traceback", output)
        lines = [line for line in result.stdout.splitlines() if line.startswith("CON-1.15:")]
        for fragment in fragments:
            self.assertTrue([line for line in lines if fragment in line], output)
        return result


def drop_reason_forgotten(schema):
    """Removes the value `forgotten` of `reason`, which the example `forgotten.json` of
    `ceyx.end` uses. No other contract holds a `ceyx.end`, so a major version excuses it."""
    schema["properties"]["reason"]["enum"].remove("forgotten")


def drop_class_internal(schema):
    """Removes the value `internal` of `class`, which examples of `ceyx.error` and of the
    contracts that hold a `ceyx.error` use."""
    schema["properties"]["class"]["enum"].remove("internal")


def raise_major(schema):
    """Raises the major version of the contract to 2."""
    schema["properties"]["contract_version"]["pattern"] = MAJOR_TWO


class UnchangedTest(ComparisonTestCase):
    """The contracts of the release compared with themselves."""

    def test_con_1_15_unchanged_contracts_pass(self):
        result = self.assert_passes()
        self.assertIn("compatibility: ok", result.stdout)


class ExampleOfTheReleaseTest(ComparisonTestCase):
    """Test case 13: a schema change that rejects an example of the last release, without a
    major version, fails; with the major version raised it passes."""

    def test_con_1_15_change_rejecting_an_example_of_the_release_fails(self):
        self.change_schema(END_SCHEMA, drop_reason_forgotten)
        self.assert_fails("contracts/examples/ceyx.end/forgotten.json", "'forgotten'")

    def test_con_1_15_same_change_with_a_major_version_passes(self):
        self.change_schema(END_SCHEMA, lambda schema: (drop_reason_forgotten(schema), raise_major(schema)))
        self.assert_passes()

    def test_con_1_15_major_version_of_a_held_contract_does_not_excuse_its_holder(self):
        self.change_schema(ERROR_SCHEMA, lambda schema: (drop_class_internal(schema), raise_major(schema)))
        result = self.assert_fails("contracts/examples/ceyx.ui_message/")
        self.assertNotIn("contracts/examples/ceyx.error/", result.stdout)


class NarrowingTest(ComparisonTestCase):
    """The roadmap row F-03: a schema that drops an enum value fails, even when no example uses
    it; every other change that could reject a document valid before fails too."""

    def test_con_1_15_dropped_enum_value_fails(self):
        self.change_schema(ERROR_SCHEMA, lambda schema: schema["properties"]["source"]["enum"].remove("menura"))
        self.assert_fails("ceyx.error", "/properties/source", "'menura'")

    def test_adm_11_5_case_4_a_value_removed_from_an_enum_names_the_schema_and_the_pointer(self):
        """Test case 4 of `administration-upgrade.md`."""
        self.change_schema(END_SCHEMA, drop_reason_forgotten)
        self.assert_fails("ceyx.end", "/properties/reason", "forgotten")

    def test_con_1_15_new_required_field_fails(self):
        self.change_schema(ERROR_SCHEMA, lambda schema: schema["required"].append("location"))
        self.assert_fails("ceyx.error", "'location'")

    def test_con_1_15_removed_field_fails(self):
        self.change_schema(ERROR_SCHEMA, lambda schema: schema["properties"].pop("available_in"))
        self.assert_fails("ceyx.error", "'available_in'")

    def test_con_1_15_lowered_upper_limit_fails(self):
        self.change_schema(ERROR_SCHEMA, lambda schema: schema["properties"]["message"].update(maxLength=10))
        self.assert_fails("ceyx.error", "/properties/message", "maxLength")

    def test_con_1_15_raised_lower_limit_fails(self):
        self.change_schema(
            ERROR_SCHEMA, lambda schema: schema["properties"]["findings_omitted"].update(minimum=2)
        )
        self.assert_fails("ceyx.error", "/properties/findings_omitted", "minimum")

    def test_con_1_15_changed_pattern_fails(self):
        self.change_schema(
            ERROR_SCHEMA, lambda schema: schema["properties"]["available_in"].update(pattern="^[0-9]+$")
        )
        self.assert_fails("ceyx.error", "/properties/available_in", "pattern")

    def test_con_1_15_changed_type_fails(self):
        self.change_schema(ERROR_SCHEMA, lambda schema: schema["properties"]["code"].update(type="integer"))
        self.assert_fails("ceyx.error", "/properties/code", "type")

    def test_con_1_15_changed_reference_fails(self):
        self.change_schema(
            ERROR_SCHEMA,
            lambda schema: schema["properties"]["limit"].update({"$ref": "common.schema.json#/$defs/uuid"}),
        )
        self.assert_fails("ceyx.error", "/properties/limit", "$ref")

    def test_con_1_15_added_condition_fails(self):
        condition = {"if": {"required": ["limit"]}, "then": {"required": ["location"]}}
        self.change_schema(ERROR_SCHEMA, lambda schema: schema.setdefault("allOf", []).append(condition))
        self.assert_fails("ceyx.error", "allOf")

    def test_con_1_15_narrowed_common_form_fails(self):
        self.change_schema(COMMON_SCHEMA, lambda schema: schema["$defs"]["uuid"].update(maxLength=3))
        self.assert_fails("common", "/$defs/uuid")

    def test_con_1_15_removed_contract_fails(self):
        (self.root / FOLDER_SCHEMA).unlink()
        shutil.rmtree(self.root / "contracts" / "examples" / "ceyx.folder")
        self.assert_fails("ceyx.folder")

    def test_con_1_15_narrowing_with_a_major_version_passes(self):
        self.change_schema(
            NAME_CLAIM_SCHEMA,
            lambda schema: (schema["required"].append("item"), raise_major(schema)),
        )
        self.assert_passes()


class WideningTest(ComparisonTestCase):
    """The roadmap row F-03: a change that only accepts more passes."""

    def test_con_1_15_added_optional_field_passes(self):
        self.change_schema(
            ERROR_SCHEMA,
            lambda schema: schema["properties"].update(hint={"type": "string", "maxLength": 100}),
        )
        self.assert_passes()

    def test_con_1_15_added_enum_value_passes(self):
        self.change_schema(ERROR_SCHEMA, lambda schema: schema["properties"]["source"]["enum"].append("mergus"))
        self.assert_passes()

    def test_con_1_15_condition_on_a_new_value_passes(self):
        def add_source(schema):
            schema["properties"]["source"]["enum"].append("mergus")
            condition = {
                "if": {"properties": {"source": {"const": "mergus"}}, "required": ["source"]},
                "then": {"required": ["location"]},
            }
            schema.setdefault("allOf", []).append(condition)

        self.change_schema(ERROR_SCHEMA, add_source)
        self.assert_passes()

    def test_con_1_15_relaxed_limits_pass(self):
        def relax(schema):
            schema["properties"]["message"]["maxLength"] = 20000
            schema["properties"]["findings_omitted"]["minimum"] = 0
            schema["required"].remove("request_id")

        self.change_schema(ERROR_SCHEMA, relax)
        self.assert_passes()

    def test_con_1_15_new_contract_passes(self):
        schema = self.read_json(FOLDER_SCHEMA)
        schema["$id"] = schema["$id"].replace("ceyx.folder", "ceyx.sample")
        self.write_json("contracts/schemas/ceyx.sample.schema.json", schema)
        self.assert_passes()


class ReleaseTest(ComparisonTestCase):
    """Which release is compared, and what happens when there is none or it is before 1.0.0."""

    def tag_release(self, *names):
        """Tags the commit of the temporary repository as each release of `names`."""
        for name in names:
            git(self.root, "-c", "tag.gpgsign=false", "tag", name)

    def narrow(self):
        """Removes a contract, and a value that an example of the release uses."""
        (self.root / FOLDER_SCHEMA).unlink()
        self.change_schema(END_SCHEMA, drop_reason_forgotten)

    def test_con_1_15_rdm_8_14_before_1_0_0_nothing_is_compared(self):
        self.tag_release("v0.4.0", "v0.10.2")
        self.narrow()
        result = run_comparison(self.root)
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        self.assertEqual(
            result.stdout,
            "compatibility: nothing is compared before 1.0.0, the last release is v0.10.2 (CON-1.15)\n",
        )

    def test_con_1_15_from_version_one_the_schemas_and_the_examples_are_compared(self):
        for name in ("v1.0.0", "v2.3.1"):
            with self.subTest(release=name):
                self.tag_release(name)
                result = run_comparison(self.root)
                self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
                self.assertEqual(result.stdout, "compatibility: ok\n")
        self.narrow()
        result = run_comparison(self.root)
        self.assertEqual(result.returncode, 1, result.stdout + result.stderr)
        self.assertIn("CON-1.15: ceyx.folder: the schema of v2.3.1 is removed", result.stdout)
        for name in ("v1.0.0", "v2.3.1"):
            self.assertIn(f"contracts/examples/ceyx.end/forgotten.json of {name}: rejected", result.stdout)

    def test_con_1_15_no_release_fails(self):
        result = run_comparison(self.root)
        self.assertEqual(result.returncode, 1, result.stdout + result.stderr)
        self.assertNotIn("Traceback", result.stdout + result.stderr)
        self.assertTrue(result.stdout.startswith("CON-1.15:"), result.stdout)

    def test_con_1_15_unknown_release_fails(self):
        result = run_comparison(self.root, "--release", "v9.9.9")
        self.assertEqual(result.returncode, 1, result.stdout + result.stderr)
        self.assertNotIn("Traceback", result.stdout + result.stderr)
        self.assertTrue(result.stdout.startswith("CON-1.15:"), result.stdout)

    def test_con_1_15_last_release_is_the_highest_release_tag(self):
        names = ["v0.9.0", "v0.10.0", "v0.10.0-rc.1", "latest", "v1", "v0.2.1"]
        self.assertEqual(last_release(names), "v0.10.0")
        self.assertIsNone(last_release(["latest", "v1.0"]))


if __name__ == "__main__":
    unittest.main()
