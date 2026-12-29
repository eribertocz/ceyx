#!/usr/bin/env python3
"""Installs a tool of Cargo that no lock file names, such as `just` (ENG-7.5).

It downloads the package of the tool from crates.io, compares its SHA-256 with that of
`scripts/ci/programs.toml`, and only then unpacks it and builds it from there, with the versions of
the lock file the package holds, whose hashes Cargo compares.

Usage: python3 scripts/ci/cargo_tool.py <tool>
"""
import io
import pathlib
import subprocess
import sys
import tarfile
import tempfile
import tomllib

import checked_download

PROGRAMS = pathlib.Path(__file__).resolve().parent / "programs.toml"
PACKAGES = "https://static.crates.io/crates"


def read_tool(text, tool):
    """Return the version and the SHA-256 that `text`, that of `programs.toml`, gives a tool."""
    found = tomllib.loads(text)["cargo"].get(tool)
    if found is None:
        raise checked_download.DownloadRefused(f"ENG-7.5: {tool} is not in {PROGRAMS.name}")
    return found["version"], found["sha256"]


def run(command):
    """Run a command that must succeed."""
    subprocess.run(command, check=True)


def install(tool, version, sha256, fetch=checked_download.download, run_command=run):
    """Download, compare, unpack and build a tool."""
    name = f"{tool}-{version}"
    package = checked_download.compared(fetch(f"{PACKAGES}/{tool}/{name}.crate"), sha256, name)
    with tempfile.TemporaryDirectory() as folder:
        with tarfile.open(fileobj=io.BytesIO(package), mode="r:gz") as content:
            content.extractall(folder, filter="data")
        run_command(["cargo", "install", "--locked", "--path", str(pathlib.Path(folder) / name)])


def main(arguments):
    """Install the tool the arguments name."""
    if len(arguments) != 1:
        print("usage: cargo_tool.py <tool>")
        return 2
    try:
        install(arguments[0], *read_tool(PROGRAMS.read_text(encoding="utf-8"), arguments[0]))
    except checked_download.DownloadRefused as error:
        print(error)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
