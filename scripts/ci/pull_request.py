"""The pull request a guard checks, read from the event file of GitHub Actions.

Text of a pull request reaches a check only through `GITHUB_EVENT_PATH` or the API of GitHub, never
through the shell or an expression of the workflow.
"""
import json
import os
import pathlib
import re
from dataclasses import dataclass, replace

ISSUE_BRANCH = re.compile(r"^issue-[0-9]+-[a-z0-9-]+$")
SPEC_BRANCH = re.compile(r"^spec/[a-z0-9-]+$")
CLOSES = re.compile(r"\bCloses #([0-9]+)\b")
ISSUE = "issue"
SPEC = "spec"


@dataclass(frozen=True)
class PullRequest:
    """The parts of a pull request the guards read."""

    number: int
    branch: str
    title: str
    body: str
    base: str
    head: str


def load_event(path):
    """Read the pull request of the event file at `path`."""
    event = json.loads(pathlib.Path(path).read_text(encoding="utf-8"))
    pull = event["pull_request"]
    return PullRequest(
        number=event.get("number"),
        branch=pull["head"]["ref"],
        title=pull.get("title") or "",
        body=pull.get("body") or "",
        base=pull["base"]["sha"],
        head=pull["head"]["sha"],
    )


def current_event():
    """Read the pull request of the event that started this run."""
    return load_event(os.environ["GITHUB_EVENT_PATH"])


def described_now(pull, client, owner, name):
    """Return `pull` with the title and the description it has now. An edit starts no run of `ci`
    (CIN-3.17), and a run that waited, or that runs again, has the event of its start."""
    now = client.rest(f"repos/{owner}/{name}/pulls/{pull.number}")
    return replace(pull, title=now.get("title") or "", body=now.get("body") or "")


def branch_kind(branch):
    """Return ISSUE or SPEC for a valid branch name (FLU-3.3), None for any other."""
    if ISSUE_BRANCH.match(branch):
        return ISSUE
    if SPEC_BRANCH.match(branch):
        return SPEC
    return None


def closed_issues(body):
    """Return the distinct issue numbers the description names with `Closes #<number>`."""
    numbers = []
    for match in CLOSES.finditer(body):
        number = int(match.group(1))
        if number not in numbers:
            numbers.append(number)
    return numbers
