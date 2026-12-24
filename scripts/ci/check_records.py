#!/usr/bin/env python3
"""The records (PRF-8): what Ceyx measured best of itself, in `records/records.json`, and its
page `records/README.md`, written from it.

    check_records.py show FILE           each value of FILE beside its record; fails only when
                                         one was not measured (`just records`, PRF-8.2)
    check_records.py compare RUN FILE    fails when a value is worse than its record allows
                                         (PRF-8.3): a count more than 1 %, what varies from one
                                         run to another more than 15 %;
                                         both on a machine as fast as the one of the record;
                                         over its bound, unless `records/defects.json` names the
                                         open defect (PRF-8.6), and even then when it is more than
                                         15 % worse than the value the defect was found with;
                                         without a record; not measured; or when the page is not
                                         the one of the records
    check_records.py page                fails when the page is not the one of the records
    check_records.py write-page          writes the page
    check_records.py propose FILE --commit COMMIT --day DAY --machine MACHINE
                                         puts each better value of FILE, and each without a
                                         record, in the records, and writes the page

FILE is what the program of `records_catalog.py` printed: a line `<name> <value> <unit> runs
<value>...` for each measurement. RUN is `counts`, for the records a pull request compares, or
`night`, for all those of the server, with the time of the fixed work beside them; the suite of the
browser compares its own (`browser/tests/speed/records.ts`), where no Python is. A value is never
measured again to pass (PRF-7.6).
"""
import argparse
import json
import math
import re
import sys

from records_catalog import CATALOG, COUNTS, FIXED_WORK, PROGRAM
from repository_files import repository_root

RULE = "PRF-8.3"
RECORDS = "records/records.json"
PAGE = "records/README.md"
DEFECTS = "records/defects.json"
NIGHT = "night"
EVERY = "every"
# The names of what is measured in the browser against a bound alone: one exact measurement each.
# `browser/tests/speed/verdict.test.ts` checks that it is one of those made there.
BROWSER = re.compile(r"^browser\.(press|scroll|movement|growth)\.[A-Z][A-Za-z ,]*\.[a-z_]+$")
# Those that depend on the speed of the machine (`browser/tests/speed/figures.ts`).
TIMED = re.compile(r"\.(answered|longest_task|longest_frame|late_frames)$")
COUNT_TOLERANCE = 0.01
VARYING_TOLERANCE = 0.15
# How much slower than with the record the machine may be; above it nothing is judged.
SLOWEST = 1.5
LOWER = "lower"
LINE = re.compile(r"^([a-z0-9_.]+) ([0-9]+\.[0-9]+) ([a-z]+) runs((?: [0-9]+\.[0-9]+)+)$")
FIELDS = ("name", "rule", "unit", "better", "data", "program", "arguments", "machine", "value",
          "fixed_work", "commit", "day")
PAGE_HEAD = """# Records

The best value Ceyx ever had of each thing it measures of itself (PRF-8). No version is worse
than these: a count more than 1 % worse fails its pull request; a time, or the memory of the
browser, more than 15 % worse fails the night and stops a release. A better value enters by a pull request.

Every time is the median of 5 runs, and each run of requests its 95th percentile over 100
requests, asked over HTTPS of a running server that holds the index, with its store beside it.
A count is the same on every machine. A time is not, so each is kept with that of a fixed piece of
work that is not Ceyx, and a night on a slower machine allows as much more as that work took more:
at most 1.5 times, above which the night fails as not measured. The bounds are never raised by it.
The memory of the browser holds the code it compiled, which
is not the same in every run.

To repeat them all on this machine, which prints each value beside the one published here:

    just records

This page is written from `records.json` by `python3 scripts/ci/check_records.py write-page`.

"""
DEFECTS_HEAD = """
## Not reached yet

These measurements are over their bound. Each is an open defect, printed every night with its
value until it is repaired; no bound is raised for it, and it fails the night when it is more
than 15 % worse than the value here, the first one measured. No version is released while this
list has a line. The names that start with `browser.` are what a person feels, measured in the
browser by `npm --prefix browser run speed`.

"""


