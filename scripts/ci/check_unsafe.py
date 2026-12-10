#!/usr/bin/env python3
"""The check `unsafe` (ENG-3.1): no unsafe code, in any crate.

Fails when the workspace does not forbid `unsafe_code`; when a crate under `crates/` does not
take the lints of the workspace; when a `.rs` file under `crates/` holds an attribute that sets
`unsafe_code` to anything but `forbid`; or when the word `unsafe` appears in code, outside a
string literal and a comment.

Usage: python3 scripts/ci/check_unsafe.py
"""
import re
import sys
import tomllib

from repository_files import files_under, read_text, report, repository_root
from rust_source import attributes, code_only

RULE = "ENG-3.1"
LINT_LEVEL = re.compile(r"\b([a-z_]+)\s*\(\s*[^()]*\bunsafe_code\b")
UNSAFE_WORD = re.compile(r"\bunsafe\b")


def find_problems(root):
    """Return one line per problem found in the repository at `root`."""
    problems = workspace_problems(root)
    problems += crate_problems(root)
    for relative in files_under(root, "crates", [".rs"]):
        problems += source_problems(relative, read_text(root, relative))
    return problems


def workspace_problems(root):
    """Check that the workspace manifest sets `unsafe_code = "forbid"`."""
    manifest = tomllib.loads(read_text(root, "Cargo.toml"))
    level = manifest.get("workspace", {}).get("lints", {}).get("rust", {}).get("unsafe_code")
    if isinstance(level, dict):
        level = level.get("level")
    if level == "forbid":
        return []
    return [f'{RULE}: Cargo.toml does not set unsafe_code = "forbid" under [workspace.lints.rust]']


def crate_problems(root):
    """Check that every crate under `crates/` takes the lints of the workspace."""
    problems = []
    for relative in files_under(root, "crates", ["Cargo.toml"]):
        if relative.rsplit("/", 1)[-1] != "Cargo.toml":
            continue
        lints = tomllib.loads(read_text(root, relative)).get("lints", {})
        if lints.get("workspace") is not True:
            problems.append(f"{RULE}: {relative} lacks [lints] with workspace = true")
    return problems


def source_problems(relative, source):
    """Check one `.rs` file: its attributes on `unsafe_code` and the word `unsafe`."""
    code = code_only(source)
    problems = []
    for line_number, _, text in attributes(code):
        for level in LINT_LEVEL.findall(text):
            if level != "forbid":
                problems.append(
                    f"{RULE}: {relative}:{line_number}: an attribute sets unsafe_code to {level},"
                    " not forbid"
                )
    for line_number, line in enumerate(code.split("\n"), start=1):
        if UNSAFE_WORD.search(line):
            problems.append(
                f"{RULE}: {relative}:{line_number}: the word unsafe outside a string and a comment"
            )
    return problems


if __name__ == "__main__":
    sys.exit(report(find_problems(repository_root())))
