#!/usr/bin/env python3
"""The archive of one platform and its bill of materials (REL-1.2, REL-1.3, REL-1.4).

The archive holds, at its root and in this order, `LICENSE`, `NOTICES`, the program and the
schema of the configuration, exactly as the program itself prints it. Owner and group are 0,
the time of every entry is that of the commit, the program has mode 0755 and the rest 0644, so
that the same program and the same commit give the same bytes. It runs on the platform of the
program, which it asks for the schema.

Usage: python3 scripts/release/package.py --platform <platform> --program <file>
       --browser <components of the browser application> --output <folder>
"""
import argparse
import gzip
import io
import json
import pathlib
import subprocess
import sys
import tarfile
import time
import tomllib
import zipfile

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))

import bill_of_materials  # noqa: E402  (after the path of this folder)
import components  # noqa: E402
import platforms  # noqa: E402

ROOT = pathlib.Path(__file__).resolve().parent.parent.parent
CONFIGURATION_SCHEMA = "ceyx.config.schema.json"
PROGRAM_MODE = 0o755
FILE_MODE = 0o644
REGULAR_FILE = 0o100000
UNIX = 3
RULER = "=" * 80


def notices(version, platform, found):
    """Return the text of `NOTICES`: each component, in the order given, with its texts."""
    parts = [f"Components inside {platforms.MODULE} {version} for {platform.identifier}, "
             f"with their licenses.\n"]
    for component in found:
        parts.append(f"{RULER}\n{component.name} {component.version}\n"
                     f"License: {component.license}\n")
        parts += [f"\n--- {text.path}\n\n{text.text.strip()}\n" for text in component.texts]
    return "\n".join(parts)


def configuration_schema(printed):
    """Return the bytes of the schema of the configuration inside what `ceyx schema` prints.

    Raises ValueError unless they are there exactly as this function writes them.
    """
    schema = json.loads(printed)[CONFIGURATION_SCHEMA]
    text = json.dumps(schema, ensure_ascii=False, separators=(",", ":"))
    if f'"{CONFIGURATION_SCHEMA}":{text}' not in printed:
        raise ValueError(f"REL-1.2: {CONFIGURATION_SCHEMA} is not what `ceyx schema` prints")
    return text.encode("utf-8")


def tar_gz(entries, commit_time):
    """Return the bytes of a compressed tar of the entries `(name, content, mode)`."""
    raw = io.BytesIO()
    with tarfile.open(fileobj=raw, mode="w", format=tarfile.USTAR_FORMAT) as archive:
        for name, content, mode in entries:
            header = tarfile.TarInfo(name)
            header.size, header.mode, header.mtime = len(content), mode, commit_time
            archive.addfile(header, io.BytesIO(content))
    return gzip.compress(raw.getvalue(), compresslevel=9, mtime=0)


def zip_file(entries, commit_time):
    """Return the bytes of a zip of the entries `(name, content, mode)`."""
    raw = io.BytesIO()
    with zipfile.ZipFile(raw, mode="w", compression=zipfile.ZIP_DEFLATED) as archive:
        for name, content, mode in entries:
            header = zipfile.ZipInfo(name, date_time=time.gmtime(commit_time)[:6])
            header.create_system = UNIX
            header.external_attr = (REGULAR_FILE | mode) << 16
            header.compress_type = zipfile.ZIP_DEFLATED
            archive.writestr(header, content)
    return raw.getvalue()


def archive(platform, entries, commit_time):
    """Return the bytes of the archive of `platform`."""
    write = zip_file if platform.is_windows else tar_gz
    return write(entries, commit_time)


def printed_schemas(program):
    """Return what `ceyx schema` prints; raise ValueError when it fails."""
    result = subprocess.run([str(pathlib.Path(program).resolve()), "schema"], capture_output=True,
                            check=False)
    if result.returncode != 0:
        raise ValueError(f"REL-1.2: `ceyx schema` ended with {result.returncode}")
    return result.stdout.decode("utf-8")


def package(platform, program, browser, output):
    """Write the archive of `platform` and its bill of materials to the folder `output`."""
    workspace = tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))
    about = workspace["workspace"]["package"]
    commit_time = int(components.output_of(["git", "-C", str(ROOT), "log", "-1", "--format=%ct"]))
    found = sorted([*components.program_components(platform.target),
                    *components.read_components(browser)], key=components.order)
    entries = [
        ("LICENSE", (ROOT / "LICENSE").read_bytes(), FILE_MODE),
        ("NOTICES", notices(about["version"], platform, found).encode("utf-8"), FILE_MODE),
        (platform.program, pathlib.Path(program).read_bytes(), PROGRAM_MODE),
        (CONFIGURATION_SCHEMA, configuration_schema(printed_schemas(program)), FILE_MODE),
    ]
    folder = pathlib.Path(output)
    folder.mkdir(parents=True, exist_ok=True)
    (folder / platforms.archive_name(about["version"], platform)).write_bytes(
        archive(platform, entries, commit_time))
    bill = bill_of_materials.archive_bill(about["version"], about["license"], found)
    (folder / platforms.bill_name(about["version"], platform)).write_bytes(bill.encode("utf-8"))


def main():
    """Write the files of the platform the arguments name."""
    parser = argparse.ArgumentParser(description="The archive of one platform of ceyx.")
    parser.add_argument("--platform", required=True, choices=sorted(platforms.BY_IDENTIFIER))
    parser.add_argument("--program", required=True)
    parser.add_argument("--browser", required=True)
    parser.add_argument("--output", required=True)
    arguments = parser.parse_args()
    try:
        package(platforms.BY_IDENTIFIER[arguments.platform], arguments.program, arguments.browser,
                arguments.output)
    except ValueError as error:
        print(error)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
