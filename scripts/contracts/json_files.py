"""Strict reading of the JSON files of `contracts/` for the check `contracts`."""

import json
from pathlib import Path


class JsonFileError(Exception):
    """A file that is not strict JSON: unreadable, malformed, a repeated name or a non-finite number."""


def _refuse_constant(name):
    raise ValueError(f"{name} is not JSON")


def _refuse_repeated_names(pairs):
    names = [name for name, _ in pairs]
    repeated = sorted({name for name in names if names.count(name) > 1})
    if repeated:
        raise ValueError(f"property name repeated: {repeated[0]}")
    return dict(pairs)


def parse_json(text: str):
    """Returns the value of a JSON text, or raises `JsonFileError` saying why it is not JSON."""
    try:
        return json.loads(
            text,
            parse_constant=_refuse_constant,
            object_pairs_hook=_refuse_repeated_names,
        )
    except ValueError as error:
        raise JsonFileError(str(error)) from error


def read_json(path: Path):
    """Returns the value of a JSON file, or raises `JsonFileError` saying why it is not JSON."""
    try:
        text = path.read_text(encoding="utf-8")
    except (OSError, UnicodeDecodeError) as error:
        raise JsonFileError(str(error)) from error
    return parse_json(text)


def json_files(folder: Path):
    """Returns the `.json` files directly inside `folder`, sorted by name."""
    if not folder.is_dir():
        return []
    return sorted(path for path in folder.iterdir() if path.is_file() and path.suffix == ".json")
