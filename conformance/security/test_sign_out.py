"""Sign-in test case 18 (SGN-1.3) over signing out: rows 11 and 38 of the "Test cases" table of
sign-in, and the refused logout tokens of back-channel sign-out. Each case drives the failure
against the real server; the frame then finds no token in any log, trace, error, address or
stored file, the address sent to the provider's sign-out included."""
import json
import secrets
import time
from urllib.parse import urlencode, urlsplit

from conformance.security.case import SecurityCase
from conformance.security.provider import CLIENT_ID
from conformance.security.signing import signed_rs256

BACK_CHANNEL_EVENT = "http://schemas.openid.net/event/backchannel-logout"
PROVIDER_SESSION = "invented-provider-session"
FORM = "application/x-www-form-urlencoded"


class SignOutFailures(SecurityCase):
    """Signing out, by the person and by the provider."""

    def logout_token(self, **changes):
        """A logout token of the provider for its session, with `changes`."""
        now = int(time.time())
        claims = {
            "iss": self.provider.issuer,
            "aud": CLIENT_ID,
            "iat": now,
            "exp": now + 120,
            "jti": secrets.token_urlsafe(12),
            "sid": PROVIDER_SESSION,
            "events": {BACK_CHANNEL_EVENT: {}},
        }
        claims.update(changes)
        claims = {name: value for name, value in claims.items() if value is not None}
        header = {"typ": "logout+jwt"}
        return self.provider.keep(signed_rs256(self.provider.key, claims, header))

    def back_channel(self, logout_token):
        """`POST /backchannel-logout` from the provider with `logout_token`."""
        body = urlencode({"logout_token": logout_token})
        return self.server.request("POST", "/backchannel-logout", {"Content-Type": FORM}, body)

    def test_sgn_1_3_row_11_back_channel_sign_out_for_a_sid(self):
        session = self.session_of(self.sign_in())
        self.assertEqual(self.back_channel(self.logout_token()).status, 200)
        self.assertNotEqual(self.server.api("GET", "/api/v1/me", session).status, 200)

    def test_sgn_1_3_row_11_refused_logout_tokens(self):
        session = self.session_of(self.sign_in())
        refused = [
            self.logout_token(nonce="invented-nonce"),
            self.logout_token(events=None),
            self.logout_token(aud="invented-other-client"),
            self.logout_token(sid=None),
        ]
        for logout_token in refused:
            self.assertEqual(self.back_channel(logout_token).status, 400)
        self.assertEqual(self.server.api("GET", "/api/v1/me", session).status, 200)

    def test_sgn_1_3_row_38_sign_out(self):
        session = self.session_of(self.sign_in())
        answer = self.server.api("POST", "/signout", session)
        self.assertEqual(answer.status, 200)
        address = json.loads(answer.body).get("address", "")
        self.assertTrue(address.startswith(f"{self.provider.issuer}/logout"))
        for value in self.provider.issued:
            self.assertNotIn(value, urlsplit(address).query)
        self.assertNotEqual(self.server.api("GET", "/api/v1/me", session).status, 200)
