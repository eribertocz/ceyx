#!/usr/bin/env python3
"""The records (PRF-8): what Ceyx measured best of itself, in `records/records.json`, and its
page `records/README.md`, written from it.

    check_records.py show FILE           each value of FILE beside its record; fails only when
                                         one was not measured (`just records`, PRF-8.2)
    check_records.py compare RUN FILE    fails when a value is worse than its record allows
                                         (PRF-8.3): a count more than 1 % worse than its record,
                                         a time of the server more than 15 % worse than that of the
                                         reference in the same run; over its bound, unless
                                         `records/defects.json` names the open defect (PRF-8.6),
                                         and even then when a count is more than 15 % worse than
                                         the value the defect was found with; without a record;
                                         not measured; or when the page is not the one of the
                                         records
    check_records.py reference           prints the commit of the reference: the one every time of
                                         the server has in the records
    check_records.py page                fails when the page is not the one of the records
    check_records.py write-page          writes the page
    check_records.py propose FILE --commit COMMIT --day DAY --machine MACHINE
                                         puts each better count of FILE, and each without a
                                         record, in the records, and all the times of the server
                                         when one is better than that of the reference; writes the
                                         page

FILE is what the program of `records_catalog.py` printed: a line `<name> <value> <unit> runs
<value>...` for each measurement, and for each time of the reference one whose name starts with
`reference.`. RUN is `counts`, for the records a pull request compares, or `night`, for all those of
the server; the suite of the browser compares its own (`browser/tests/speed/records.ts`), where no
Python is. A value is never measured again to pass (PRF-7.6).
"""
import argparse
import json
import math
import re
import sys

from records_catalog import (CATALOG, COUNTS, DEFECTS_HEAD, FIXED_WORK, PAGE_HEAD, PROGRAM,
                             REFERENCE)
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
LOWER = "lower"
LINE = re.compile(r"^([a-z0-9_.]+) ([0-9]+\.[0-9]+) ([a-z]+) runs((?: [0-9]+\.[0-9]+)+)$")
FIELDS = ("name", "rule", "unit", "better", "data", "program", "arguments", "machine", "value",
          "commit", "day")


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
    """Tell whether `value` is what the defect `name` keeps of the fixed work of the browser: its
    time when it depends on the speed of the machine, and nothing when it does not. The server has
    none: its times are compared with those of the reference."""
    if not name.startswith("browser.") or TIMED.search(name) is None:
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
                or not is_number(value)):
            raise RecordsError(f"{RECORDS}: {name} does not hold what the catalog says")
        records[name] = record
    if len(commits_of_times(records)) > 1:
        raise RecordsError(f"{RECORDS}: the times of the server are not all of one commit, the"
                           " reference")
    return records


def commits_of_times(records):
    """Return the commits the times of the server have in `records`."""
    return {records[entry.name]["commit"] for entry in CATALOG
            if entry.is_time and entry.name in records}


def reference_of(root):
    """Return the commit of the reference (PRF-8.3)."""
    commits = commits_of_times(read_records(root))
    if not commits:
        raise RecordsError(f"{RECORDS}: no time of the server names the commit of the reference")
    return commits.pop()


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


def worse(value, best, tolerance):
    """Tell whether `value` is worse than `best` by more than `tolerance`."""
    return value > best * (1 + tolerance)


def change_of(value, best):
    """Return how much worse `value` is than `best`, as a part of it."""
    return (value - best) / best if best else 0.0


def beside_the_record(entry, value, record):
    """Return what the line of `value` says of its `record`, and its problem or None. A time is
    printed beside its record and never judged by it: it is of another machine."""
    if record is None:
        return ", no record", "has no record"
    best = written(record["value"], entry.unit)
    change = change_of(value, record["value"])
    said = f", record {best} ({change:+.1%})"
    allowed = VARYING_TOLERANCE if entry.varies else COUNT_TOLERANCE
    if entry.is_time or not worse(value, record["value"], allowed):
        return said, None
    return said, f"is {change:.1%} worse than its record {best}"


