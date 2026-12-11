"""Tests of the common forms (CON-1.23) and of the published place of the schemas (CON-1.20).

They read the real repository: `contracts/schemas/` and the table of CON-1.23 in
`spec/contracts/README.md`.
"""

import json
import re
import unittest
from pathlib import Path

REPOSITORY = Path(__file__).resolve().parents[3]
SCHEMAS = REPOSITORY / "contracts" / "schemas"
README = REPOSITORY / "spec" / "contracts" / "README.md"
ADDRESS = "https://ceyx.invalid/contracts/"
TABLE_HEADER = "| Type | JSON Schema | Also checked by the reader |"
FORM_NAME = re.compile(r"\|\s*`([a-z0-9_]+)`\s*\|")
SAFE_LIMIT = 9007199254740991


def read_json(path):
    """Reads one JSON file."""
    return json.loads(path.read_text(encoding="utf-8"))


def rows_of_the_table(readme_text):
    """Returns the rows of the table of CON-1.23, without its header and separator line."""
    lines = readme_text.splitlines()
    if TABLE_HEADER not in lines:
        raise AssertionError(
            f"the header of the table of CON-1.23 is not found: {TABLE_HEADER}"
        )
    rows = []
    for line in lines[lines.index(TABLE_HEADER) + 2 :]:
        if not line.startswith("|"):
            break
        rows.append(line)
    if not rows:
        raise AssertionError("the table of CON-1.23 has no row")
    return rows


def forms_of_the_table(readme_text):
    """Returns the pattern of each form of the table of CON-1.23, by the form's name.

    A form is a row whose first cell is one backticked name and whose other cells hold
    `pattern` followed by a backticked pattern. The rest of the row is read whole, never split
    on `|`, because a pattern may hold a raw `|`.
    """
    forms = {}
    for row in rows_of_the_table(readme_text):
        name = FORM_NAME.match(row)
        if not name:
            continue
        found = re.search(r"pattern `([^`]+)`", row[name.end() :])
        if found:
            forms[name.group(1)] = found.group(1)
    return forms


def assert_one_definition_per_form(case, forms, common):
    """Asserts that the `$defs` of `common` are exactly the forms plus `safe_integer`."""
    case.assertEqual(set(common["$defs"]), set(forms) | {"safe_integer"})


def assert_patterns_copied(case, forms, common):
    """Asserts that each form is defined as a string with the pattern of the table."""
    for name, pattern in forms.items():
        with case.subTest(name=name):
            case.assertEqual(
                common["$defs"].get(name), {"type": "string", "pattern": pattern}
            )


class CommonFormsTest(unittest.TestCase):
    """CON-1.23: `common.schema.json` defines each common form once, as its table says."""

    def setUp(self):
        self.common = read_json(SCHEMAS / "common.schema.json")
        self.forms = forms_of_the_table(README.read_text(encoding="utf-8"))

    def test_con_1_23_common_schema_has_no_top_level_type(self):
        self.assertEqual(
            self.common["$schema"], "https://json-schema.org/draft/2020-12/schema"
        )
        self.assertNotIn("type", self.common)

    def test_con_1_23_exactly_one_definition_per_type(self):
        assert_one_definition_per_form(self, self.forms, self.common)

    def test_con_1_23_patterns_copied_from_the_table(self):
        assert_patterns_copied(self, self.forms, self.common)

    def test_con_1_23_safe_integer_range(self):
        self.assertEqual(
            self.common["$defs"]["safe_integer"],
            {"type": "integer", "minimum": -SAFE_LIMIT, "maximum": SAFE_LIMIT},
        )


HEADER = TABLE_HEADER
SEPARATOR = "|---|---|---|"
TEXT_ROW = "| `text(n)` | string, `maxLength` n | NFC (CON-1.12) |"
DECIMAL_ROW = "| `decimal` | string, pattern `^-?(0|[1-9][0-9]*)(\\.[0-9]+)?$` | At most 38 digits |"
EXAMPLE_ROW = "| `example_form` | string, pattern `^[a-z]$` | — |"


class TableReadingTest(unittest.TestCase):
    """CON-1.23: the forms are read from the table of the README, its authority."""

    def test_con_1_23_real_table_gives_the_seven_forms(self):
        forms = forms_of_the_table(README.read_text(encoding="utf-8"))
        self.assertEqual(
            set(forms),
            {"id", "identity", "uuid", "decimal", "date", "instant", "language"},
        )

    def test_con_1_23_form_missing_from_common_schema_is_named(self):
        readme = README.read_text(encoding="utf-8")
        text = readme.replace(
            HEADER + "\n" + SEPARATOR, HEADER + "\n" + SEPARATOR + "\n" + EXAMPLE_ROW
        )
        forms = forms_of_the_table(text)
        self.assertEqual(forms["example_form"], "^[a-z]$")
        common = read_json(SCHEMAS / "common.schema.json")
        with self.assertRaises(AssertionError) as raised:
            assert_one_definition_per_form(self, forms, common)
        self.assertIn("example_form", str(raised.exception))

    def test_con_1_23_text_gives_no_form_and_decimal_keeps_its_bars(self):
        text = f"{HEADER}\n{SEPARATOR}\n{TEXT_ROW}\n{DECIMAL_ROW}"
        self.assertEqual(
            forms_of_the_table(text), {"decimal": "^-?(0|[1-9][0-9]*)(\\.[0-9]+)?$"}
        )

    def test_con_1_23_missing_header_fails_saying_so(self):
        with self.assertRaisesRegex(AssertionError, "header"):
            forms_of_the_table(f"{SEPARATOR}\n{DECIMAL_ROW}")

    def test_con_1_23_table_without_rows_fails_saying_so(self):
        with self.assertRaisesRegex(AssertionError, "no row"):
            forms_of_the_table(f"{HEADER}\n{SEPARATOR}\n\n{DECIMAL_ROW}")


class PublishedPlaceTest(unittest.TestCase):
    """CON-1.20: each schema has its fixed address, under the project's licence."""

    def test_con_1_20_every_schema_has_its_fixed_address(self):
        for path in sorted(SCHEMAS.glob("*.schema.json")):
            with self.subTest(schema=path.name):
                self.assertEqual(read_json(path)["$id"], ADDRESS + path.name)

    def test_con_1_20_the_licence_is_apache_2_0(self):
        licence = (REPOSITORY / "LICENSE").read_text(encoding="utf-8")
        self.assertIn("Apache License", licence)
        self.assertIn("Version 2.0", licence)


if __name__ == "__main__":
    unittest.main()
