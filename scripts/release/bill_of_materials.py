#!/usr/bin/env python3
"""The bill of materials of the executable `ceyx` for one target (CIN-4.5).

It reads `cargo metadata --format-version 1 --locked --filter-platform <target>` and takes the
packages the binary links with: the closure of the normal dependencies of the package `ceyx`,
without build or development dependencies. It writes CycloneDX 1.5 JSON with sorted keys, an
indent of two spaces and one final newline, and no time and no serial number, so that the same
`Cargo.lock` gives the same bytes on every platform.

With `--containerfile`, it is the bill of materials of the container image (CIN-4.6): the image
`ceyx` is the container of its metadata, and its components are the base image the
`FROM` line of the file pins by digest, then the packages of the executable.

Usage: python3 scripts/release/bill_of_materials.py --target <target> --output <file>
       [--containerfile <file>]
"""
import argparse
import json
import pathlib
import re
import subprocess
import sys

ROOT_PACKAGE = "ceyx"
VERSION_PART = re.compile(r"[.+-]")
PINNED_BASE = re.compile(
    r"^FROM\s+(?P<name>[a-z0-9./_-]+):(?P<tag>[A-Za-z0-9._-]+)@(?P<digest>sha256:[0-9a-f]{64})\s*$"
)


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


def base_image(containerfile):
    """Return the name, tag and digest of the base image of a Containerfile's text.

    Raises ValueError unless its one `FROM` line names an image with a tag pinned by digest.
    """
    lines = [line for line in containerfile.splitlines() if line.startswith("FROM")]
    found = PINNED_BASE.match(lines[0]) if len(lines) == 1 else None
    if found is None:
        raise ValueError("CIN-4.6: the Containerfile has no one base image pinned by digest")
    return found["name"], found["tag"], found["digest"]


def base_component(base):
    """Return the CycloneDX component of the base image `(name, tag, digest)`."""
    name, tag, digest = base
    last = name.rsplit("/", 1)[-1]
    escaped = digest.replace(":", "%3A")
    return {
        "type": "container",
        "name": name,
        "version": digest,
        "purl": f"pkg:oci/{last}@{escaped}?repository_url={name}&tag={tag}",
    }


def render(metadata, base=None):
    """Return the text of the bill of materials of a `cargo metadata` output.

    With `base`, the `(name, tag, digest)` of a base image, it is that of the container image.
    """
    root, linked = linked_packages(metadata)
    linked.sort(key=lambda package: (package["name"], version_key(package["version"])))
    components = [component(package) for package in linked]
    kind = "application"
    if base is not None:
        kind = "container"
        components.insert(0, base_component(base))
    document = {
        "bomFormat": "CycloneDX",
        "specVersion": "1.5",
        "version": 1,
        "metadata": {"component": {"type": kind, "name": root["name"], "version": root["version"]}},
        "components": components,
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
    parser.add_argument("--containerfile")
    arguments = parser.parse_args()
    base = None
    if arguments.containerfile:
        try:
            base = base_image(pathlib.Path(arguments.containerfile).read_text(encoding="utf-8"))
        except ValueError as error:
            print(error)
            return 1
    metadata = cargo_metadata(arguments.target)
    if metadata is None:
        print(f"CIN-4.5: cargo metadata failed for {arguments.target}")
        return 1
    with pathlib.Path(arguments.output).open("w", encoding="utf-8", newline="\n") as output:
        output.write(render(metadata, base))
    return 0


if __name__ == "__main__":
    sys.exit(main())
