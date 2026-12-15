"""The releases of the repository and the files of `contracts/` they hold, read with git (CON-1.15).

A release is a tag `v<major>.<minor>.<patch>`. Files are read from the release with
`git ls-tree` and `git show`: nothing is checked out and nothing is downloaded.
"""

import re
import subprocess
from pathlib import Path

RELEASE_TAG = re.compile(r"^v(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)$")


class ReleaseError(Exception):
    """A git command on the repository or on a release failed; the message says why."""


def _git(root: Path, *arguments):
    try:
        result = subprocess.run(
            ["git", "-C", str(root), *arguments],
            capture_output=True,
            text=True,
            encoding="utf-8",
            check=False,
        )
    except OSError as error:
        raise ReleaseError(f"git cannot run ({error})") from error
    if result.returncode != 0:
        reason = result.stderr.strip().splitlines()
        raise ReleaseError(reason[-1] if reason else f"git exited with {result.returncode}")
    return result.stdout


def release_version(name):
    """Returns the (major, minor, patch) of a release tag."""
    return tuple(int(part) for part in RELEASE_TAG.match(name).groups())


def release_tags(root: Path):
    """Returns the release tags of the repository at `root`, oldest version first."""
    output = _git(root, "for-each-ref", "--format=%(refname:short)", "refs/tags")
    names = [name for name in output.splitlines() if RELEASE_TAG.match(name)]
    return sorted(names, key=release_version)


def last_release(names):
    """Returns the release tag of highest version among `names`, or None when there is none."""
    releases = [name for name in names if RELEASE_TAG.match(name)]
    return max(releases, key=release_version) if releases else None


def files_at(root: Path, release: str, folder: str):
    """Returns the paths of the files under `folder` in `release`, sorted."""
    output = _git(root, "ls-tree", "-r", "--name-only", f"{release}^{{commit}}", "--", folder)
    return sorted(output.splitlines())


def read_at(root: Path, release: str, path: str):
    """Returns the text of the file `path` in `release`."""
    return _git(root, "show", f"{release}^{{commit}}:{path}")
