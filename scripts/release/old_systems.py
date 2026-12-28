#!/usr/bin/env python3
"""The oldest systems a program of the release runs on (REL-1.7, DLV-2.3, DLV-2.4).

`read` reads the program file. That of Linux needs no symbol of the GNU C library later than
2.34 and no library that a minimal Ubuntu 22.04, Debian 12 or Red Hat Enterprise Linux 9 lacks;
that of macOS runs on macOS 14; that of Windows on version 10.0, which Windows 11 and Windows
Server 2022 are, without the C++ runtime that neither has by itself.

`run` runs `ceyx version` and `ceyx schema` in a minimal image of each of the three Linux
systems, pinned by digest and without network. Each command must answer what it answers here,
and end with 0. With `--rehearsal`, for a pull request, one thing is tolerated: a command that the
program does not have yet, which it refuses with `CYX_ADM_ARGUMENTS_INVALID` here and there. The
summary of the run names it, and a tag never passes with it.

Usage: python3 scripts/release/old_systems.py read --platform <platform> --program <file>
       python3 scripts/release/old_systems.py run --program <file> [--rehearsal]
"""
import argparse
import pathlib
import re
import subprocess
import sys
from typing import NamedTuple

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))

import platforms  # noqa: E402  (after the path of this folder)
import program_file  # noqa: E402
from rehearsal import write_notes  # noqa: E402

NEWEST_GLIBC = (2, 34)
GLIBC_VERSION = re.compile(r"GLIBC_([0-9]+)\.([0-9]+)(?:\.[0-9]+)?")
OTHER_LIBRARIES = {"libgcc_s.so.1"}
GLIBC_LIBRARIES = {"ld-linux-x86-64.so.2", "libc.so.6", "libdl.so.2", "libm.so.6",
                   "libpthread.so.0", "librt.so.1"}
OLDEST_MACOS = (14, 0)
OLDEST_WINDOWS = (10, 0)
WINDOWS_RUNTIME = re.compile(r"^(vcruntime|msvcp|msvcr|concrt)", re.IGNORECASE)
OLD_LINUX = (
    # Origin (ENG-7.5): no signed list; the registry of Docker, by the tag below; 2026-12-28;
    # `docker buildx imagetools inspect docker.io/library/ubuntu:22.04`.
    "docker.io/library/ubuntu:22.04"
    "@sha256:f8094bc50f643efc04935a4bc01e4050c7e117cfaefc6653c8215aa876f7762f",
    # Origin (ENG-7.5): no signed list; the registry of Docker, by the tag below; 2026-12-28;
    # `docker buildx imagetools inspect docker.io/library/debian:12-slim`.
    "docker.io/library/debian:12-slim"
    "@sha256:8fc23199a66929a35c183c2592c022cd5a99f07fd512fc0e1b9cee4b7329fe2c",
    # Origin (ENG-7.5): no signed list; the registry of Red Hat, by this digest, since the tag names a
    # later image now; 2026-12-28; `docker buildx imagetools inspect` of the name below.
    "registry.access.redhat.com/ubi9/ubi-minimal:latest"
    "@sha256:ef035740c07083958046691de352cf88de710866187d28116e9616afb55e8215",
)
COMMANDS = ("version", "schema")
REFUSED = 2
REFUSAL = b"CYX_ADM_ARGUMENTS_INVALID"


class Answer(NamedTuple):
    """What a command answered: its exit code and its standard output."""

    code: int
    output: bytes


def linux_problems(content):
    """Return what a Linux program needs that one of the three systems lacks, one line each."""
    program = program_file.ElfProgram(content)
    problems = [f"it loads {library}, which a minimal system lacks" for library in program.libraries
                if library not in GLIBC_LIBRARIES | OTHER_LIBRARIES]
    for needed in program.versions:
        if needed.library not in GLIBC_LIBRARIES:
            continue
        found = GLIBC_VERSION.fullmatch(needed.version)
        if found is None or (int(found[1]), int(found[2])) > NEWEST_GLIBC:
            symbols = ", ".join(needed.symbols) or "no symbol"
            problems.append(f"it needs {needed.version} of {needed.library} ({symbols})")
    return problems


def macos_problems(content):
    """Return one line for each system later than macOS 14 a macOS program states as its oldest."""
    return [f"it is built for macOS {major}.{minor}, later than macOS 14"
            for major, minor in program_file.macos_versions(content)
            if (major, minor) > OLDEST_MACOS]


def windows_problems(content):
    """Return what a Windows program needs that Windows 11 or Windows Server 2022 lacks."""
    program = program_file.windows_program(content)
    problems = [f"it is built for Windows {major}.{minor}, later than 10.0"
                for major, minor in sorted({program.system, program.subsystem})
                if (major, minor) > OLDEST_WINDOWS]
    return problems + [f"it loads {library}, which Windows does not have by itself"
                       for library in program.libraries if WINDOWS_RUNTIME.match(library)]


def problems_of(platform, content):
    """Return why a program does not run on the oldest systems of `platform`, one line each."""
    system = platform.identifier.split("-", 1)[0]
    find = {"linux": linux_problems, "macos": macos_problems, "windows": windows_problems}[system]
    try:
        return find(content)
    except program_file.FormatError as error:
        return [str(error)]


def execute(command):
    """Run a command; return its answer. What it writes to standard error is shown."""
    result = subprocess.run(command, stdout=subprocess.PIPE, check=False)
    return Answer(result.returncode, result.stdout)


def in_image(image, program, command):
    """Return the command line that runs `ceyx <command>` in `image`, read only and offline."""
    return ["docker", "run", "--rm", "--read-only", "--network", "none", "--volume",
            f"{program}:/ceyx:ro", "--entrypoint", "/ceyx", image, command]


def run_problems(program, rehearsal, run=execute):
    """Return (problems, notes) of the commands of `program` in the three Linux systems."""
    problems, notes = [], []
    for command in COMMANDS:
        here = run([program, command])
        absent = here.code == REFUSED and REFUSAL in here.output
        if absent and rehearsal:
            notes.append(f"REL-1.7: `ceyx {command}` is not a command of this program yet; "
                         "a tag stops here until it is")
        elif here.code != 0:
            problems.append(f"`ceyx {command}` ended with {here.code} on this machine")
        for image in OLD_LINUX:
            there = run(in_image(image, program, command))
            if there != here:
                problems.append(f"`ceyx {command}` ended with {there.code} in {image}, with "
                                f"{here.code} on this machine, or its answer is another")
    return problems, notes


def main():
    """Run the command of the arguments."""
    parser = argparse.ArgumentParser(description="The oldest systems of a program of ceyx.")
    commands = parser.add_subparsers(dest="command", required=True)
    read = commands.add_parser("read")
    read.add_argument("--platform", required=True, choices=sorted(platforms.BY_IDENTIFIER))
    read.add_argument("--program", required=True)
    run = commands.add_parser("run")
    run.add_argument("--program", required=True)
    run.add_argument("--rehearsal", action="store_true")
    arguments = parser.parse_args()
    program = pathlib.Path(arguments.program).resolve()
    notes = []
    if arguments.command == "read":
        problems = problems_of(platforms.BY_IDENTIFIER[arguments.platform], program.read_bytes())
    else:
        problems, notes = run_problems(str(program), arguments.rehearsal)
    write_notes(notes)
    for problem in problems:
        print(f"REL-1.7: {program.name}: {problem}")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
