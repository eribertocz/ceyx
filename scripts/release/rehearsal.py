"""What a rehearsal of a release lets go on (the run of the release workflow on a pull request).

A rehearsal must reach its end before the version is complete, so a few things that stop a tag are
only noted in it: each is printed as a warning and listed in the summary of the run.
"""
import os
import pathlib


def write_notes(notes, summary=None):
    """Print each note, and add it to the file `summary` when there is one: the one given, or that
    of the run."""
    summary = summary or os.environ.get("GITHUB_STEP_SUMMARY")
    for note in notes:
        print(f"::warning::{note}")
    if notes and summary:
        with pathlib.Path(summary).open("a", encoding="utf-8") as written:
            written.writelines(f"- {note}\n" for note in notes)
