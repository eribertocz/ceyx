#!/usr/bin/env python3
"""The budgets of speed (PRF-7): the counts of a pull request (`just speed-budgets`, PRF-7.2) and
the times of the night (`just speed-absolute`, PRF-7.3).

    check_speed.py machine                 prints which reference machine this one is, or why it
                                           is none (PRF-2.1)
    check_speed.py count PROGRAM FOLDER    counts under Callgrind the instructions of each work of
                                           PROGRAM, `crates/ceyx/examples/speed`, on the
                                           definitions in FOLDER, and prints them
    check_speed.py compare counts FILE     fails when a count of FILE is more than 10 % over its
                                           committed value, has none, or was not measured
    check_speed.py compare absolute FILE   fails when a time of FILE is over its budget or was not
                                           measured; on a machine that is not the reference one it
                                           prints every value, says so and fails nothing
    check_speed.py write-counts FILE       puts the counts of FILE in the place of the committed
                                           ones, which only the maintainer approves (PRF-7.6)

FILE holds a line `<name> <value> <unit> runs <value>...` for each measurement. A value is
measured once and judged as it is: there is no way here to measure it again (PRF-7.6, TST-1.3).
"""
import argparse
import dataclasses
import json
import os
import pathlib
import re
import subprocess
import sys
import tempfile
import tomllib

from repository_files import repository_root

COUNTS_FILE = "perf/counts/instructions.json"
MACHINES_FILE = "perf/reference-machine.toml"
NOT_REFERENCE = "not on the reference machine"
COUNT_RULE = "PRF-7.2"
TIME_RULE = "PRF-7.3"
COUNT_TOLERANCE_PERCENT = 10
SERVER = "reference_server"
COMPUTER = "reference_computer"
INSTRUCTIONS = "instructions"
LINE = re.compile(r"^([a-z0-9_.]+) ([0-9]+(?:\.[0-9]+)?) ([a-z]+) runs((?: [0-9]+(?:\.[0-9]+)?)+)$")
COLLECTED = re.compile(r"^==[0-9]+== Collected : ([0-9]+)$", re.MULTILINE)


class SpeedError(Exception):
    """A measurement or a committed value cannot be read."""


@dataclasses.dataclass(frozen=True)
class Count:
    """A count of instructions: its name, the work of the program, its definition and the function
    that holds the work."""

    name: str
    work: str
    definition: str
    function: str


@dataclasses.dataclass(frozen=True)
class Budget:
    """An absolute budget: its name, its rule, its unit, its bound and its reference machine."""

    name: str
    rule: str
    unit: str
    bound: float
    machine: str


# PRF-7.2: what is counted. The issue that builds a work adds its line, its function in
# `crates/ceyx/examples/speed` and its committed count.
COUNTS = (
    Count("canonical_form.dashboard_a", "canonical_form", "dashboard_a.json",
          "counted_canonical_form"),
    Count("canonical_form.dashboard_b", "canonical_form", "dashboard_b.json",
          "counted_canonical_form"),
    Count("planner.dashboard_a", "planner", "dashboard_a.json", "counted_plan"),
    Count("planner.dashboard_b", "planner", "dashboard_b.json", "counted_plan"),
    # Over 10 000 rows, the most of PRF-3.4: the definition has no part in it.
    Count("context_calculations.most_rows", "context_calculations", "dashboard_a.json",
          "counted_calculations"),
)

# PRF-7.3: what is judged on a reference machine. The issue that builds what a row of PRF-1.2
# measures adds its line here and its measurement to `perf/measure`.
BUDGETS = (
    # PRF-2.12: the laboratory answers in 0 ms, so that a budget measures Ceyx.
    Budget("laboratory.answer", "PRF-2.12", "ms", 1.0, SERVER),
    Budget("viewing.query_added", "PRF-1.5", "ms", 50.0, SERVER),
    Budget("fingerprint.row_and_core", "PRF-1.6", "us", 60.0, SERVER),
)


@dataclasses.dataclass(frozen=True)
class Machine:
    """The machine this runs on: the image of its runner, its processor and its cores."""

    image_os: str
    processor: str
    cores: int


