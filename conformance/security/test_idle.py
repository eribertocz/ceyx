"""Sign-in test case 18 (SGN-1.3) over row 25 of the "Test cases" table of sign-in: a page left
open with its event stream and retries until its session ends by idle time. The idle time is
its minimum, 5 minutes (CFG), so the case waits that long; no request of the page is an act of
the person (SGN-4.8), so none moves "last used". The frame then finds no token in any log,
trace, error, address or stored file."""
import http.client
import threading
import time

from conformance.security.case import SecurityCase
from conformance.security.server import HOST

IDLE_SECONDS = 5 * 60
# An ended session's streams are closed within 5 seconds (SGN-4.3); a little more for the machine.
END_SECONDS = 5 + 10
RETRY_EVERY_SECONDS = 30
NOT_AN_ACT = "auto"
SESSION_ENDED = b"session_ended"
STREAM_READ_BYTES = 4096


def cookie_header(cookies):
    """The `Cookie` header of `cookies`."""
    return "; ".join(f"{name}={value}" for name, value in cookies.items())


class EventStream(threading.Thread):
    """The event stream of the page, read until it closes; what it received is in `received`."""

    def __init__(self, server, session):
        super().__init__(daemon=True)
        self.received = b""
        self.connection = http.client.HTTPSConnection(
            HOST, server.port, context=server.context, timeout=IDLE_SECONDS + END_SECONDS
        )
        self.connection.request("GET", "/api/v1/events", headers={
            "Cookie": cookie_header(session),
            "Origin": server.origin,
            "Sec-Fetch-Site": "same-origin",
            "Accept": "text/event-stream",
            "Ceyx-Request": NOT_AN_ACT,
        })
        self.response = self.connection.getresponse()

    def run(self):
        try:
            while chunk := self.response.read1(STREAM_READ_BYTES):
                self.received += chunk
        except OSError:
            pass
        finally:
            self.connection.close()


class IdleEnd(SecurityCase):
    """A page left open until its session ends by idle time."""

    extra_configuration = SecurityCase.extra_configuration + f'\n[session]\nidle = "{IDLE_SECONDS // 60}m"\n'

    def retry(self, session):
        """A retry of the page: `GET /api/v1/me` not marked as an act of the person."""
        return self.server.api("GET", "/api/v1/me", session, extra_headers={"Ceyx-Request": NOT_AN_ACT})

    def test_sgn_1_3_row_25_a_page_left_open_with_its_event_stream_and_retries(self):
        session = self.session_of(self.sign_in())
        stream = EventStream(self.server, session)
        self.assertEqual(stream.response.status, 200)
        stream.start()
        signed_in = time.monotonic()
        while stream.is_alive() and time.monotonic() - signed_in < IDLE_SECONDS + END_SECONDS:
            self.retry(session)
            stream.join(RETRY_EVERY_SECONDS)
        stream.join(END_SECONDS)
        self.assertFalse(stream.is_alive(), "the stream outlived the idle time")
        self.assertIn(SESSION_ENDED, stream.received)
        self.assertGreaterEqual(time.monotonic() - signed_in, IDLE_SECONDS - RETRY_EVERY_SECONDS)
