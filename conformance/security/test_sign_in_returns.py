"""Sign-in test case 18 (SGN-1.3) over the failures of the start and of the return: rows 2 to
7 and 21 to 23 of the "Test cases" table of sign-in, and 27, signing in again over a session.
Each case drives the failure against the real server; the frame then finds no token in any log,
trace, error, address or stored file. Then the reason of each refusal in the log (SGN-12)."""
import re
from urllib.parse import urlencode

from conformance.security.case import ATTEMPT_COOKIE, SESSION_COOKIE, Attempt, SecurityCase
from conformance.security.otlp import Receiver, attributes, fields, items_of
from conformance.security.server import Server
from conformance.security.signing import RsaKey, signed_hs256, signed_rs256, unsigned

ATTACKER_KEY_SEED = 20270112
LARGE_TOKEN_BYTES = 17 * 1024
STARTS_IN_A_MINUTE = 20
STOP_WITHIN_SECONDS = 30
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


class ReasonsInTheLog(SecurityCase):
    """SGN-12: the log says why a sign-in was refused, and nothing the provider wrote."""

    TOKEN = "invented-token-the-provider-writes"
    HOSTILE = f"{TOKEN}\n<b>{TOKEN}</b>"
    PUSHED_PATH = "/pushed"
    DISCOVERY_PATH = "/.well-known/openid-configuration"

    entry_keys = ""

    def setUp(self):
        self.provider.scripted = {}
        self.provider.offers = {}
        self.provider.header_text = None
        super().setUp()

    def start_server(self, name="server", keys=None, store=None):
        folder = f"{self.case_folder}/{name}"
        server = Server(folder, self.certificates, self.provider, self.extra_configuration, keys, store)
        text = server.configuration.read_text(encoding="utf-8")
        proof = 'client_secret = { env = "CLIENT_SECRET" }\n'
        self.assertIn(proof, text)
        server.configuration.write_text(text.replace(proof, proof + self.entry_keys), encoding="utf-8")
        self.servers.append(server)
        return self.stack.enter_context(server)

    def refusals(self, server=None):
        """The name, the level and what the provider answered of each line of a refusal or of a
        scope that was not given."""
        return [
            (record["message"].split(".", 1)[1], record["level"], record.get("neighbor_code"),
             record.get("neighbor_status"))
            for record in (server or self.server).records()
            if record["message"].startswith("sign_in_")
        ]

    def errors(self):
        """The answer of an error that writes the text everywhere it can."""
        return {"error": self.HOSTILE, "error_description": self.HOSTILE, "error_uri": self.HOSTILE,
                self.HOSTILE: self.HOSTILE}

    def pushed_attempt(self, server):
        """The attempt of a start whose request was pushed: its `state` and `nonce` are in what the
        provider received."""
        answer = server.navigate("/signin")
        self.assertEqual(answer.status, 302, answer.text())
        form = self.provider.received[-1]["form"]
        attempt = Attempt.__new__(Attempt)
        attempt.state, attempt.nonce = form["state"][0], form["nonce"][0]
        attempt.cookies = {ATTEMPT_COOKIE: answer.cookies()[ATTEMPT_COOKIE]}
        return attempt

    def hostile_starts(self, server):
        """Starts whose provider writes the text in each answer of the start; gives the names of
        their refusals."""
        scripted = self.provider.scripted
        for path, names in (
            (self.DISCOVERY_PATH, ("discovery_failed", "discovery_failed")),
            ("/jwks", ("keys_failed", "keys_failed")),
            (self.PUSHED_PATH, ("pushed_request_refused", "pushed_request_failed")),
        ):
            for (status, document), name in zip(((400, self.errors()), (200, self.HOSTILE)), names):
                scripted[path] = (status, document)
                self.assertEqual(server.navigate("/signin").status, 200)
                yield name
            del scripted[path]
        scripted[self.PUSHED_PATH] = (201, {"request_uri": "urn:invented:request", **self.errors()})

    def hostile_returns(self, server):
        """Returns that write the text in each parameter, in the token answer and in the ID token;
        gives the names of their refusals."""
        text = self.HOSTILE
        for extra, name in (
            ({"state": text}, "state_unknown"),
            ({"iss": text}, "issuer_different"),
            ({"error": text, "error_description": text, "error_uri": text}, "provider_error"),
        ):
            attempt = self.pushed_attempt(server)
            self.assert_refused(self.come_back(attempt, server, extra=extra))
            yield name
        for status, document in ((400, self.errors()), (200, text)):
            attempt = self.pushed_attempt(server)
            self.provider.token_answer = lambda _request, answer=(status, document): answer
            self.assert_refused(self.come_back(attempt, server, extra={"code": text}))
            yield "exchange_failed"
        for changes, name in (
            ({"iss": text}, "issuer"), ({"aud": text}, "audience"), ({"nonce": text}, "nonce"),
            ({"groups": [text]}, "no_role"), ({"groups": text}, "no_groups"),
        ):
            attempt = self.pushed_attempt(server)
            nonce = changes.pop("nonce", attempt.nonce)
            self.answer_with(self.provider.id_token(nonce, **changes))
            self.assert_refused(self.come_back(attempt, server))
            yield name
        attempt = self.pushed_attempt(server)
        self.answer_with(text)
        self.provider.issued.discard(text)
        self.assert_refused(self.come_back(attempt, server))
        yield "size_and_form"

    def hostile_scope(self, server):
        """A person who enters, the scopes of the token answer being the text."""
        attempt = self.pushed_attempt(server)
        tokens = self.provider.tokens(self.provider.id_token(attempt.nonce))
        self.provider.token_answer = lambda _request: (200, {**tokens, "scope": self.HOSTILE})
        self.session_of(self.come_back(attempt, server))

    def drive(self, server):
        """Has the provider write the text in every place it can; gives the names of the lines
        `server` must have written, in order."""
        self.provider.offers = {
            "pushed_authorization_request_endpoint": f"{self.provider.issuer}{self.PUSHED_PATH}"}
        self.provider.header_text = self.HOSTILE.replace("\n", " ")
        names = [*self.hostile_starts(server), *self.hostile_returns(server)]
        self.hostile_scope(server)
        return names + ["accipiter_discover", "accipiter_query"]

    def assert_not_said(self, text):
        """Nothing of the text of the provider is in `text`."""
        for part in (self.TOKEN, "<b>", "</b>"):
            self.assertNotIn(part, text)

    def test_sgn_12_4_sgn_12_1_no_text_of_the_provider_is_in_a_line_of_standard_output(self):
        names = self.drive(self.server)
        lines = self.refusals()
        self.assertEqual([name for name, *_ in lines], names)
        self.assertEqual({code for _, _, code, _ in lines}, {None, "unrecognized"})
        self.assert_not_said(self.server.printed())

    def test_sgn_12_4_sgn_12_1_no_text_of_the_provider_reaches_an_otlp_destination(self):
        receiver = self.stack.enter_context(Receiver(self.certificates))
        self.extra_configuration += receiver.configuration("logs")
        server = self.start_server("otlp")
        names = self.drive(server)
        server.ask_to_stop()
        server.process.wait(STOP_WITHIN_SECONDS)
        bodies = receiver.bodies("logs")
        records = [attributes(fields(item).get(6, [])) for body in bodies for item in items_of(body)[2]]
        messages = [record["message"] for record in records]
        sent = [name.split(".", 1)[1] for name in messages if name.startswith("sign_in_")]
        self.assertEqual(sent, names)
        self.assertIn("unrecognized", {record.get("neighbor_code") for record in records})
        for body in bodies:
            self.assert_not_said(body.decode("latin-1"))
        self.assert_not_said(server.printed())

    def test_sgn_12_4_no_text_of_the_user_information_is_in_a_line(self):
        self.entry_keys = 'groups_from = "userinfo"\n'
        server = self.start_server("userinfo")
        self.provider.header_text = self.HOSTILE.replace("\n", " ")
        subject = self.provider.claims("")["sub"]
        expected = []
        for status, document, name, code, said in (
            (403, self.errors(), "user_information_call_failed", "unrecognized", 403),
            (200, self.HOSTILE, "user_information_not_an_object", None, 200),
            (200, {"sub": self.HOSTILE}, "user_information_subject_different", None, 200),
            (200, {"sub": subject, "groups": [self.HOSTILE]}, "no_role", None, None),
            (200, {"sub": subject, "groups": self.HOSTILE}, "no_groups", None, None),
        ):
            self.provider.scripted["/userinfo"] = (status, document)
            self.assert_refused(self.sign_in(server))
            level = "warn" if name == "no_groups" else "info"
            expected.append((name, level, code, said))
        self.assertEqual(self.refusals(server), expected)
        self.assert_not_said(server.printed())

    def test_sgn_12_1_sgn_12_2_case_1_no_role_and_no_groups_give_the_same_bytes(self):
        answers = [self.sign_in(groups=groups) for groups in (["invented-nobody"], None, "invented-readers")]
        self.assertEqual(self.refusals(), [("no_role", "info", None, None)]
                         + [("no_groups", "warn", None, None)] * 2)
        identifier = re.compile(r"[0-9a-f]{8}(?:-[0-9a-f]{4}){3}-[0-9a-f]{12}")
        logged = [record["request_id"] for record in self.server.records()
                  if record["message"].startswith("sign_in_")]
        shown = [identifier.findall(answer.body.decode("utf-8")) for answer in answers]
        self.assertEqual(shown, [[found] for found in logged])
        told = {identifier.sub("", re.sub(r"(?im)^date: .*$", "", answer.text())) for answer in answers}
        self.assertEqual(len(told), 1, told)