def this_machine(environment=os.environ, processors=pathlib.Path("/proc/cpuinfo")):
    """Return the machine this runs on. One that is no hosted runner has no image."""
    is_hosted = environment.get("RUNNER_ENVIRONMENT") == "github-hosted"
    image = environment.get("ImageOS", "") if is_hosted else ""
    try:
        text = processors.read_text(encoding="utf-8")
    except OSError:
        text = ""
    names = re.findall(r"^model name\s*:\s*(.+?)\s*$", text, re.MULTILINE)
    return Machine(image, names[0] if names else "", len(names))


def read_machines(root):
    """Return the reference machines of `perf/reference-machine.toml`."""
    try:
        return tomllib.loads((root / MACHINES_FILE).read_text(encoding="utf-8"))
    except (OSError, tomllib.TOMLDecodeError) as error:
        raise SpeedError(f"{MACHINES_FILE}: {error}") from error


def difference_from(machine, reference):
    """Return why `machine` is not the `reference` machine, or None when it is."""
    if not reference.get("is_available"):
        return "no runner of today is that machine"
    if machine.image_os != reference["image_os"]:
        return f"it is no runner {reference['runner']}"
    if machine.cores != reference["cores"]:
        return f"it has {machine.cores} cores, not {reference['cores']}"
    if machine.processor not in reference["processors"]:
        return f"its processor is {machine.processor}"
    return None


def describe_machine(machines, machine):
    """Return the lines that say of each reference machine whether `machine` is it."""
    lines = []
    for name in (SERVER, COMPUTER):
        difference = difference_from(machine, machines[name])
        lines.append(f"{name}: this machine" if difference is None
                     else f"{name}: {NOT_REFERENCE}: {difference}")
    return lines


def read_measurements(text):
    """Return the value and the unit of each measurement of `text`, by name."""
    found = {}
    for line in text.splitlines():
        match = LINE.match(line)
        if not match:
            continue
        name = match.group(1)
        if name in found:
            raise SpeedError(f"{name} was measured twice")
        found[name] = (float(match.group(2)), match.group(3))
    return found


def read_counts(root):
    """Return the committed count of each name."""
    try:
        counts = json.loads((root / COUNTS_FILE).read_text(encoding="utf-8"))
    except (OSError, ValueError) as error:
        raise SpeedError(f"{COUNTS_FILE}: {error}") from error
    if not isinstance(counts, dict) or any(type(value) is not int or value <= 0
                                           for value in counts.values()):
        raise SpeedError(f"{COUNTS_FILE}: it does not hold a positive integer for each name")
    return counts


def measured_in(measurements, name, unit):
    """Return the value of `name` in `measurements`, or None when it is not there in `unit`."""
    value, found = measurements.get(name, (None, None))
    return value if found == unit else None


def compare_counts(root, text, output):
    """Print each count of `text` beside its committed value, and return the problems."""
    committed = read_counts(root)
    measurements = read_measurements(text)
    problems = [f"{COUNT_RULE}: {COUNTS_FILE} has {name}, which nothing counts"
                for name in sorted(committed.keys() - {count.name for count in COUNTS})]
    for count in COUNTS:
        value = measured_in(measurements, count.name, INSTRUCTIONS)
        base = committed.get(count.name)
        if value is None:
            problems.append(f"{COUNT_RULE}: {count.name} was not measured")
            continue
        if base is None:
            print(f"{count.name}: {value:.0f} instructions, none committed", file=output)
            problems.append(f"{COUNT_RULE}: {count.name} has no committed count")
            continue
        change = (value - base) / base
        print(f"{count.name}: {value:.0f} instructions, committed {base} ({change:+.1%})",
              file=output)
        # In integers, so that 10 % exactly passes.
        if value * 100 > base * (100 + COUNT_TOLERANCE_PERCENT):
            problems.append(f"{COUNT_RULE}: {count.name} is {change:.1%} over its committed count"
                            f" {base}, more than {COUNT_TOLERANCE_PERCENT} %")
    return problems


