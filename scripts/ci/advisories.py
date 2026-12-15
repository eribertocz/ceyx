#!/usr/bin/env python3
"""The daily check `advisories` (CIN-2.1): security advisories against the locked dependencies
of `main`, one issue each, never two for one advisory.

It runs `cargo deny --format json check advisories` over `Cargo.lock` and
`npm audit --package-lock-only --audit-level=low --json` over `browser/package-lock.json`: both
read only the lock files. An advisory is one identifier (RUSTSEC for a crate, GHSA for an npm
package) with every locked package it affects; unmaintained and unsound crates are advisories
too. A yanked version is printed and opens nothing. Before it opens an issue for an advisory it
reads every issue of the repository, open or closed: when one is titled for that advisory, it
opens none, so an advisory never gets two.

An advisory never makes the run fail: its issue tracks it. The run fails only when the output of
a tool cannot be read (status 2), which includes an advisory that lacks a field, or when an issue
it needs cannot be opened (status 1). Nothing is retried (CIN-3.3).

Usage: python3 scripts/ci/advisories.py (in a run of GitHub Actions, with `GITHUB_TOKEN`)
"""
import json
import re
import subprocess
import sys
import urllib.error
from dataclasses import dataclass

import github_api

CARGO_SOURCE = "cargo deny check advisories"
NPM_SOURCE = "npm audit"
CARGO_COMMAND = ["cargo", "deny", "--format", "json", "check", "advisories"]
NPM_COMMAND = ["npm", "audit", "--package-lock-only", "--audit-level=low", "--json"]
NPM_FOLDER = "browser"
BELOW_LOW = {"info"}
TITLE_PREFIX = "Security advisory "
TITLE_PATTERN = re.compile(r"^Security advisory (\S+):")
YANKED = "yanked"
UNREADABLE = 2
NOT_OPENED = 1
MALFORMED = (AttributeError, KeyError, TypeError)


class ToolOutputError(Exception):
    """The output of `cargo deny` or `npm audit` is not the report it should be."""


@dataclass(frozen=True)
class Advisory:
    """One security advisory: its identifier, title and address, the tool that reported it and
    the locked packages it affects, each as `<name> <version or range>`."""

    identifier: str
    title: str
    url: str
    source: str
    packages: tuple


def cargo_records(output):
    """Return the JSON records `cargo deny` wrote, one per line; raise ToolOutputError when a line
    is not a JSON object or when no summary ends the check, as when the advisory database was not
    read."""
    records = []
    for line in output.splitlines():
        if not line.strip():
            continue
        try:
            record = json.loads(line)
        except json.JSONDecodeError as error:
            raise ToolOutputError(f"cargo deny wrote a line that is not JSON: {line}") from error
        if not isinstance(record, dict):
            raise ToolOutputError(f"cargo deny wrote a line that is not a record: {line}")
        records.append(record)
    if not any(record.get("type") == "summary" for record in records):
        raise ToolOutputError("cargo deny ended without a summary: the check did not run")
    return records


def cargo_advisory(record):
    """Return the advisory of one record of `cargo deny`, or None when it carries none; print
    the yanked version of a yanked diagnostic."""
    fields = record.get("fields") or {}
    if record.get("type") != "diagnostic":
        return None
    if fields.get("code") == YANKED:
        print(f"CIN-2.1: yanked: {yanked_versions(fields)}")
    advisory = fields.get("advisory")
    if not advisory:
        return None
    crates = sorted(f"{graph['Krate']['name']} {graph['Krate']['version']}"
                    for graph in fields.get("graphs", []) if "Krate" in graph)
    return Advisory(advisory["id"], advisory["title"], advisory.get("url") or "",
                    CARGO_SOURCE, tuple(crates or [advisory["package"]]))


def cargo_advisories(output):
    """Return the advisories of the JSON lines `cargo deny` wrote, and print each yanked version;
    raise ToolOutputError when the output is not a finished check, or when a record lacks a
    field or has another shape."""
    advisories = []
    for record in cargo_records(output):
        try:
            advisory = cargo_advisory(record)
        except MALFORMED as error:
            raise ToolOutputError(
                f"cargo deny wrote a record that cannot be read ({error!r})") from error
        if advisory:
            advisories.append(advisory)
    return advisories


def yanked_versions(fields):
    """Return the locked versions a yanked diagnostic names, or its message."""
    labels = [label.get("span", "") for label in fields.get("labels", []) if label.get("span")]
    return ", ".join(labels) or fields.get("message", "")


def npm_advisory(vulnerability, via):
    """Return the advisory one `via` of a vulnerability of `npm audit` describes, or None when
    it names another package or is below low."""
    if not isinstance(via, dict) or via.get("severity") in BELOW_LOW:
        return None
    url = via.get("url") or ""
    identifier = url.rstrip("/").rsplit("/", 1)[-1] if url else f"npm-{via['source']}"
    package = f"{vulnerability['name']} {vulnerability.get('range', '')}".strip()
    return Advisory(identifier, via["title"], url, NPM_SOURCE, (package,))


