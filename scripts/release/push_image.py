#!/usr/bin/env python3
"""The push of the container image to its public registry (REL-1.6), only on a tag.

It pushes the image of the OCI archive of the release under the tag `<version>` and no other,
without changing a byte of its manifest, then reads the manifest back: its digest must be the
`image_digest` of the release sheet. A tag that exists is never pushed again: when it already
holds that digest, a run that is repeated goes on; otherwise it stops.

The registry may answer `denied`, or the status 403, for a package that does not exist yet. The
workflow signs in in a step before this one, which stops the job when it fails; whoever may push may
read, so after that answer the push decides: it makes the package or it fails. Any other answer that
does not say whether the tag exists stops the push. The manifest read back after the push has no
such doubt: whatever is not the digest of the sheet stops the release.

Usage: python3 scripts/release/push_image.py --version <X.Y.Z> --folder <files of the release>
"""
import argparse
import hashlib
import json
import pathlib
import subprocess
import sys
from typing import NamedTuple

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))

import oci_image  # noqa: E402  (after the path of this folder)
import platforms  # noqa: E402

IMAGE = "ghcr.io/eribertocz/ceyx"
ABSENT = ("manifest unknown", "name unknown", "403 (forbidden)", "denied")


class PushStopped(ValueError):
    """The image was not pushed, or is not the one of the sheet; the message says why."""


class Answer(NamedTuple):
    """What a command answered: its exit code, its standard output and its errors."""

    code: int
    output: bytes
    errors: str


def execute(command):
    """Run a command; return its answer."""
    result = subprocess.run(command, capture_output=True, check=False)
    return Answer(result.returncode, result.stdout, result.stderr.decode("utf-8", "replace"))


def registry_digest(reference, run):
    """Return the digest of the manifest the registry holds at `reference`, or None when it shows
    none.

    Raises PushStopped when the registry does not say whether it exists.
    """
    answer = run(["skopeo", "inspect", "--raw", f"docker://{reference}"])
    if answer.code == 0:
        return f"sha256:{hashlib.sha256(answer.output).hexdigest()}"
    if any(text in answer.errors.lower() for text in ABSENT):
        return None
    raise PushStopped(f"REL-1.6: {reference} could not be read\n{answer.errors}")


def push(version, archive, digest, run=execute):
    """Push the image of `archive`, whose manifest has `digest`, under the tag `version`."""
    reference = f"{IMAGE}:{version}"
    if oci_image.manifest_digest(archive) != digest:
        raise PushStopped(f"REL-1.6: the image of {archive} is not {digest}")
    before = registry_digest(reference, run)
    if before == digest:
        return
    if before is not None:
        raise PushStopped(f"REL-1.6: {reference} exists and is {before}, not {digest}")
    answer = run(["skopeo", "copy", "--preserve-digests", f"oci-archive:{archive}",
                  f"docker://{reference}"])
    if answer.code != 0:
        raise PushStopped(f"REL-1.6: the push of {reference} failed\n{answer.errors}")
    after = registry_digest(reference, run)
    if after != digest:
        raise PushStopped(f"REL-1.6: {reference} is {after} in the registry, not {digest}")


def main():
    """Push the image of the release the arguments name."""
    parser = argparse.ArgumentParser(description="The push of the image of ceyx.")
    parser.add_argument("--version", required=True)
    parser.add_argument("--folder", required=True)
    arguments = parser.parse_args()
    folder = pathlib.Path(arguments.folder)
    sheet = json.loads((folder / platforms.sheet_name(arguments.version)).read_text("utf-8"))
    digest = next(entry["image_digest"] for entry in sheet["files"] if entry["role"] == "image")
    try:
        push(arguments.version, folder / platforms.image_name(arguments.version), digest)
    except ValueError as error:
        print(error)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
