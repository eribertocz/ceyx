"""Paths and the entries that cover them: the `## Files` of an issue and the specification scope.

An entry ending with `/` covers a directory and everything below it; any other entry covers
exactly one file.
"""
import re

LIST_LINE = re.compile(r"^\s*[-*] +(.*)$")
FILES_HEADING = "## Files"


def is_covered(path, entries):
    """Tell whether one of `entries` covers `path`."""
    return any(path.startswith(entry) if entry.endswith("/") else path == entry for entry in entries)


def read_scope_entries(text):
    """Return the entries of `.github/specification-scope.txt`; blank and `#` lines are skipped."""
    entries = []
    for line in text.split("\n"):
        line = line.strip()
        if line and not line.startswith("#"):
            entries.append(line)
    return entries


def files_entries(body):
    """Return the entries of the `## Files` section of an issue body.

    An entry is the first word of a list line (`- ` or `* `), without backticks, up to the first
    space or comma. Several entries may share a line, separated by `, `, each possibly in
    backticks. Text after the paths (such as "(new)") is ignored.
    """
    entries = []
    for line in files_section(body):
        match = LIST_LINE.match(line)
        if match:
            entries.extend(entries_of_line(match.group(1)))
    return entries


def files_section(body):
    """Return the lines of the `## Files` section, up to the next heading of level 2 or less."""
    lines = body.replace("\r\n", "\n").split("\n")
    section = []
    inside = False
    for line in lines:
        if re.match(r"^#{1,2} ", line):
            inside = line.strip() == FILES_HEADING
            continue
        if inside:
            section.append(line)
    return section


def entries_of_line(text):
    """Return the entries at the start of one list line."""
    entries = []
    while True:
        word = re.match(r"([^\s,]+)", text)
        if not word:
            return entries
        entry = word.group(1).replace("`", "")
        if entry:
            entries.append(entry)
        text = text[word.end():]
        if not text.startswith(", "):
            return entries
        text = text[2:]
