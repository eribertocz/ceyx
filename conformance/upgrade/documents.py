"""The documents two versions of Ceyx store on one store (STO-11.7): while both serve, each
document is written in the oldest version of its contract that both read, so the schemas of the
last release accept every document of the contracts it has."""
import json
import sys
from pathlib import Path

from jsonschema import Draft202012Validator

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "scripts" / "contracts"))

from schemas import load_schemas  # The scripts of the repository are not a package.

CONTRACT = "contract"
MOST_MESSAGE_CHARACTERS = 200


def numbers(version):
    """`version` as numbers, to compare it."""
    return tuple(int(part) for part in version.split("."))


def contracts_in(value):
    """Every document of a contract in `value`, at any depth."""
    if isinstance(value, dict):
        if isinstance(value.get(CONTRACT), str) and "contract_version" in value:
            yield value
        for member in value.values():
            yield from contracts_in(member)
    elif isinstance(value, list):
        for member in value:
            yield from contracts_in(member)


def stored_documents(objects):
    """The documents of `objects`, by the name of the object. The sealed ones and the files of
    the browser application are not documents."""
    documents = {}
    for name, data in objects.items():
        try:
            document = json.loads(data)
        except ValueError:
            continue
        if isinstance(document, dict):
            documents[name] = document
    return documents


def validators(root):
    """A validator for each contract whose schema is in `contracts/schemas/` under `root`."""
    loaded = load_schemas(root)
    if loaded.problems:
        raise RuntimeError(f"the schemas of {root} cannot be used: {loaded.problems}")
    return {name: Draft202012Validator(schema, registry=loaded.registry)
            for name, schema in loaded.by_contract.items()}


def refused(objects, accepted_by):
    """The triples (object, contract, why) of each document of `objects` that the validator of its
    contract in `accepted_by` refuses. A contract without a validator is one the last release
    does not have, and does not read."""
    found = []
    for name, held in sorted(stored_documents(objects).items()):
        for document in contracts_in(held):
            validator = accepted_by.get(document[CONTRACT])
            error = next(validator.iter_errors(document), None) if validator else None
            if error is not None:
                found.append((name, document[CONTRACT], error.message[:MOST_MESSAGE_CHARACTERS]))
    return found
