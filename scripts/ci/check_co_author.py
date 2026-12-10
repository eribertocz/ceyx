#!/usr/bin/env python3
"""The check `co-author` (FLU-3.4): every commit of the pull request names the AI.

Every commit of `<base>..<head>` has, in the last paragraph of its message, a line starting with
`Co-Authored-By: Claude`; the key is compared without regard to case.

Usage: python3 scripts/ci/check_co_author.py (in a pull request run of GitHub Actions)
"""
import re
import sys

import git_history
import pull_request
from repository_files import report

KEY = "co-authored-by:"
NAME = "Claude"
SHORT_HASH = 12


def last_paragraph(message):
    """Return the lines of the last paragraph of a commit message."""
    paragraphs = re.split(r"\n[ \t]*\n", message.strip())
    return paragraphs[-1].split("\n")


def has_trailer(message):
    """Tell whether the last paragraph has a line `Co-Authored-By: Claude…`."""
    for line in last_paragraph(message):
        if line.lower().startswith(KEY) and line[len(KEY):].lstrip().startswith(NAME):
            return True
    return False


def find_problems(commits):
    """Return one line per commit, given as (hash, message), that lacks the trailer."""
    return [
        f"FLU-3.4: commit {sha[:SHORT_HASH]} has no line Co-Authored-By: Claude"
        " in the last paragraph of its message"
        for sha, message in commits
        if not has_trailer(message)
    ]


def main():
    """Run the check on the pull request of this run."""
    pull = pull_request.current_event()
    return report(find_problems(git_history.commits(pull.base, pull.head)))


if __name__ == "__main__":
    sys.exit(main())
