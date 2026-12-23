"""An act whose person goes away goes to its end (STO-3.17, storage test case 42): the store takes 5
seconds to create the record, the announcement or the step of an act, and the person closes the
connection meanwhile. The act is done, its record says so, another server shows it, and the next
act on that server is done."""
import contextlib
import http.client
import json
import threading
import time

from conformance.security.library import (
    ADMINISTRATORS_GROUP,
    LIMITS,
    LibraryCase,
    request_document,
    with_people,
)
from conformance.security.object_store import ObjectStore, ObjectStoreServer
from conformance.security.pki import HOST
from conformance.security.server import REQUEST_TIMEOUT_SECONDS
from conformance.security.test_library_acts import ObjectStoreLibraryServer

SLOW_SECONDS = 5
# What the act writes, in its order (STO-3.15): the prefix of the object and a text of its body.
WRITES = {
    "record": ("activity/", b'"create_folder"'),
    "announcement": ("feeds/", b'"announcement"'),
    "step": ("folders/", b""),
}


class SlowStore(ObjectStore):
    """The stand-in store, one create of which takes [`SLOW_SECONDS`]."""

    def __init__(self, certificates):
        super().__init__(certificates)
        self.slow = None
        self.begun = threading.Event()

    def slow_down(self, prefix, text):
        """Makes the next create of a key that starts with `prefix`, whose body holds `text`,
        slow; `begun` is set when it arrives."""
        self.begun.clear()
        self.slow = (prefix, text)

    def create(self, key, body):
        with self.lock:
            is_slow = self.slow and key.startswith(self.slow[0]) and self.slow[1] in body
            if is_slow:
                self.slow = None
        if is_slow:
            self.begun.set()
            time.sleep(SLOW_SECONDS)
        return super().create(key, body)


class LeftActs(LibraryCase):
    """Acts left on one of two servers that share a store."""

    @classmethod
    def start_server(cls, name, store=None):
        if not cls.servers:
            cls.store = cls.stack.enter_context(SlowStore(cls.certificates))
        folder = f"{cls.folder}/{name}"
        return cls.started(with_people(
            ObjectStoreLibraryServer(folder, cls.certificates, cls.provider, LIMITS, cls.store)))

    @classmethod
    def make_world(cls):
        cls.other = cls.start_server("other")
        cls.person("administrator", ADMINISTRATORS_GROUP)

    def ask_and_leave(self, name):
        """Asks the first server to create the folder `name`, and closes the connection once the
        store has begun its slow create."""
        server, person = self.server, self.administrator()
        connection = http.client.HTTPSConnection(
            HOST, server.port, context=server.context, timeout=REQUEST_TIMEOUT_SECONDS)
        cookies = "; ".join(f"{cookie}={value}" for cookie, value in person.cookies.items())
        headers = {"Ceyx-Request": "act", "Origin": server.origin, "Sec-Fetch-Site": "same-origin",
                   "Content-Type": "application/json", "Cookie": cookies}
        with contextlib.closing(connection):
            body = request_document("create_folder", name=name)
            connection.request("POST", "/api/v1/folders", body=body, headers=headers)
            self.assertTrue(self.store.begun.wait(REQUEST_TIMEOUT_SECONDS), "the store was never asked")

    def listed(self, name, server):
        """The identifier of the folder `name` as `server` lists it, or `None`."""
        answer = self.administrator().get("/folders", server=server)
        items = json.loads(answer.body).get("items", []) if answer.status == 200 else []
        return next((item["id"] for item in items if item["name"] == name), None)

    def outcome(self, folder):
        """The outcome of the record of the act that created `folder`."""
        records = self.document(self.administrator().get("/activity?limit=200"))["items"]
        return [record["outcome"] for record in records
                if record["act"] == "create_folder" and record["object"]["id"] == folder]

    def is_done_in_a_feed(self):
        """Whether a feed says that the last step of the folder tree is done."""
        stored = self.store.stored()
        last = max(int(key.rsplit("/", 1)[1]) for key in stored if key.startswith("folders/"))
        steps = [json.loads(body) for key, body in stored.items() if key.startswith("feeds/")]
        done = {"kind": "done", "number": last, "outcome": "done", "sequence": "folders"}
        return any(done in step["body"]["records"] for step in steps)

    def test_sto_3_17_test_case_42_an_act_whose_person_left_is_done(self):
        for write, (prefix, text) in WRITES.items():
            with self.subTest(write=write):
                name = f"Left at its {write}"
                self.store.slow_down(prefix, text)
                self.ask_and_leave(name)
                self.wait_for(lambda: self.listed(name, self.other), "the folder on the other server")
                self.wait_for(self.is_done_in_a_feed, "the end of the act in the feed")
                self.assertEqual(self.outcome(self.listed(name, self.other)), ["done"])
                self.new_folder(self.administrator(), f"After the {write}")
