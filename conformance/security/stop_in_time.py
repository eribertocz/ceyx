"""Delivery test case 19 (REL-4.5): the signal to stop with 100 streams open, a request in course
and a store that no longer answers. The server ends with 0 within 60 seconds, `server.drain` at
its default, and OTLP destinations that never answer (ADM-6.10). `crates/ceyx/tests/stopping.rs` runs it on every platform, Windows included, so its
name is not one the cases of the job `security` are found by."""
import contextlib
import http.client
import tempfile
import threading
import time
import unittest
from concurrent.futures import ThreadPoolExecutor

from conformance.security.case import SESSION_COOKIE, Attempt
from conformance.security.isolation import EventStream
from conformance.security.library import KeptConnection, Person, request_document, with_people
from conformance.security.library import ADMINISTRATORS_GROUP, LIMITS
from conformance.security.object_store import ObjectStore, ObjectStoreServer
from conformance.security.otlp import Receiver
from conformance.security.pki import Certificates
from conformance.security.provider import Provider

STREAMS = 100
# The most streams of one session (CON-14.10).
STREAMS_PER_SESSION = 4
OPENED_AT_ONCE = 20
STOP_WITHIN_SECONDS = 60
READY_WITHIN_SECONDS = 60
# Longer than a request to the store waits for its first answer, so that the server meets the
# silence before the signal.
SILENCE_SECONDS = 6


class SilentStoreServer(KeptConnection, ObjectStoreServer):
    """`ceyx serve` over the stand-in store, one connection per thread."""

    def __init__(self, *arguments):
        self.kept = threading.local()
        super().__init__(*arguments)


class StopInTime(unittest.TestCase):
    """A stop the store does not help with."""

    def setUp(self):
        self.stack = contextlib.ExitStack()
        self.addCleanup(self.stack.close)
        self.folder = self.stack.enter_context(tempfile.TemporaryDirectory())
        self.certificates = Certificates(self.folder)
        self.provider = self.stack.enter_context(Provider(self.certificates))
        self.store = self.stack.enter_context(ObjectStore(self.certificates))
        self.stack.callback(self.store.answering.set)
        self.receiver = self.stack.enter_context(Receiver(self.certificates, silent=True))
        extra = LIMITS + self.receiver.configuration("logs", "traces", "metrics")
        self.server = with_people(SilentStoreServer(
            f"{self.folder}/server", self.certificates, self.provider, extra, self.store))

    def person(self, number):
        """The person `number`, an administrator who just signed in."""
        attempt = Attempt(self.server.navigate("/signin"))
        token = self.provider.id_token(attempt.nonce, sub=f"invented-{number}", sid=f"invented-session-{number}",
                                       groups=[ADMINISTRATORS_GROUP])
        self.provider.token_answer = lambda _request: (200, self.provider.tokens(token))
        query = {"code": self.provider.keep(f"code-{attempt.state[:8]}"), "state": attempt.state}
        answer = self.server.navigate(self.server.return_address(query), attempt.cookies)
        cookies = {SESSION_COOKIE: answer.cookies()[SESSION_COOKIE]}
        return Person(f"person-{number}", [ADMINISTRATORS_GROUP], self.server, cookies)

    def assert_stops_in_time(self):
        """The server, asked to stop now, ends with 0 in time, and its last record says it passed."""
        asked = time.monotonic()
        self.server.ask_to_stop()
        code = self.server.process.wait(STOP_WITHIN_SECONDS)
        took = time.monotonic() - asked
        self.assertEqual(code, 0, self.server.printed())
        self.assertLess(took, STOP_WITHIN_SECONDS)
        self.assertEqual(self.server.messages()[-1], "passed")

    def ask_for_a_folder(self, person):
        """An act the store never answers: its request is in course when the signal comes."""
        with contextlib.suppress(OSError, http.client.HTTPException):
            person.post("/folders", request_document("create_folder", name="Never stored"))

    def test_rel_4_5_case_19_100_streams_and_a_silent_store_end_within_60_seconds(self):
        self.stack.enter_context(self.server)
        people = [self.person(number) for number in range(STREAMS // STREAMS_PER_SESSION)]
        # Several at once: a name with two addresses makes each connection wait on some platforms.
        with ThreadPoolExecutor(OPENED_AT_ONCE) as opening:
            streams = list(opening.map(EventStream, people * STREAMS_PER_SESSION))
        self.assertEqual([stream.response.status for stream in streams], [200] * STREAMS)

        self.store.answering.clear()
        threading.Thread(target=self.ask_for_a_folder, args=(people[0],), daemon=True).start()
        time.sleep(SILENCE_SECONDS)
        self.assertTrue(all(stream.thread.is_alive() for stream in streams), "a stream closed before the signal")

        self.assert_stops_in_time()
        for signal in ("traces", "metrics"):
            self.assertTrue(self.receiver.bodies(signal), f"no call of {signal}")
        for stream in streams:
            stream.thread.join(STOP_WITHIN_SECONDS)
            self.assertFalse(stream.thread.is_alive(), "a stream outlived the server")
            self.assertEqual(stream.lines[-1], ": closing\n", "CON-33.4")
            stream.close()

    def test_rel_4_5_a_store_silent_since_the_start_never_delays_the_signal(self):
        self.store.last_answered = "registry/"
        self.server.launch()
        self.addCleanup(self.server.__exit__, None, None, None)
        deadline = time.monotonic() + READY_WITHIN_SECONDS
        while "ok server.listen" not in self.server.printed():
            self.assertLess(time.monotonic(), deadline, self.server.printed())
            time.sleep(0.05)
        self.assertFalse(self.store.answering.is_set())
        self.assert_stops_in_time()


if __name__ == "__main__":
    unittest.main()
