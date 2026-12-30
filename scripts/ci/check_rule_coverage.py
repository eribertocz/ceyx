#!/usr/bin/env python3
"""The check `rule-coverage` (TST-1.1, CFS-1.3, CIN-1.4): every rule has a test or a case.

The rules, the tests and what a test cites are those of `rule_citations.py`. Rules of the
prefixes of TST-1.7 never need a test, but a test may cite them. Three modes:

- `--tests`: every test cites at least one rule, and every rule a test or a case cites exists
  in the index (CFS-1.3).
- `--pull-request` (in a pull request run of GitHub Actions, with the whole history): every
  rule the `## Rule IDs` of the pull request's one issue names is cited by a test or a case of
  the head; and no rule of the index cited at the merge base is cited by none at the head. The
  issue is read at its approved revision, as `check_scope.py` reads it (FLU-4.9): one with no
  approval, or no readable revision, fails. A specification pull request has nothing to check.
- `--version <version>`: every rule of `spec/coverage/<version>.md` is cited by a test or a
  case of the working tree (the release gate, CIN-4.2).

That the tests pass is the work of the checks that run them.

Usage: python3 scripts/ci/check_rule_coverage.py --tests | --pull-request | --version <version>
"""
import argparse
import sys

import approved_issues
import git_history
import github_api
import pull_request
import rule_citations
from github_issue import read_issue
from repository_files import report, repository_root

SPECIFICATION_LINE = "rule-coverage: specification pull request, nothing to check"


def index_of(tree):
    """Return the sections of the index of `tree`, each with its rules."""
    return rule_citations.index_sections(tree.read(rule_citations.INDEX) or "")


def covered(tree):
    """Return every rule cited by a test or a case of `tree`."""
    return {rule for citation in rule_citations.citations(tree) for rule in citation.rules}


def tests_problems(tree):
    """Mode `--tests`: tests that cite no rule, and citations of rules that do not exist."""
    known = {rule for section in index_of(tree) for rule in section}
    problems = []
    for citation in rule_citations.citations(tree):
        if not citation.rules and citation.kind == "test":
            problems.append(f"TST-1.1: {citation.file}: test {citation.name} cites no rule")
        for rule in citation.rules:
            if rule not in known:
                problems.append(
                    f"CFS-1.3: {citation.file}: {citation.kind} {citation.name} cites {rule},"
                    " which does not exist"
                )
    return problems


def version_problems(tree, version):
    """Mode `--version`: rules of the version's coverage scope with no test and no case."""
    path = f"spec/coverage/{version}.md"
    text = tree.read(path)
    if text is None:
        return [f"TST-1.1: {path} does not exist"]
    cited = covered(tree)
    rules = [
        rule
        for cell in rule_citations.table_column(text, rule_citations.RULES_COLUMN)
        for rule in rule_citations.RULE.findall(cell)
    ]
    return [
        f"TST-1.1: {rule} has no test and no case"
        for rule in dict.fromkeys(rules)
        if not rule_citations.is_exempt(rule) and rule not in cited
    ]


def pull_request_problems(
    branch, body, read_issue_record, read_approved_list, base_tree, head_tree
):
    """Mode `--pull-request`; `read_issue_record(number)` gives an IssueRecord and
    `read_approved_list()` the ApprovedList of `main`."""
    if pull_request.branch_kind(branch) == pull_request.SPEC:
        return []
    sections = index_of(head_tree)
    cited_at_head = covered(head_tree)
    problems = []
    issues = pull_request.closed_issues(body)
    if len(issues) == 1:
        problems += issue_problems(
            read_issue_record(issues[0]), read_approved_list(), sections, cited_at_head
        )
    known = {rule for section in sections for rule in section}
    lost = covered(base_tree) - cited_at_head
    problems += [
        f"CIN-1.4: {rule} had a test on main and has none now"
        for section in sections
        for rule in section
        if rule in lost and rule in known and not rule_citations.is_exempt(rule)
    ]
    return problems


def issue_problems(record, approved_list, sections, cited_at_head):
    """Rules of the issue's approved `## Rule IDs` that do not exist or have no test or case; or
    why the issue has no approved revision to read."""
    revision, problems = approved_issues.approved_revision(record, approved_list)
    if revision is None:
        return problems
    rules, unknown = rule_citations.issue_rules(revision[1], sections)
    problems = [f"TST-1.1: the issue names {rule}, which does not exist" for rule in unknown]
    problems += [
        f"CIN-1.4: {rule} is named by the issue and has no test or case"
        for rule in rules
        if not rule_citations.is_exempt(rule) and rule not in cited_at_head
    ]
    return problems


def run_pull_request():
    """Run the mode `--pull-request` on the pull request of this run."""
    pull = pull_request.current_event()
    if pull_request.branch_kind(pull.branch) == pull_request.SPEC:
        print(SPECIFICATION_LINE)
        return 0
    client = github_api.client_from_environment()
    owner, name = github_api.repository_from_environment()
    pull = pull_request.described_now(pull, client, owner, name)
    base = git_history.git("merge-base", pull.base, pull.head).strip()
    return report(
        pull_request_problems(
            pull.branch,
            pull.body,
            lambda number: read_issue(client, owner, name, number),
            lambda: approved_issues.read_approved_list(approved_issues.MAIN, repository_root()),
            rule_citations.CommitTree(base),
            rule_citations.CommitTree(pull.head),
        )
    )


def main():
    """Run the mode the arguments name."""
    parser = argparse.ArgumentParser(description="The check rule-coverage.")
    mode = parser.add_mutually_exclusive_group(required=True)
    mode.add_argument("--tests", action="store_true")
    mode.add_argument("--pull-request", action="store_true")
    mode.add_argument("--version")
    arguments = parser.parse_args()
    if arguments.pull_request:
        return run_pull_request()
    tree = rule_citations.WorkingTree(repository_root())
    if arguments.tests:
        return report(tests_problems(tree))
    return report(version_problems(tree, arguments.version))


if __name__ == "__main__":
    sys.exit(main())
