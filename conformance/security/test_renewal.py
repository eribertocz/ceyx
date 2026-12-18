"""The renewal of the access tokens by `ceyx serve`: rows 8, 9, 10, 35, 36 and 37 of the "Test
cases" table of sign-in (SGN-5.3 to SGN-5.5, SGN-6.5, SGN-6.6), each a failure or a contest
around a renewal, and sign-in test case 18 (SGN-1.3) over each of them: the frame finds no token
in any log, trace, error, address or stored file.

The server renews a token 60 seconds before it expires (SGN-5.3), so a sign-in whose access token
lives 62 seconds is renewed about 2 seconds later. A session is renewed by the servers that met
it on a request (`GET /api/v1/capabilities`). The provider answers each refresh as the case
says, and keeps when it came and the refresh token it carried.
"""
import time

from conformance.security.case import SecurityCase
from conformance.security.object_store import ObjectStore, ObjectStoreServer
from conformance.security.provider import token

# An access token renewed 2 seconds after the sign-in (SGN-5.3).
SHORT_LIFE_SECONDS = 62
# An access token not renewed during a case.
LONG_LIFE_SECONDS = 3600
# An access token renewed 5 seconds after the sign-in (SGN-5.3).
FIVE_SECONDS_LIFE = 65
RENEWAL_AHEAD_SECONDS = 60
# An access token that expires while the provider cannot be reached (SGN-5.3).
EXPIRED_SOON_SECONDS = 2
# How long a case waits for what it expects, and how often it looks.
WAIT_SECONDS = 30
LOOK_SECONDS = 0.1
# How long a case waits to see that nothing more comes.
QUIET_SECONDS = 4
# A claim without result is taken over after 30 seconds (SGN-5.4).
TAKE_OVER_SECONDS = 30
# The pauses between the tries while the provider cannot be reached: 1, 2, 4 seconds, each with
# up to half more as its random part (SGN-5.5, PRF-5.7), and a little more for the machine.
PAUSES_SECONDS = (1, 2, 4)
RANDOM_PART = 0.5
MACHINE_SECONDS = 0.6
CAPABILITIES = "/api/v1/capabilities"
SESSION_ENDED = b"CYX_SIGN_SESSION_ENDED"
OTHER_PERSON = "invented-person-0002"
NOT_REACHABLE = (503, {"error": "temporarily_unavailable"})
REFUSED = (400, {"error": "invalid_grant"})


def grant_of(request):
    """The `grant_type` of a request to the token endpoint."""
    return (request["form"].get("grant_type") or [""])[0]


