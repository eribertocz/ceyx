#!/usr/bin/env python3
"""The traceability table of a version (TST-1.4, CIN-4.5).

One row for each rule of `spec/coverage/<version>.md`, in its order. A rule cited by tests or
conformance cases (`rule_citations.py`) is covered by each of them: a test as
`<path>::<name>`, a case as its path, sorted and joined by `<br>`. Otherwise a rule of a prefix
of TST-1.7 is covered by the check the table of TST-1.7 names for its prefix, and a rule that
`spec/coverage/sections.md` marks `exempt` (its own row, else its section's) by the check that
row names. A rule with none of these fails the table: each is named on one line and nothing is
written. With `--rehearsal`, for a pull request, where the version is not complete yet, those rules
are listed in the summary of the run and their rows say `none yet`.

Usage: python3 scripts/release/traceability.py --version <version> --output <file> [--rehearsal]
"""
import argparse
import pathlib
import sys

FOLDER = pathlib.Path(__file__).resolve().parent
sys.path[:0] = [str(FOLDER), str(FOLDER.parent / "ci")]

import rule_citations  # noqa: E402  (after the path of scripts/ci)
from rehearsal import write_notes  # noqa: E402

TESTING = "spec/engineering/testing-and-ci.md"
SECTIONS = "spec/coverage/sections.md"
EXEMPTION_RULE = "- **TST-1.7.**"
EXEMPT = "exempt"


def prefix_checks(testing_text):
    """Return the check of each prefix of the table of TST-1.7."""
    after = testing_text.split(EXEMPTION_RULE, 1)[-1] if EXEMPTION_RULE in testing_text else ""
    prefixes = rule_citations.table_column(after, "Prefix")
    checks = rule_citations.table_column(after, "Enforced by")
    found = {}
    for cell, check in zip(prefixes, checks):
        for prefix in cell.split(","):
            found[prefix.strip()] = check
    return found


def exempt_rows(sections_text):
    """Return the check of each section or rule that `sections.md` marks `exempt`.

    Its rows are `| Section | Version | Covered by |`, the last cell only on `exempt` rows.
    """
    found = {}
    for line in sections_text.split("\n"):
        cells = [cell.strip() for cell in line.strip().strip("|").split("|")]
        if line.startswith("|") and len(cells) >= 3 and cells[1] == EXEMPT:
            found[cells[0]] = cells[2]
    return found


def citers(tree):
    """Return, for each rule, the tests and cases that cite it, as the table writes them."""
    found = {}
    for citation in rule_citations.citations(tree):
        written = citation.file
        if citation.kind == "test":
            written = f"{citation.file}::{citation.name}"
        for rule in citation.rules:
            found.setdefault(rule, set()).add(written)
    return found


def exemption(rule, checks, exempt):
    """Return the check that covers an exempt rule, or None when the rule is not exempt."""
    if rule_citations.is_exempt(rule):
        return checks.get(rule.split("-", 1)[0])
    section = rule.rsplit(".", 1)[0]
    return exempt.get(rule, exempt.get(section))


def table(tree, version):
    """Return (text of the table, rules covered by nothing) of `version`."""
    scope = tree.read(f"spec/coverage/{version}.md") or ""
    rules = [
        rule
        for cell in rule_citations.table_column(scope, rule_citations.RULES_COLUMN)
        for rule in rule_citations.RULE.findall(cell)
    ]
    cited = citers(tree)
    checks = prefix_checks(tree.read(TESTING) or "")
    exempt = exempt_rows(tree.read(SECTIONS) or "")
    lines = [f"# Traceability of {version}", "", "| Rule | Covered by |", "|---|---|"]
    uncovered = []
    for rule in dict.fromkeys(rules):
        check = exemption(rule, checks, exempt)
        if rule in cited:
            lines.append(f"| {rule} | {'<br>'.join(sorted(cited[rule]))} |")
        elif check:
            lines.append(f"| {rule} | exempt: {check} |")
        else:
            uncovered.append(rule)
            lines.append(f"| {rule} | none yet |")
    return "\n".join(lines) + "\n", uncovered


def run(root, version, output, rehearsal=False):
    """Write the table of `version` of the repository at `root` to `output`; return the status."""
    text, uncovered = table(rule_citations.WorkingTree(root), version)
    problems = [f"TST-1.4: {rule} has no test, case or check" for rule in uncovered]
    if rehearsal:
        write_notes([f"{problem}; a tag stops here until it has one" for problem in problems])
    elif problems:
        print("\n".join(problems))
        return 1
    path = pathlib.Path(output)
    path.parent.mkdir(parents=True, exist_ok=True)
    with path.open("w", encoding="utf-8", newline="\n") as written:
        written.write(text)
    return 0


def main():
    """Write the table of the version the arguments name."""
    parser = argparse.ArgumentParser(description="The traceability table of a version.")
    parser.add_argument("--version", required=True)
    parser.add_argument("--output", required=True)
    parser.add_argument("--rehearsal", action="store_true")
    arguments = parser.parse_args()
    return run(FOLDER.parent.parent, arguments.version, arguments.output, arguments.rehearsal)


if __name__ == "__main__":
    sys.exit(main())
