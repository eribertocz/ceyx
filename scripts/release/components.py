#!/usr/bin/env python3
"""The components a program of Ceyx holds, with their licenses and their texts (REL-1.3).

They are the crates the program of one platform links, read from `cargo tree` (normal
dependencies of the package `ceyx`, without procedural macros, which only run while it is
built), the standard library of Rust, and the packages of npm inside the browser application,
which `browser_packages.mjs` lists. A component carries every license and notice file its package
holds, in any of its folders; one that holds no license gets the standard texts of its expression
(`scripts/release/licenses/`). One whose license is not an SPDX expression stops the release.

As a command, it reads the list of `browser_packages.mjs` and writes the components of the
browser application, with their texts, as JSON for the job of each platform.

Usage: python3 scripts/release/components.py --packages <list> --output <file>
"""
import argparse
import json
import pathlib
import re
import subprocess
import sys
from typing import NamedTuple

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))

import spdx  # noqa: E402  (after the path of this folder)

ROOT_PACKAGE = "ceyx"
TREE_LINE = re.compile(r"^(?P<name>\S+) v(?P<version>\S+)(?: \(.*\))?$")
LICENSE_FILE = re.compile(r"^(un|mit-|apache-)?licen[cs]e|^copying|^copyright", re.IGNORECASE)
NOTICE_FILE = re.compile(r"^notice|^third[-_]?party[-_]?(licen[cs]es|notices)", re.IGNORECASE)
LICENSE_FOLDERS = {"licenses", "licences"}
CODE_ENDINGS = {".c", ".cc", ".css", ".go", ".h", ".js", ".json", ".mjs", ".py", ".rs", ".sh",
                ".svelte", ".toml", ".ts", ".yml"}
STANDARD_LIBRARY_LICENSE = "MIT OR Apache-2.0"
STANDARD_LIBRARY_NOTICES = "share/doc/rust/COPYRIGHT-library.html"


class ComponentRefused(ValueError):
    """A component the release cannot describe; the message names it (REL-1.3)."""


class Text(NamedTuple):
    """One license or notice file: its path in the package and its text."""

    path: str
    text: str


class Component(NamedTuple):
    """One component: what its bill of materials and `NOTICES` say of it."""

    name: str
    version: str
    purl: str
    license: str
    texts: tuple


def order(component):
    """Order components by name, then by version, compared byte by byte (REL-1.3)."""
    return component.name.encode("utf-8"), component.version.encode("utf-8"), component.purl


def read_text(path):
    """Return the text of a license file with the line ends of Unix.

    Raises ComponentRefused when it is not UTF-8.
    """
    try:
        return path.read_bytes().decode("utf-8-sig").replace("\r\n", "\n")
    except UnicodeDecodeError as error:
        raise ComponentRefused(f"REL-1.3: {path} is not UTF-8") from error


def carried_files(folder, declared=None):
    """Return the license and the notice files of the package at `folder`, two lists of paths.

    `declared` is the path of the license file its manifest names, or None.
    """
    folder = pathlib.Path(folder)
    licenses, notices = set(), set()
    if declared is not None:
        licenses.add((folder / declared).resolve())
    for path in folder.resolve().rglob("*"):
        inside = path.relative_to(folder.resolve()).parts
        if "node_modules" in inside or path.suffix.lower() in CODE_ENDINGS or not path.is_file():
            continue
        in_license_folder = any(part.lower() in LICENSE_FOLDERS for part in inside[:-1])
        if LICENSE_FILE.search(path.name) or in_license_folder:
            licenses.add(path)
        elif NOTICE_FILE.search(path.name):
            notices.add(path)
    return sorted(licenses), sorted(notices)


def describe(name, version, purl, expression, folder, declared=None):
    """Return the component of the package at `folder`, with its texts.

    Raises ComponentRefused, naming it, when its license is not an SPDX expression.
    """
    if not isinstance(expression, str):
        raise ComponentRefused(f"REL-1.3: {name} {version} declares no license as text")
    try:
        identifiers = spdx.identifiers(expression)
    except spdx.NotAnExpression as error:
        raise ComponentRefused(f"REL-1.3: the license of {name} {version}: {error}") from error
    base = pathlib.Path(folder).resolve()
    licenses, notices = carried_files(folder, declared)
    texts = [Text(path.relative_to(base).as_posix() if path.is_relative_to(base) else path.name,
                  read_text(path)) for path in licenses + notices]
    if not licenses:
        texts = [Text(f"{identifier}, standard text", spdx.standard_text(identifier))
                 for identifier in identifiers] + texts
    if not all(text.text.strip() for text in texts):
        raise ComponentRefused(f"REL-1.3: {name} {version} carries an empty license file")
    return Component(name, version, purl, expression, tuple(texts))


