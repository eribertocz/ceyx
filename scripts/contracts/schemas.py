"""The schemas of `contracts/schemas/`: reading, the draft 2020-12 check, references and CON-1.9.

References resolve through a `referencing.Registry` built only from the files of
`contracts/schemas/`; the registry has no retrieval function, so nothing is fetched over the
network.
"""

from dataclasses import dataclass, field
from pathlib import Path
from urllib.parse import urldefrag, urljoin

from jsonschema import Draft202012Validator
from jsonschema.exceptions import SchemaError
from referencing import Registry, Resource
from referencing.exceptions import Unresolvable
from referencing.jsonschema import DRAFT202012

from json_files import JsonFileError, json_files, read_json

SCHEMA_SUFFIX = ".schema.json"
COMMON_FORMS = "common"
"""The stem of `common.schema.json`, the shared definitions of CON-1.23, which is no contract."""


@dataclass
class LoadedSchemas:
    """The usable schemas by contract name, the registry that resolves them, and the problems found."""

    by_contract: dict = field(default_factory=dict)
    registry: Registry = field(default_factory=Registry)
    problems: list = field(default_factory=list)


def _pointer_token(token):
    return str(token).replace("~", "~0").replace("/", "~1")


def _walk(value, pointer=""):
    """Yields every (JSON Pointer, object) pair inside `value`, the value itself first."""
    if isinstance(value, dict):
        yield pointer, value
        for name, item in value.items():
            yield from _walk(item, f"{pointer}/{_pointer_token(name)}")
    elif isinstance(value, list):
        for index, item in enumerate(value):
            yield from _walk(item, f"{pointer}/{index}")


def number_problems(name, schema):
    """CON-1.9: the type `number` anywhere, and property names that are not ASCII."""
    problems = []
    for pointer, node in _walk(schema):
        declared = node.get("type")
        types = declared if isinstance(declared, list) else [declared]
        if "number" in types:
            problems.append(f"CON-1.9: {name}: the type number at {pointer or '/'}")
        properties = node.get("properties")
        names = list(properties) if isinstance(properties, dict) else []
        required = node.get("required")
        names += [item for item in required if isinstance(item, str)] if isinstance(required, list) else []
        for property_name in sorted(set(names)):
            if not property_name.isascii():
                problems.append(
                    f"CON-1.9: {name}: the property name {property_name!r} is not ASCII, at {pointer or '/'}"
                )
    return problems


def _reference_problems(name, schema, registry):
    problems = []
    resolver = registry.resolver(base_uri=schema.get("$id", ""))
    for pointer, node in _walk(schema):
        reference = node.get("$ref")
        if not isinstance(reference, str):
            continue
        try:
            resolver.lookup(reference)
        except Unresolvable:
            problems.append(
                f"CON-1.11: {name}: the reference {reference!r} at {pointer} does not resolve"
            )
    return problems


def _referred_files(schema, file_by_id):
    """The schema files `schema` refers to with a `$ref` to another file, in document order."""
    base = schema.get("$id", "")
    own = file_by_id.get(base)
    referred = []
    for _, node in _walk(schema):
        reference = node.get("$ref")
        if not isinstance(reference, str):
            continue
        target = file_by_id.get(urldefrag(urljoin(base, reference)).url)
        if target is not None and target != own and target not in referred:
            referred.append(target)
    return referred


def _usable_files(resolving, referrals):
    """The files that resolve and refer, through any number of files, only to such files.

    It removes files until none is removed, so a cycle of files that resolve stays usable.
    """
    usable = set(resolving)
    removed = True
    while removed:
        removed = False
        for file_name in sorted(usable):
            if any(target not in usable for target in referrals[file_name]):
                usable.discard(file_name)
                removed = True
    return usable


def _unusable_reference_problems(resolving, referrals):
    """CON-1.11: one line per file that resolves but refers to a file that is not usable."""
    usable = _usable_files(resolving, referrals)
    problems = []
    for file_name in resolving:
        unusable = [target for target in referrals[file_name] if target not in usable]
        if file_name not in usable and unusable:
            problems.append(
                f"CON-1.11: contracts/schemas/{file_name}: it refers to {unusable[0]}, which is not usable"
            )
    return usable, problems


def _read_schema(path, problems):
    name = f"contracts/schemas/{path.name}"
    try:
        schema = read_json(path)
        Draft202012Validator.check_schema(schema)
    except JsonFileError as error:
        problems.append(f"CON-1.11: {name}: not valid JSON ({error})")
        return None
    except SchemaError as error:
        problems.append(f"CON-1.11: {name}: not a valid draft 2020-12 schema ({error.message})")
        return None
    if not isinstance(schema, dict):
        problems.append(f"CON-1.11: {name}: not a schema object")
        return None
    return schema


def load_schemas(root: Path) -> LoadedSchemas:
    """Reads every schema of `contracts/schemas/` and checks each one (criteria 4.1 and 4.2)."""
    loaded = LoadedSchemas()
    readable = {}
    for path in json_files(root / "contracts" / "schemas"):
        name = f"contracts/schemas/{path.name}"
        if not path.name.endswith(SCHEMA_SUFFIX):
            loaded.problems.append(f"CON-1.11: {name}: a schema file is named <contract>{SCHEMA_SUFFIX}")
            continue
        schema = _read_schema(path, loaded.problems)
        if schema is not None:
            readable[path.name] = schema
    resources = [
        (schema["$id"], Resource.from_contents(schema, default_specification=DRAFT202012))
        for schema in readable.values()
        if isinstance(schema.get("$id"), str)
    ]
    loaded.registry = Registry().with_resources(resources)
    file_by_id = {schema["$id"]: name for name, schema in readable.items() if isinstance(schema.get("$id"), str)}
    resolving = []
    for file_name, schema in readable.items():
        name = f"contracts/schemas/{file_name}"
        loaded.problems.extend(number_problems(name, schema))
        reference_problems = _reference_problems(name, schema, loaded.registry)
        loaded.problems.extend(reference_problems)
        if not reference_problems:
            resolving.append(file_name)
    referrals = {file_name: _referred_files(readable[file_name], file_by_id) for file_name in resolving}
    usable, problems = _unusable_reference_problems(resolving, referrals)
    loaded.problems.extend(problems)
    for file_name in resolving:
        contract = file_name.removesuffix(SCHEMA_SUFFIX)
        if contract != COMMON_FORMS and file_name in usable:
            loaded.by_contract[contract] = readable[file_name]
    return loaded
