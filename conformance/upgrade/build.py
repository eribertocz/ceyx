#!/usr/bin/env python3
"""Builds the two executables of the check `upgrade` (ADM-11.4), each with its browser application
inside (CIN-4.6): the last release, from its tag, and the version under test, from the working
tree. The last release is the highest release below the version of the workspace, as in the
restore of a release (CIN-4.7), so the check compares two versions also once this one has its tag.

It writes `<folder>/last` and `<folder>/current`, each with the executable `ceyx`, the files of the
application in `browser/`, the schemas of its contracts in `contracts/schemas/` and its version in
`version.txt`. The sources of the last release are read from its tag with git into
`<folder>/source`; nothing is downloaded but the locked packages.

Usage: python3 conformance/upgrade/build.py <folder>
"""
import os
import shutil
import subprocess
import sys
import tarfile
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
for scripts in ("contracts", "release"):
    sys.path.insert(0, str(ROOT / "scripts" / scripts))

from previous_release import previous_tag  # The scripts of the repository are not a package.
from releases import release_tags

MARK = "tag.txt"


def version_of(source):
    """The version of the workspace in `source`."""
    manifest = tomllib.loads((source / "Cargo.toml").read_text(encoding="utf-8"))
    return manifest["workspace"]["package"]["version"]


def run(source, *command, **variables):
    """Runs `command` in `source` with `variables`, and stops the build when it fails."""
    subprocess.run(command, cwd=source, env={**os.environ, **variables}, check=True)


def sources_of(tag, folder):
    """The sources of the release `tag`, read into `folder` once."""
    mark = folder / MARK
    if mark.is_file() and mark.read_text(encoding="utf-8") == tag:
        return folder
    shutil.rmtree(folder, ignore_errors=True)
    folder.mkdir(parents=True)
    archive = folder.parent / "source.tar"
    run(ROOT, "git", "archive", "--output", str(archive), f"{tag}^{{commit}}")
    with tarfile.open(archive) as files:
        files.extractall(folder, filter="data")
    archive.unlink()
    mark.write_text(tag, encoding="utf-8")
    return folder


def build(source, built):
    """Builds the application and the executable of `source` into the folder `built`."""
    application = source / "target" / "browser"
    for step in (("ci", "--no-audit", "--no-fund"), ("run", "generate"), ("run", "build")):
        run(source, "npm", "--prefix", "browser", *step)
    target = source / "target"
    run(source, "cargo", "build", "--locked", "-p", "ceyx", "--target-dir", str(target),
        CEYX_APPLICATION=str(application))
    shutil.rmtree(built, ignore_errors=True)
    built.mkdir(parents=True)
    shutil.copy2(target / "debug" / "ceyx", built / "ceyx")
    shutil.copytree(application, built / "browser")
    shutil.copytree(source / "contracts" / "schemas", built / "contracts" / "schemas")
    (built / "version.txt").write_text(version_of(source) + "\n", encoding="utf-8")


def main(arguments):
    """Builds both versions into the folder of the arguments."""
    if len(arguments) != 1:
        print("usage: build.py <folder>")
        return 2
    folder = Path(arguments[0]).resolve()
    version = version_of(ROOT)
    tag = previous_tag(release_tags(ROOT), version)
    if tag is None:
        print(f"ADM-11.4: no release precedes {version}")
        return 1
    build(sources_of(tag, folder / "source"), folder / "last")
    build(ROOT, folder / "current")
    print(f"ADM-11.4: {tag} and {version} are built")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
