#!/usr/bin/env python3
"""The previous release and its program (CIN-4.7, REL-1.9, STO-11.11).

`tag` reads the tags of the published releases, one per line, from the standard input and
prints the tag of the highest version below `--version`; it fails when there is none. `files`
prints the files of the release `--version` that give its Linux program, one per line: the
executable and `SHA256SUMS` until 0.3.0; from 0.4.0 the archive, its checksums and the bundle of the
checksums. `program` verifies that bundle, for the tag of that version (ENG-7.5), then checks the
first file against the second in `--folder`, and writes the program to `--output`.

Usage: python3 scripts/release/previous_release.py tag --version <X.Y.Z> < tags
       python3 scripts/release/previous_release.py files --version <X.Y.Z>
       python3 scripts/release/previous_release.py program --version <X.Y.Z> --folder <folder>
           --output <file>
"""
import argparse
import pathlib
import re
import sys
import tarfile

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))

import checksums  # noqa: E402  (after the path of this folder)
import platforms  # noqa: E402
import signature  # noqa: E402

RELEASE_TAG = re.compile(r"^v([0-9]+)\.([0-9]+)\.([0-9]+)$")
VERSION = re.compile(r"^([0-9]+)\.([0-9]+)\.([0-9]+)$")
FIRST_WITH_ARCHIVES = (0, 4, 0)
REPOSITORY = "eribertocz/ceyx"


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


def files(version):
    """Return the names of the file that holds the program, of its checksums and, from 0.4.0, of
    the bundle of the checksums (REL-1.9)."""
    if numbers(VERSION.match(version)) < FIRST_WITH_ARCHIVES:
        return f"{platforms.MODULE}-{version}-{platforms.LINUX.target}", "SHA256SUMS"
    sums = platforms.checksums_name(version)
    return platforms.archive_name(version, platforms.LINUX), sums, platforms.bundle_name(sums)


def program(version, folder, run_command=signature.run):
    """Return the bytes of the program of a release, from its files in `folder`.

    Raises ValueError when the signature of its checksums is not that of the release, or when the
    files do not match them or hold no program.
    """
    name, sums, *bundles = files(version)
    path = pathlib.Path(folder) / name
    for bundle in bundles:
        signature.verify(pathlib.Path(folder) / sums, pathlib.Path(folder) / bundle, REPOSITORY,
                         version, run_command)
    if not checksums.matches_sums(path, (pathlib.Path(folder) / sums).read_text(encoding="utf-8")):
        raise ValueError(f"REL-1.9: {name} does not match {sums}")
    if not name.endswith(".tar.gz"):
        return path.read_bytes()
    with tarfile.open(path) as archive:
        found = [entry for entry in archive if entry.name == platforms.MODULE and entry.isfile()]
        if len(found) != 1:
            raise ValueError(f"REL-1.9: {name} does not hold one program {platforms.MODULE}")
        return archive.extractfile(found[0]).read()


def print_previous_tag(version):
    """Print the tag of the release before `version`; raise ValueError when there is none."""
    found = previous_tag(sys.stdin.read().splitlines(), version)
    if found is None:
        raise ValueError(f"CIN-4.7: no release precedes {version}")
    print(found)


def write_program(version, folder, output, run_command=signature.run):
    """Write the program of a release to `output`, as a file that can be run."""
    path = pathlib.Path(output)
    path.write_bytes(program(version, folder, run_command))
    path.chmod(0o755)


def main():
    """Run the command of the arguments."""
    parser = argparse.ArgumentParser(description="The previous release of Ceyx.")
    commands = parser.add_subparsers(dest="command", required=True)
    for name in ("tag", "files", "program"):
        commands.add_parser(name).add_argument("--version", required=True)
    commands.choices["program"].add_argument("--folder", required=True)
    commands.choices["program"].add_argument("--output", required=True)
    arguments = parser.parse_args()
    if not VERSION.match(arguments.version):
        print(f"CIN-4.7: {arguments.version} is not a version X.Y.Z")
        return 1
    try:
        if arguments.command == "tag":
            print_previous_tag(arguments.version)
        elif arguments.command == "files":
            print("\n".join(files(arguments.version)))
        else:
            write_program(arguments.version, arguments.folder, arguments.output)
    except ValueError as error:
        print(error)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
