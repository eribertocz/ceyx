#!/usr/bin/env python3
"""The job `changes` (CIN-3.9): which checks the paths changed by a pull request run.

It prints one word and writes it as the output `kind` of the step:

- `text`: the event is `pull_request` and every changed path is a text path; only the guards,
  `spec-structure`, `rule-coverage` and `error-registry` run.
- `browser`: the event is `pull_request`, every changed path is a text path, under `browser/`
  or `browser-dependencies.toml`, and at least one is not a text path; every check runs but
  `platforms`, which builds only the server.
- `full`: any other case, any other event included, and a pull request that changes nothing;
  every check runs.

The list of text paths is here and only here. Code or a check that starts reading a text path
takes it out of this list in the same pull request, and changing the list is changing a check
(CIN-3.1).

Usage: python3 scripts/ci/changed_paths.py (in a run of GitHub Actions; a pull request run
needs a checkout with the whole history)
"""
import os
import sys

import git_history
import pull_request

TEXT = "text"
BROWSER = "browser"
FULL = "full"
PULL_REQUEST_EVENT = "pull_request"

TEXT_FOLDERS = ("spec/", "drafts/", ".claude/", ".github/ISSUE_TEMPLATE/")
NOT_TEXT_FOLDERS = ("spec/contracts/", "spec/architecture/")
TEXT_FILES = {
    "AGENTS.md",
    "CLAUDE.md",
    "LICENSE",
    ".github/CODEOWNERS",
    ".github/PULL_REQUEST_TEMPLATE.md",
}
NOT_TEXT_FILES = {"spec/reference/error-codes.md"}
BROWSER_FOLDER = "browser/"
BROWSER_FILES = {"browser-dependencies.toml"}


def is_text_path(path):
    """Tell whether `path` is a text path of CIN-3.9: no code or check reads it."""
    if path in NOT_TEXT_FILES or path.startswith(NOT_TEXT_FOLDERS):
        return False
    return path in TEXT_FILES or path.startswith(TEXT_FOLDERS)


def is_browser_path(path):
    """Tell whether `path` belongs to the browser application alone, which `platforms` skips."""
    return path.startswith(BROWSER_FOLDER) or path in BROWSER_FILES


def kind_of_change(event, paths):
    """Return TEXT, BROWSER or FULL for the changed `paths` of a run started by `event`."""
    if event != PULL_REQUEST_EVENT or not paths:
        return FULL
    if all(is_text_path(path) for path in paths):
        return TEXT
    if all(is_text_path(path) or is_browser_path(path) for path in paths):
        return BROWSER
    return FULL


def changed_paths_of_run(event):
    """Return the paths the pull request of this run changes; none for any other event."""
    if event != PULL_REQUEST_EVENT:
        return []
    pull = pull_request.current_event()
    return git_history.changed_paths(pull.base, pull.head)


def main():
    """Print the kind of change and write it as the output `kind` of the step."""
    event = os.environ.get("GITHUB_EVENT_NAME", "")
    kind = kind_of_change(event, changed_paths_of_run(event))
    print(kind)
    output = os.environ.get("GITHUB_OUTPUT")
    if output:
        with open(output, "a", encoding="utf-8") as file:
            file.write(f"kind={kind}\n")
    return 0


if __name__ == "__main__":
    sys.exit(main())
