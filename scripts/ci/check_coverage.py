#!/usr/bin/env python3
"""The check `coverage` (TST-1.9): each crate of the server and each module of the browser
application at or over its floor of `coverage-floors.toml`, and floors that only rise.

The server is measured by `cargo llvm-cov --json --summary-only` (lines and regions; branches are
not measured on the stable toolchain), the browser application by the `json-summary` reporter
of Vitest with V8 (lines and branches). A crate is a folder of `crates/`; a module of the
browser application is a folder of `browser/src/`, or a file directly in it. A part with nothing
to measure is at 100 %. The check fails when a measured part has no floor, when a floor names a
part that was not measured, when a floor does not hold exactly its two measures from 0 to 100,
when a part is under its floor, and, with `--base`, when a floor of `coverage-floors.toml` at
that revision was lowered or removed.

Usage: python3 scripts/ci/check_coverage.py [--root ROOT] [--base REVISION] SERVER BROWSER
"""
import argparse
import json
import math
import pathlib
import subprocess
import sys
import tomllib
from fractions import Fraction

from repository_files import report, repository_root

RULE = "TST-1.9"
FLOORS_FILE = "coverage-floors.toml"
MEASURES = {"server": ("lines", "regions"), "browser": ("lines", "branches")}


def server_measures(llvm_report, root):
    """Return, for each crate, the (covered, count) of its lines and of its regions."""
    measures = {}
    for file in llvm_report["data"][0]["files"]:
        parts = relative_parts(file["filename"], root)
        if len(parts) < 3 or parts[0] != "crates":
            continue
        summary = file["summary"]
        add(measures, parts[1], {name: (summary[name]["covered"], summary[name]["count"])
                                 for name in MEASURES["server"]})
    return measures


def browser_measures(summary, root):
    """Return, for each module, the (covered, total) of its lines and of its branches."""
    measures = {}
    for path, entry in summary.items():
        if path == "total":
            continue
        parts = relative_parts(path, root)
        if len(parts) < 3 or parts[:2] != ("browser", "src"):
            continue
        add(measures, parts[2], {name: (entry[name]["covered"], entry[name]["total"])
                                 for name in MEASURES["browser"]})
    return measures


def relative_parts(path, root):
    """Return the parts of `path` relative to `root`, or none when it is outside `root`."""
    try:
        return pathlib.Path(path).resolve().relative_to(pathlib.Path(root).resolve()).parts
    except ValueError:
        return ()


def add(measures, part, counts):
    """Add the counts of one file to the measures of `part`."""
    totals = measures.setdefault(part, {name: (0, 0) for name in counts})
    for name, (covered, count) in counts.items():
        totals[name] = (totals[name][0] + covered, totals[name][1] + count)


def find_problems(server, browser, floors, base_floors):
    """Return one line per problem of the measures `server` and `browser` against `floors`,
    and of `floors` against `base_floors` (None when there are no earlier floors)."""
    problems = []
    for side, measures in (("server", server), ("browser", browser)):
        side_floors = floors.get(side, {})
        for part in sorted(set(measures) | set(side_floors)):
            problems += part_problems(side, part, measures.get(part), side_floors.get(part))
    if base_floors is not None:
        problems += lowered_floors(floors, base_floors)
    return problems


def part_problems(side, part, measure, floor):
    """Return the problems of one crate or module: its floor, then each of its measures."""
    if floor is None:
        return [f"{RULE}: {side} {part}: no floor in {FLOORS_FILE}"]
    if measure is None:
        return [f"{RULE}: {side} {part}: a floor, but nothing measured"]
    names = MEASURES[side]
    if not valid_floor(floor, names):
        return [f"{RULE}: {side} {part}: a floor holds exactly {names[0]} and {names[1]}, "
                "each from 0 to 100"]
    problems = []
    for name in names:
        covered, count = measure[name]
        percent = Fraction(100) if count == 0 else Fraction(100 * covered, count)
        if percent < Fraction(str(floor[name])):
            shown = math.floor(percent * 1000) / 1000
            problems.append(f"{RULE}: {side} {part}: {name} {shown:.3f} % ({covered} of {count}), "
                            f"under its floor of {floor[name]} %")
    return problems


def valid_floor(floor, names):
    """Tell whether `floor` holds exactly the measures `names`, each a number from 0 to 100."""
    if not isinstance(floor, dict) or set(floor) != set(names):
        return False
    return all(isinstance(floor[name], (int, float)) and not isinstance(floor[name], bool)
               and 0 <= floor[name] <= 100 for name in names)


def lowered_floors(floors, base_floors):
    """Return one line per floor of `base_floors` that `floors` lowers or removes."""
    problems = []
    for side in MEASURES:
        side_floors = floors.get(side, {})
        for part, base in sorted(base_floors.get(side, {}).items()):
            floor = side_floors.get(part)
            if floor is None:
                problems.append(f"{RULE}: {side} {part}: floor removed")
                continue
            for name in MEASURES[side]:
                before, after = base.get(name), floor.get(name) if isinstance(floor, dict) else None
                if isinstance(before, (int, float)) and isinstance(after, (int, float)) \
                        and Fraction(str(after)) < Fraction(str(before)):
                    problems.append(f"{RULE}: {side} {part}: floor of {name} lowered from "
                                    f"{before} to {after}")
    return problems


def base_floors_at(root, revision):
    """Return the floors of `coverage-floors.toml` at `revision`, or None when that revision has
    no such file. Raises `LookupError` when `revision` does not exist."""
    def git(*arguments):
        return subprocess.run(["git", "-C", str(root), *arguments], capture_output=True,
                              text=True, check=False)
    if git("rev-parse", "--verify", "--quiet", f"{revision}^{{commit}}").returncode != 0:
        raise LookupError(revision)
    shown = git("show", f"{revision}:{FLOORS_FILE}")
    return tomllib.loads(shown.stdout) if shown.returncode == 0 else None


def main(arguments):
    """Run the check on the two reports named in `arguments`; return the exit status."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--root", default=str(repository_root()))
    parser.add_argument("--base")
    parser.add_argument("server")
    parser.add_argument("browser")
    options = parser.parse_args(arguments)
    root = pathlib.Path(options.root)
    floors = tomllib.loads((root / FLOORS_FILE).read_text(encoding="utf-8"))
    base = None
    if options.base is not None:
        try:
            base = base_floors_at(root, options.base)
        except LookupError:
            return report([f"{RULE}: the revision {options.base} does not exist"])
    server = server_measures(json.loads(pathlib.Path(options.server).read_text("utf-8")), root)
    browser = browser_measures(json.loads(pathlib.Path(options.browser).read_text("utf-8")), root)
    return report(find_problems(server, browser, floors, base))


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
