"""Sign-in test case 18 (SGN-1.3) over the failures around a held session: rows 12 to 14, 19,
24, 26 and 29 of the "Test cases" table of sign-in. Each case drives the failure against the
real server; the frame then finds no token in any log, trace, error, address or stored file."""
import shutil

from conformance.security.case import SESSION_COOKIE, SecurityCase
from conformance.security.server import SESSION_KEY

OTHER_SITE = "https://invented-elsewhere.example"
NEW_SESSION_KEY = "404142434445464748494a4b4c4d4e4f505152535455565758595a5b5c5d5e5f"
HELD_REQUESTS = 1000
REQUESTS_PER_MINUTE = 300
TOO_MANY_REQUESTS = b"CYX_ADM_TOO_MANY_REQUESTS"
SESSIONS_FOLDER = "sessions"


def session_objects(server):
    """The names of the session objects of the store of `server`."""
    folder = server.store / SESSIONS_FOLDER
    return sorted(path.name for path in folder.iterdir()) if folder.is_dir() else []


class SessionFailures(SecurityCase):
    """Requests on a session that must fail, and the store of the sessions."""

    def me(self, cookies=None, server=None, **extra):
        """`GET /api/v1/me` of the browser application."""
        return (server or self.server).api("GET", "/api/v1/me", cookies, **extra)

    def test_sgn_1_3_row_12_a_session_cookie_sent_from_another_site(self):
        session = self.session_of(self.sign_in())
        refused = self.me(session, extra_headers={"Origin": OTHER_SITE, "Sec-Fetch-Site": "cross-site"})
        self.assertNotEqual(refused.status, 200)

    def test_sgn_1_3_row_13_a_session_identifier_in_the_address_or_a_header(self):
        session = self.session_of(self.sign_in())
        identifier = session[SESSION_COOKIE]
        in_address = self.server.api("GET", f"/api/v1/me?session={identifier}")
        self.assertNotEqual(in_address.status, 200)
        for header in ("Authorization", "Ceyx-Session", SESSION_COOKIE):
            value = f"Bearer {identifier}" if header == "Authorization" else identifier
            self.assertNotEqual(self.me(extra_headers={header: value}).status, 200)

    def test_sgn_1_3_row_14_the_store_read_without_the_key(self):
        session = self.session_of(self.sign_in())
        names = [str(path) for path in self.server.stored()]
        self.assertTrue(session_objects(self.server))
        for name in names:
            self.assertNotIn(session[SESSION_COOKIE], name)

    def test_sgn_1_3_row_19_a_key_replaced_while_a_session_is_open(self):
        session = self.session_of(self.sign_in())
        store = self.server.store
        self.server.__exit__(None, None, None)
        replaced = self.start_server("replaced", [NEW_SESSION_KEY, SESSION_KEY], store)
        self.assertEqual(self.me(session, replaced).status, 200)
        self.session_of(self.sign_in(replaced))

    def test_sgn_1_3_row_24_the_steps_of_one_session_copied_under_another(self):
        first = self.session_of(self.sign_in())
        before = session_objects(self.server)
        second = self.session_of(self.sign_in(sub="invented-person-0002"))
        [copied_into] = [name for name in session_objects(self.server) if name not in before]
        [copied_from] = before
        store = self.server.store
        self.server.__exit__(None, None, None)
        target = store / SESSIONS_FOLDER / copied_into
        shutil.rmtree(target)
        shutil.copytree(store / SESSIONS_FOLDER / copied_from, target)
        again = self.start_server("again", store=store)
        self.assertNotEqual(self.me(second, again).status, 200)
        self.assertEqual(self.me(first, again).status, 200)

    def test_sgn_1_3_row_26_the_sessions_the_browser_reads_before_the_idle_alert(self):
        session = self.session_of(self.sign_in())
        self.assertEqual(self.server.api("GET", "/api/v1/me/sessions", session).status, 200)

    def test_sgn_1_3_row_29_a_thousand_requests_on_a_held_session(self):
        """The first 300 answer 200; the others answer the limit of ADM-5.1 (ADM-5.2)."""
        session = self.session_of(self.sign_in())
        answers = [self.me(session) for _ in range(HELD_REQUESTS)]
        accepted, refused = answers[:REQUESTS_PER_MINUTE], answers[REQUESTS_PER_MINUTE:]
        self.assertEqual({answer.status for answer in accepted}, {200})
        self.assertEqual({answer.status for answer in refused}, {429})
        for answer in refused:
            self.assertIn(TOO_MANY_REQUESTS, answer.body)

