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
DEFINITION_OF_TYPE = {
    "`id`": "id",
    "`identity`": "identity",
    "`uuid`": "uuid",
    "`decimal`": "decimal",
    "`date`": "date",
    "`instant`": "instant",
    "`language`": "language",
}
SAFE_LIMIT = 9007199254740991


def read_json(path):
    """Reads one JSON file."""
    return json.loads(path.read_text(encoding="utf-8"))


def patterns_of_the_table():
    """Returns the pattern of each type of the table of CON-1.23, by its definition name."""
    patterns = {}
    for line in README.read_text(encoding="utf-8").splitlines():
        cells = [cell.strip() for cell in line.strip().strip("|").split("|")]
        if cells[0] in DEFINITION_OF_TYPE:
            row = line.split("|", 2)[2]
            found = re.search(r"pattern `([^`]+)`", row)
            if found:
                patterns[DEFINITION_OF_TYPE[cells[0]]] = found.group(1)
    return patterns


class CommonFormsTest(unittest.TestCase):
    """CON-1.23: `common.schema.json` defines each common form once, as its table says."""

    def setUp(self):
        self.common = read_json(SCHEMAS / "common.schema.json")

    def test_con_1_23_common_schema_has_no_top_level_type(self):
        self.assertEqual(self.common["$schema"], "https://json-schema.org/draft/2020-12/schema")
        self.assertNotIn("type", self.common)

    def test_con_1_23_exactly_one_definition_per_type(self):
        expected = set(DEFINITION_OF_TYPE.values()) | {"safe_integer"}
        self.assertEqual(set(self.common["$defs"]), expected)

    def test_con_1_23_patterns_copied_from_the_table(self):
        patterns = patterns_of_the_table()
        self.assertEqual(set(patterns), set(DEFINITION_OF_TYPE.values()))
        for name, pattern in patterns.items():
            with self.subTest(name=name):
                self.assertEqual(
                    self.common["$defs"][name], {"type": "string", "pattern": pattern}
                )

    def test_con_1_23_safe_integer_range(self):
        self.assertEqual(
            self.common["$defs"]["safe_integer"],
            {"type": "integer", "minimum": -SAFE_LIMIT, "maximum": SAFE_LIMIT},
        )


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
