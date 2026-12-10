#!/usr/bin/env python3
"""The check `dependency-graph` (ENG-2.1, ENG-2.2): the order of the modules.

Reads `architecture/order.toml`, the tables of 8.5 and 8.6 of
`spec/architecture/architecture.md` and the graph of the workspace given by
`cargo metadata --format-version 1 --no-deps --locked`.

Fails (ENG-2.1) when a crate uses a crate with an equal or higher number; when the graph has a
cycle; when a crate has no number; when a limit of `order.toml` is broken (the doors use each
other, a crate uses the composition root); or when a limit names an unknown module. Fails
(ENG-2.2) when the order differs from the tables of the architecture.

Usage: python3 scripts/ci/check_dependency_graph.py
"""
import dataclasses
import json
import subprocess
import sys
import tomllib

from repository_files import read_text, report, repository_root

GRAPH_RULE = "ENG-2.1"
ORDER_RULE = "ENG-2.2"
CRATE_PREFIX = "ceyx-"
ORDER_FILE = "architecture/order.toml"
ARCHITECTURE_FILE = "spec/architecture/architecture.md"
TABLES = (("server", "## 8.5 "), ("browser", "## 8.6 "))


class InputError(Exception):
    """An input of the check that cannot be read, with the rule whose check needs it."""

    def __init__(self, rule, message):
        super().__init__(message)
        self.rule = rule


@dataclasses.dataclass
class Module:
    """One row of the order: the number, the name and the title of a module."""

    number: int
    name: str
    title: str


@dataclasses.dataclass
class Order:
    """The order of the modules and its further limits (`architecture/order.toml`)."""

    server: list
    browser: list
    server_doors_independent: list
    server_only: list
    browser_only: list
    composition_root: str


def find_problems(root):
    """Return one line per problem found in the repository at `root`."""
    order = read_order(root)
    problems = graph_violations(order, read_graph(root))
    return problems + order_differences(order, read_text(root, ARCHITECTURE_FILE))


def text_field(table, key):
    """Return the text under `key` of a table of `order.toml`."""
    value = table.get(key)
    if not isinstance(value, str):
        raise InputError(GRAPH_RULE, f"order.toml: missing text `{key}`")
    return value


def modules_of(table, side):
    """Return the modules of the side `server` or `browser` of `order.toml`."""
    rows = table.get(side, {}).get("modules")
    if not isinstance(rows, list):
        raise InputError(GRAPH_RULE, f"order.toml: missing [{side}] modules")
    modules = []
    for row in rows:
        number = row.get("number")
        if not isinstance(number, int):
            raise InputError(GRAPH_RULE, "order.toml: missing `number`")
        modules.append(Module(number, text_field(row, "name"), text_field(row, "title")))
    return modules


def read_order(root):
    """Read `architecture/order.toml` of the repository at `root`."""
    table = tomllib.loads(read_text(root, ORDER_FILE))
    limits = table.get("limits")
    if not isinstance(limits, dict):
        raise InputError(GRAPH_RULE, "order.toml: missing [limits]")
    doors = limits.get("server_doors_independent")
    if not isinstance(doors, list):
        raise InputError(GRAPH_RULE, "order.toml: missing `server_doors_independent`")
    if not all(isinstance(door, str) for door in doors):
        raise InputError(GRAPH_RULE, "order.toml: a door is not text")
    return Order(
        server=modules_of(table, "server"),
        browser=modules_of(table, "browser"),
        server_doors_independent=list(doors),
        server_only=[
            text_field(limits, "server_only_accipiter"),
            text_field(limits, "server_only_storage"),
        ],
        browser_only=[text_field(limits, "browser_only_server")],
        composition_root=text_field(limits, "composition_root"),
    )


def module_name(crate_name):
    """Return the module of a crate: `ceyx-activity-log` is `activity_log`."""
    return crate_name.removeprefix(CRATE_PREFIX).replace("-", "_")


def read_graph(root):
    """Return the crates of the workspace and their arrows to other crates of the workspace."""
    command = ["cargo", "metadata", "--format-version", "1", "--no-deps", "--locked"]
    try:
        result = subprocess.run(command, cwd=root, capture_output=True, check=False)
    except OSError as error:
        raise InputError(GRAPH_RULE, f"cargo metadata: {error}") from error
    if result.returncode != 0:
        raise InputError(GRAPH_RULE, result.stderr.decode("utf-8", "replace").strip())
    try:
        packages = json.loads(result.stdout)["packages"]
    except (ValueError, KeyError) as error:
        raise InputError(GRAPH_RULE, f"cargo metadata: {error}") from error
    graph = {}
    for package in packages:
        graph[module_name(package["name"])] = {
            module_name(dependency["name"])
            for dependency in package["dependencies"]
            if isinstance(dependency.get("path"), str)
        }
    return graph


