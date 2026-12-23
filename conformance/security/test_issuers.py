"""The attacks that mix two issuers of one installation (REL-5, the row `GET /signin/return/{issuer}`
of the threat model): the return address of the other, an `iss` of the other, a token of the
other, a sign-out token of the other with the same `sid`, and a group chosen to match an
administrator's; and what two companies side by side are: people who never mix. Each case runs
against the real server; the frame then finds no token of either in any log, answer, address or
stored file."""
import json

from conformance.security.issuers import (
    ADMINISTRATORS_GROUP, FIRST, SECOND, SECOND_NAME, IssuersCase, TwoIssuersServer,
)

SESSION_ENDED = b"CYX_SIGN_SESSION_ENDED"
SIGN_FAILED = b"CYX_SIGN_FAILED"
TOKEN_INVALID = b"CYX_SIGN_TOKEN_INVALID"
ROUTE_NOT_FOUND = b"CYX_HTTP_ROUTE_NOT_FOUND"
SIGN_IN_PAGE = b"0;url=/#signin\""
BOTH = (FIRST, SECOND)


def other_than(entry):
    """The entry that is not `entry`."""
    return SECOND if entry == FIRST else FIRST


class MixedReturns(IssuersCase):
    """An answer, a code or a token of one issuer given as if it were of the other."""

    def assert_mix_refused(self, attempt, arrived, **extra):
        """The answer to `attempt` that arrives at `arrived` is refused, no provider called."""
        before = self.called()
        answer = self.come_back_to(arrived, attempt, **extra)
        self.assert_refused(answer)
        self.assertIn(SIGN_FAILED, answer.body)
        self.assertEqual(self.called(), before, "a provider was called")

    def test_rel_5_5_case_25_an_answer_at_the_return_address_of_the_other_issuer(self):
        for entry in BOTH:
            with self.subTest(attempt=entry):
                attempt = self.start_at(entry)
                self.answer_at(FIRST, attempt)
                self.answer_at(SECOND, attempt)
                self.assert_mix_refused(attempt, other_than(entry))
                self.assert_mix_refused(attempt, entry)

    def test_rel_5_5_sgn_3_4_an_answer_whose_iss_is_the_other_issuer(self):
        for entry in BOTH:
            with self.subTest(attempt=entry):
                attempt = self.start_at(entry)
                self.answer_at(entry, attempt)
                issuer = self.provider_of(other_than(entry)).issuer
                self.assert_mix_refused(attempt, entry, iss=issuer)

    def test_rel_5_1_an_id_token_of_the_other_issuer(self):
        for entry in BOTH:
            other = self.provider_of(other_than(entry))
            with self.subTest(attempt=entry):
                attempt = self.start_at(entry)
                id_token = other.id_token(attempt.nonce)
                provider = self.provider_of(entry)
                provider.token_answer = lambda _request, p=provider, t=id_token: (200, p.tokens(t))
                self.assert_refused(self.come_back_to(entry, attempt))

    def test_rel_5_1_an_id_token_that_states_the_other_issuer(self):
        for entry in BOTH:
            with self.subTest(attempt=entry):
                attempt = self.start_at(entry)
                self.answer_at(entry, attempt, iss=self.provider_of(other_than(entry)).issuer)
                self.assert_refused(self.come_back_to(entry, attempt))

    def test_rel_5_5_the_parameter_issuer_of_an_answer_chooses_nothing(self):
        attempt = self.start_at(SECOND)
        self.answer_at(SECOND, attempt)
        self.provider.received.clear()
        self.session_of(self.come_back_to(SECOND, attempt, issuer=FIRST))
        self.assertEqual(self.provider.received, [], "the other provider was called")

    def test_rel_5_5_a_return_address_of_no_issuer_is_an_unknown_path(self):
        attempt = self.start_at(SECOND)
        unknown = self.server.navigate("/signin/unknown", attempt.cookies)
        self.assertEqual(unknown.status, 404)
        for name in ("nobody", FIRST, "Partner", "%70artner"):
            answer = self.server.navigate(f"/signin/return/{name}?state={attempt.state}", attempt.cookies)
            with self.subTest(name=name):
                self.assertEqual(answer.status, 404)
                self.assertIn(ROUTE_NOT_FOUND, answer.body)
                self.assertEqual(answer.cookies(), unknown.cookies())
        self.answer_at(SECOND, attempt)
        self.session_of(self.come_back_to(SECOND, attempt))

    def test_rel_5_4_case_24_a_start_that_names_no_issuer_starts_nothing(self):
        before, stored = self.called(), len(self.server.stored())
        for query in ("", "?issuer=nobody", "?issuer=", f"?issuer={FIRST}&issuer={SECOND}",
                      f"?place=/x&issuer={self.partner.issuer}"):
            answer = self.server.navigate(f"/signin{query}")
            with self.subTest(query=query):
                self.assertEqual(answer.status, 200)
                self.assertIn(SIGN_IN_PAGE, answer.body)
                self.assertEqual(answer.cookies(), {})
        self.assertEqual(self.called(), before)
        attempts = [path for path in self.server.stored() if path.startswith("sign_in")]
        self.assertEqual(attempts, [])
        self.assertGreaterEqual(len(self.server.stored()), stored)


