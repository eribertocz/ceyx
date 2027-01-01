#!/usr/bin/env python3
"""The comparison of `contracts/` with the last release, part of the check `contracts` (CON-1.15).

It fails, one line per problem naming the rule, when a schema of `contracts/schemas/` may reject
a document the schema of the last release accepted (`schema_compatibility.py`), or rejects an
example of a past release of the same major version, unless the major version of that contract
rose. The major version of a contract is the first number its `contract_version` pattern
accepts (`^1\\.[0-9]+\\.[0-9]+$` is major 1). `common.schema.json` has no version of its own, so
it never narrows. Otherwise it prints `compatibility: ok` and exits 0.

While the last release is before 1.0.0 nothing is compared, neither the schemas nor the examples:
it says so in one line and exits 0 (CON-1.15, RDM-8.14).

The last release is the tag `v<major>.<minor>.<patch>` of highest version; the past releases are
every such tag up to it. `--release <ref>` compares with that commit alone instead. Files of a
release are read with git; nothing is downloaded. No release to compare with is a failure.

    python3 scripts/contracts/compatibility.py [--root <repository>] [--release <ref>]
"""

import argparse
import re
import sys
from pathlib import Path

from jsonschema import Draft202012Validator

from documents import first_error
from json_files import JsonFileError, parse_json, read_json
from releases import ReleaseError, files_at, last_release, read_at, release_tags, release_version
from schema_compatibility import narrowings
from schemas import SCHEMA_SUFFIX, load_schemas

REPOSITORY = Path(__file__).resolve().parents[2]
RULE = "CON-1.15"
SCHEMAS = "contracts/schemas"
EXAMPLES = "contracts/examples"
FIRST_COMPARED = (1, 0, 0)
MAJOR_PATTERN = re.compile(r"^\^\(?((?:0|[1-9][0-9]*)(?:\|(?:0|[1-9][0-9]*))*)\)?\\\.")


def major_version(schema):
    """Returns the highest major version the `contract_version` pattern of `schema` accepts, or None."""
    try:
        pattern = schema["properties"]["contract_version"]["pattern"]
    except (KeyError, TypeError):
        return None
    match = MAJOR_PATTERN.match(pattern) if isinstance(pattern, str) else None
    return max(int(major) for major in match.group(1).split("|")) if match else None


def major_rose(old, new):
    """True when the major version of the contract is higher in `new` than in `old`."""
    before, after = major_version(old), major_version(new)
    return before is not None and after is not None and after > before


def schemas_at(root: Path, release: str):
    """Returns the schemas of `release` by file stem, read strictly."""
    schemas = {}
    for path in files_at(root, release, SCHEMAS):
        name = path.removeprefix(f"{SCHEMAS}/")
        if "/" not in name and name.endswith(SCHEMA_SUFFIX):
            schemas[name.removesuffix(SCHEMA_SUFFIX)] = parse_json(read_at(root, release, path))
    return schemas


def schema_problems(root: Path, release: str, old_schemas: dict):
    """Every narrowing of a schema of `release`, and every schema of `release` that is gone."""
    problems = []
    for stem, old in sorted(old_schemas.items()):
        path = root / SCHEMAS / f"{stem}{SCHEMA_SUFFIX}"
        if not path.is_file():
            problems.append(f"{RULE}: {stem}: the schema of {release} is removed")
            continue
        try:
            new = read_json(path)
        except JsonFileError as error:
            problems.append(f"{RULE}: {stem}: the schema cannot be read ({error})")
            continue
        if major_rose(old, new):
            continue
        for line in narrowings(old, new):
            problems.append(f"{RULE}: {stem}: {line}, since {release}, without a new major version")
    return problems


def _example_problem(root: Path, release: str, path: str, loaded, majors: dict):
    contract = path.split("/")[-2]
    schema = loaded.by_contract.get(contract)
    if schema is None:
        return f"{RULE}: {path} of {release}: no usable schema of {contract} reads it"
    before = majors.get(contract)
    after = major_version(schema)
    if before is not None and after is not None and after > before:
        return None
    try:
        document = parse_json(read_at(root, release, path))
    except JsonFileError as error:
        return f"{RULE}: {path} of {release}: not valid JSON ({error})"
    error = first_error(Draft202012Validator(schema, registry=loaded.registry), document)
    if error is None:
        return None
    return f"{RULE}: {path} of {release}: rejected without a new major version: {error}"


def example_problems(root: Path, release: str, old_schemas: dict, loaded):
    """Every example of `release` the current schema of the same major version rejects."""
    majors = {stem: major_version(schema) for stem, schema in old_schemas.items()}
    problems = []
    for path in files_at(root, release, EXAMPLES):
        parts = path.split("/")
        if len(parts) != 4 or not path.endswith(".json"):
            continue
        problem = _example_problem(root, release, path, loaded, majors)
        if problem is not None:
            problems.append(problem)
    return problems


def past_releases(root: Path, chosen):
    """The release compared with the schemas, and every release whose examples must still be read.

    The list is empty when the last release is before 1.0.0: nothing is compared (CON-1.15)."""
    if chosen is not None:
        return chosen, [chosen]
    tags = release_tags(root)
    release = last_release(tags)
    if release is None or release_version(release) < FIRST_COMPARED:
        return release, []
    return release, [tag for tag in tags if release_version(tag) <= release_version(release)]


def compare(root: Path, chosen=None):
    """Returns every problem of compatibility of `contracts/` under `root`, one line each, and
    the line that says how the comparison ended when there is none."""
    try:
        release, releases = past_releases(root, chosen)
        if release is None:
            return [f"{RULE}: no release tag v<major>.<minor>.<patch> to compare with"], ""
        if not releases:
            return [], f"nothing is compared before 1.0.0, the last release is {release} ({RULE})"
        loaded = load_schemas(root)
        problems = schema_problems(root, release, schemas_at(root, release))
        for past in releases:
            problems += example_problems(root, past, schemas_at(root, past), loaded)
    except ReleaseError as error:
        return [f"{RULE}: the release cannot be read ({error})"], ""
    except JsonFileError as error:
        return [f"{RULE}: a schema of the release is not valid JSON ({error})"], ""
    return problems, "ok"


def main(arguments):
    """Runs the comparison and returns the exit status."""
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--root", type=Path, default=REPOSITORY, help="the repository to compare")
    parser.add_argument("--release", help="the commit to compare with, instead of the last release tag")
    options = parser.parse_args(arguments)
    problems, ending = compare(options.root.resolve(), options.release)
    for problem in problems:
        print(problem)
    if problems:
        return 1
    print(f"compatibility: {ending}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
