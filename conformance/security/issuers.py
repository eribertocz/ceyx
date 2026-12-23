"""The frame of the cases of several issuers (REL-5): two stand-in providers, the companies of one
installation, and one `ceyx serve` that signs people in at both at the same time.

The second provider has its own key, its own client and its own groups, so that nothing of one is
worth anything at the other but by a defect of the server.
"""
import json
import secrets
import time
from urllib.parse import parse_qs, urlencode, urlsplit

from conformance.security.case import Attempt, SecurityCase
from conformance.security.leaks import leaks
from conformance.security.provider import CLIENT_ID, Provider
from conformance.security.server import CLIENT_SECRET, Server
from conformance.security.signing import RsaKey, signed_rs256

FIRST, SECOND = "people", "partner"
SECOND_NAME = "Invented Partner"
SECOND_SECRET = "invented-client-secret-of-the-second-issuer"
SECOND_KEY_SEED = 20270113
SECOND_KEY_ID = "invented-partner-key"
ADMINISTRATORS_GROUP = "invented-administrators"
SECOND_PREFIX = "partner/"
BACK_CHANNEL_EVENT = "http://schemas.openid.net/event/backchannel-logout"
FORM = "application/x-www-form-urlencoded"
READERS_LINE = 'readers = ["invented-readers"]\n'


def second_entry(issuer):
    """The second entry of `identity.issuers`, whose groups are read with a prefix (REL-5.3)."""
    return (
        f"[[identity.issuers]]\nid = \"{SECOND}\"\nname = \"{SECOND_NAME}\"\n"
        f"issuer = \"{issuer}\"\nclient_id = \"{CLIENT_ID}\"\n"
        "client_secret = { env = \"SECOND_SECRET\" }\nlogout_hint = true\n"
        f"group_prefix = \"{SECOND_PREFIX}\"\n\n"
    )


class TwoIssuersServer(Server):
    """`ceyx serve` with the entries of two providers, or of the one `only` names."""

    def __init__(self, folder, certificates, providers, extra="", store=None, only=None):
        super().__init__(folder, certificates, providers[0], extra, None, store)
        text = self.configuration.read_text(encoding="utf-8")
        first, roles = text.index("[[identity.issuers]]"), text.index("[roles]\n")
        entries = {FIRST: text[first:roles], SECOND: second_entry(providers[1].issuer)}
        written = "".join(entries[name] for name in ([only] if only else entries))
        text = text[:first] + written + text[roles:].replace(
            READERS_LINE,
            f'readers = ["invented-readers", "{SECOND_PREFIX}invented-readers"]\n'
            f'administrators = ["{ADMINISTRATORS_GROUP}"]\n',
        )
        self.configuration.write_text(text, encoding="utf-8")

    def environment(self):
        """The environment of the server, with the client secret of the second entry."""
        return {**super().environment(), "SECOND_SECRET": SECOND_SECRET}


class IssuersCase(SecurityCase):
    """A case run against a server that signs people in at two providers."""

    @classmethod
    def setUpClass(cls):
        super().setUpClass()
        cls.partner = Provider(cls.certificates)
        cls.partner.key = RsaKey(SECOND_KEY_SEED, SECOND_KEY_ID)
        cls.partner.__enter__()

    @classmethod
    def tearDownClass(cls):
        cls.partner.__exit__(None, None, None)
        super().tearDownClass()

    def setUp(self):
        self.partner.token_answer = None
        self.partner.user_information = None
        self.partner.received.clear()
        super().setUp()

    def tearDown(self):
        for server in self.servers:
            found = leaks(server, self.partner, [SECOND_SECRET, CLIENT_SECRET])
            self.assertEqual(found, [], "a token of the second issuer left the server (SGN-1.3)")
        super().tearDown()

    def start_server(self, name="server", keys=None, store=None, only=None):
        folder = f"{self.case_folder}/{name}"
        providers = (self.provider, self.partner)
        server = TwoIssuersServer(
            folder, self.certificates, providers, self.extra_configuration, store, only)
        self.servers.append(server)
        return self.stack.enter_context(server)

    def provider_of(self, entry):
        """The stand-in provider of the entry `entry`."""
        return self.partner if entry == SECOND else self.provider

    def start_at(self, entry, server=None):
        """Starts a sign-in at `entry`; the person is sent to its provider and to no other."""
        answer = (server or self.server).navigate(f"/signin?issuer={entry}")
        self.assertEqual(answer.status, 302, answer.text())
        address = answer.header("Location")
        self.assertTrue(address.startswith(f"{self.provider_of(entry).issuer}/authorize?"), address)
        self.assertEqual(
            parse_qs(urlsplit(address).query)["redirect_uri"],
            [(server or self.server).origin + self.return_path(entry)],
        )
        return Attempt(answer)

    def return_path(self, entry):
        """The path of the return address of `entry` (REL-5.5)."""
        return "/signin/return" if entry == FIRST else f"/signin/return/{entry}"

    def answer_at(self, entry, attempt, **changes):
        """Makes the token endpoint of `entry` answer a valid ID token of its person, with
        `changes`."""
        provider = self.provider_of(entry)
        id_token = provider.id_token(attempt.nonce, **changes)
        provider.token_answer = lambda _request: (200, provider.tokens(id_token))

    def come_back_to(self, entry, attempt, server=None, **extra):
        """The answer to `attempt` arrives at the return address of `entry`."""
        code = self.provider_of(entry).keep(f"code-{attempt.state[:8]}")
        query = urlencode({"code": code, "state": attempt.state, **extra})
        return (server or self.server).navigate(f"{self.return_path(entry)}?{query}", attempt.cookies)

    def sign_in_at(self, entry, server=None, **changes):
        """A whole sign-in at `entry`; the answer of the return."""
        attempt = self.start_at(entry, server)
        self.answer_at(entry, attempt, **changes)
        return self.come_back_to(entry, attempt, server)

    def me(self, session, server=None):
        """`GET /api/v1/me` on `session`."""
        return (server or self.server).api("GET", "/api/v1/me", session)

    def capabilities(self, session):
        """`GET /api/v1/capabilities` on `session`, read."""
        answer = self.server.api("GET", "/api/v1/capabilities", session)
        self.assertEqual(answer.status, 200, answer.text())
        return json.loads(answer.body)

    def logout_token(self, entry, key=None, **changes):
        """A logout token of the provider of `entry`, signed with `key` or its own, with
        `changes`."""
        provider = self.provider_of(entry)
        now = int(time.time())
        claims = {
            "iss": provider.issuer, "aud": CLIENT_ID, "iat": now, "exp": now + 120,
            "jti": secrets.token_urlsafe(12), "sid": "invented-provider-session",
            "events": {BACK_CHANNEL_EVENT: {}}, **changes,
        }
        claims = {name: value for name, value in claims.items() if value is not None}
        return provider.keep(signed_rs256(key or provider.key, claims, {"typ": "logout+jwt"}))

    def back_channel(self, logout_token):
        """`POST /backchannel-logout` with `logout_token`."""
        body = urlencode({"logout_token": logout_token})
        return self.server.request("POST", "/backchannel-logout", {"Content-Type": FORM}, body)

    def called(self):
        """How many requests both providers received so far."""
        return len(self.provider.received) + len(self.partner.received)
