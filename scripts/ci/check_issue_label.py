#!/usr/bin/env python3
"""The check `issue-label` (FLU-4.1): the issue of the pull request has exactly one of `spec` and
`impl`, and it matches the branch.

`impl` for an `issue-` branch, `spec` for a `spec/` branch. A `spec/` pull request that names no
issue passes.

Usage: python3 scripts/ci/check_issue_label.py (in a pull request run of GitHub Actions)
"""
import sys

import github_api
import pull_request
from repository_files import report

KIND_LABELS = ("spec", "impl")
EXPECTED = {pull_request.ISSUE: "impl", pull_request.SPEC: "spec"}
BRANCH_NAMES = {pull_request.ISSUE: "an issue- branch", pull_request.SPEC: "a spec/ branch"}


def find_problems(branch, body, read_labels):
    """Return one line per problem; `read_labels(number)` gives the label names of an issue."""
    kind = pull_request.branch_kind(branch)
    issues = pull_request.closed_issues(body)
    if not issues:
        if kind == pull_request.SPEC:
            return []
        return ["FLU-4.1: the description names no issue with Closes #<number>"]
    problems = []
    for number in issues:
        carried = [label for label in KIND_LABELS if label in read_labels(number)]
        if len(carried) != 1:
            problems.append(
                f"FLU-4.1: issue #{number} carries {len(carried)} of the labels spec and impl;"
                " it carries exactly one"
            )
        elif kind is not None and carried[0] != EXPECTED[kind]:
            problems.append(
                f"FLU-4.1: issue #{number} carries {carried[0]}; {BRANCH_NAMES[kind]} closes an"
                f" issue labeled {EXPECTED[kind]}"
            )
    return problems


def main():
    """Run the check on the pull request of this run."""
    pull = pull_request.current_event()
    client = github_api.client_from_environment()
    owner, name = github_api.repository_from_environment()
    pull = pull_request.described_now(pull, client, owner, name)

    def read_labels(number):
        issue = client.rest(f"repos/{owner}/{name}/issues/{number}")
        return [label["name"] for label in issue.get("labels", [])]

    return report(find_problems(pull.branch, pull.body, read_labels))


if __name__ == "__main__":
    sys.exit(main())
