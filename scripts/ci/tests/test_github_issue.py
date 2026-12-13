"""Tests of reading an issue and its approved revision from GitHub (FLU-4.9, CIN-3.5).

GraphQL is not available to the sessions that write these tests, so its answers are recorded
here; the REST answers too. No network.
"""
import json
import unittest

import scripts.ci.tests.support  # Puts scripts/ci on the import path.

import github_api
from github_issue import read_issue

ISSUE = {
    "number": 7,
    "created_at": "2026-12-01T09:00:00Z",
    "body": "## Files\n\n- `b.rs`\n",
    "labels": [{"name": "impl"}, {"name": "approved"}],
}

EVENTS = [
    {"event": "labeled", "label": {"name": "impl"}, "created_at": "2026-12-01T09:00:01Z"},
    {"event": "labeled", "label": {"name": "approved"}, "created_at": "2026-12-02T10:00:00Z"},
    {"event": "unlabeled", "label": {"name": "approved"}, "created_at": "2026-12-03T10:00:00Z"},
    {"event": "labeled", "label": {"name": "approved"}, "created_at": "2026-12-04T10:00:00Z"},
    {"event": "renamed", "created_at": "2026-12-05T10:00:00Z"},
]


def edits_page(nodes, next_cursor=None):
    return {
        "repository": {
            "issue": {
                "userContentEdits": {
                    "nodes": nodes,
                    "pageInfo": {"hasNextPage": next_cursor is not None, "endCursor": next_cursor},
                }
            }
        }
    }


EDIT_PAGES = {
    None: edits_page(
        [{"editedAt": "2026-12-06T10:00:00Z", "diff": "## Files\n\n- `b.rs`\n"}], "cursor-1"
    ),
    "cursor-1": edits_page(
        [
            {"editedAt": "2026-12-03T10:30:00Z", "diff": "## Files\n\n- `a.rs`\n"},
            {"editedAt": "2026-12-01T09:00:00Z", "diff": "## Files\n\n- `z.rs`\n"},
        ]
    ),
}


class RecordedClient:
    """Answers the requests of `read_issue` from the recorded answers above."""

    def __init__(self, test_case):
        self.test_case = test_case

    def rest(self, path):
        self.test_case.assertEqual(path, "repos/owner/name/issues/7")
        return ISSUE

    def rest_pages(self, path):
        self.test_case.assertEqual(path, "repos/owner/name/issues/7/events")
        return EVENTS

    def graphql(self, query, variables):
        self.test_case.assertIn("userContentEdits", query)
        self.test_case.assertEqual(variables["number"], 7)
        return EDIT_PAGES[variables["cursor"]]


class RecordedResponse:
    def __init__(self, document):
        self.document = document

    def __enter__(self):
        return self

    def __exit__(self, *arguments):
        return False

    def read(self):
        return json.dumps(self.document).encode("utf-8")


class ReadIssueTest(unittest.TestCase):
    def test_flu_4_9_reads_labels_approvals_and_every_page_of_edits(self):
        record = read_issue(RecordedClient(self), "owner", "name", 7)
        self.assertEqual(record.labels, ["impl", "approved"])
        self.assertEqual(record.approvals, ["2026-12-02T10:00:00Z", "2026-12-04T10:00:00Z"])
        self.assertEqual(len(record.edits), 3)

    def test_flu_4_9_approved_revision_is_newest_edit_not_later_than_last_approval(self):
        record = read_issue(RecordedClient(self), "owner", "name", 7)
        self.assertEqual(
            record.approved_revision(), ("2026-12-03T10:30:00Z", "## Files\n\n- `a.rs`\n")
        )

    def test_flu_4_9_revision_at_the_time_of_a_commit_of_main(self):
        record = read_issue(RecordedClient(self), "owner", "name", 7)
        self.assertEqual(
            record.revision_at("2026-12-03T11:30:00+01:00"),
            ("2026-12-03T10:30:00Z", "## Files\n\n- `a.rs`\n"),
        )
        self.assertEqual(
            record.revision_at("2026-12-03T11:29:59+01:00"),
            ("2026-12-01T09:00:00Z", "## Files\n\n- `z.rs`\n"),
        )
        self.assertIsNone(record.revision_at("2026-11-30T09:00:00Z"))

    def test_cin_3_5_rest_pages_until_a_short_page(self):
        requested = []
        pages = {1: [{"n": index} for index in range(100)], 2: [{"n": 100}]}

        def opener(request, timeout):
            requested.append(request.full_url)
            self.assertEqual(request.get_header("Authorization"), "Bearer token")
            page = int(request.full_url.rsplit("page=", 1)[1])
            return RecordedResponse(pages[page])

        client = github_api.GitHubClient("token", "https://api.example", "https://graphql.example",
                                         opener)
        self.assertEqual(len(client.rest_pages("repos/o/n/issues/7/events")), 101)
        self.assertEqual(requested, [
            "https://api.example/repos/o/n/issues/7/events?per_page=100&page=1",
            "https://api.example/repos/o/n/issues/7/events?per_page=100&page=2",
        ])

    def test_cin_3_5_graphql_errors_are_failures(self):
        def opener(request, timeout):
            return RecordedResponse({"errors": [{"message": "invented"}]})

        client = github_api.GitHubClient("token", "https://api.example", "https://graphql.example",
                                         opener)
        with self.assertRaises(github_api.GitHubError):
            client.graphql("query { viewer { login } }", {})


if __name__ == "__main__":
    unittest.main()
