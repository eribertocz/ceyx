#!/usr/bin/env python3
"""The checksums of a release (REL-1.1, DLV-4.1) and the proof that nothing changed after them.

`write` lists every other file of the table of REL-1.1 but the bundles, with its SHA-256, in the
order of the bytes of its name, as `sha256sum` does; it fails unless the folder holds exactly
those files. `verify` fails unless the folder holds exactly the files of the release, each with
the SHA-256 the checksums give, and, with `--bundles`, the bundle of each file of C6 too.

Usage: python3 scripts/release/checksums.py write --version <X.Y.Z> --folder <folder>
       python3 scripts/release/checksums.py verify --version <X.Y.Z> --folder <folder> [--bundles]
"""
import argparse
import hashlib
import pathlib
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))

import platforms  # noqa: E402  (after the path of this folder)


def sha256_of(path):
    """Return the SHA-256 of the file at `path`, in lower-case hexadecimal."""
    with pathlib.Path(path).open("rb") as content:
        return hashlib.file_digest(content, "sha256").hexdigest()


def matches_sums(path, sums):
    """Return whether the text `sums` names the file at `path` with its SHA-256."""
    name = pathlib.Path(path).name
    expected = [line.split()[0] for line in sums.splitlines()
                if len(line.split()) == 2 and line.split()[1].lstrip("*") == name]
    return len(expected) == 1 and expected[0] == sha256_of(path)


def listed_files(version):
    """Return the files the checksums list, in the order of the bytes of their names."""
    names = [*platforms.described_files(version), platforms.sheet_name(version),
             *platforms.other_files(version)]
    return sorted(names, key=lambda name: name.encode("utf-8"))


def differences(folder, expected):
    """Return one line for each file `folder` lacks or should not hold."""
    found = {path.name for path in pathlib.Path(folder).iterdir()}
    return ([f"REL-1.1: {name} is missing" for name in sorted(set(expected) - found)]
            + [f"REL-1.1: {name} is not a file of the release"
               for name in sorted(found - set(expected))])


def text_of(folder, version):
    """Return the text of the checksums file of the files of `folder`."""
    return "".join(f"{sha256_of(pathlib.Path(folder) / name)}  {name}\n"
                   for name in listed_files(version))


def write(folder, version):
    """Write the checksums file; return the problems that stop it."""
    problems = differences(folder, listed_files(version))
    if not problems:
        path = pathlib.Path(folder) / platforms.checksums_name(version)
        path.write_text(text_of(folder, version), encoding="utf-8", newline="\n")
    return problems


def verify(folder, version, bundles):
    """Return one line for each file missing, not expected or changed after the checksums."""
    checksums = platforms.checksums_name(version)
    expected = [*listed_files(version), checksums]
    if bundles:
        expected += [platforms.bundle_name(name) for name in platforms.signed_files(version)]
    problems = differences(folder, expected)
    if problems:
        return problems
    written = (pathlib.Path(folder) / checksums).read_text(encoding="utf-8").splitlines()
    actual = text_of(folder, version).splitlines()
    if len(written) != len(actual):
        return [f"REL-1.8: {checksums} does not list the files of the release"]
    return [f"REL-1.8: {line.split()[-1]} is not the file of {checksums}"
            for line, before in zip(actual, written) if line != before]


def main():
    """Run the command of the arguments."""
    parser = argparse.ArgumentParser(description="The checksums of a release of ceyx.")
    parser.add_argument("command", choices=["write", "verify"])
    parser.add_argument("--version", required=True)
    parser.add_argument("--folder", required=True)
    parser.add_argument("--bundles", action="store_true")
    arguments = parser.parse_args()
    if arguments.command == "write":
        problems = write(arguments.folder, arguments.version)
    else:
        problems = verify(arguments.folder, arguments.version, arguments.bundles)
    for problem in problems:
        print(problem)
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