def beside_the_reference(entry, value, reference):
    """Return what the line of the time `value` says of that of the `reference` in the same run,
    and its problem or None."""
    if reference is None or reference[1] != entry.unit or reference[0] <= 0:
        return ", its reference not measured", "was not measured: its reference was not"
    best = written(reference[0], entry.unit)
    change = change_of(value, reference[0])
    said = f", reference {best} ({change:+.1%})"
    if not worse(value, reference[0], VARYING_TOLERANCE):
        return said, None
    return said, f"is {change:.1%} worse than the reference in this run, {best}"


def beside_the_bound(entry, value, defect):
    """Return what the line of `value` says of its bound, and its problem or None."""
    if entry.bound is None or value <= entry.bound:
        return "", None
    bound = written(entry.bound, entry.unit)
    said = f", over its bound {bound}"
    if defect is None:
        return said, f"is over its bound {bound}"
    found = written(defect["value"], entry.unit)
    said += f" (defect #{defect['issue']}, found at {found})"
    if entry.is_time or not worse(value, defect["value"], VARYING_TOLERANCE):
        return said, None
    return said, f"is more than 15 % worse than its open defect, {found}"


def judge(entry, measured, reference, record, defect):
    """Return the line of one measurement, and why it fails, or None. `reference` is what was
    measured of the reference, or None for a run that measures none."""
    if measured is None:
        return f"{entry.name}: not measured", f"{entry.name} was not measured"
    value, unit = measured
    if unit != entry.unit:
        return f"{entry.name}: in {unit}", f"{entry.name} was measured in {unit}, not {entry.unit}"
    found = [beside_the_record(entry, value, record), beside_the_bound(entry, value, defect)]
    if entry.is_time and reference is not None:
        found.insert(1, beside_the_reference(entry, value, reference.get(entry.name)))
    line = f"{entry.name}: {written(value, unit)}" + "".join(said for said, _ in found)
    problems = [problem for _, problem in found if problem]
    return line, f"{entry.name} {' and '.join(problems)}" if problems else None


def references_of(measurements):
    """Return what was measured of the reference among `measurements`, by the name of the record."""
    return {name.removeprefix(REFERENCE): measured for name, measured in measurements.items()
            if name.startswith(REFERENCE)}


def compare(root, run, text, output):
    """Print each value of `text` beside its record, and each time beside that of the reference;
    return the problems of `run`. Only `night` needs the reference."""
    records, defects = read_records(root), read_defects(root)
    measurements = read_measurements(text)
    references = references_of(measurements)
    if run == NIGHT and not references:
        return [f"{RULE}: the reference was not measured, so no time of the server is compared"]
    problems = []
    for entry in entries_of(run):
        line, problem = judge(entry, measurements.get(entry.name),
                              references if references else None, records.get(entry.name),
                              defects.get(entry.name))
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


def moves_the_reference(measurements, records):
    """Tell whether the times of `measurements` take the place of those of `records`, all of them:
    when a time has no record; or when one is better than that of the reference in the same run by
    more than what it may be worse, for two runs of one program differ too, and none is worse."""
    entries = [entry for entry in CATALOG if entry.is_time]
    if any(measurements.get(entry.name, (None, None))[1] != entry.unit for entry in entries):
        return False
    if any(entry.name not in records for entry in entries):
        return True
    references = references_of(measurements)
    if any(entry.name not in references for entry in entries):
        return False
    pairs = [(measurements[entry.name][0], references[entry.name][0]) for entry in entries]
    return (any(value < best * (1 - VARYING_TOLERANCE) for value, best in pairs)
            and not any(worse(value, best, VARYING_TOLERANCE) for value, best in pairs))


def propose(root, text, commit, day, machine):
    """Put what is better in `text`, and each count without a record, in the records of `root`."""
    records = read_records(root)
    measurements = read_measurements(text)
    moves = moves_the_reference(measurements, records)
    for entry in CATALOG:
        value, unit = measurements.get(entry.name, (None, None))
        best = records.get(entry.name)
        if unit != entry.unit:
            continue
        if moves if entry.is_time else best is None or value < best["value"]:
            records[entry.name] = {**facts(entry), "machine": machine, "value": value,
                                   "commit": commit, "day": day}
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
    commands.add_parser("reference")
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
        elif asked.command == "reference":
            print(reference_of(root), file=output)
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
