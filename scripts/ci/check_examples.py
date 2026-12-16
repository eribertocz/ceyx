#!/usr/bin/env python3
"""The examples part of the check `lint` (ENG-5.8): every public function of the Contracts
module has an example in its documentation.

A public function is an item `pub fn` (also `const`, `async`, `unsafe` or `extern`) of a `.rs`
file under `crates/contracts/src/`, test code excluded: the files under a `tests` folder and the
files `tests.rs`. Its documentation is the block of `///` lines right above it, attributes
between them allowed; an example is a fenced code block in it, a line that starts with three
backticks. `test` runs the examples (`cargo test --doc`). The lint `missing_doc_code_examples`
would do the same, but it exists only on the nightly toolchain.

Usage: python3 scripts/ci/check_examples.py
"""
import re
import sys

from repository_files import files_under, read_text, report, repository_root
from rust_source import code_only

RULE = "ENG-5.8"
FOLDER = "crates/contracts/src"
PUBLIC_FUNCTION = re.compile(
    r"^\s*pub\s+(?:(?:const|async|unsafe|extern(?:\s+\"[^\"]*\")?)\s+)*fn\s+([A-Za-z_]\w*)")
FENCE = re.compile(r"^\s*///\s*```")


def find_problems(root):
    """Return one line per public function of Contracts in the repository at `root` without an
    example in its documentation."""
    problems = []
    for relative in files_under(root, FOLDER, [".rs"]):
        if is_test_file(relative):
            continue
        source = read_text(root, relative)
        lines = source.split("\n")
        for index, line in enumerate(code_only(source).split("\n")):
            match = PUBLIC_FUNCTION.match(line)
            if match and not has_example(lines, index):
                problems.append(f"{RULE}: {relative}:{index + 1}: {match.group(1)} has no "
                                "example in its documentation")
    return problems


def is_test_file(relative):
    """Tell whether the file at `relative` is test code: under a `tests` folder, or `tests.rs`."""
    parts = relative.split("/")
    return "tests" in parts[:-1] or parts[-1] == "tests.rs"


def has_example(lines, function_index):
    """Tell whether the documentation right above the line `function_index` holds an example."""
    index = function_index - 1
    while index >= 0 and lines[index].strip().startswith("#["):
        index -= 1
    while index >= 0 and lines[index].strip().startswith("///"):
        if FENCE.match(lines[index]):
            return True
        index -= 1
    return False


if __name__ == "__main__":
    sys.exit(report(find_problems(repository_root())))
