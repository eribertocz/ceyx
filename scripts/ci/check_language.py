#!/usr/bin/env python3
"""The check `language` (FLU-10.1): warns about a title, a description or a commit message that
is not in English. It never fails.

It warns on any of a fixed list of characters, and on any of a fixed list of Spanish words taken
as whole words without regard to case. A warning names only what it found from those lists,
never the text itself.

Usage: python3 scripts/ci/check_language.py (in a pull request run of GitHub Actions)
"""
import re
import sys

import git_history
import pull_request

CHARACTERS = "ñ Ñ á é í ó ú Á É Í Ó Ú ü Ü ¿ ¡".split()
WORDS = (
    "agregar ahora archivo archivos cambio cambios corregir cuando donde ejemplo entonces esta"
    " este esto falla gracias hola nueva nuevo para pero porque prueba pruebas que una usuario"
).split()
WORD = re.compile(r"\b(" + "|".join(WORDS) + r")\b", re.IGNORECASE)
SHORT_HASH = 12


def quoted(items):
    """Return the items, each in double quotes, separated by commas."""
    return ", ".join(f'"{item}"' for item in items)


def warnings_of(subject, text):
    """Return the warnings of one text, named by `subject`."""
    found = []
    characters = [character for character in CHARACTERS if character in text]
    if characters:
        found.append(
            f"::warning::FLU-10.1: {subject} has characters of another language: {quoted(characters)}"
        )
    words = sorted({match.lower() for match in WORD.findall(text)})
    if words:
        found.append(f"::warning::FLU-10.1: {subject} has words of another language: {quoted(words)}")
    return found


def find_warnings(title, body, commits):
    """Return the warnings of the title, the description and each commit (hash, message)."""
    found = warnings_of("the title", title) + warnings_of("the description", body)
    for sha, message in commits:
        found += warnings_of(f"commit {sha[:SHORT_HASH]}", message)
    return found


def run(pull, read_commits):
    """Print the warnings of a pull request and return 0; `read_commits(base, head)` lists commits."""
    for warning in find_warnings(pull.title, pull.body, read_commits(pull.base, pull.head)):
        print(warning)
    return 0


if __name__ == "__main__":
    sys.exit(run(pull_request.current_event(), git_history.commits))