def crate_expression(declared):
    """Return the license of a crate with the old separator `/` of Cargo, which means `OR`."""
    return " OR ".join(part.strip() for part in declared.split("/")) if declared else declared


def linked_packages(tree, metadata):
    """Return the packages of `cargo metadata` that the lines of `cargo tree` name, but `ceyx`."""
    known = {}
    for package in metadata["packages"]:
        known.setdefault((package["name"], package["version"]), []).append(package)
    linked = {}
    for line in filter(None, tree.splitlines()):
        found = TREE_LINE.match(line)
        packages = known.get((found["name"], found["version"]), []) if found else []
        if len(packages) != 1:
            raise ComponentRefused(f"REL-1.3: `cargo metadata` does not have one package {line}")
        linked[packages[0]["id"]] = packages[0]
    if [package["name"] for package in linked.values()].count(ROOT_PACKAGE) != 1:
        raise ComponentRefused("REL-1.3: `cargo tree` does not name the package ceyx")
    return [package for package in linked.values() if package["name"] != ROOT_PACKAGE]


def crate(package):
    """Return the component of one package of `cargo metadata`."""
    return describe(
        package["name"], package["version"], f"pkg:cargo/{package['name']}@{package['version']}",
        crate_expression(package["license"]), pathlib.Path(package["manifest_path"]).parent,
        package["license_file"],
    )


def standard_library(version, sysroot):
    """Return the component of the standard library of the toolchain at `sysroot`."""
    notices = pathlib.Path(sysroot) / STANDARD_LIBRARY_NOTICES
    if not notices.is_file():
        raise ComponentRefused(f"REL-1.3: the toolchain has no {STANDARD_LIBRARY_NOTICES}")
    texts = [Text(f"{identifier}, standard text", spdx.standard_text(identifier))
             for identifier in spdx.identifiers(STANDARD_LIBRARY_LICENSE)]
    texts.append(Text(notices.name, read_text(notices)))
    return Component("std", version, f"pkg:generic/rust-std@{version}", STANDARD_LIBRARY_LICENSE,
                     tuple(texts))


def output_of(command):
    """Return what a command prints; raise ComponentRefused, with its errors, when it fails."""
    result = subprocess.run(command, capture_output=True, encoding="utf-8", check=False)
    if result.returncode != 0:
        raise ComponentRefused(f"REL-1.3: {' '.join(command)} failed\n{result.stderr}")
    return result.stdout


def program_components(target):
    """Return the crates the program links for `target` and the standard library."""
    metadata = output_of(["cargo", "metadata", "--format-version", "1", "--locked",
                          "--filter-platform", target])
    tree = output_of(["cargo", "tree", "--locked", "--package", ROOT_PACKAGE, "--target", target,
                      "--edges", "normal,no-proc-macro", "--prefix", "none", "--no-dedupe",
                      "--format", "{p}"])
    found = [crate(package) for package in linked_packages(tree, json.loads(metadata))]
    version = output_of(["rustc", "--version"]).split()[1]
    return [*found, standard_library(version, output_of(["rustc", "--print", "sysroot"]).strip())]


def npm_package(folder):
    """Return the component of the package of npm installed at `folder`."""
    manifest = json.loads((pathlib.Path(folder) / "package.json").read_text(encoding="utf-8"))
    name, version = manifest["name"], manifest["version"]
    return describe(name, version, f"pkg:npm/{name.replace('@', '%40', 1)}@{version}",
                    manifest.get("license"), folder)


def write_components(components, path):
    """Write components as JSON, in the order of REL-1.3."""
    found = [component._replace(texts=[text._asdict() for text in component.texts])._asdict()
             for component in sorted(components, key=order)]
    text = json.dumps(found, indent=2, ensure_ascii=False) + "\n"
    pathlib.Path(path).write_text(text, encoding="utf-8", newline="\n")


def read_components(path):
    """Return the components `write_components` wrote at `path`."""
    found = json.loads(pathlib.Path(path).read_text(encoding="utf-8"))
    return [Component(**{**entry, "texts": tuple(Text(**text) for text in entry["texts"])})
            for entry in found]


def main():
    """Write the components of the browser application."""
    parser = argparse.ArgumentParser(description="The components of the browser application.")
    parser.add_argument("--packages", required=True)
    parser.add_argument("--output", required=True)
    arguments = parser.parse_args()
    folders = json.loads(pathlib.Path(arguments.packages).read_text(encoding="utf-8"))
    try:
        write_components([npm_package(folder) for folder in folders], arguments.output)
    except ComponentRefused as error:
        print(error)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