class RecordsError(Exception):
    """The records or a measurement cannot be read."""


def read_measurements(text):
    """Return the value and the unit of each measurement of `text`, by name."""
    found = {}
    for line in text.splitlines():
        match = LINE.match(line)
        if not match:
            continue
        name = match.group(1)
        if name in found:
            raise RecordsError(f"{name} was measured twice")
        found[name] = (float(match.group(2)), match.group(3))
    return found


def read_json(root, relative):
    """Return the JSON document at `relative` under `root`."""
    try:
        return json.loads((root / relative).read_text(encoding="utf-8"))
    except (OSError, ValueError) as error:
        raise RecordsError(f"{relative}: {error}") from error


def is_number(value):
    """Tell whether `value` is a number that can be compared."""
    return type(value) in (int, float) and math.isfinite(value)


def is_fixed_work(name, value):
    """Tell whether `value` is what the measurement `name` keeps of the fixed work: its time when
    it depends on the speed of the machine, and nothing when it does not."""
    timed = {entry.name: entry.unit == "ms" for entry in CATALOG}
    if not timed.get(name, name.startswith("browser.") and TIMED.search(name) is not None):
        return value is None
    return is_number(value) and value > 0


def read_defects(root):
    """Return each open defect, its issue and its first value, by the name of its measurement."""
    defects = read_json(root, DEFECTS)
    catalog = {entry.name for entry in CATALOG}
    for name, defect in defects.items():
        if name not in catalog and not BROWSER.match(name):
            raise RecordsError(f"{DEFECTS}: {name} is no measurement")
        if (not isinstance(defect, dict) or set(defect) != {"issue", "value", FIXED_WORK}
                or type(defect["issue"]) is not int or not is_number(defect["value"])
                or not is_fixed_work(name, defect[FIXED_WORK])):
            raise RecordsError(f"{DEFECTS}: {name} does not hold its issue, its first value and the"
                               " time of the fixed work with it")
    return defects


def read_records(root):
    """Return each record by name, after checking that it holds what the catalog says."""
    records = {}
    catalog = {entry.name: entry for entry in CATALOG}
    for record in read_json(root, RECORDS)["records"]:
        name = record.get("name")
        entry = catalog.get(name)
        if entry is None or name in records:
            raise RecordsError(f"{RECORDS}: {name} is no record of the catalog, or is twice")
        value = record.get("value")
        if (set(record) != set(FIELDS) or {**record, **facts(entry)} != record
                or not is_number(value) or not is_fixed_work(name, record[FIXED_WORK])):
            raise RecordsError(f"{RECORDS}: {name} does not hold what the catalog says")
        records[name] = record
    return records


def facts(entry):
    """Return the members of a record that `entry` gives."""
    return {"name": entry.name, "rule": entry.rule, "unit": entry.unit, "better": LOWER,
            "data": entry.data, "program": entry.program, "arguments": entry.arguments}


def written(value, unit):
    """Return `value` as a person reads it."""
    if unit == "requests":
        return f"{value:.0f}"
    if unit == "ms" and value >= 1_000:
        return f"{value / 1_000:.1f} s"
    if unit == "bytes" and value >= 1_000_000:
        return f"{value / 1_000_000:.2f} MB"
    return f"{value:.1f} {unit}"


def entries_of(run):
    """Return the entries of the catalog that `run` compares."""
    return [entry for entry in CATALOG
            if run == EVERY or entry.arguments == [COUNTS]
            or run == NIGHT and entry.program == PROGRAM]


def slower(kept, fixed_work):
    """Return how many times slower than with `kept`, a record or a defect, the machine is by its
    `fixed_work`: never less than 1, and None when it is too slow to compare."""
    if kept[FIXED_WORK] is None:
        return 1.0
    factor = max(1.0, fixed_work / kept[FIXED_WORK])
    return factor if factor <= SLOWEST else None


