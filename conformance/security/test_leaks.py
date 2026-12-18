"""The search of sign-in test case 18 (SGN-1.3) finds a token wherever the server lets it out;
without these cases, a search that finds nothing would prove nothing."""
import tempfile
import unittest
from pathlib import Path
from types import SimpleNamespace

from conformance.security.leaks import forms_of, leaks
from conformance.security.server import Answer

ID_TOKEN = "eyJhbGciOiJSUzI1NiJ9.eyJzdWIiOiJpbnZlbnRlZCJ9.aW52ZW50ZWQtc2lnbmF0dXJl"
ACCESS_TOKEN = "access-invented-0001"


class StandInServer:
    """What a server let out, written by the case."""

    def __init__(self, store, printed="", answers=()):
        self.store = Path(store)
        self.answers = list(answers)
        self.output = printed

    def printed(self):
        return self.output

    def stored(self):
        return {path.name: path.read_bytes() for path in self.store.iterdir()}


class SearchTests(unittest.TestCase):
    """Each place of the search, with a token in it."""

    def setUp(self):
        self.folder = tempfile.TemporaryDirectory()
        self.provider = SimpleNamespace(issued={ID_TOKEN, ACCESS_TOKEN}, received=[])

    def tearDown(self):
        self.folder.cleanup()

    def server(self, **parts):
        return StandInServer(self.folder.name, **parts)

    def test_sgn_1_3_a_jwt_is_searched_whole_and_by_its_payload_and_signature(self):
        self.assertEqual(
            forms_of(ID_TOKEN),
            {ID_TOKEN, "eyJzdWIiOiJpbnZlbnRlZCJ9", "aW52ZW50ZWQtc2lnbmF0dXJl"},
        )
        self.assertEqual(forms_of(ACCESS_TOKEN), {ACCESS_TOKEN})

    def test_sgn_1_3_nothing_is_found_when_nothing_leaked(self):
        answer = Answer(200, [("Content-Type", "text/html")], b"<!doctype html>")
        self.assertEqual(leaks(self.server(printed="ok", answers=[answer]), self.provider), [])

    def test_sgn_1_3_a_token_in_the_printed_output_is_found(self):
        found = leaks(self.server(printed=f"refused {ACCESS_TOKEN}"), self.provider)
        self.assertEqual(found, [(ACCESS_TOKEN, "the printed output")])

    def test_sgn_1_3_a_signature_in_an_error_body_is_found(self):
        answer = Answer(400, [], b'{"detail":"aW52ZW50ZWQtc2lnbmF0dXJl"}')
        found = leaks(self.server(answers=[answer]), self.provider)
        self.assertEqual(found, [(ID_TOKEN[:24], "answer 1")])

    def test_sgn_1_3_a_token_in_an_address_is_found(self):
        answer = Answer(302, [("Location", f"https://invented.example/?t={ACCESS_TOKEN}")], b"")
        self.provider.received.append({"path": f"/logout?id_token_hint={ID_TOKEN}"})
        found = leaks(self.server(answers=[answer]), self.provider)
        self.assertIn((ACCESS_TOKEN, "answer 1"), found)
        self.assertIn((ID_TOKEN[:24], "the address of request 1 to the provider"), found)

    def test_sgn_1_3_a_token_in_a_stored_file_is_found(self):
        Path(self.folder.name, "step").write_bytes(ACCESS_TOKEN.encode("ascii"))
        found = leaks(self.server(), self.provider)
        self.assertEqual(found, [(ACCESS_TOKEN, "the stored file step")])

    def test_sgn_1_3_a_secret_given_to_the_search_is_found(self):
        found = leaks(self.server(printed="invented-client-secret"), self.provider, ["invented-client-secret"])
        self.assertEqual(found, [("invented-client-secret", "the printed output")])
