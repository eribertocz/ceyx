"""Tests of the daily check `advisories` (CIN-2.1): the advisories read from `cargo deny` and
`npm audit`, and one issue per advisory, never two. Every advisory, crate and package here is
invented; no network.
"""
import json
import unittest

import scripts.ci.tests.support  # Puts scripts/ci on the import path.

import github_api
from advisories import (
    Advisory,
    ToolOutputError,
    cargo_advisories,
    issue_title,
    merge,
    npm_advisories,
    publish,
)

CARGO_LOG = {"type": "log", "fields": {"level": "WARN", "message": "a log line"}}


def cargo_diagnostic(identifier, crate, version, code="vulnerability", severity="error"):
    """One diagnostic of `cargo deny --format json check advisories` about an advisory."""
    return {"type": "diagnostic", "fields": {
        "code": code, "severity": severity, "message": f"Flaw in {crate}",
        "advisory": {"id": identifier, "package": crate, "title": f"Flaw in {crate}",
                     "url": f"https://advisories.example/{identifier}"},
        "graphs": [{"Krate": {"name": crate, "version": version}, "parents": []}],
    }}


def cargo_output(*records):
    return "".join(json.dumps(record) + "\n" for record in records)


def npm_report(vulnerabilities):
    return json.dumps({"auditReportVersion": 2, "vulnerabilities": vulnerabilities,
                       "metadata": {}})


def npm_via(identifier, package, severity="high"):
    return {"source": 1, "name": package, "dependency": package,
            "title": f"Flaw in {package}", "severity": severity, "range": "<2.0.0",
            "url": f"https://github.com/advisories/{identifier}"}


FIXTURE_ADVISORY = Advisory(
    identifier="RUSTSEC-2099-0001", title="Flaw in invented-crate",
    url="https://advisories.example/RUSTSEC-2099-0001", source="cargo deny check advisories",
    packages=("invented-crate 1.0.0",))


class FakeGitHub:
    """Answers the list of open issues from recorded issues and keeps what was sent."""

    def __init__(self, open_issues):
        self.open_issues = open_issues
        self.sent = []

    def __call__(self, request, timeout):
        document = None if request.data is None else json.loads(request.data.decode("utf-8"))
        self.sent.append((request.get_method(), request.full_url, document))
        if request.get_method() == "GET":
            return Answer(self.open_issues)
        number = 100 + len(self.sent)
        self.open_issues = self.open_issues + [{"number": number, "title": document["title"]}]
        return Answer({"number": number})

    def posted(self):
        return [sent for sent in self.sent if sent[0] == "POST"]


class Answer:
    def __init__(self, document):
        self.text = json.dumps(document).encode("utf-8")

    def __enter__(self):
        return self

    def __exit__(self, *details):
        return False

    def read(self):
        return self.text


def client_of(fake):
    return github_api.GitHubClient("token", "https://api.example", "unused", fake)


class ReadAdvisoriesTest(unittest.TestCase):
    def test_cin_2_1_cargo_deny_advisories_are_read_from_its_diagnostics(self):
        output = cargo_output(CARGO_LOG,
                              cargo_diagnostic("RUSTSEC-2099-0001", "invented-crate", "1.0.0"),
                              {"type": "summary", "fields": {}})
        self.assertEqual(cargo_advisories(output), [FIXTURE_ADVISORY])

    def test_cin_2_1_cargo_deny_unmaintained_and_unsound_are_advisories(self):
        output = cargo_output(
            cargo_diagnostic("RUSTSEC-2099-0002", "old-crate", "0.1.0", code="unmaintained"),
            cargo_diagnostic("RUSTSEC-2099-0003", "odd-crate", "0.2.0", code="unsound"))
        self.assertEqual([advisory.identifier for advisory in cargo_advisories(output)],
                         ["RUSTSEC-2099-0002", "RUSTSEC-2099-0003"])

    def test_cin_2_1_cargo_deny_diagnostics_without_an_advisory_are_not_advisories(self):
        yanked = {"type": "diagnostic", "fields": {"code": "yanked", "severity": "error",
                                                   "message": "yanked crate"}}
        self.assertEqual(cargo_advisories(cargo_output(yanked)), [])

    def test_cin_2_1_cargo_deny_output_that_is_not_json_is_an_error(self):
        with self.assertRaises(ToolOutputError):
            cargo_advisories("error: failed to fetch the advisory database\n")

    def test_cin_2_1_npm_audit_advisories_are_read_from_its_report(self):
        report = npm_report({
            "invented-package": {"name": "invented-package", "severity": "high",
                                 "range": "1.0.0 - 1.9.9",
                                 "via": [npm_via("GHSA-aaaa-bbbb-cccc", "invented-package")]},
            "wrapper": {"name": "wrapper", "severity": "high", "range": "3.0.0",
                        "via": ["invented-package"]},
        })
        self.assertEqual(npm_advisories(report), [Advisory(
            identifier="GHSA-aaaa-bbbb-cccc", title="Flaw in invented-package",
            url="https://github.com/advisories/GHSA-aaaa-bbbb-cccc", source="npm audit",
            packages=("invented-package 1.0.0 - 1.9.9",))])

    def test_cin_2_1_npm_audit_leaves_out_advisories_below_low(self):
        report = npm_report({
            "invented-package": {"name": "invented-package", "severity": "info",
                                 "range": "1.0.0",
                                 "via": [npm_via("GHSA-dddd-eeee-ffff", "invented-package",
                                                 severity="info")]},
        })
        self.assertEqual(npm_advisories(report), [])

    def test_cin_2_1_npm_audit_error_or_unreadable_report_is_an_error(self):
        for output in ('{"error": {"code": "ENOLOCK", "summary": "no lock file"}}', "not json"):
            with self.subTest(output=output), self.assertRaises(ToolOutputError):
                npm_advisories(output)

    def test_cin_2_1_one_advisory_on_two_packages_is_one_advisory(self):
        output = cargo_output(
            cargo_diagnostic("RUSTSEC-2099-0001", "invented-crate", "2.0.0"),
            cargo_diagnostic("RUSTSEC-2099-0001", "invented-crate", "1.0.0"),
            cargo_diagnostic("RUSTSEC-2099-0001", "invented-crate", "1.0.0"))
        merged = merge(cargo_advisories(output))
        self.assertEqual(len(merged), 1)
        self.assertEqual(merged[0].packages, ("invented-crate 1.0.0", "invented-crate 2.0.0"))


