#!/usr/bin/env python3
"""The weights of the eight parts of `full-matrix end-to-end` (CIN-3.18), from measured times.

Playwright cuts its ordered list of cases into consecutive parts: of equal numbers of cases, or in
proportion to the weights of `PWTEST_SHARD_WEIGHTS`. A case in one browser takes several times what
it takes in another, so equal numbers give parts that end far from each other. This script reads
the logs of the eight parts of one or more runs, takes the time of each case, the mean of the runs,
and prints the cases of each part that give all eight the same time: the value of
`PWTEST_SHARD_WEIGHTS` in the workflow of those runs, `ci.yml` or `full-matrix.yml`, which stays
right while the cases of the browsers grow together. Every case still runs once, whatever the weights are.

Usage: python3 scripts/ci/end_to_end_parts.py <log of part 1> ... <log of part 8> [the eight logs
       of another run of the same cases ...]
"""
import re
import sys

PARTS = 8
UNITS = {"ms": 0.001, "s": 1.0, "m": 60.0}
# A line of the list reporter: mark, number, [project], file, title and time.
CASE = re.compile(r"\s\S\s+\d+ \[([^\]]+)\] › .+ \(([0-9.]+)(ms|s|m)\)\s*$")
# Every part runs it before its own cases, so it is of none (`matrix.ts`).
SETUP = "icons"


def seconds_of(text):
    """Return the time of each case of the log of a part, in its order."""
    found = (CASE.search(line) for line in text.splitlines())
    return [float(case[2]) * UNITS[case[3]] for case in found if case and case[1] != SETUP]


def mean_of(runs):
    """Return the mean time of each case of `runs`, each the times of the same cases.

    Raises ValueError when the runs do not hold the same number of cases, or hold none.
    """
    if not runs or not runs[0] or len({len(run) for run in runs}) != 1:
        raise ValueError("CIN-3.18: the logs do not hold the same cases")
    return [sum(times) / len(times) for times in zip(*runs)]


def weights_of(seconds, parts=PARTS):
    """Return the number of consecutive cases of each part that share out the time equally."""
    share = sum(seconds) / parts
    counts = [0] * parts
    before = 0.0
    for time in seconds:
        counts[min(int((before + time / 2) / share), parts - 1)] += 1
        before += time
    return counts


def main(paths):
    """Print the weights that the logs at `paths` give."""
    if not paths or len(paths) % PARTS:
        print("usage: end_to_end_parts.py <the logs of the eight parts of a run> ...")
        return 2
    times = []
    for path in paths:
        with open(path, encoding="utf-8") as file:
            times.append(seconds_of(file.read()))
    runs = [sum(times[start:start + PARTS], []) for start in range(0, len(times), PARTS)]
    try:
        weights = weights_of(mean_of(runs))
    except ValueError as error:
        print(error)
        return 1
    print(":".join(str(weight) for weight in weights))
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
