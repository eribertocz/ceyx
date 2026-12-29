#!/usr/bin/env python3
"""The check `scope` (FLU-3.3, FLU-3.5, FLU-5.1, CIN-3.5, FLU-4.9): the branch, its issue and the
paths it changes.

- The branch is `issue-<number>-<short-name>` or `spec/<topic>`.
- The description names issues with `Closes #<number>`: exactly one for an `issue-` branch,
  one or none for a `spec/` branch.
- A `spec/` branch changes only the specification scope; an `issue-` branch changes none of it.
- An `issue-` branch changes only paths under the `## Files` of its issue, read from its
  approved revision (FLU-4.9). An issue in `.github/approved-issues.txt` of `main` is approved;
  its revision is the one current at the commit of `main` that listed it. An issue not listed
  is approved only by the label `approved`, its revision the one current when the label was
  last added.
- An `issue-` branch paired with a `spec/` branch in `.github/paired-branches.txt` of `main`
  (CIN-3.11) may change a path of the specification scope, outside its `## Files`, only when the
  content of the path at the head of the pull request is its content at the head of the paired
  branch.

Usage: python3 scripts/ci/check_scope.py (in a pull request run of GitHub Actions)
"""
import sys

import approved_issues
import git_history
import github_api
import paired_branches
import pull_request
from github_issue import APPROVED, read_issue
from issue_files import files_entries, is_covered, read_scope_entries
from repository_files import read_text, report, repository_root

SCOPE_FILE = ".github/specification-scope.txt"


def find_problems(
    branch, body, paths, scope_entries, read_issue_record, read_approved_list, read_paired_list,
    revisions,
):
    """Return one line per problem.

    `read_issue_record(number)` gives an IssueRecord; `read_approved_list()` gives the
    ApprovedList of `main` and `read_paired_list()` its PairedList, both read only for an
    `issue-` branch naming one issue; `revisions` compares the head with a paired branch
    (PairedRevisions).
    """
    kind = pull_request.branch_kind(branch)
    if kind is None:
        return [
            f"FLU-3.3: the branch {branch} is neither issue-<number>-<short-name> nor spec/<topic>"
        ]
    issues = pull_request.closed_issues(body)
    problems = issue_count_problems(kind, issues)
    if kind != pull_request.ISSUE or len(issues) != 1:
        return problems + scope_problems(kind, paths, scope_entries)
    paired_list = read_paired_list()
    problems += paired_list.problems
    found, accepted = paired_problems(
        issues[0], paths, scope_entries, paired_list.branch_of(issues[0]), revisions
    )
    problems += found
    approved_list = read_approved_list()
    problems += approved_list.problems
    record = read_issue_record(issues[0])
    remaining = [path for path in paths if path not in accepted]
    problems += files_problems(record, approved_list.listed_at(record.number), remaining)
    return problems


def paired_problems(number, paths, scope_entries, paired_branch, revisions):
    """Check the paths of the specification scope an `issue-` branch changes (CIN-3.11, FLU-5.1).

    Return (problems, accepted paths). Without a paired branch every such path is a problem.
    """
    in_scope = [path for path in paths if is_covered(path, scope_entries)]
    if paired_branch is None or not in_scope:
        return scope_problems(pull_request.ISSUE, in_scope, scope_entries), set()
    if not revisions.branch_exists(paired_branch):
        return [
            f"CIN-3.11: the branch {paired_branch}, paired with issue #{number} in"
            f" {paired_branches.LIST_PATH} of main, cannot be read"
        ], set()
    accepted = {path for path in in_scope if revisions.same_content(paired_branch, path)}
    return [
        f"CIN-3.11: {path} at the head of the pull request differs from its content at the"
        f" head of {paired_branch}, paired with issue #{number}"
        for path in in_scope
        if path not in accepted
    ], accepted


def issue_count_problems(kind, issues):
    """Check how many issues the description names with `Closes #<number>`."""
    if len(issues) > 1:
        return [
            f"CIN-3.5: the description names {len(issues)} issues with Closes #<number>;"
            " it names at most one"
        ]
    if kind == pull_request.ISSUE and not issues:
        return [
            "CIN-3.5: the description names no issue with Closes #<number>;"
            " an issue- branch names exactly one"
        ]
    return []


def scope_problems(kind, paths, scope_entries):
    """Check the changed paths against the specification scope (FLU-5.1)."""
    problems = []
    for path in paths:
        covered = is_covered(path, scope_entries)
        if kind == pull_request.SPEC and not covered:
            problems.append(
                f"FLU-5.1: {path} is outside the specification scope; a spec/ branch changes only it"
            )
        if kind == pull_request.ISSUE and covered:
            problems.append(
                f"FLU-5.1: {path} is in the specification scope; an issue- branch never changes it"
            )
    return problems


def files_problems(record, listed_at, paths):
    """Check the changed paths against the approved `## Files` of the issue (CIN-3.5, FLU-4.9).

    `listed_at` is the time the issue was listed in the approved issues, or None.
    """
    if listed_at is not None:
        revision = record.revision_at(listed_at)
        moment = f"it was listed in {approved_issues.LIST_PATH}"
    else:
        problem = label_problem(record)
        if problem:
            return [problem]
        revision = record.approved_revision()
        moment = "its last approval"
    if revision is None:
        return [
            f"CIN-3.5: issue #{record.number} has no readable revision of its body"
            f" from before {moment}"
        ]
    time, body = revision
    entries = files_entries(body)
    return [
        f"CIN-3.5: {path} is not under the Files of issue #{record.number}"
        f" (approved revision of {time})"
        for path in paths
        if not is_covered(path, entries)
    ]


def label_problem(record):
    """Check that an issue not listed is approved by the label `approved`, or return None."""
    if APPROVED not in record.labels:
        return (
            f"CIN-3.5: issue #{record.number} is not in {approved_issues.LIST_PATH} of main"
            " and does not carry the label approved"
        )
    if not record.approvals:
        return f"CIN-3.5: issue #{record.number} was never labeled approved"
    return None


def main():
    """Run the check on the pull request of this run."""
    pull = pull_request.current_event()
    client = github_api.client_from_environment()
    owner, name = github_api.repository_from_environment()
    pull = pull_request.described_now(pull, client, owner, name)
    scope_entries = read_scope_entries(read_text(repository_root(), SCOPE_FILE))
    paths = git_history.changed_paths(pull.base, pull.head)
    return report(
        find_problems(
            pull.branch,
            pull.body,
            paths,
            scope_entries,
            lambda number: read_issue(client, owner, name, number),
            lambda: approved_issues.read_approved_list(approved_issues.MAIN, repository_root()),
            lambda: paired_branches.read_paired_list(paired_branches.MAIN, repository_root()),
            paired_branches.PairedRevisions(root=str(repository_root()), head=pull.head),
        )
    )


if __name__ == "__main__":
    sys.exit(main())
