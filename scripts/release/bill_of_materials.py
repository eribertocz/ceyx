#!/usr/bin/env python3
"""The bills of materials of a release (REL-1.4, CIN-4.6), in CycloneDX 1.5 JSON.

That of an archive holds the program `ceyx` with its version and license, then each component of
`components.py` with its name, version, package URL and one license written as `expression`. It
has sorted keys, an indent of two spaces and one final newline, and no time and no serial
number, so that the same components give the same bytes.

As a command, it writes the bill of the container image from that of the Linux archive: the
image `ceyx` is the container of its metadata, and its components are the base image the `FROM`
line of the Containerfile pins by digest, then every component of the archive.

Usage: python3 scripts/release/bill_of_materials.py --bill <bill of the archive>
       --containerfile <file> --output <file>
"""
import argparse
import json
import pathlib
import re
import sys

PROGRAM = "ceyx"
PINNED_BASE = re.compile(
    r"^FROM\s+(?P<name>[a-z0-9./_-]+):(?P<tag>[A-Za-z0-9._-]+)@(?P<digest>sha256:[0-9a-f]{64})"
    r"\s+AS\s+base\s*$"
)
FINAL_STAGE = "FROM scratch"


def entry(kind, name, version, expression, purl):
    """Return one CycloneDX component."""
    return {"type": kind, "name": name, "version": version, "purl": purl,
            "licenses": [{"expression": expression}]}


def document(kind, version, components):
    """Return a CycloneDX document that describes `ceyx`, a program or a container."""
    return {
        "bomFormat": "CycloneDX",
        "specVersion": "1.5",
        "version": 1,
        "metadata": {"component": {"type": kind, "name": PROGRAM, "version": version}},
        "components": components,
    }


def text_of(bill):
    """Return the text of a CycloneDX document."""
    return json.dumps(bill, indent=2, sort_keys=True, ensure_ascii=False) + "\n"


def archive_bill(version, license_expression, components):
    """Return the text of the bill of an archive: the program, then `components` in order."""
    program = entry("application", PROGRAM, version, license_expression,
                    f"pkg:github/eribertocz/ceyx@v{version}")
    found = [entry("library", component.name, component.version, component.license, component.purl)
             for component in components]
    return text_of(document("application", version, [program, *found]))


def base_image(containerfile):
    """Return the name, tag and digest of the base image of a Containerfile's text.

    Raises ValueError unless its first stage is `base`, an image with a tag pinned by digest, and
    its second and last one starts empty.
    """
    lines = [line.rstrip() for line in containerfile.splitlines() if line.startswith("FROM")]
    found = PINNED_BASE.match(lines[0]) if lines[1:] == [FINAL_STAGE] else None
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


def image_bill(archive, base):
    """Return the text of the bill of the image of `base` with the program of the bill `archive`."""
    version = archive["metadata"]["component"]["version"]
    return text_of(document("container", version, [base_component(base), *archive["components"]]))


def main():
    """Write the bill of materials of the container image."""
    parser = argparse.ArgumentParser(description="The bill of materials of the image of ceyx.")
    parser.add_argument("--bill", required=True)
    parser.add_argument("--containerfile", required=True)
    parser.add_argument("--output", required=True)
    arguments = parser.parse_args()
    archive = json.loads(pathlib.Path(arguments.bill).read_text(encoding="utf-8"))
    try:
        base = base_image(pathlib.Path(arguments.containerfile).read_text(encoding="utf-8"))
    except ValueError as error:
        print(error)
        return 1
    pathlib.Path(arguments.output).write_text(image_bill(archive, base), encoding="utf-8",
                                              newline="\n")
    return 0


if __name__ == "__main__":
    sys.exit(main())
