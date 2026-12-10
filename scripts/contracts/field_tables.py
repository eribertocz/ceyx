"""The field tables of the specification compared with the schemas (CON-1.11), and the registry of codes."""

import re
from pathlib import Path

KNOWN_TABLES = {
    "ceyx.error": ("spec/contracts/service.md", "CON-13.9"),
}
"""For each contract whose field table the check knows: the specification file and the rule
whose paragraph the table follows."""

REGISTRY = "spec/reference/error-codes.md"
REQUIRED_CELL = "Yes"
_CODE_ROW = re.compile(r"^\| `([A-Z][A-Z0-9_]*)` \|")
_FIELD_NAME = re.compile(r"`([^`]+)`")


class TableError(Exception):
    """The field table of a contract cannot be found or read."""


def registry_codes(root: Path):
    """Returns the codes of `spec/reference/error-codes.md`."""
    text = (root / REGISTRY).read_text(encoding="utf-8")
    return {match.group(1) for line in text.splitlines() if (match := _CODE_ROW.match(line))}


def _cells(line):
    return [cell.strip() for cell in line.strip().strip("|").split("|")]


def _table_lines(text, rule):
    lines = text.splitlines()
    marker = f"**{rule}.**"
    starts = [index for index, line in enumerate(lines) if marker in line]
    if not starts:
        raise TableError(f"the rule {rule} is not found")
    table = []
    for line in lines[starts[0] + 1 :]:
        if line.startswith("|"):
            table.append(line)
        elif table:
            break
    if len(table) < 2:
        raise TableError(f"no field table follows the rule {rule}")
    return table


def read_field_table(root: Path, contract: str):
    """Returns {field name: Required cell} of the field table of `contract`."""
    relative, rule = KNOWN_TABLES[contract]
    table = _table_lines((root / relative).read_text(encoding="utf-8"), rule)
    header = _cells(table[0])
    if header[:3] != ["Field", "Type", "Required"]:
        raise TableError(f"the table of {rule} does not start with Field, Type, Required")
    fields = {}
    for line in table[2:]:
        cells = _cells(line)
        for name in _FIELD_NAME.findall(cells[0]):
            fields[name] = cells[2]
    return fields


def table_problems(root: Path, schemas: dict):
    """CON-1.11: the fields and the required fields of each known table equal the schema's."""
    problems = []
    for contract in sorted(set(KNOWN_TABLES) & set(schemas)):
        relative, rule = KNOWN_TABLES[contract]
        where = f"CON-1.11: {contract}: the table of {rule} in {relative}"
        try:
            fields = read_field_table(root, contract)
        except (OSError, TableError) as error:
            problems.append(f"{where}: {error}")
            continue
        schema = schemas[contract]
        properties = set(schema.get("properties", {}))
        required = set(schema.get("required", []))
        for name in sorted(set(fields) - properties):
            problems.append(f"{where}: the field {name} is not a property of the schema")
        for name in sorted(properties - set(fields)):
            problems.append(f"{where}: the property {name} of the schema is not in the table")
        for name in sorted(fields):
            if fields[name] == REQUIRED_CELL and name not in required:
                problems.append(f"{where}: the field {name} is required in the table, not in the schema")
        for name in sorted(required & set(fields)):
            if fields[name] != REQUIRED_CELL:
                problems.append(f"{where}: the field {name} is required in the schema, not in the table")
    return problems
