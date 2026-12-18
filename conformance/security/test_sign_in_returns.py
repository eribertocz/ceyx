"""Sign-in test case 18 (SGN-1.3) over the failures of the start and of the return: rows 2 to
7 and 21 to 23 of the "Test cases" table of sign-in, and 27, signing in again over a session.
Each case drives the failure against the real server; the frame then finds no token in any log,
trace, error, address or stored file."""
import re
from urllib.parse import urlencode

from conformance.security.case import ATTEMPT_COOKIE, SESSION_COOKIE, Attempt, SecurityCase
from conformance.security.signing import RsaKey, signed_hs256, signed_rs256, unsigned

ATTACKER_KEY_SEED = 20270112
LARGE_TOKEN_BYTES = 17 * 1024
STARTS_IN_A_MINUTE = 20
RANDOM_BITS = re.compile(r"^[0-9a-f]{64}$")


class ReturnFailures(SecurityCase):
    """The failures of the return, each refused without letting a token out."""

    def refused_with(self, id_token):
        """Signs in with `id_token` as the provider's answer and asserts the return refused."""
        attempt = self.start()
        self.answer_with(self.provider.keep(id_token(attempt.nonce)))
        self.assert_refused(self.come_back(attempt))

    def test_sgn_1_3_row_2_an_answer_with_a_state_already_used(self):
        attempt = self.start()
        self.answer_with(self.provider.id_token(attempt.nonce))
        self.session_of(self.come_back(attempt))
        self.answer_with(self.provider.id_token(attempt.nonce))
        self.assert_refused(self.come_back(attempt))

    def test_sgn_1_3_row_3_an_id_token_signed_with_none(self):
        self.refused_with(lambda nonce: unsigned(self.provider.claims(nonce)))

    def test_sgn_1_3_row_3_an_id_token_signed_with_a_symmetric_algorithm(self):
        secret = b"invented-symmetric-secret"
        self.refused_with(
            lambda nonce: signed_hs256(secret, self.provider.claims(nonce), self.provider.key.kid)
        )

    def test_sgn_1_3_row_3_an_id_token_with_its_key_carried_in_it(self):
        attacker = RsaKey(ATTACKER_KEY_SEED, self.provider.key.kid)
        self.refused_with(
            lambda nonce: signed_rs256(
                attacker, self.provider.claims(nonce), {"jwk": attacker.public_jwk()}
            )
        )

    def test_sgn_1_3_row_4_an_id_token_for_another_audience(self):
        self.refused_with(lambda nonce: self.provider.id_token(nonce, aud="invented-other-client"))

    def test_sgn_1_3_row_4_an_id_token_for_another_authorized_party(self):
        self.refused_with(lambda nonce: self.provider.id_token(nonce, azp="invented-other-client"))

    def test_sgn_1_3_row_4_an_id_token_with_another_nonce(self):
        self.refused_with(lambda _nonce: self.provider.id_token("invented-other-nonce"))

    def test_sgn_1_3_row_4_an_expired_id_token(self):
        claims = self.provider.claims("")
        self.refused_with(
            lambda nonce: self.provider.id_token(
                nonce, iat=claims["iat"] - 7200, exp=claims["iat"] - 3600
            )
        )

    def test_sgn_1_3_row_4_an_id_token_without_subject(self):
        self.refused_with(lambda nonce: self.provider.id_token(nonce, sub=None))

    def test_sgn_1_3_row_4_an_id_token_of_17_kib(self):
        self.refused_with(
            lambda nonce: self.provider.id_token(nonce, padding="x" * LARGE_TOKEN_BYTES)
        )

    def test_sgn_1_3_row_5_a_return_address_changed_in_the_answer(self):
        attempt = self.start()
        self.answer_with(self.provider.id_token(attempt.nonce))
        elsewhere = "https://invented-elsewhere.example/"
        changed = {"redirect_uri": elsewhere, "place": elsewhere}
        answer = self.come_back(attempt, extra=changed)
        self.session_of(answer)
        self.assertNotIn(b"invented-elsewhere", answer.body)

    def test_sgn_1_3_row_6_a_person_in_no_configured_group(self):
        self.refused_with(lambda nonce: self.provider.id_token(nonce, groups=["invented-nobody"]))

    def test_sgn_1_3_row_7_a_groups_claim_missing(self):
        self.refused_with(lambda nonce: self.provider.id_token(nonce, groups=None))

    def test_sgn_1_3_row_7_a_groups_claim_that_is_not_a_list(self):
        self.refused_with(lambda nonce: self.provider.id_token(nonce, groups="invented-readers"))

    def test_sgn_1_3_row_21_a_valid_answer_in_a_browser_that_did_not_start_it(self):
        attempt = self.start()
        self.answer_with(self.provider.id_token(attempt.nonce))
        self.assert_refused(self.come_back(attempt, cookies={}))

    def test_sgn_1_3_row_22_the_return_and_an_arrival_from_another_site(self):
        attempt = self.start()
        self.answer_with(self.provider.id_token(attempt.nonce))
        query = urlencode({"code": self.provider.keep("code-from-the-provider"), "state": attempt.state})
        page = self.server.navigate(f"/signin/return?{query}", attempt.cookies, site="cross-site")
        self.assertEqual(page.status, 200)
        session = self.session_of(page)
        self.assertEqual(self.server.navigate("/", session).status, 200)
        arrival = self.server.navigate("/signin", site="cross-site")
        self.assertEqual(arrival.status, 200)
        self.assertIsNone(arrival.header("Location"))

    def test_sgn_1_3_row_27_signing_in_again_over_a_session(self):
        session = self.session_of(self.sign_in())
        attempt = Attempt(self.server.navigate("/signin", session))
        self.answer_with(self.provider.id_token(attempt.nonce))
        cookies = {**session, **attempt.cookies}
        self.session_of(self.come_back(attempt, cookies=cookies))


    def test_sgn_1_3_the_cookies_carry_random_bits_and_nothing_else(self):
        self.sign_in()
        self.refused_with(lambda nonce: self.provider.id_token(nonce, aud="invented-other-client"))
        set_cookies = [cookie for answer in self.server.answers for cookie in answer.cookies().items()]
        self.assertTrue(set_cookies)
        for name, value in set_cookies:
            self.assertIn(name, (SESSION_COOKIE, ATTEMPT_COOKIE))
            if value:
                self.assertRegex(value, RANDOM_BITS)


class StartFailures(SecurityCase):
    """Too many starts from one address, with the limit of the configuration's default."""

    extra_configuration = ""

    def test_sgn_1_3_row_23_twenty_one_starts_in_a_minute_from_one_address(self):
        for _ in range(STARTS_IN_A_MINUTE):
            self.start()
        refused = self.server.navigate("/signin")
        self.assertNotEqual(refused.status, 302)
        self.assertIsNone(refused.header("Location"))

