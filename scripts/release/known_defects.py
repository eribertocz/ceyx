#!/usr/bin/env python3
"""No release with a known defect (CIN-4.2): `records/defects.json` has no line.

Each line of that file is an open defect: a measurement over its bound, with its issue (PRF-8.6).
It names each one and stops the release before anything is built; a file that cannot be read stops
it too. With `--rehearsal`, for a pull request, the defects are listed in the summary of the run,
which goes on.

Usage: python3 scripts/release/known_defects.py [--rehearsal]
"""
import argparse
import pathlib
import sys

FOLDER = pathlib.Path(__file__).resolve().parent
sys.path[:0] = [str(FOLDER), str(FOLDER.parent / "ci")]

import check_records  # noqa: E402  (after the path of scripts/ci)
from rehearsal import write_notes  # noqa: E402


def lines_of(root):
    """Return one line for each known defect of the repository at `root`, by name.

    Raises RecordsError when the file cannot be read.
    """
    return [f"CIN-4.2: the known defect {name} (#{defect['issue']}) in {check_records.DEFECTS}"
            for name, defect in sorted(check_records.read_defects(root).items())]


def run(root, rehearsal):
    """Print or note each known defect of the repository at `root`; return the status."""
    try:
        lines = lines_of(root)
    except check_records.RecordsError as error:
        print(f"CIN-4.2: {error}")
        return 1
    if rehearsal:
        write_notes([f"{line}; a tag stops here until it is repaired" for line in lines])
        return 0
    for line in lines:
        print(line)
    return 1 if lines else 0


def main():
    """Read the known defects of this repository."""
    parser = argparse.ArgumentParser(description="The known defects of a version of ceyx.")
    parser.add_argument("--rehearsal", action="store_true")
    return run(FOLDER.parent.parent, parser.parse_args().rehearsal)


if __name__ == "__main__":
    sys.exit(main())
