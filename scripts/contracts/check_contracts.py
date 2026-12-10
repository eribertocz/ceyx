#!/usr/bin/env python3
"""The check `contracts`: the schemas, examples and test kit of `contracts/` (CON-1.1, CON-1.9,
CON-1.11, CON-1.16).

It prints one line per problem, naming the rule, and exits 1 when there is any; otherwise it
prints `contracts: ok` and exits 0. It reads only files of the repository: no network, no git.

    python3 scripts/contracts/check_contracts.py [--root <repository>]
"""

import argparse
import sys
from pathlib import Path

from documents import example_problems, test_kit_problems
from field_tables import registry_codes, table_problems
from schemas import load_schemas

REPOSITORY = Path(__file__).resolve().parents[2]


def find_problems(root: Path):
    """Returns every problem of `contracts/` under `root`, one line each."""
    loaded = load_schemas(root)
    problems = list(loaded.problems)
    problems += example_problems(root, loaded.by_contract, loaded.registry)
    try:
        codes = registry_codes(root)
    except OSError as error:
        problems.append(f"CON-1.16: the registry of codes cannot be read ({error})")
        codes = set()
    problems += test_kit_problems(root, loaded.by_contract, loaded.registry, codes)
    problems += table_problems(root, loaded.by_contract)
    return problems


def main(arguments):
    """Runs the check and returns the exit status."""
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--root", type=Path, default=REPOSITORY, help="the repository to check")
    options = parser.parse_args(arguments)
    problems = find_problems(options.root.resolve())
    for problem in problems:
        print(problem)
    if problems:
        return 1
    print("contracts: ok")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
