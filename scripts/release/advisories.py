"""The security advisories a release fixes, read from its notes (REL-2.5).

They are the identifiers `GHSA-…` under the heading "Security" of
`spec/releases/<version>.md`. Each one must be a published advisory of this repository.
"""
import json
import re
import subprocess

REPOSITORY = "eribertocz/ceyx"
HEADING = re.compile(r"^(#+)\s+(.*?)\s*$")
WRITTEN = re.compile(r"\bGHSA[-\w]*", re.IGNORECASE)
IDENTIFIER = re.compile(r"GHSA(-[23456789cfghjmpqrvwx]{4}){3}")


class AdvisoryRefused(ValueError):
    """The notes name an advisory that does not exist; the message names it."""


def security_section(notes):
    """Return the text under the headings "Security" of the release notes."""
    inside, lines = 0, []
    for line in notes.splitlines():
        heading = HEADING.match(line)
        if heading and (not inside or len(heading[1]) <= inside):
            inside = len(heading[1]) if heading[2].lower() == "security" else 0
        elif inside:
            lines.append(line)
    return "\n".join(lines)


def published(identifier):
    """Return whether `identifier` is a published advisory of the repository.

    Raises AdvisoryRefused when the code host gives no answer to that.
    """
    result = subprocess.run(
        ["gh", "api", f"repos/{REPOSITORY}/security-advisories/{identifier}"],
        capture_output=True, encoding="utf-8", check=False,
    )
    if result.returncode != 0:
        if "HTTP 404" in result.stderr:
            return False
        raise AdvisoryRefused(f"REL-2.5: {identifier} could not be read\n{result.stderr}")
    advisory = json.loads(result.stdout)
    return advisory["ghsa_id"] == identifier and advisory["state"] == "published"


def fixed(notes, is_published=published):
    """Return the advisories the notes say the release fixes, sorted, each once.

    Raises AdvisoryRefused for one that is not an identifier or that `is_published` does not know.
    """
    found = sorted(set(WRITTEN.findall(security_section(notes))))
    for identifier in found:
        if not IDENTIFIER.fullmatch(identifier) or not is_published(identifier):
            raise AdvisoryRefused(
                f"REL-2.5: {identifier} is not a published advisory of {REPOSITORY}")
    return found
