#!/usr/bin/env python3
"""The check of a release against the delivery contract C6 by `ornis-delivery` (REL-1.8).

The checker comes from the release of `ornis` that `ornis_delivery.toml` pins. Before it is
unpacked, its archive must have the pinned SHA-256; the list of checksums of that release must give
that same SHA-256 for it; and the list and the archive must each have a bundle made by the release
workflow of `ornis` for its tag, on a runner of the code host (`gh attestation verify`). It then
reads the folder of the release. On a tag its exit code must be 0, without a finding; with
`--rehearsal`, for a pull request, where nothing is signed, it must find
`ORN_DLV_SIGNATURE_MISSING` once for each file of C6 and nothing else.

Usage: python3 scripts/release/delivery_check.py --version <X.Y.Z> --folder <folder>
       --work <empty folder> [--rehearsal]
"""
import argparse
import json
import pathlib
import re
import subprocess
import sys
import tarfile
import tomllib

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))

import checksums  # noqa: E402  (after the path of this folder)
import platforms  # noqa: E402
import signature  # noqa: E402

PIN = pathlib.Path(__file__).resolve().parent / "ornis_delivery.toml"
REPOSITORY = "eribertocz/ornis"
UNSIGNED = "ORN_DLV_SIGNATURE_MISSING"
FINDINGS = 1


class CheckStopped(ValueError):
    """The checker cannot be trusted, or did not finish; the message says why."""


def read_pin(text):
    """Return the version and the SHA-256 of the pin; raise CheckStopped when one is missing."""
    pin = tomllib.loads(text)
    if not re.fullmatch(r"[0-9]+\.[0-9]+\.[0-9]+", pin["version"]):
        raise CheckStopped("REL-1.8: ornis_delivery.toml pins no version of ornis")
    if not re.fullmatch(r"[0-9a-f]{64}", pin["sha256"]):
        raise CheckStopped("REL-1.8: ornis_delivery.toml pins no SHA-256 of ornis-delivery")
    return pin["version"], pin["sha256"]


def verified_checker(work, version, sha256, run_command=signature.run):
    """Download, verify and unpack the checker in `work`; return the path of its program."""
    name = f"ornis-{version}-{platforms.LINUX.identifier}.tar.gz"
    archive, listed = work / name, work / f"ornis-{version}-sha256sums.txt"
    bundles = {path: work / platforms.bundle_name(path.name) for path in (listed, archive)}
    run_command(["gh", "release", "download", f"v{version}", "--repo", REPOSITORY,
                 "--dir", str(work), "--pattern", name, "--pattern", bundles[archive].name,
                 "--pattern", listed.name, "--pattern", bundles[listed].name])
    if checksums.sha256_of(archive) != sha256:
        raise CheckStopped(f"REL-1.8: {name} does not have the SHA-256 ornis_delivery.toml pins")
    for path, bundle in bundles.items():
        signature.verify(path, bundle, REPOSITORY, version, run_command)
    if not checksums.matches_sums(archive, listed.read_text(encoding="utf-8")):
        raise CheckStopped(f"ENG-7.5: {listed.name} does not give {name} the SHA-256 of the pin")
    program = work / "program"
    with tarfile.open(archive) as content:
        content.extractall(program, filter="data")
    return program / "ornis-delivery"


def verdict(code, findings, version, rehearsal):
    """Return one line for each reason the release does not pass."""
    if not rehearsal:
        problems = [f"REL-1.8: {json.dumps(finding)}" for finding in findings]
        return problems or ([f"REL-1.8: ornis-delivery ended with {code}"] if code != 0 else [])
    problems = [f"REL-1.8: {json.dumps(finding)}" for finding in findings
                if finding["code"] != UNSIGNED]
    unsigned = sorted(finding["file"] for finding in findings if finding["code"] == UNSIGNED)
    expected = sorted(platforms.bundle_name(name) for name in platforms.signed_files(version))
    if unsigned != expected:
        problems.append(f"REL-1.8: the missing bundles are {unsigned}, not {expected}")
    if code != FINDINGS:
        problems.append(f"REL-1.8: ornis-delivery ended with {code}, not {FINDINGS}")
    return problems


def check(program, folder, report):
    """Run the checker over `folder`; return its exit code and its findings."""
    result = subprocess.run([str(program), "check", str(folder), "--report", str(report)],
                            check=False)
    if not report.is_file():
        raise CheckStopped(f"REL-1.8: ornis-delivery ended with {result.returncode}, no report")
    return result.returncode, json.loads(report.read_text(encoding="utf-8"))["findings"]


def main():
    """Check the release the arguments name."""
    parser = argparse.ArgumentParser(description="The check of a release of ceyx against C6.")
    parser.add_argument("--version", required=True)
    parser.add_argument("--folder", required=True)
    parser.add_argument("--work", required=True)
    parser.add_argument("--rehearsal", action="store_true")
    arguments = parser.parse_args()
    work = pathlib.Path(arguments.work)
    work.mkdir(parents=True)
    try:
        program = verified_checker(work, *read_pin(PIN.read_text(encoding="utf-8")))
        code, findings = check(program, arguments.folder, work / "report.json")
    except (CheckStopped, signature.CommandFailed) as error:
        print(error)
        return 1
    problems = verdict(code, findings, arguments.version, arguments.rehearsal)
    for problem in problems:
        print(problem)
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