class PeopleOfTwoIssuers(IssuersCase):
    """The people, groups, sessions and sign-outs of two issuers side by side."""

    def test_rel_5_2_case_22_one_sub_at_two_issuers_is_two_people(self):
        same = {"name": "Invented Person", "email": "person@invented.example"}
        first = self.session_of(self.sign_in_at(FIRST, **same))
        second = self.session_of(self.sign_in_at(SECOND, **same))
        people = [json.loads(self.me(session).body)["id"] for session in (first, second)]
        self.assertEqual(people[0]["subject"], people[1]["subject"])
        self.assertEqual([person["issuer"] for person in people],
                         [self.provider.issuer, self.partner.issuer])
        listed = json.loads(self.server.api("GET", "/api/v1/me/sessions", first).body)
        self.assertEqual(len(listed["sessions"]), 1)

    def test_rel_5_3_case_23_a_group_chosen_to_match_an_administrators_gives_nothing(self):
        for groups in ([ADMINISTRATORS_GROUP], ["invented-readers", ADMINISTRATORS_GROUP]):
            answer = self.sign_in_at(SECOND, groups=groups)
            with self.subTest(groups=groups):
                if len(groups) == 1:
                    self.assert_refused(answer)
                    continue
                session = self.session_of(answer)
                refused = self.server.api("GET", "/api/v1/admin/health", session)
                self.assertEqual(refused.status, 403)
        administrator = self.session_of(self.sign_in_at(FIRST, groups=[ADMINISTRATORS_GROUP]))
        health = self.server.api("GET", "/api/v1/admin/health", administrator)
        self.assertEqual(health.status, 200)
        listed = json.loads(health.body)["identity_providers"]
        self.assertEqual([provider["id"] for provider in listed], [FIRST, SECOND])

    def test_rel_5_6_case_26_a_sign_out_token_ends_only_the_sessions_of_its_issuer(self):
        first = self.session_of(self.sign_in_at(FIRST))
        second = self.session_of(self.sign_in_at(SECOND))
        self.assertEqual(self.back_channel(self.logout_token(SECOND)).status, 200)
        self.assertEqual(self.me(second).status, 401)
        self.assertEqual(self.me(first).status, 200)

    def test_rel_5_6_a_sign_out_token_signed_by_the_other_issuer_or_of_none_is_refused(self):
        sessions = [self.session_of(self.sign_in_at(entry)) for entry in BOTH]
        for logout_token in (
            self.logout_token(FIRST, key=self.partner.key),
            self.logout_token(SECOND, key=self.provider.key),
            self.logout_token(SECOND, iss="https://invented-nobody.example"),
            self.logout_token(SECOND, iss=None),
            self.logout_token(SECOND, iss=[self.partner.issuer]),
        ):
            answer = self.back_channel(logout_token)
            self.assertEqual(answer.status, 400)
            self.assertIn(TOKEN_INVALID, answer.body)
        self.assertEqual([self.me(session).status for session in sessions], [200, 200])

    def test_rel_5_6_a_sign_out_goes_to_the_issuer_of_the_session(self):
        for entry in BOTH:
            session = self.session_of(self.sign_in_at(entry))
            answer = json.loads(self.server.api("POST", "/signout", session).body)
            with self.subTest(entry=entry):
                self.assertTrue(answer["address"].startswith(f"{self.provider_of(entry).issuer}/logout?"))
                self.assertEqual("logout_hint=" in answer["address"], entry == SECOND)
            again = json.loads(self.server.api("POST", "/signout", session).body)
            self.assertNotIn("address", again)

    def test_rel_5_6_case_27_the_sessions_of_an_issuer_that_leaves_end(self):
        first = self.session_of(self.sign_in_at(FIRST))
        second = self.session_of(self.sign_in_at(SECOND))
        store = self.server.store
        self.server.__exit__(None, None, None)
        after = self.start_server("after", store=store, only=FIRST)
        ended = self.me(second, after)
        self.assertEqual(ended.status, 401)
        self.assertIn(SESSION_ENDED, ended.body)
        self.assertEqual(self.me(first, after).status, 200)
        after.__exit__(None, None, None)
        back = self.start_server("back", store=store)
        self.assertEqual(self.me(second, back).status, 401)
        self.assertEqual(self.me(first, back).status, 200)

    def test_rel_5_8_case_29_the_browser_receives_the_names_and_no_address(self):
        answer = self.server.request("GET", "/installation")
        issuers = json.loads(answer.body)["issuers"]
        self.assertEqual(issuers, [{"id": FIRST, "name": "localhost"},
                                   {"id": SECOND, "name": SECOND_NAME}])
        for provider in (self.provider, self.partner):
            self.assertNotIn(provider.issuer.encode("ascii"), answer.body)


class OneDown(IssuersCase):
    """A server that starts while the second provider does not answer (REL-5.7)."""

    def setUp(self):
        self.up = False
        answer = self.partner.answer
        self.partner.answer = lambda request: answer(request) if self.up else (503, {})
        self.addCleanup(delattr, self.partner, "answer")
        super().setUp()

    def test_rel_5_7_case_28_it_starts_with_the_first_and_takes_the_second_once_it_answers(self):
        self.assertIn('"message":"FAIL identity.discovery CYX_SIGN_PROVIDER_UNAVAILABLE /identity/issuers/1/issuer"}\n',
                      self.server.printed())
        first = self.session_of(self.sign_in_at(FIRST))
        self.assertEqual(self.me(first).status, 200)
        refused = self.server.navigate(f"/signin?issuer={SECOND}")
        self.assertIn(b"CYX_SIGN_PROVIDER_UNAVAILABLE", refused.body)
        self.up = True
        self.session_of(self.sign_in_at(SECOND))
        self.assertEqual(self.me(first).status, 200)

    def test_rel_5_7_case_28_it_does_not_start_with_both_down(self):
        answer = self.provider.answer
        self.provider.answer = lambda request: (503, {})
        try:
            with self.assertRaisesRegex(RuntimeError, "ceyx serve stopped"):
                with TwoIssuersServer(f"{self.case_folder}/both", self.certificates,
                                      (self.provider, self.partner)):
                    pass
        finally:
            del self.provider.answer
        self.assertIsNotNone(answer)
