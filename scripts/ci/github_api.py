"""A minimal client of the GitHub REST and GraphQL APIs, with the token of the run.

Nothing is retried (CIN-3.3): a failed request fails the check.
"""
import email.utils
import json
import os
import urllib.request

PAGE_SIZE = 100
TIMEOUT_SECONDS = 30


class GitHubError(Exception):
    """GitHub answered a request with an error."""


class GitHubClient:
    """Reads from GitHub with a token; `opener` sends a request (replaced in tests)."""

    def __init__(self, token, api_url, graphql_url, opener=urllib.request.urlopen):
        self.token = token
        self.api_url = api_url.rstrip("/")
        self.graphql_url = graphql_url
        self.opener = opener

    def request(self, url, data):
        """Return the request of `url` with the token: a POST of `data` when given."""
        request = urllib.request.Request(url, data=data, method="GET" if data is None else "POST")
        request.add_header("Authorization", f"Bearer {self.token}")
        request.add_header("Accept", "application/vnd.github+json")
        return request

    def send(self, url, document=None):
        """Send one request, a POST of `document` when given, and return the decoded answer."""
        data = None if document is None else json.dumps(document).encode("utf-8")
        request = self.request(url, data)
        with self.opener(request, timeout=TIMEOUT_SECONDS) as response:
            body = response.read().decode("utf-8")
        return json.loads(body) if body else {}

    def now(self):
        """Return the time of GitHub, from the `Date` of its answer to a request of the API
        root; never the clock of the machine."""
        request = self.request(f"{self.api_url}/", None)
        with self.opener(request, timeout=TIMEOUT_SECONDS) as response:
            return email.utils.parsedate_to_datetime(response.headers["Date"])

    def rest(self, path):
        """Return the answer of `GET <api>/<path>`."""
        return self.send(f"{self.api_url}/{path}")

    def rest_pages(self, path):
        """Return every item of a listed resource, page after page, until a short page."""
        items = []
        page = 1
        while True:
            answer = self.send(f"{self.api_url}/{path}?per_page={PAGE_SIZE}&page={page}")
            items.extend(answer)
            if len(answer) < PAGE_SIZE:
                return items
            page += 1

    def graphql(self, query, variables):
        """Return the `data` of a GraphQL query; an answer with errors raises GitHubError."""
        answer = self.send(self.graphql_url, {"query": query, "variables": variables})
        if answer.get("errors") or "data" not in answer:
            raise GitHubError(f"GraphQL answered with errors: {answer.get('errors')}")
        return answer["data"]


def client_from_environment():
    """Build the client from the variables GitHub Actions sets, and the token of the run."""
    return GitHubClient(
        os.environ["GITHUB_TOKEN"],
        os.environ.get("GITHUB_API_URL", "https://api.github.com"),
        os.environ.get("GITHUB_GRAPHQL_URL", "https://api.github.com/graphql"),
    )


def repository_from_environment():
    """Return (owner, name) of the repository of the run."""
    owner, name = os.environ["GITHUB_REPOSITORY"].split("/", 1)
    return owner, name
