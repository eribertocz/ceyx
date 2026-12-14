#!/usr/bin/env python3
"""The skips part of the check `lint` (TST-1.3): no test is skipped, disabled or retried.

Fails, outside comments and string literals, on:

- `#[ignore` or a `#[cfg_attr(…, ignore)]` in a `.rs` file;
- `.skip`, `.skipIf`, `.runIf`, `.only`, `.todo`, `.fixme`, `xit`, `xtest` or `xdescribe`, and
  `retries` set to anything but `0`, in a `.ts`, `.js`, `.mjs`, `.cjs` or `.svelte` file;
- `.skip`, `skipIf`, `skipUnless`, `skipTest`, `SkipTest` or `expectedFailure` in a `.py` file;
- `--retries` with a value other than `0` in a script of a `package.json`.

Every file of the repository is read; build and dependency folders (`target`, `node_modules`)
are skipped.

Usage: python3 scripts/ci/check_skips.py
"""
import io
import json
import re
import sys
import tokenize

from check_doors import without_comments
from repository_files import files_under, read_text, report, repository_root
from rust_source import blank, code_only

RULE = "TST-1.3"
NAME_END = r"(?![A-Za-z0-9_$])"
NAME_START = r"(?<![A-Za-z0-9_$.])"
PYTHON_NAME_START = r"(?<![A-Za-z0-9_])"
RUST_PATTERNS = [
    ("#[ignore", re.compile(r"#\s*\[\s*ignore" + NAME_END)),
    ("cfg_attr ignore",
     re.compile(r"#\s*\[\s*cfg_attr\s*\([^\]]*[,(]\s*ignore\s*(?:[,)=])")),
]
SCRIPT_PATTERNS = [
    (".skip", re.compile(r"\.\s*skip" + NAME_END)),
    (".only", re.compile(r"\.\s*only" + NAME_END)),
    (".skipIf", re.compile(r"\.\s*skipIf" + NAME_END)),
    (".runIf", re.compile(r"\.\s*runIf" + NAME_END)),
    (".todo", re.compile(r"\.\s*todo" + NAME_END)),
    (".fixme", re.compile(r"\.\s*fixme" + NAME_END)),
    ("xit", re.compile(NAME_START + "xit" + NAME_END)),
    ("xtest", re.compile(NAME_START + "xtest" + NAME_END)),
    ("xdescribe", re.compile(NAME_START + "xdescribe" + NAME_END)),
    ("retries", re.compile(r"(?<![A-Za-z0-9_$-])retries\s*(?:[:(]|=(?!=))(?!\s*0(?![0-9.]))")),
]
PYTHON_PATTERNS = [(".skip", re.compile(r"\.\s*skip" + NAME_END))] + [
    (name, re.compile(PYTHON_NAME_START + name + NAME_END))
    for name in ("skipIf", "skipUnless", "skipTest", "SkipTest", "expectedFailure")
]
PACKAGE_PATTERNS = [("--retries", re.compile(r"--retries(?:[= ](?!\s*0(?![0-9.]))|$)"))]
SCRIPT_SUFFIXES = [".ts", ".js", ".mjs", ".cjs", ".svelte"]


def find_problems(root):
    """Return one line per skipped, disabled or retried test found in the repository at `root`."""
    problems = []
    for relative in files_under(root, "", [".rs"]):
        problems += line_problems(relative, code_only(read_text(root, relative)), RUST_PATTERNS)
    for relative in files_under(root, "", SCRIPT_SUFFIXES):
        code = without_strings(without_comments(read_text(root, relative)))
        problems += line_problems(relative, code, SCRIPT_PATTERNS)
    for relative in files_under(root, "", [".py"]):
        code = python_code_only(read_text(root, relative))
        problems += line_problems(relative, code, PYTHON_PATTERNS)
    for relative in files_under(root, "", ["package.json"]):
        problems += package_problems(relative, read_text(root, relative))
    return problems


def line_problems(relative, code, patterns):
    """Return one problem per pattern found on each line of `code`."""
    problems = []
    for line_number, line in enumerate(code.split("\n"), start=1):
        for token, pattern in patterns:
            if pattern.search(line):
                problems.append(f"{RULE}: {relative}:{line_number}: {token}")
    return problems


def without_strings(code):
    """Return TypeScript or JavaScript `code`, comments already blanked, with strings blanked."""
    return re.sub(r"\"(?:\\.|[^\"\\\n])*\"|'(?:\\.|[^'\\\n])*'|`(?:\\.|[^`\\])*`",
                  lambda match: blank(match.group(0)), code)


def python_code_only(source):
    """Return Python `source` with its comments and string literals blanked, lines kept."""
    lines = source.split("\n")
    try:
        tokens = list(tokenize.generate_tokens(io.StringIO(source).readline))
    except (tokenize.TokenError, SyntaxError):
        return source
    for token in reversed(tokens):
        if token.type in (tokenize.STRING, tokenize.COMMENT) or token.type == getattr(
                tokenize, "FSTRING_MIDDLE", None):
            lines = blank_span(lines, token.start, token.end)
    return "\n".join(lines)


def blank_span(lines, start, end):
    """Return `lines` with the text from `start` to `end` (line, column; lines from 1) blanked."""
    (first, first_column), (last, last_column) = start, end
    for index in range(first - 1, last):
        line = lines[index]
        begin = first_column if index == first - 1 else 0
        finish = last_column if index == last - 1 else len(line)
        lines[index] = line[:begin] + " " * (finish - begin) + line[finish:]
    return lines


def package_problems(relative, text):
    """Return one problem per script of the `package.json` at `relative` that retries a test."""
    scripts = json.loads(text).get("scripts", {})
    return [
        f"{RULE}: {relative}: script {name}: {token}"
        for name, command in sorted(scripts.items())
        for token, pattern in PACKAGE_PATTERNS
        if pattern.search(command)
    ]


if __name__ == "__main__":
    sys.exit(report(find_problems(repository_root())))
