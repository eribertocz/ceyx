"""The frame of a security case: an invented authority and the stand-in provider for the class,
a fresh `ceyx serve` with its own store for each case, the steps of a sign-in, and the search of
SGN-1.3 at the end of every case."""
import contextlib
import tempfile
import unittest
from urllib.parse import parse_qs, urlsplit

from conformance.security.leaks import leaks
from conformance.security.pki import Certificates
from conformance.security.provider import Provider
from conformance.security.server import CLIENT_SECRET, Server

SESSION_COOKIE = "__Host-Http-ceyx-session"
ATTEMPT_COOKIE = "__Host-ceyx-signin"
# The text of SGN-10.1 the failure page navigates to is not read here: a failure is told from
# a success by the session cookie, which only a success sets.
STARTS_PER_ADDRESS = 1000


class Attempt:
    """A started sign-in: the `state` and `nonce` the server sent the provider, and the attempt
    cookie it set."""

    def __init__(self, answer):
        query = parse_qs(urlsplit(answer.header("Location") or "").query)
        self.state = query["state"][0]
        self.nonce = query["nonce"][0]
        self.cookies = {ATTEMPT_COOKIE: answer.cookies()[ATTEMPT_COOKIE]}


class SecurityCase(unittest.TestCase):
    """A case run against a fresh server; it fails if any token leaked (SGN-1.3)."""

    extra_configuration = f"\n[sign_in]\nstarts_per_address = {STARTS_PER_ADDRESS}\n"

    @classmethod
    def setUpClass(cls):
        cls.folder = tempfile.TemporaryDirectory()
        cls.certificates = Certificates(cls.folder.name)
        cls.provider = Provider(cls.certificates)
        cls.provider.__enter__()

    @classmethod
    def tearDownClass(cls):
        cls.provider.__exit__(None, None, None)
        cls.folder.cleanup()

    def setUp(self):
        self.stack = contextlib.ExitStack()
        self.case_folder = self.stack.enter_context(tempfile.TemporaryDirectory())
        self.provider.token_answer = None
        self.provider.user_information = None
        self.provider.received.clear()
        self.servers = []
        self.server = self.start_server()

    def tearDown(self):
        try:
            for server in self.servers:
                found = leaks(server, self.provider, [CLIENT_SECRET])
                self.assertEqual(found, [], "a token left the server (SGN-1.3)")
        finally:
            self.stack.close()

    def start_server(self, name="server", keys=None, store=None):
        """Starts `ceyx serve` in the folder `name` of the case, with the session keys `keys`
        and the store `store` when given."""
        folder = f"{self.case_folder}/{name}"
        server = Server(folder, self.certificates, self.provider, self.extra_configuration, keys, store)
        self.servers.append(server)
        return self.stack.enter_context(server)

    def start(self, server=None):
        """Starts a sign-in on `server` and returns its [`Attempt`]."""
        answer = (server or self.server).navigate("/signin")
        self.assertEqual(answer.status, 302)
        return Attempt(answer)

    def answer_with(self, id_token):
        """Makes the token endpoint answer `id_token` with new access and refresh tokens."""
        self.provider.token_answer = lambda _request: (200, self.provider.tokens(id_token))

    def come_back(self, attempt, server=None, cookies=None, extra=None):
        """The return from the provider for `attempt`, with a new code, the attempt's cookie
        unless `cookies` is given, and the parameters `extra`."""
        query = {"code": self.provider.keep(f"code-{attempt.state[:8]}"), "state": attempt.state}
        query.update(extra or {})
        target = (server or self.server).return_address(query)
        return (server or self.server).navigate(target, attempt.cookies if cookies is None else cookies)

    def sign_in(self, server=None, **changes):
        """A whole sign-in whose ID token has `changes`; returns the answer of the return."""
        attempt = self.start(server)
        self.answer_with(self.provider.id_token(attempt.nonce, **changes))
        return self.come_back(attempt, server)

    def session_of(self, answer):
        """The session cookie `answer` sets, which only a sign-in that succeeded sets."""
        value = answer.cookies().get(SESSION_COOKIE)
        self.assertTrue(value, "the sign-in did not open a session")
        return {SESSION_COOKIE: value}

    def assert_refused(self, answer):
        """The return was refused: the failure page, and no session."""
        self.assertEqual(answer.status, 200)
        self.assertFalse(answer.cookies().get(SESSION_COOKIE), "a refused return opened a session")
