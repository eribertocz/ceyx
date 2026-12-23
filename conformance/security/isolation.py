"""The check `isolation` (TST-2.5 kind 4): nobody receives an item of another person beyond their
grants, in any answer or event.

The world names each item with the texts that give it away, its `id` and its name, and the people
who may receive it. `beyond_grants` finds the texts of every other item in what a person
received.
"""
import contextlib
import http.client
import socket
import threading
from dataclasses import dataclass

from conformance.security.pki import HOST

STREAM_TIMEOUT_SECONDS = 60


@dataclass(frozen=True)
class Item:
    """An item of the world: its `id`, its name and the names of the people who may receive it."""

    id: str
    name: str
    seen_by: frozenset


def beyond_grants(person, received, items):
    """The pairs (name of the item, place) of each item of `items` that `person` may not receive
    and whose `id` or name is in `received`, the texts they received by place."""
    return [
        (item.name, place)
        for item in items
        if person not in item.seen_by
        for place, text in received.items()
        if item.id in text or item.name in text
    ]


class EventStream:
    """The event stream of one person (`GET /events`, CON-33), read until it is closed."""

    def __init__(self, person):
        server = person.server
        self.connection = http.client.HTTPSConnection(
            HOST, server.port, context=server.context, timeout=STREAM_TIMEOUT_SECONDS
        )
        headers = {
            "Ceyx-Request": "auto",
            "Origin": server.origin,
            "Sec-Fetch-Site": "same-origin",
            "Cookie": "; ".join(f"{name}={value}" for name, value in person.cookies.items()),
        }
        self.connection.connect()
        self.socket = self.connection.sock
        self.connection.request("GET", "/api/v1/events", headers=headers)
        self.response = self.connection.getresponse()
        self.lines = []
        self.thread = threading.Thread(target=self.read, daemon=True)
        self.thread.start()

    def read(self):
        """Keeps each line until the stream ends or is closed."""
        with contextlib.suppress(OSError, http.client.HTTPException):
            while line := self.response.readline():
                self.lines.append(line.decode("utf-8"))

    def text(self):
        """Everything received so far."""
        return "".join(list(self.lines))

    def close(self):
        """Closes the stream, which ends its reading."""
        with contextlib.suppress(OSError):
            self.socket.shutdown(socket.SHUT_RDWR)
        self.thread.join(STREAM_TIMEOUT_SECONDS)
        self.response.close()
        self.socket.close()