def npm_advisories(output):
    """Return the advisories, of severity low or above, of the report `npm audit` wrote; raise
    ToolOutputError when it is not a report, or when a vulnerability lacks a field or has
    another shape."""
    try:
        report = json.loads(output)
    except json.JSONDecodeError as error:
        raise ToolOutputError("npm audit wrote a report that is not JSON") from error
    if not isinstance(report, dict) or "error" in report or "vulnerabilities" not in report:
        raise ToolOutputError(f"npm audit did not write a report: {output.strip()}")
    try:
        found = [npm_advisory(vulnerability, via)
                 for vulnerability in report["vulnerabilities"].values()
                 for via in vulnerability.get("via", [])]
    except MALFORMED as error:
        raise ToolOutputError(
            f"npm audit wrote a vulnerability that cannot be read ({error!r})") from error
    return [advisory for advisory in found if advisory]


def merge(advisories):
    """Return one advisory per identifier, with the packages of all, sorted by identifier."""
    merged = {}
    for advisory in advisories:
        known = merged.get(advisory.identifier)
        packages = set(advisory.packages) | set(known.packages if known else ())
        merged[advisory.identifier] = Advisory(advisory.identifier, advisory.title, advisory.url,
                                               advisory.source, tuple(sorted(packages)))
    return [merged[identifier] for identifier in sorted(merged)]


def issue_title(advisory):
    """Return the title of the issue of `advisory`, which names its identifier."""
    return f"{TITLE_PREFIX}{advisory.identifier}: {advisory.title}"


def issue_body(advisory):
    """Return the body of the issue of `advisory`."""
    lines = [f"`{advisory.source}` reports the advisory {advisory.identifier} against the "
             "locked dependencies of `main` (CIN-2.1).", "", f"- Advisory: {advisory.url}",
             "- Affected packages:"]
    lines.extend(f"  - `{package}`" for package in advisory.packages)
    return "\n".join(lines) + "\n"


def every_issue(client, owner, name):
    """Return every issue and pull request of the repository, open or closed, page after page."""
    items = []
    page = 1
    while True:
        answer = client.rest(f"repos/{owner}/{name}/issues?state=all"
                             f"&per_page={github_api.PAGE_SIZE}&page={page}")
        items.extend(answer)
        if len(answer) < github_api.PAGE_SIZE:
            return items
        page += 1


def advisory_issues(client, owner, name):
    """Return {identifier: number} of the issues, open or closed, titled for an advisory."""
    found = {}
    for issue in every_issue(client, owner, name):
        match = TITLE_PATTERN.match(issue.get("title") or "")
        if match and "pull_request" not in issue:
            found.setdefault(match.group(1), issue["number"])
    return found


def publish(client, owner, name, advisories):
    """Open one issue for each advisory with no issue, open or closed; return the numbers
    opened."""
    known = advisory_issues(client, owner, name)
    opened = []
    for advisory in merge(advisories):
        if advisory.identifier in known:
            print(f"CIN-2.1: {advisory.identifier} already has issue #{known[advisory.identifier]}")
            continue
        answer = client.send(f"{client.api_url}/repos/{owner}/{name}/issues",
                             {"title": issue_title(advisory), "body": issue_body(advisory)})
        known[advisory.identifier] = answer["number"]
        opened.append(answer["number"])
        print(f"CIN-2.1: {advisory.identifier} opened issue #{answer['number']}")
    return opened


def run(command, folder=None):
    """Run `command` and return (exit status, standard output, standard error)."""
    result = subprocess.run(command, cwd=folder, capture_output=True, text=True, check=False)
    return result.returncode, result.stdout, result.stderr


def main(run_command=run, client_factory=github_api.client_from_environment):
    """Read both reports and open the issues; return the exit status of the run."""
    _, _, cargo_errors = run_command(CARGO_COMMAND)
    _, npm_output, _ = run_command(NPM_COMMAND, NPM_FOLDER)
    try:
        advisories = cargo_advisories(cargo_errors) + npm_advisories(npm_output)
    except ToolOutputError as error:
        print(f"CIN-2.1: {error}")
        return UNREADABLE
    owner, name = github_api.repository_from_environment()
    try:
        publish(client_factory(), owner, name, advisories)
    except (github_api.GitHubError, urllib.error.URLError) as error:
        print(f"CIN-2.1: an issue could not be opened: {error}")
        return NOT_OPENED
    print(f"CIN-2.1: {len(merge(advisories))} advisories, each with its issue")
    return 0


if __name__ == "__main__":
    sys.exit(main())
