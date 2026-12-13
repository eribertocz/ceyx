"""The paired pull requests, `.github/paired-branches.txt` of `main` (CIN-3.11, FLU-5.1).

One pair per line, `<issue number> spec/<topic>`; lines starting with `#` and blank lines are
ignored. The branch of a paired issue carries the commits of its `spec/` branch unchanged: a
path of the specification scope it changes must have, at the head of the pull request, the
content it has at the head of the paired branch.
"""
import re
import subprocess
from dataclasses import dataclass

LIST_PATH = ".github/paired-branches.txt"
MAIN = "origin/main"
REMOTE = "origin/"
PAIR = re.compile(r"^([0-9]+)\s+(spec/[a-z0-9-]+)$")


@dataclass(frozen=True)
class PairedList:
    """The `spec/` branch paired with each issue, and the problems of the list."""

    branches: dict
    problems: list

    @classmethod
    def from_text(cls, text):
        """Read one revision of the list; a problem names its line."""
        branches = {}
        problems = []
        for index, line in enumerate(text.split("\n"), start=1):
            line = line.strip()
            if not line or line.startswith("#"):
                continue
            match = PAIR.match(line)
            if match is None:
                problems.append(
                    f"CIN-3.11: line {index} of {LIST_PATH} of main is neither"
                    f" <issue number> spec/<topic>, a comment nor blank: {line}"
                )
                continue
            number = int(match.group(1))
            if number in branches:
                problems.append(
                    f"CIN-3.11: line {index} of {LIST_PATH} of main pairs issue #{number}"
                    " a second time"
                )
                continue
            branches[number] = match.group(2)
        return cls(branches=branches, problems=problems)

    def branch_of(self, number):
        """Return the `spec/` branch paired with issue `number`, or None."""
        return self.branches.get(number)


def show(root, revision, path):
    """Return the bytes of `path` at `revision` in the checkout at `root`, or None if absent."""
    result = subprocess.run(
        ["git", "-C", str(root), "show", f"{revision}:{path}"], capture_output=True, check=False
    )
    return result.stdout if result.returncode == 0 else None


def read_paired_list(revision, root):
    """Read the paired list of `revision`; a revision without the list pairs nothing."""
    text = show(root, revision, LIST_PATH)
    return PairedList.from_text("" if text is None else text.decode("utf-8"))


@dataclass(frozen=True)
class PairedRevisions:
    """The head of the pull request and the heads of the paired branches, in one checkout."""

    root: str
    head: str

    def branch_exists(self, branch):
        """Tell whether the head of `branch` can be read from the remote of the checkout."""
        result = subprocess.run(
            ["git", "-C", str(self.root), "rev-parse", "--verify", "--quiet",
             f"{REMOTE}{branch}^{{commit}}"],
            capture_output=True, check=False,
        )
        return result.returncode == 0

    def same_content(self, branch, path):
        """Tell whether `path` is the same at the head of the pull request and of `branch`.

        A path absent from both, as a deletion carried from the branch, is the same.
        """
        return show(self.root, self.head, path) == show(self.root, f"{REMOTE}{branch}", path)
