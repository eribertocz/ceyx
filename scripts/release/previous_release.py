#!/usr/bin/env python3
"""The previous release and its executable (CIN-4.7, STO-11.11).

`tag` reads the tags of the published releases, one per line, from the standard input and
prints the tag of the highest version below `--version`; it fails when there is none. `verify`
checks a downloaded file against the `SHA256SUMS` of its release, and fails unless that file
names it with its SHA-256.

Usage: python3 scripts/release/previous_release.py tag --version <X.Y.Z> < tags
       python3 scripts/release/previous_release.py verify --sums <SHA256SUMS> --file <file>
"""
import argparse
import hashlib
import pathlib
import re
import sys

RELEASE_TAG = re.compile(r"^v([0-9]+)\.([0-9]+)\.([0-9]+)$")
VERSION = re.compile(r"^([0-9]+)\.([0-9]+)\.([0-9]+)$")


def numbers(found):
    """Return the three numbers of a version matched by RELEASE_TAG or VERSION."""
    return tuple(int(part) for part in found.groups())


def previous_tag(tags, version):
    """Return the tag `vX.Y.Z` of the highest version below `version`, or None."""
    current = numbers(VERSION.match(version))
    below = []
    for tag in tags:
        found = RELEASE_TAG.match(tag.strip())
        if found and numbers(found) < current:
            below.append((numbers(found), tag.strip()))
    return max(below)[1] if below else None


def sha256_of(path):
    """Return the hexadecimal SHA-256 of the file at `path`."""
    digest = hashlib.sha256()
    with pathlib.Path(path).open("rb") as source:
        for block in iter(lambda: source.read(1 << 20), b""):
            digest.update(block)
    return digest.hexdigest()


def matches_sums(path, sums):
    """Return whether the text `sums` names the file at `path` with its SHA-256."""
    name = pathlib.Path(path).name
    expected = [line.split()[0] for line in sums.splitlines()
                if len(line.split()) == 2 and line.split()[1].lstrip("*") == name]
    return len(expected) == 1 and expected[0] == sha256_of(path)


def main():
    """Run the command of the arguments."""
    parser = argparse.ArgumentParser(description="The previous release of Ceyx.")
    commands = parser.add_subparsers(dest="command", required=True)
    tag = commands.add_parser("tag")
    tag.add_argument("--version", required=True)
    verify = commands.add_parser("verify")
    verify.add_argument("--sums", required=True)
    verify.add_argument("--file", required=True)
    arguments = parser.parse_args()
    if arguments.command == "tag":
        if not VERSION.match(arguments.version):
            print(f"CIN-4.7: {arguments.version} is not a version X.Y.Z")
            return 1
        found = previous_tag(sys.stdin.read().splitlines(), arguments.version)
        if found is None:
            print(f"CIN-4.7: no release precedes {arguments.version}")
            return 1
        print(found)
        return 0
    sums = pathlib.Path(arguments.sums).read_text(encoding="utf-8")
    if not matches_sums(arguments.file, sums):
        print(f"CIN-4.7: {pathlib.Path(arguments.file).name} does not match {arguments.sums}")
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