class Renewals(SecurityCase):
    """Sessions whose access tokens the server renews."""

    def setUp(self):
        super().setUp()
        self.refreshes = []
        self.refresh_answer = None
        self.life = SHORT_LIFE_SECONDS
        self.id_token = None

    def token_endpoint(self, request):
        """The sign-in's tokens for a code; for a refresh, the answer of the case."""
        if grant_of(request) != "refresh_token":
            return 200, self.tokens(self.id_token, self.life)
        used = (request["form"].get("refresh_token") or [""])[0]
        self.refreshes.append((time.monotonic(), used))
        return self.refresh_answer(request)

    def tokens(self, id_token, life):
        """New access and refresh tokens that live `life` seconds, with `id_token` if any."""
        answer = {
            "token_type": "Bearer",
            "access_token": self.provider.keep(token("access")),
            "refresh_token": self.provider.keep(token("refresh")),
            "expires_in": life,
        }
        if id_token is not None:
            answer["id_token"] = self.provider.keep(id_token)
        return answer

    def renewed(self, life=LONG_LIFE_SECONDS, **changes):
        """The answer of a refresh with new tokens of `life` seconds, and an ID token of the
        same person with `changes` (no `nonce` at renewal), or none when `changes` holds
        `id_token=None`."""
        if "id_token" in changes:
            return lambda _request: (200, self.tokens(None, life))
        return lambda _request: (200, self.tokens(self.provider.id_token(None, **changes), life))

    def signed_in(self, server=None):
        """A session signed in on `server` whose access token lives `self.life` seconds, met by
        a request on `server`."""
        server = server or self.server
        attempt = self.start(server)
        self.id_token = self.provider.id_token(attempt.nonce)
        self.provider.token_answer = self.token_endpoint
        session = self.session_of(self.come_back(attempt, server))
        self.assertEqual(self.capabilities(session, server).status, 200)
        return session

    def two_servers(self):
        """Two servers that share one object store (a local folder serves one server only,
        STO-4.3)."""
        store = self.stack.enter_context(ObjectStore(self.certificates))
        servers = []
        for name in ("first", "second"):
            folder = f"{self.case_folder}/{name}"
            server = ObjectStoreServer(
                folder, self.certificates, self.provider, self.extra_configuration, store)
            self.servers.append(server)
            servers.append(self.stack.enter_context(server))
        return servers

    def capabilities(self, session, server=None):
        """`GET /api/v1/capabilities` of the browser application with `session`."""
        return (server or self.server).api("GET", CAPABILITIES, session)

    def wait_for(self, condition, seconds=WAIT_SECONDS):
        """Waits until `condition()` holds, failing after `seconds`."""
        deadline = time.monotonic() + seconds
        while time.monotonic() < deadline:
            if condition():
                return
            time.sleep(LOOK_SECONDS)
        self.fail("the expected renewal did not come")

    def assert_ends(self, session, server=None):
        """The session ends at its renewal: its requests answer `CYX_SIGN_SESSION_ENDED`."""
        self.wait_for(lambda: self.capabilities(session, server).status != 200)
        self.assertIn(SESSION_ENDED, self.capabilities(session, server).body)

    def test_sgn_5_3_the_token_is_renewed_60_seconds_before_it_expires(self):
        self.life = FIVE_SECONDS_LIFE
        self.refresh_answer = self.renewed()
        signed_in = time.monotonic()
        session = self.signed_in()
        self.wait_for(lambda: self.refreshes)
        ahead = FIVE_SECONDS_LIFE - RENEWAL_AHEAD_SECONDS
        self.assertGreaterEqual(self.refreshes[0][0] - signed_in, ahead - MACHINE_SECONDS)
        self.assertLessEqual(self.refreshes[0][0] - signed_in, ahead + 1 + MACHINE_SECONDS)
        time.sleep(QUIET_SECONDS)
        self.assertEqual(len(self.refreshes), 1, "a token of an hour is not renewed again")
        self.assertEqual(self.capabilities(session).status, 200)

    def test_sgn_5_3_sgn_5_5_a_token_known_expired_ends_the_session_while_unreachable(self):
        self.life = EXPIRED_SOON_SECONDS
        self.refresh_answer = lambda _request: NOT_REACHABLE
        session = self.signed_in()
        self.assert_ends(session)
        self.assertGreaterEqual(len(self.refreshes), 2, "tried again while the token was valid")

    def test_sgn_1_3_sgn_6_2_row_8_a_person_removed_from_their_group(self):
        self.refresh_answer = self.renewed(groups=["invented-elsewhere"])
        session = self.signed_in()
        self.assert_ends(session)
        self.assertEqual(len(self.refreshes), 1)

    def test_sgn_1_3_sgn_5_4_row_9_two_servers_renew_the_same_session_at_once(self):
        first, other = self.two_servers()
        self.refresh_answer = self.renewed()
        session = self.signed_in(first)
        self.assertEqual(self.capabilities(session, other).status, 200)
        self.wait_for(lambda: self.refreshes)
        time.sleep(QUIET_SECONDS)
        self.assertEqual(len(self.refreshes), 1, "one renewal")
        self.assertEqual(self.capabilities(session, first).status, 200)
        self.assertEqual(self.capabilities(session, other).status, 200)

    def test_sgn_1_3_sgn_5_5_row_10_the_provider_down_during_renewal(self):
        self.refresh_answer = lambda _request: NOT_REACHABLE
        self.life = RENEWAL_AHEAD_SECONDS + 15
        session = self.signed_in()
        self.wait_for(lambda: len(self.refreshes) >= len(PAUSES_SECONDS) + 1)
        self.assertEqual(self.capabilities(session).status, 200, "the token is still valid")
        times = [moment for moment, _used in self.refreshes]
        for number, pause in enumerate(PAUSES_SECONDS):
            waited = times[number + 1] - times[number]
            self.assertGreaterEqual(waited, pause, f"the pause after try {number + 1}")
            self.assertLessEqual(waited, pause * (1 + RANDOM_PART) + MACHINE_SECONDS)

    def test_sgn_5_5_a_refusal_of_the_provider_ends_the_session(self):
        self.refresh_answer = lambda _request: REFUSED
        session = self.signed_in()
        self.assert_ends(session)
        self.assertEqual(len(self.refreshes), 1)

    def test_sgn_1_3_sgn_5_4_row_35_the_renewing_server_stops_after_its_claim(self):
        first, other = self.two_servers()

        def stop_the_first(_request):
            first.process.kill()
            first.process.wait()
            self.refresh_answer = self.renewed()
            return NOT_REACHABLE

        self.refresh_answer = stop_the_first
        session = self.signed_in(first)
        self.wait_for(lambda: self.refreshes)
        self.assertEqual(self.capabilities(session, other).status, 200)
        self.wait_for(lambda: len(self.refreshes) >= 2, TAKE_OVER_SECONDS + WAIT_SECONDS)
        self.assertGreaterEqual(self.refreshes[1][0] - self.refreshes[0][0], TAKE_OVER_SECONDS)
        self.assertEqual(self.refreshes[1][1], self.refreshes[0][1], "the claim taken over")
        time.sleep(QUIET_SECONDS)
        self.assertEqual(len(self.refreshes), 2)
        self.assertEqual(self.capabilities(session, other).status, 200, "the session goes on")

    def test_sgn_1_3_sgn_6_5_row_36_a_renewal_answers_an_id_token_of_another_sub(self):
        self.refresh_answer = self.renewed(sub=OTHER_PERSON)
        self.assert_ends(self.signed_in())

    def test_sgn_1_3_sgn_6_5_row_36_a_renewal_answers_user_information_of_another_sub(self):
        self.refresh_answer = self.renewed(id_token=None)
        self.provider.user_information = lambda _request: (
            200, {"sub": OTHER_PERSON, "groups": ["invented-readers"]})
        self.assert_ends(self.signed_in())

    def test_sgn_1_3_sgn_6_6_row_37_a_renewal_without_id_token_reads_user_information(self):
        self.refresh_answer = self.renewed(id_token=None)
        self.provider.user_information = lambda _request: (
            200, {"sub": "invented-person-0001", "groups": ["invented-readers"]})
        session = self.signed_in()
        self.wait_for(lambda: self.refreshes)
        self.wait_for(lambda: any(
            request["path"].startswith("/userinfo") for request in list(self.provider.received)))
        time.sleep(QUIET_SECONDS)
        self.assertEqual(self.capabilities(session).status, 200)

    def test_sgn_1_3_sgn_6_6_row_37_a_renewal_without_id_token_whose_user_information_fails(self):
        self.refresh_answer = self.renewed(id_token=None)
        self.provider.user_information = lambda _request: (500, {"error": "server_error"})
        self.assert_ends(self.signed_in())
