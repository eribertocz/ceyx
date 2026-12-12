#!/usr/bin/env python3
"""The bill of materials of the executable `ceyx` for one target (CIN-4.5).

It reads `cargo metadata --format-version 1 --locked --filter-platform <target>` and takes the
packages the binary links with: the closure of the normal dependencies of the package `ceyx`,
without build or development dependencies. It writes CycloneDX 1.5 JSON with sorted keys, an
indent of two spaces and one final newline, and no time and no serial number, so that the same
`Cargo.lock` gives the same bytes on every platform.

Usage: python3 scripts/release/bill_of_materials.py --target <target> --output <file>
"""
import argparse
import json
import pathlib
import re
import subprocess
import sys

ROOT_PACKAGE = "ceyx"
VERSION_PART = re.compile(r"[.+-]")


def linked_packages(metadata):
    """Return the root package `ceyx` and the packages its normal dependencies reach."""
    packages = {package["id"]: package for package in metadata["packages"]}
    members = set(metadata["workspace_members"])
    root = next(
        identifier
        for identifier, package in packages.items()
        if package["name"] == ROOT_PACKAGE and identifier in members
    )
    nodes = {node["id"]: node for node in metadata["resolve"]["nodes"]}
    reached = set()
    pending = [root]
    while pending:
        for dependency in nodes[pending.pop()]["deps"]:
            normal = any(kind["kind"] is None for kind in dependency["dep_kinds"])
            if normal and dependency["pkg"] not in reached:
                reached.add(dependency["pkg"])
                pending.append(dependency["pkg"])
    reached.discard(root)
    return packages[root], [packages[identifier] for identifier in reached]


def version_key(version):
    """Order versions by their numeric parts, then by their other parts as text."""
    parts = VERSION_PART.split(version)
    return [(0, int(part), "") if part.isdigit() else (1, 0, part) for part in parts]


def component(package):
    """Return the CycloneDX component of one package."""
    found = {
        "type": "library",
        "name": package["name"],
        "version": package["version"],
        "purl": f"pkg:cargo/{package['name']}@{package['version']}",
    }
    if package.get("source"):
        found["externalReferences"] = [{"type": "distribution", "url": package["source"]}]
    return found


def render(metadata):
    """Return the text of the bill of materials of a `cargo metadata` output."""
    root, linked = linked_packages(metadata)
    linked.sort(key=lambda package: (package["name"], version_key(package["version"])))
    document = {
        "bomFormat": "CycloneDX",
        "specVersion": "1.5",
        "version": 1,
        "metadata": {
            "component": {"type": "application", "name": root["name"], "version": root["version"]}
        },
        "components": [component(package) for package in linked],
    }
    return json.dumps(document, indent=2, sort_keys=True) + "\n"


def cargo_metadata(target):
    """Return the `cargo metadata` output of the workspace for `target`, or None on failure."""
    command = ["cargo", "metadata", "--format-version", "1", "--locked"]
    command += ["--filter-platform", target]
    result = subprocess.run(command, capture_output=True, text=True, check=False)
    if result.returncode != 0:
        return None
    return json.loads(result.stdout)


def main():
    """Write the bill of materials of the target the arguments name."""
    parser = argparse.ArgumentParser(description="The bill of materials of ceyx.")
    parser.add_argument("--target", required=True)
    parser.add_argument("--output", required=True)
    arguments = parser.parse_args()
    metadata = cargo_metadata(arguments.target)
    if metadata is None:
        print(f"CIN-4.5: cargo metadata failed for {arguments.target}")
        return 1
    with pathlib.Path(arguments.output).open("w", encoding="utf-8", newline="\n") as output:
        output.write(render(metadata))
    return 0


if __name__ == "__main__":
    sys.exit(main())
