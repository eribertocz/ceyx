#!/usr/bin/env python3
"""The files of a release attached to the one the maintainer published (CIN-4.4, REL-1.8), only on
a tag.

It attaches every file of the folder in one command. When that command stopped half way and the job
runs again, it attaches only the files that are missing: each one already there is downloaded and
must have the same bytes. Nothing attached is ever replaced or removed: a file with other bytes, or
whose upload did not end, stops it before anything is attached.

Usage: python3 scripts/release/attach_files.py --tag <vX.Y.Z> --folder <files of the release>
"""
import argparse
import json
import pathlib
import subprocess
import sys
import tempfile

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))

import checksums  # noqa: E402  (after the path of this folder)

UPLOADED = "uploaded"


class AttachStopped(ValueError):
    """The files were not attached; the message says why."""


def execute(command):
    """Run a command and return its standard output; raise AttachStopped when it fails."""
    result = subprocess.run(command, capture_output=True, text=True, check=False)
    if result.returncode != 0:
        raise AttachStopped(f"CIN-4.4: {' '.join(command[:3])} failed\n{result.stderr}")
    return result.stdout


def attached(tag, names, run):
    """Return which of `names` the release `tag` already holds, in order.

    Raises AttachStopped when the upload of one of them did not end.
    """
    assets = json.loads(run(["gh", "release", "view", tag, "--json", "assets"]))["assets"]
    states = {asset["name"]: asset.get("state", UPLOADED) for asset in assets}
    held = [name for name in names if name in states]
    broken = [name for name in held if states[name] != UPLOADED]
    if broken:
        raise AttachStopped(f"CIN-4.4: the upload of {', '.join(broken)} did not end; the "
                            "maintainer removes it from the release before the job runs again")
    return held


def differing(tag, folder, held, run):
    """Return which of the files `held` by the release `tag` have other bytes than in `folder`."""
    different = []
    for name in held:
        with tempfile.TemporaryDirectory() as downloads:
            run(["gh", "release", "download", tag, "--pattern", name, "--dir", downloads])
            there = checksums.sha256_of(pathlib.Path(downloads) / name)
        if there != checksums.sha256_of(folder / name):
            different.append(name)
    return different


def attach(tag, folder, run=execute):
    """Attach to the release `tag` the files of `folder` it does not hold; return their names."""
    folder = pathlib.Path(folder)
    names = sorted(path.name for path in folder.iterdir())
    held = attached(tag, names, run)
    different = differing(tag, folder, held, run)
    if different:
        raise AttachStopped(f"CIN-4.4: {', '.join(different)} is attached to {tag} with other "
                            "bytes; nothing is replaced")
    missing = [name for name in names if name not in held]
    if missing:
        run(["gh", "release", "upload", tag, *(str(folder / name) for name in missing)])
    return missing


def main():
    """Attach the files of the release the arguments name."""
    parser = argparse.ArgumentParser(description="The files of a release of ceyx, attached.")
    parser.add_argument("--tag", required=True)
    parser.add_argument("--folder", required=True)
    arguments = parser.parse_args()
    try:
        names = attach(arguments.tag, arguments.folder)
    except AttachStopped as error:
        print(error)
        return 1
    print(f"CIN-4.4: attached now: {', '.join(names) or 'nothing, every file was there'}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
