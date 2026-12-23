#!/usr/bin/env python3
"""The examples part of the check `lint` (ENG-5.8): every public function of the
modules ENG-5.8 names, Contracts and the doors of Text, Crypto, Configuration, Roles, Limits,
Images and Archive, has an example in its documentation.

A public function is an item `pub fn` (also `const`, `async`, `unsafe` or `extern`) of a `.rs`
file under `crates/<module>/src/`, test code excluded: the files under a `tests` folder and the
files `tests.rs`. Its documentation is the block of `///` lines right above it, attributes
between them allowed; an example is a fenced code block in it, a line that starts with three
backticks. An example marked `ignore`, `no_run`, `compile_fail` or `text` asserts no result, so it
is none. `test` runs the examples (`cargo test --doc`). The lint `missing_doc_code_examples`
would do the same, but it exists only on the nightly toolchain.

Usage: python3 scripts/ci/check_examples.py
"""
import re
import sys

from repository_files import files_under, read_text, report, repository_root
from rust_source import code_only

RULE = "ENG-5.8"
MODULES = ("contracts", "text", "crypto", "configuration", "roles", "limits", "images", "archive")
PUBLIC_FUNCTION = re.compile(
    r"^\s*pub\s+(?:(?:const|async|unsafe|extern(?:\s+\"[^\"]*\")?)\s+)*fn\s+([A-Za-z_]\w*)")
FENCE = re.compile(r"^\s*///\s*```(.*)$")
NOT_RUN = re.compile(r"\b(?:ignore\w*|no_run|compile_fail|text)\b")


def find_problems(root):
    """Return one line per public function of the modules of ENG-5.8 in the repository at `root`
    without an example in its documentation."""
    problems = []
    for relative in source_files(root):
        source = read_text(root, relative)
        lines = source.split("\n")
        for index, line in enumerate(code_only(source).split("\n")):
            match = PUBLIC_FUNCTION.match(line)
            if match and not has_example(lines, index):
                problems.append(f"{RULE}: {relative}:{index + 1}: {match.group(1)} has no "
                                "example in its documentation")
    return problems


def source_files(root):
    """Yield the source files of the modules of ENG-5.8, test code excluded."""
    for module in MODULES:
        for relative in files_under(root, f"crates/{module}/src", [".rs"]):
            if not is_test_file(relative):
                yield relative


def is_test_file(relative):
    """Tell whether the file at `relative` is test code: under a `tests` folder, or `tests.rs`."""
    parts = relative.split("/")
    return "tests" in parts[:-1] or parts[-1] == "tests.rs"


def has_example(lines, function_index):
    """Tell whether the documentation right above the line `function_index` holds an example
    that runs."""
    index = function_index - 1
    while index >= 0 and lines[index].strip().startswith("#["):
        index -= 1
    fences = []
    while index >= 0 and lines[index].strip().startswith("///"):
        fences += [found.group(1) for found in [FENCE.match(lines[index])] if found]
        index -= 1
    # The fences are read upwards: each pair is the closing one and then the opening one.
    return any(not NOT_RUN.search(opening) for opening in fences[1::2])


if __name__ == "__main__":
    sys.exit(report(find_problems(repository_root())))