def judge(entry, measured, record, defects, fixed_work):
    """Return the line of one measurement, and why it fails, or None."""
    if measured is None:
        return f"{entry.name}: not measured", f"{entry.name} was not measured"
    value, unit = measured
    if unit != entry.unit:
        return f"{entry.name}: in {unit}", f"{entry.name} was measured in {unit}, not {entry.unit}"
    line = f"{entry.name}: {written(value, unit)}"
    is_over = entry.bound is not None and value > entry.bound
    defect = defects.get(entry.name) if is_over else None
    for kept in (record, defect):
        if kept is not None and slower(kept, fixed_work) is None:
            problem = (f"was not measured: the fixed work took {written(fixed_work, 'ms')}, and"
                       f" {written(kept[FIXED_WORK], 'ms')} with the value it is compared with")
            return f"{line}, on a machine too slow to compare", f"{entry.name} {problem}"
    problems = []
    if record is None:
        line += ", no record"
        problems.append("has no record")
    else:
        best = record["value"]
        change = (value - best) / best if best else 0.0
        line += f", record {written(best, unit)} ({change:+.1%})"
        allowed = VARYING_TOLERANCE if entry.varies else COUNT_TOLERANCE
        if value > best * (1 + allowed) * slower(record, fixed_work):
            problems.append(f"is {change:.1%} worse than its record {written(best, unit)}")
    if is_over:
        line += f", over its bound {written(entry.bound, unit)}"
        if defect is not None:
            found = written(defect["value"], unit)
            line += f" (defect #{defect['issue']}, found at {found})"
            if value > defect["value"] * (1 + VARYING_TOLERANCE) * slower(defect, fixed_work):
                problems.append(f"is more than 15 % worse than its open defect, {found}")
        else:
            problems.append(f"is over its bound {written(entry.bound, unit)}")
    return line, f"{entry.name} {' and '.join(problems)}" if problems else None


def fixed_work_of(measurements):
    """Return the time of the fixed work among `measurements`, in milliseconds, or None."""
    time, unit = measurements.get(FIXED_WORK, (None, None))
    return time if unit == "ms" and time > 0 else None


def compare(root, run, text, output):
    """Print each value of `text` beside its record; return the problems of `run`."""
    records, defects = read_records(root), read_defects(root)
    measurements = read_measurements(text)
    problems = []
    fixed_work = fixed_work_of(measurements)
    if run != COUNTS:
        if fixed_work is None:
            return [f"{RULE}: {FIXED_WORK} was not measured"]
        print(f"{FIXED_WORK}: {written(fixed_work, 'ms')}", file=output)
    for entry in entries_of(run):
        line, problem = judge(entry, measurements.get(entry.name), records.get(entry.name), defects,
                              fixed_work)
        print(line, file=output)
        if problem:
            problems.append(f"{RULE}: {problem}")
    return problems


def show(root, text, output):
    """Print each value of `text` beside its record; return what was not measured. The records
    are of the runner: another machine is never judged by its times (PRF-2.1)."""
    return [problem for problem in compare(root, EVERY, text, output)
            if problem.endswith("was not measured")]


def page_of(root):
    """Return the text of the page of the records of `root`."""
    records, defects = read_records(root), read_defects(root)
    lines = ["| What | Record | Bound | Data | Machine | Commit | Day |",
             "|---|---|---|---|---|---|---|"]
    for entry in CATALOG:
        record = records.get(entry.name)
        if record is None:
            continue
        bound = "—" if entry.bound is None else written(entry.bound, entry.unit)
        if entry.name in defects:
            bound += f", not reached: #{defects[entry.name]['issue']}"
        data = record["data"]
        size = (f"{data['items']:,} items in {data['folders']:,} folders".replace(",", " ")
                if data["items"] else "None")
        lines.append(f"| {entry.title} | {written(record['value'], entry.unit)} | {bound} | {size}"
                     f" | {record['machine']} | `{record['commit'][:7]}` | {record['day']} |")
    return PAGE_HEAD + "\n".join(lines) + "\n" + defects_of(defects)