def graph_violations(order, graph):
    """Return the violations of the order and of its limits in the graph (ENG-2.1)."""
    numbers = {module.name: module.number for module in order.server}
    root = order.composition_root
    violations = []
    for source in sorted(graph):
        arrows = sorted(graph[source])
        if root in arrows:
            violations.append(f"`{source}` uses the composition root `{root}`")
        if source == root:
            violations += [f"crate `{target}` has no number" for target in arrows
                           if target != root and target not in numbers]
            continue
        if source not in numbers:
            violations.append(f"crate `{source}` has no number")
            continue
        violations += arrow_violations(order, numbers, source, arrows)
    violations += cycles(graph)
    violations += limit_names(order)
    return [f"{GRAPH_RULE}: {violation}" for violation in violations]


def arrow_violations(order, numbers, source, arrows):
    """Return the violations of the arrows of one numbered crate that is not the root."""
    violations = []
    doors = order.server_doors_independent
    for target in arrows:
        if target == order.composition_root:
            continue
        if target not in numbers:
            violations.append(f"crate `{target}` has no number")
        elif numbers[target] >= numbers[source]:
            violations.append(f"`{source}` ({numbers[source]}) uses `{target}`"
                              f" ({numbers[target]}), not a lower number")
        if source in doors and target in doors:
            violations.append(f"door `{source}` uses door `{target}`")
    return violations


def limit_names(order):
    """Return one message per module named by a limit and missing from its table."""
    server = {module.name for module in order.server}
    browser = {module.name for module in order.browser}
    unknown = [name for name in order.server_doors_independent + order.server_only
               if name not in server]
    unknown += [name for name in order.browser_only if name not in browser]
    return [f"limit names unknown module `{name}`" for name in unknown]


def cycles(graph):
    """Return one message per module that lies on a cycle of the graph."""
    return [f"cycle through `{start}`" for start in sorted(graph)
            if reaches(graph, start, start, set())]


def reaches(graph, source, target, seen):
    """Tell whether `target` can be reached from `source` through the arrows of the graph."""
    for following in sorted(graph.get(source, ())):
        if following == target:
            return True
        if following not in seen:
            seen.add(following)
            if reaches(graph, following, target, seen):
                return True
    return False


def table_rows(document, heading):
    """Return the rows (number and title) of the table under the heading that starts so."""
    lines = document.split("\n")
    starts = [index for index, line in enumerate(lines) if line.startswith(heading)]
    if not starts:
        raise InputError(ORDER_RULE, f"architecture.md: no section `{heading}`")
    rows = []
    for line in lines[starts[0] + 1:]:
        if line.startswith("## "):
            break
        cells = [cell.strip() for cell in line.split("|")]
        if len(cells) >= 3 and is_number(cells[1]):
            rows.append((int(cells[1]), cells[2]))
    return rows


def is_number(text):
    """Tell whether `text` is a whole number, optionally signed."""
    return text.removeprefix("-").removeprefix("+").isdigit() and text.isascii()


def written_row(row):
    """Write a row, or its absence, as the Rust check wrote it: `Some((1, "Contracts"))`."""
    if row is None:
        return "None"
    title = row[1].replace("\\", "\\\\").replace('"', '\\"')
    return f'Some(({row[0]}, "{title}"))'


def order_differences(order, document):
    """Return the differences between the order and the tables of 8.5 and 8.6 (ENG-2.2)."""
    differences = []
    for side, heading in TABLES:
        expected = table_rows(document, heading)
        actual = [(module.number, module.title) for module in getattr(order, side)]
        for row in range(max(len(expected), len(actual))):
            in_order = actual[row] if row < len(actual) else None
            in_table = expected[row] if row < len(expected) else None
            if in_order != in_table:
                differences.append(
                    f"{ORDER_RULE}: [{side}] row {row + 1}: order.toml {written_row(in_order)},"
                    f" {heading.strip()}: {written_row(in_table)}"
                )
    return differences


def main():
    """Run the check on this repository and return its exit status."""
    try:
        return report(find_problems(repository_root()))
    except InputError as error:
        return report([f"{error.rule}: {error}"])
    except (OSError, tomllib.TOMLDecodeError) as error:
        return report([f"{GRAPH_RULE}: {error}"])


if __name__ == "__main__":
    sys.exit(main())
