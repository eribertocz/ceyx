#!/usr/bin/env python3
"""The daily check `advisories` (CIN-2.1): security advisories against the locked dependencies
of `main`, one issue each, never two for one advisory.

It runs `cargo deny --format json check advisories` over `Cargo.lock` and
`npm audit --package-lock-only --audit-level=low --json` over `browser/package-lock.json`: both
read only the lock files. An advisory is one identifier (RUSTSEC for a crate, GHSA for an npm
package) with every locked package it affects. Before it opens an issue for an advisory it reads
the open issues of the repository: when one is titled for that advisory, it opens none.

It fails when either tool fails, which it does while an advisory stands, after it has opened the
issues; and when the output of a tool cannot be read. Nothing is retried (CIN-3.3).

Usage: python3 scripts/ci/advisories.py (in a run of GitHub Actions, with `GITHUB_TOKEN`)
"""
import json
import re
import subprocess
import sys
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


def cargo_advisories(output):
    """Return the advisories of the JSON lines `cargo deny` wrote; raise ToolOutputError when a
    line is not JSON."""
    advisories = []
    for line in output.splitlines():
        if not line.strip():
            continue
        try:
            record = json.loads(line)
        except json.JSONDecodeError as error:
            raise ToolOutputError(f"cargo deny wrote a line that is not JSON: {line}") from error
        fields = record.get("fields") or {}
        advisory = fields.get("advisory")
        if record.get("type") != "diagnostic" or not advisory:
            continue
        crates = sorted(f"{graph['Krate']['name']} {graph['Krate']['version']}"
                        for graph in fields.get("graphs", []) if "Krate" in graph)
        advisories.append(Advisory(advisory["id"], advisory["title"], advisory.get("url") or "",
                                   CARGO_SOURCE, tuple(crates or [advisory["package"]])))
    return advisories


def npm_advisories(output):
    """Return the advisories, of severity low or above, of the report `npm audit` wrote; raise
    ToolOutputError when it is not a report."""
    try:
        report = json.loads(output)
    except json.JSONDecodeError as error:
        raise ToolOutputError("npm audit wrote a report that is not JSON") from error
    if not isinstance(report, dict) or "error" in report or "vulnerabilities" not in report:
        raise ToolOutputError(f"npm audit did not write a report: {output.strip()}")
    advisories = []
    for vulnerability in report["vulnerabilities"].values():
        for via in vulnerability.get("via", []):
            if not isinstance(via, dict) or via.get("severity") in BELOW_LOW:
                continue
            url = via.get("url") or ""
            identifier = url.rstrip("/").rsplit("/", 1)[-1] if url else f"npm-{via['source']}"
            package = f"{vulnerability['name']} {vulnerability.get('range', '')}".strip()
            advisories.append(Advisory(identifier, via["title"], url, NPM_SOURCE, (package,)))
    return advisories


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


def open_advisory_issues(client, owner, name):
    """Return {identifier: number} of the open issues titled for an advisory."""
    found = {}
    for issue in client.rest_pages(f"repos/{owner}/{name}/issues"):
        match = TITLE_PATTERN.match(issue.get("title") or "")
        if match and "pull_request" not in issue:
            found.setdefault(match.group(1), issue["number"])
    return found


def publish(client, owner, name, advisories):
    """Open one issue for each advisory with no open issue; return the numbers opened."""
    known = open_advisory_issues(client, owner, name)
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


def main():
    """Read both reports, open the issues and fail when a tool failed."""
    cargo_status, _, cargo_errors = run(CARGO_COMMAND)
    npm_status, npm_output, _ = run(NPM_COMMAND, NPM_FOLDER)
    try:
        advisories = cargo_advisories(cargo_errors) + npm_advisories(npm_output)
    except ToolOutputError as error:
        print(f"CIN-2.1: {error}")
        return 2
    client = github_api.client_from_environment()
    owner, name = github_api.repository_from_environment()
    publish(client, owner, name, advisories)
    if cargo_status != 0 or npm_status != 0:
        print(f"CIN-2.1: cargo deny exited {cargo_status}, npm audit exited {npm_status}")
        return 1
    print("CIN-2.1: no advisory against the locked dependencies")
    return 0


if __name__ == "__main__":
    sys.exit(main())
