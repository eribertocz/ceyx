#!/usr/bin/env python3
"""The check that a SHA-256 written by hand says where it comes from (ENG-7.5), a part of
`ci-scripts`.

It reads the workflows, the scripts and the `justfile`, where any SHA-256 is that of a program CI or
the release downloads, and in `conformance/` the images named by digest: what else has its form there
is an invented key. A lock file and the tests of the scripts are left out.

The first time a file writes a value, the comment above it, or above what it is a part of, says:

    Origin (ENG-7.5): signed list of <what> <version>; <year-month-day>; `<command>`
    Origin (ENG-7.5): no signed list; <where it was obtained>; <year-month-day>; `<command>`

Usage: python3 scripts/ci/check_origins.py [root]
"""
import pathlib
import re
import sys

from repository_files import files_under, read_text, report, repository_root

FOLDERS = (".github/workflows", "scripts")
IMAGES_FOLDER = "conformance"
SUFFIXES = (".yml", ".yaml", ".toml", ".py", ".mjs", ".sh", "Containerfile")
FILES = ("justfile",)
TESTS = "/tests/"
SHA_256 = re.compile(r"(?<![0-9a-f])[0-9a-f]{64}(?![0-9a-f])")
DIGEST = re.compile(r"(?<=@sha256:)[0-9a-f]{64}(?![0-9a-f])")
ORIGIN = re.compile(r"Origin \(ENG-7\.5\): (signed list of [^;]+ [^; ]+|no signed list; [^;]+);"
                    r" \d{4}-\d{2}-\d{2}; `[^`]+`")
# A line that is a part of the one above it: the rest of a name, or what a key or a bracket opens.
CONTINUES = re.compile(r"""^\s*["']?@sha256:""")
OPENS = re.compile(r"[:(]\s*$")
# A closed list: these were not under the "Files" of the issue that brought the check (#861). The
# issue "Sign-in that explains itself" of 0.5.0 writes their comments and takes the list out.
STILL_WITHOUT = ("conformance/identity/providers.py", "conformance/upgrade/store.py")


def comment_above(lines, index):
    """Return the text of the comment right above the line `index`."""
    found = []
    while index > 0 and lines[index - 1].lstrip().startswith("#"):
        index -= 1
        found.insert(0, lines[index].strip().lstrip("#").strip())
    return " ".join(found)


def says_origin(lines, index):
    """Tell whether the value at the line `index` has the comment of its origin beside it."""
    if ORIGIN.search(comment_above(lines, index)):
        return True
    if index == 0:
        return False
    above = lines[index - 1]
    return bool(CONTINUES.match(lines[index]) or OPENS.search(above)) and says_origin(lines,
                                                                                      index - 1)


def problems_of(path, text):
    """Return one line for each SHA-256 of a file whose origin is not said."""
    value = DIGEST if path.startswith(f"{IMAGES_FOLDER}/") else SHA_256
    lines = text.split("\n")
    seen, problems = set(), []
    for index, line in enumerate(lines):
        for found in value.findall(line):
            if found not in seen and not says_origin(lines, index):
                problems.append(f"ENG-7.5: {path}:{index + 1}: {found} has no comment of its origin")
            seen.add(found)
    return problems


def find_problems(root):
    """Return the problems of every file the check reads."""
    paths = [path for folder in (*FOLDERS, IMAGES_FOLDER)
             for path in files_under(root, folder, SUFFIXES)
             if TESTS not in path and path not in STILL_WITHOUT]
    paths += [path for path in FILES if (root / path).is_file()]
    return [problem for path in paths for problem in problems_of(path, read_text(root, path))]


def main():
    """Print the problems of the repository; return 1 when there is one."""
    root = pathlib.Path(sys.argv[1]) if len(sys.argv) > 1 else repository_root()
    return report(find_problems(root))


if __name__ == "__main__":
    sys.exit(main())
