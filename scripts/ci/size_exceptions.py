"""Reading `size-exceptions.toml`, the exceptions to the size limits the maintainer approved.

One table `[[exception]]` per exception, with `path`, `item` (`"file"` or a function name),
`lines` and `reason`, all required (ENG-3.5).
"""
import pathlib
import tomllib

RULE = "ENG-3.5"
FILE_NAME = "size-exceptions.toml"
FIELDS = {"path": str, "item": str, "lines": int, "reason": str}


def read_exceptions(root):
    """Return (exceptions, problems): the well-formed entries and one line per malformed one."""
    path = pathlib.Path(root) / FILE_NAME
    try:
        document = tomllib.loads(path.read_text(encoding="utf-8"))
    except (OSError, tomllib.TOMLDecodeError) as error:
        return [], [f"{RULE}: {FILE_NAME} cannot be read: {error}"]
    extra = sorted(set(document) - {"exception"})
    problems = [f"{RULE}: {FILE_NAME}: unexpected key {key}" for key in extra]
    entries = document.get("exception", [])
    if not isinstance(entries, list):
        return [], problems + [f"{RULE}: {FILE_NAME}: exception is not a list of tables"]
    exceptions = []
    for number, entry in enumerate(entries, start=1):
        entry_problems = entry_problems_of(root, number, entry)
        if entry_problems:
            problems += entry_problems
        else:
            exceptions.append(entry)
    return exceptions, problems


def entry_problems_of(root, number, entry):
    """Return the problems of one entry: a missing, extra or mistyped field, or a missing path."""
    prefix = f"{RULE}: {FILE_NAME}: exception {number}"
    if not isinstance(entry, dict):
        return [f"{prefix} is not a table"]
    problems = [f"{prefix} has the unexpected field {key}" for key in sorted(set(entry) - set(FIELDS))]
    for field, kind in FIELDS.items():
        value = entry.get(field)
        if not is_valid(value, kind):
            problems.append(f"{prefix} lacks a valid {field} ({kind.__name__})")
    if not problems and not (pathlib.Path(root) / entry["path"]).is_file():
        problems.append(f"{prefix} names {entry['path']}, which does not exist")
    return problems


def is_valid(value, kind):
    """Tell whether `value` is a non-blank text or a positive integer, as `kind` asks."""
    if kind is str:
        return isinstance(value, str) and bool(value.strip())
    return isinstance(value, int) and not isinstance(value, bool) and value > 0
