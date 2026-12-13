"""An issue as the guards read it: its labels, its approvals and its approved revision (FLU-4.9).

The revision current at a moment is the newest edit of the issue's history not later than it.
For an issue listed in `.github/approved-issues.txt`, the moment is the commit of `main` that
listed it (`approved_issues`). For any other issue, until the label stops approving, the
approved revision is the body that was current when the label `approved` was last added:
the newest edit of the issue's history (GraphQL `userContentEdits`, each edit with `editedAt`
and `diff`, the whole body of that revision) whose `editedAt` is not later than the last
`labeled` event of `approved` (REST issue events). A body that was never edited is the current
body.
"""
from dataclasses import dataclass
from datetime import datetime

APPROVED = "approved"
EDITS_QUERY = """
query($owner: String!, $name: String!, $number: Int!, $cursor: String) {
  repository(owner: $owner, name: $name) {
    issue(number: $number) {
      userContentEdits(first: 100, after: $cursor) {
        nodes { editedAt diff }
        pageInfo { hasNextPage endCursor }
      }
    }
  }
}
"""


def instant(text):
    """Read a time of GitHub, such as `2026-12-02T10:00:00Z`."""
    return datetime.fromisoformat(text)


@dataclass(frozen=True)
class IssueRecord:
    """An issue: its current labels and body, the times `approved` was added, and its edits."""

    number: int
    labels: list
    approvals: list
    created_at: str
    body: str
    edits: list

    def approved_revision(self):
        """Return (time, body) of the revision current at the last time `approved` was added."""
        if not self.approvals:
            return None
        return self.revision_at(max(self.approvals, key=instant))

    def revision_at(self, moment):
        """Return (time, body) of the revision current at `moment`, or None when none is readable.

        `moment` is a time of GitHub or of git, such as `2026-12-02T10:00:00+00:00`.
        """
        if not self.edits:
            return self.created_at, self.body
        earlier = [edit for edit in self.edits if instant(edit[0]) <= instant(moment)]
        if not earlier:
            return None
        time, body = max(earlier, key=lambda edit: instant(edit[0]))
        return (time, body) if body is not None else None


def read_issue(client, owner, name, number):
    """Read issue `number` of `owner/name`: REST for the issue and its events, GraphQL for edits."""
    issue = client.rest(f"repos/{owner}/{name}/issues/{number}")
    events = client.rest_pages(f"repos/{owner}/{name}/issues/{number}/events")
    approvals = [
        event["created_at"]
        for event in events
        if event.get("event") == "labeled" and (event.get("label") or {}).get("name") == APPROVED
    ]
    return IssueRecord(
        number=number,
        labels=[label["name"] for label in issue.get("labels", [])],
        approvals=approvals,
        created_at=issue["created_at"],
        body=issue.get("body") or "",
        edits=read_edits(client, owner, name, number),
    )


def read_edits(client, owner, name, number):
    """Return (editedAt, diff) of every edit of the issue's body, through every page."""
    edits = []
    cursor = None
    while True:
        variables = {"owner": owner, "name": name, "number": number, "cursor": cursor}
        data = client.graphql(EDITS_QUERY, variables)
        history = data["repository"]["issue"]["userContentEdits"]
        edits.extend((node["editedAt"], node["diff"]) for node in history["nodes"])
        if not history["pageInfo"]["hasNextPage"]:
            return edits
        cursor = history["pageInfo"]["endCursor"]
