"""The examples (CON-1.1) and the test kit (CON-1.16) checked against their schemas."""

from pathlib import Path

from jsonschema import Draft202012Validator

from json_files import JsonFileError, json_files, read_json

EXPECTED = "expected.json"


def _folders(parent: Path):
    if not parent.is_dir():
        return []
    return sorted(path for path in parent.iterdir() if path.is_dir())


def _first_error(validator, document):
    """Returns the message and JSON Pointer of the first error, or None when the document is valid."""
    errors = sorted(validator.iter_errors(document), key=lambda error: list(error.absolute_path))
    if not errors:
        return None
    pointer = "".join(f"/{token}" for token in errors[0].absolute_path)
    return f"{errors[0].message} at {pointer or '/'}"


def example_problems(root: Path, schemas: dict, registry):
    """CON-1.1: every example meets its schema, and every contract with a schema has an example."""
    problems = []
    examples = root / "contracts" / "examples"
    with_examples = set()
    for folder in _folders(examples):
        contract = folder.name
        schema = schemas.get(contract)
        if schema is None:
            problems.append(f"CON-1.1: contracts/examples/{contract}: no usable schema for this contract")
            continue
        validator = Draft202012Validator(schema, registry=registry)
        for path in json_files(folder):
            with_examples.add(contract)
            name = f"contracts/examples/{contract}/{path.name}"
            try:
                error = _first_error(validator, read_json(path))
            except JsonFileError as reason:
                problems.append(f"CON-1.1: {name}: not valid JSON ({reason})")
                continue
            if error is not None:
                problems.append(f"CON-1.1: {name}: does not meet its schema: {error}")
    for contract in sorted(set(schemas) - with_examples):
        problems.append(f"CON-1.1: {contract}: the contract has a schema and no example")
    return problems


def _expected_entries(folder: Path, problems):
    name = f"contracts/test-kit/{folder.name}/{EXPECTED}"
    try:
        expected = read_json(folder / EXPECTED)
    except JsonFileError as reason:
        problems.append(f"CON-1.16: {name}: missing or not valid JSON ({reason})")
        return {}
    if not isinstance(expected, dict):
        problems.append(f"CON-1.16: {name}: not an object")
        return {}
    return expected


def _entry_problems(name, entry, codes):
    if not isinstance(entry, dict) or set(entry) != {"code", "pointer"}:
        return [f"CON-1.16: {name}: the entry is not an object with exactly code and pointer"]
    code, pointer = entry["code"], entry["pointer"]
    problems = []
    if code not in codes:
        problems.append(f"CON-1.16: {name}: the code {code!r} is not in spec/reference/error-codes.md")
    if not isinstance(pointer, str) or not (pointer == "" or pointer.startswith("/")):
        problems.append(f"CON-1.16: {name}: the pointer {pointer!r} is not a JSON Pointer")
    return problems


def _kit_problems(folder: Path, schema, registry, codes):
    problems = []
    expected = _expected_entries(folder, problems)
    validator = Draft202012Validator(schema, registry=registry)
    files = [path for path in json_files(folder) if path.name != EXPECTED]
    for path in files:
        name = f"contracts/test-kit/{folder.name}/{path.name}"
        if path.name not in expected:
            problems.append(f"CON-1.16: {name}: no entry in {EXPECTED}")
        try:
            document = read_json(path)
        except JsonFileError:
            continue
        if _first_error(validator, document) is None:
            problems.append(f"CON-1.16: {name}: meets its schema, but an invalid file must not")
    names = {path.name for path in files}
    for file_name in sorted(expected):
        name = f"contracts/test-kit/{folder.name}/{EXPECTED}: {file_name}"
        if file_name not in names:
            problems.append(f"CON-1.16: {name}: the entry has no file")
        problems.extend(_entry_problems(name, expected[file_name], codes))
    return problems


def test_kit_problems(root: Path, schemas: dict, registry, codes: set):
    """CON-1.16: each invalid file fails its schema and has an entry naming a registry code."""
    problems = []
    for folder in _folders(root / "contracts" / "test-kit"):
        schema = schemas.get(folder.name)
        if schema is None:
            problems.append(f"CON-1.16: contracts/test-kit/{folder.name}: no usable schema for this contract")
            continue
        problems.extend(_kit_problems(folder, schema, registry, codes))
    return problems