def compare_absolute(root, machine, text, output):
    """Print each time of `text` beside its budget, and return the problems of those whose
    reference machine is `machine`. One measured on another machine is printed so and judged
    nothing (PRF-2.1), a missing one included."""
    machines = read_machines(root)
    measurements = read_measurements(text)
    problems = []
    for budget in BUDGETS:
        value = measured_in(measurements, budget.name, budget.unit)
        difference = difference_from(machine, machines[budget.machine])
        said = "not measured" if value is None else f"{value:.3f} {budget.unit}"
        line = f"{budget.name}: {said}, budget {budget.bound:g} {budget.unit} ({budget.rule})"
        if difference is not None:
            print(f"{line}, {NOT_REFERENCE}: {difference}", file=output)
            continue
        print(line, file=output)
        if value is None:
            problems.append(f"{TIME_RULE}: {budget.name} was not measured")
        elif value > budget.bound:
            problems.append(f"{TIME_RULE}: {budget.name} took {said}, over its budget"
                            f" {budget.bound:g} {budget.unit} ({budget.rule})")
    return problems


def count_instructions(program, folder, output):
    """Print the instructions of each work of `program` on the definitions of `folder`."""
    for count in COUNTS:
        with tempfile.TemporaryDirectory() as scratch:
            command = ["valgrind", "--tool=callgrind",
                       f"--callgrind-out-file={os.path.join(scratch, 'callgrind.out')}",
                       "--collect-atstart=no", f"--toggle-collect=*{count.function}*",
                       program, count.work, os.path.join(folder, count.definition)]
            try:
                run = subprocess.run(command, capture_output=True, text=True, check=False)
            except FileNotFoundError as error:
                raise SpeedError("the counts need `valgrind`, which is not installed") from error
        collected = COLLECTED.search(run.stderr)
        if run.returncode != 0 or collected is None or int(collected.group(1)) == 0:
            raise SpeedError(f"{count.name} could not be counted:\n{run.stderr.strip()}")
        instructions = collected.group(1)
        print(f"{count.name} {instructions} {INSTRUCTIONS} runs {instructions}", file=output)


def write_counts(root, text):
    """Put every count of `text` in the place of the committed ones."""
    measurements = read_measurements(text)
    counts = {}
    for count in COUNTS:
        value = measured_in(measurements, count.name, INSTRUCTIONS)
        if value is None:
            raise SpeedError(f"{count.name} was not measured")
        counts[count.name] = int(value)
    path = root / COUNTS_FILE
    path.write_text(json.dumps(counts, indent=2) + "\n", encoding="utf-8")


def arguments_of(arguments):
    """Return the command and its arguments."""
    parser = argparse.ArgumentParser(description="The budgets of speed (PRF-7).")
    commands = parser.add_subparsers(dest="command", required=True)
    commands.add_parser("machine")
    counting = commands.add_parser("count")
    counting.add_argument("program")
    counting.add_argument("folder")
    comparing = commands.add_parser("compare")
    comparing.add_argument("kind", choices=("counts", "absolute"))
    comparing.add_argument("file")
    commands.add_parser("write-counts").add_argument("file")
    return parser.parse_args(arguments)


def main(root, arguments, output=sys.stdout, machine=None):
    """Run the command of `arguments` on the repository at `root`; return the exit status."""
    asked = arguments_of(arguments)
    machine = machine or this_machine()
    problems = []
    try:
        text = pathlib.Path(asked.file).read_text(encoding="utf-8") if "file" in asked else ""
        if asked.command == "machine":
            print("\n".join(describe_machine(read_machines(root), machine)), file=output)
        elif asked.command == "count":
            count_instructions(asked.program, asked.folder, output)
        elif asked.command == "write-counts":
            write_counts(root, text)
        elif asked.kind == "counts":
            problems = compare_counts(root, text, output)
        else:
            problems = compare_absolute(root, machine, text, output)
    except (OSError, SpeedError) as error:
        problems = [f"PRF-7.1: {error}"]
    for problem in problems:
        print(problem, file=output)
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main(repository_root(), sys.argv[1:]))
