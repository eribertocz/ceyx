"""A user agent for the identity conformance tests: it sends one request at a time, follows no
redirection by itself, keeps the cookies of each origin and reaches the server under test,
whose public address `https://ceyx.example` it maps to the port where that server listens.
"""

import http.client
import urllib.parse
from dataclasses import dataclass, field
from http.cookies import SimpleCookie

from conformance.identity.providers import SERVER_ADDRESS

SERVER_HOST = urllib.parse.urlsplit(SERVER_ADDRESS).hostname
LOCAL_HOST = "localhost"
TIMEOUT_SECONDS = 30
NAVIGATION_HEADERS = {"Sec-Fetch-Mode": "navigate", "Sec-Fetch-Dest": "document"}


@dataclass(frozen=True)
class Answer:
    """One answer: its status, its headers with names in lower case, and its body."""

    status: int
    headers: dict
    body: bytes

    @property
    def location(self):
        """The `Location` header, or an empty text."""
        return self.headers.get("location", "")

    def text(self):
        """The body as UTF-8 text."""
        return self.body.decode("utf-8")


@dataclass
class Agent:
    """The user agent of one person: a TLS context, the port of the server under test, and
    the cookies kept per origin."""

    context: object
    server_port: int
    cookies: dict = field(default_factory=dict)

    def request(self, method, address, headers=None, body=None):
        """Sends one request to the absolute `address` with its origin's cookies; keeps the
        cookies of the answer."""
        parts = urllib.parse.urlsplit(address)
        origin = f"{parts.scheme}://{parts.netloc}"
        port = self.server_port if parts.hostname == SERVER_HOST else parts.port or 443
        target = parts.path or "/"
        if parts.query:
            target += "?" + parts.query
        sent = {"Host": parts.netloc, **(headers or {})}
        kept = self.cookies.get(origin, {})
        if kept:
            sent["Cookie"] = "; ".join(f"{name}={value}" for name, value in kept.items())
        connection = http.client.HTTPSConnection(
            LOCAL_HOST if parts.hostname == SERVER_HOST else parts.hostname,
            port,
            context=self.context,
            timeout=TIMEOUT_SECONDS,
        )
        try:
            connection.request(method, target, body=body, headers=sent)
            response = connection.getresponse()
            answer = Answer(
                response.status,
                {name.lower(): value for name, value in response.getheaders()},
                response.read(),
            )
            self.keep_cookies(origin, response.msg.get_all("Set-Cookie") or [])
        finally:
            connection.close()
        return answer

    def keep_cookies(self, origin, lines):
        """Keeps the cookies `lines` set for `origin`; an empty or expired one is removed."""
        kept = self.cookies.setdefault(origin, {})
        for line in lines:
            cookie = SimpleCookie()
            cookie.load(line)
            for name, morsel in cookie.items():
                if morsel.value and morsel["max-age"] not in ("0", 0):
                    kept[name] = morsel.value
                else:
                    kept.pop(name, None)

    def navigate(self, address, site="none"):
        """A navigation of the person to `address`, as a browser sends it, from a page of the
        relation `site` to it (`none`, `same-origin` or `cross-site`)."""
        return self.request("GET", address, {**NAVIGATION_HEADERS, "Sec-Fetch-Site": site})

    def submit(self, address, fields):
        """The person submits a form of `fields` to `address`, from a page of its origin."""
        body = urllib.parse.urlencode(fields)
        headers = {
            **NAVIGATION_HEADERS,
            "Sec-Fetch-Site": "same-origin",
            "Content-Type": "application/x-www-form-urlencoded",
        }
        return self.request("POST", address, headers, body)

    def server(self, method, path):
        """A call of the browser application to the server under test, as an act of the
        person (CON-29.1)."""
        headers = {"Ceyx-Request": "act", "Origin": SERVER_ADDRESS,
                   "Sec-Fetch-Site": "same-origin"}
        return self.request(method, SERVER_ADDRESS + path, headers)
