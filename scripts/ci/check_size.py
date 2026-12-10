#!/usr/bin/env python3
"""The check `size` (ENG-3.5): a code file has at most 400 lines and a function at most 50.

Code files are the `.rs` files under `crates/` and the `.ts` and `.svelte` files under
`browser/src/`. Test code is not counted against the 400 lines: in a `.rs` file, everything from
the first line `#[cfg(test)]` to the end; every file under a `tests` or `benches` folder of a
crate; every `.test.ts` file. An entry of `size-exceptions.toml` with `item = "file"` allows a
file up to its `lines`. No file has more than 600 lines, tests included, with or without an
exception.

Functions are measured by `lint` (`too-many-lines-threshold` in `clippy.toml`). This check fails
when `clippy::too_many_lines` is allowed or expected anywhere but on a function that
`size-exceptions.toml` lists by `item` and `path`.

Usage: python3 scripts/ci/check_size.py
"""
import re
import sys

from repository_files import files_under, read_text, report, repository_root
from rust_source import attributes, code_only
from size_exceptions import read_exceptions

RULE = "ENG-3.5"
CODE_LIMIT = 400
FILE_LIMIT = 600
TEST_START = "#[cfg(test)]"
TOO_MANY_LINES = re.compile(r"\b(?:allow|expect)\s*\([^()]*\bclippy\s*::\s*too_many_lines\b")
FUNCTION = re.compile(
    r"\s*(?:pub(?:\s*\([^)]*\))?\s+)?(?:(?:const|async|unsafe|extern)\s+)*fn\s+([A-Za-z_]\w*)"
)


def find_problems(root):
    """Return one line per problem found in the repository at `root`."""
    exceptions, problems = read_exceptions(root)
    file_allowances = {entry["path"]: entry["lines"] for entry in exceptions if entry["item"] == "file"}
    listed_functions = {(entry["path"], entry["item"]) for entry in exceptions if entry["item"] != "file"}
    code_files = files_under(root, "crates", [".rs"]) + files_under(root, "browser/src", [".ts", ".svelte"])
    for relative in code_files:
        source = read_text(root, relative)
        problems += length_problems(relative, source, file_allowances.get(relative, CODE_LIMIT))
        if relative.endswith(".rs"):
            problems += allowance_problems(relative, source, listed_functions)
    return problems


def is_test_file(relative):
    """Tell whether the whole file is test code: under `tests` or `benches` of a crate, or `.test.ts`."""
    parts = relative.split("/")
    in_test_folder = parts[0] == "crates" and ("tests" in parts[2:-1] or "benches" in parts[2:-1])
    return in_test_folder or relative.endswith(".test.ts")


def code_line_count(relative, lines):
    """Count the lines of a file that are not test code."""
    if is_test_file(relative):
        return 0
    if relative.endswith(".rs"):
        for index, line in enumerate(lines):
            if line.strip() == TEST_START:
                return index
    return len(lines)


def length_problems(relative, source, code_limit):
    """Check the 600 lines of every file and the code lines against `code_limit`."""
    lines = source.splitlines()
    if len(lines) > FILE_LIMIT:
        return [f"{RULE}: {relative} has {len(lines)} lines, more than {FILE_LIMIT}"]
    code_lines = code_line_count(relative, lines)
    if code_lines > code_limit:
        return [f"{RULE}: {relative} has {code_lines} lines of code, more than {code_limit}"]
    return []


def allowance_problems(relative, source, listed_functions):
    """Check every `allow` or `expect` of `clippy::too_many_lines` in one `.rs` file."""
    code = code_only(source)
    spans = {offset: offset + len(text) for _, offset, text in attributes(code)}
    problems = []
    for line_number, offset, text in attributes(code):
        if not TOO_MANY_LINES.search(text):
            continue
        name = None if text.startswith("#!") else function_after(code, spans[offset], spans)
        if name is None:
            problems.append(
                f"{RULE}: {relative}:{line_number}: clippy::too_many_lines allowed on no function"
                " listed in size-exceptions.toml"
            )
        elif (relative, name) not in listed_functions:
            problems.append(
                f"{RULE}: {relative}:{line_number}: clippy::too_many_lines allowed on `{name}`,"
                " which size-exceptions.toml does not list"
            )
    return problems


def function_after(code, position, spans):
    """Return the name of the function the attribute ending at `position` applies to, or None."""
    while True:
        while position < len(code) and code[position].isspace():
            position += 1
        if position not in spans:
            break
        position = spans[position]
    match = FUNCTION.match(code, position)
    return match.group(1) if match else None


if __name__ == "__main__":
    sys.exit(report(find_problems(repository_root())))