class PublishTest(unittest.TestCase):
    def test_cin_2_1_a_new_advisory_opens_one_issue(self):
        fake = FakeGitHub([])
        opened = publish(client_of(fake), "owner", "name", [FIXTURE_ADVISORY])
        self.assertEqual(len(opened), 1)
        method, url, document = fake.posted()[0]
        self.assertEqual((method, url), ("POST", "https://api.example/repos/owner/name/issues"))
        self.assertEqual(document["title"], issue_title(FIXTURE_ADVISORY))
        for text in ("RUSTSEC-2099-0001", "invented-crate 1.0.0",
                     "https://advisories.example/RUSTSEC-2099-0001",
                     "cargo deny check advisories"):
            self.assertIn(text, document["body"])
        self.assertNotIn("labels", document)

    def test_cin_2_1_an_advisory_with_an_open_issue_opens_none(self):
        fake = FakeGitHub([{"number": 7, "title": issue_title(FIXTURE_ADVISORY)}])
        self.assertEqual(publish(client_of(fake), "owner", "name", [FIXTURE_ADVISORY]), [])
        self.assertEqual(fake.posted(), [])

    def test_cin_2_1_two_runs_open_one_issue(self):
        fake = FakeGitHub([])
        publish(client_of(fake), "owner", "name", [FIXTURE_ADVISORY])
        publish(client_of(fake), "owner", "name", [FIXTURE_ADVISORY])
        self.assertEqual(len(fake.posted()), 1)

    def test_cin_2_1_the_same_advisory_twice_in_one_run_opens_one_issue(self):
        fake = FakeGitHub([])
        publish(client_of(fake), "owner", "name", [FIXTURE_ADVISORY, FIXTURE_ADVISORY])
        self.assertEqual(len(fake.posted()), 1)

    def test_cin_2_1_an_issue_of_another_advisory_or_a_pull_request_does_not_count(self):
        title = issue_title(FIXTURE_ADVISORY)
        fake = FakeGitHub([
            {"number": 3, "title": "Security advisory RUSTSEC-2099-0009: another flaw"},
            {"number": 4, "title": title, "pull_request": {"url": "https://api.example/pr/4"}},
            {"number": 5, "title": "Mentions RUSTSEC-2099-0001 in passing"},
        ])
        opened = publish(client_of(fake), "owner", "name", [FIXTURE_ADVISORY])
        self.assertEqual(len(opened), 1)
        self.assertEqual(fake.posted()[0][2]["title"], title)

    def test_cin_2_1_issues_are_opened_in_the_order_of_the_identifiers(self):
        later = Advisory("RUSTSEC-2099-0005", "Later flaw", "https://advisories.example/5",
                         "cargo deny check advisories", ("later-crate 1.0.0",))
        fake = FakeGitHub([])
        publish(client_of(fake), "owner", "name", [later, FIXTURE_ADVISORY])
        self.assertEqual([sent[2]["title"] for sent in fake.posted()],
                         [issue_title(FIXTURE_ADVISORY), issue_title(later)])


if __name__ == "__main__":
    unittest.main()
