"""The list of approved issues, `.github/approved-issues.txt` of `main` (FLU-4.9, CIN-3.5).

One issue number per line; lines starting with `#` and blank lines are ignored. An issue is
approved while its number is in the list of `main`. Its approval time is that of the first
commit of `main`'s first-parent history whose list holds the number: the merge of the
specification pull request that listed it, or the commit itself when it was pushed directly.
An issue that is not listed is approved only by the label `approved` (`github_issue`).
"""
import re
import subprocess
from dataclasses import dataclass

import git_history
from github_issue import APPROVED

LIST_PATH = ".github/approved-issues.txt"
MAIN = "origin/main"
NUMBER = re.compile(r"^[0-9]+$")
FIELD_END = "\x1f"


def read_numbers(text):
    """Return (numbers, problems) of one revision of the list; a problem names its line."""
    numbers = []
    problems = []
    for index, line in enumerate(text.split("\n"), start=1):
        line = line.strip()
        if not line or line.startswith("#"):
            continue
        if NUMBER.match(line):
            numbers.append(int(line))
        else:
            problems.append(
                f"FLU-4.9: line {index} of {LIST_PATH} of main is neither a number, a comment"
                f" nor blank: {line}"
            )
    return numbers, problems


@dataclass(frozen=True)
class ApprovedList:
    """The numbers of the current list, each with the time it was listed, and its problems."""

    listed: dict
    problems: list

    @classmethod
    def from_history(cls, history):
        """Build the list from its revisions on `main`, (commit time, text), oldest first."""
        first_listed = {}
        for time, text in history:
            for number in read_numbers(text)[0]:
                first_listed.setdefault(number, time)
        if not history:
            return cls(listed={}, problems=[])
        numbers, problems = read_numbers(history[-1][1])
        return cls(listed={number: first_listed[number] for number in numbers}, problems=problems)

    def listed_at(self, number):
        """Return the time issue `number` was listed, or None when the list does not hold it."""
        return self.listed.get(number)


def read_history(branch, root):
    """Return (commit time, text) of every revision of the list on `branch`, oldest first.

    Only the first-parent history counts: a commit of a merged branch is not a commit of `main`.
    A commit that removed the list gives an empty revision.
    """
    output = git_history.git(
        "-C", str(root), "log", "--first-parent", "--reverse",
        f"--format=%H{FIELD_END}%cI", branch, "--", LIST_PATH,
    )
    history = []
    for line in output.split("\n"):
        if not line:
            continue
        sha, time = line.split(FIELD_END, 1)
        try:
            text = git_history.git("-C", str(root), "show", f"{sha}:{LIST_PATH}")
        except subprocess.CalledProcessError:
            text = ""
        history.append((time, text))
    return history


def read_approved_list(branch, root):
    """Read the list of approved issues of `branch` in the checkout at `root`."""
    return ApprovedList.from_history(read_history(branch, root))


def approved_revision(record, approved_list):
    """Return (revision, problems) of the approved revision of an issue, a time and a body: what
    every check that reads an approved issue reads (FLU-4.9, CIN-3.5).

    `record` is its IssueRecord. A listed issue is read as it was when `approved_list` listed it,
    whatever its labels say; any other, as it was when the label `approved` was last added. An
    issue with no approval, or with no readable revision from then, gives None and one problem.
    """
    listed_at = approved_list.listed_at(record.number)
    if listed_at is not None:
        revision = record.revision_at(listed_at)
        moment = f"it was listed in {LIST_PATH}"
    else:
        problem = label_problem(record)
        if problem:
            return None, [problem]
        revision = record.approved_revision()
        moment = "its last approval"
    if revision is None:
        return None, [
            f"CIN-3.5: issue #{record.number} has no readable revision of its body"
            f" from before {moment}"
        ]
    return revision, []


def label_problem(record):
    """Check that an issue not listed is approved by the label `approved`, or return None."""
    if APPROVED not in record.labels:
        return (
            f"CIN-3.5: issue #{record.number} is not in {LIST_PATH} of main"
            " and does not carry the label approved"
        )
    if not record.approvals:
        return f"CIN-3.5: issue #{record.number} was never labeled approved"
    return None