def defects_of(defects):
    """Return the part of the page that says which bounds are not reached yet (PRF-8.6)."""
    if not defects:
        return ""
    lines = [f"- `{name}`: {defect['value']:g}, #{defect['issue']}"
             for name, defect in sorted(defects.items())]
    return DEFECTS_HEAD + "\n".join(lines) + "\n"


def page_problems(root):
    """Return the problem of a page that is not the one of the records (PRF-8.1)."""
    try:
        held = (root / PAGE).read_text(encoding="utf-8")
    except OSError:
        held = None
    if held == page_of(root):
        return []
    return [f"PRF-8.1: {PAGE} is not written from {RECORDS}:"
            " python3 scripts/ci/check_records.py write-page"]


def is_better(value, fixed_work, best):
    """Tell whether `value`, with its `fixed_work`, is better than the record `best`: less, and
    less for the speed of its machine too, so that no fast machine makes a record by itself."""
    if value >= best["value"]:
        return False
    return fixed_work is None or value / fixed_work <= best["value"] / best[FIXED_WORK]


def propose(root, text, commit, day, machine):
    """Put each better value of `text`, and each without a record, in the records of `root`."""
    records = read_records(root)
    measurements = read_measurements(text)
    for entry in CATALOG:
        measured = measurements.get(entry.name)
        best = records.get(entry.name)
        if measured is None or measured[1] != entry.unit:
            continue
        fixed_work = fixed_work_of(measurements) if entry.unit == "ms" else None
        if entry.unit == "ms" and fixed_work is None:
            raise RecordsError(f"{FIXED_WORK} was not measured")
        if best is None or is_better(measured[0], fixed_work, best):
            records[entry.name] = {**facts(entry), "machine": machine, "value": measured[0],
                                   FIXED_WORK: fixed_work, "commit": commit, "day": day}
    ordered = [{field: records[entry.name][field] for field in FIELDS}
               for entry in CATALOG if entry.name in records]
    (root / RECORDS).write_text(json.dumps({"records": ordered}, indent=2) + "\n", encoding="utf-8")
    (root / PAGE).write_text(page_of(root), encoding="utf-8")


def arguments_of(arguments):
    """Return the command and its arguments."""
    parser = argparse.ArgumentParser(description="The records (PRF-8).")
    commands = parser.add_subparsers(dest="command", required=True)
    commands.add_parser("show").add_argument("file")
    comparing = commands.add_parser("compare")
    comparing.add_argument("run", choices=(COUNTS, NIGHT))
    comparing.add_argument("file")
    commands.add_parser("page")
    commands.add_parser("write-page")
    proposing = commands.add_parser("propose")
    proposing.add_argument("file")
    for name in ("--commit", "--day", "--machine"):
        proposing.add_argument(name, required=True)
    return parser.parse_args(arguments)


def main(root, arguments, output=sys.stdout):
    """Run the command of `arguments` on the repository at `root`; return the exit status."""
    asked = arguments_of(arguments)
    try:
        if "file" in asked:
            with open(asked.file, encoding="utf-8") as file:
                text = file.read()
        problems = []
        if asked.command == "show":
            problems = show(root, text, output)
        elif asked.command == "compare":
            problems = compare(root, asked.run, text, output) + page_problems(root)
        elif asked.command == "page":
            problems = page_problems(root)
        elif asked.command == "write-page":
            (root / PAGE).write_text(page_of(root), encoding="utf-8")
        else:
            propose(root, text, asked.commit, asked.day, asked.machine)
    except (OSError, RecordsError) as error:
        problems = [f"{RULE}: {error}"]
    for problem in problems:
        print(problem, file=output)
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main(repository_root(), sys.argv[1:]))
