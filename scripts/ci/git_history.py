"""What a pull request changes, read with `git` from a checkout with its whole history."""
import subprocess

COMMIT_END = "\x1e"
FIELD_END = "\x1f"


def git(*arguments):
    """Run `git` with `arguments` and return what it prints; a failure raises an error."""
    return subprocess.run(
        ["git", *arguments], check=True, capture_output=True, text=True, encoding="utf-8"
    ).stdout


def changed_paths(base, head):
    """Return the paths changed by the pull request: `git diff --name-only --no-renames base...head`."""
    output = git("diff", "--name-only", "--no-renames", f"{base}...{head}")
    return [line for line in output.split("\n") if line]


def commits(base, head):
    """Return (hash, message) of every commit of `base..head`."""
    output = git("log", f"--format=%H{FIELD_END}%B{COMMIT_END}", f"{base}..{head}")
    found = []
    for record in output.split(COMMIT_END):
        record = record.lstrip("\n")
        if record:
            sha, message = record.split(FIELD_END, 1)
            found.append((sha, message))
    return found
