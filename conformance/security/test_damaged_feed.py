"""Storage test case 41 (STO-5.17): the step of a feed that tells of a sign-out is damaged. The
other server refuses the session 11 seconds later, goes on answering and stays ready; Health and
the technical log name the feed and the step."""
import time

from conformance.security.library import (
    ADMINISTRATORS_GROUP,
    LIMITS,
    LibraryCase,
    group,
    with_people,
)
from conformance.security.object_store import ObjectStore
from conformance.security.test_library_acts import ObjectStoreLibraryServer

# One second more than the time of STO-5.10.
REFUSED_AFTER_SECONDS = 11


class DamagedFeed(LibraryCase):
    """Two servers of one store, the feed of the first damaged from a sign-out on."""

    @classmethod
    def start_server(cls, name, store=None):
        if not cls.servers:
            cls.store = cls.stack.enter_context(ObjectStore(cls.certificates))
        folder = f"{cls.folder}/{name}"
        server = ObjectStoreLibraryServer(folder, cls.certificates, cls.provider, LIMITS, cls.store)
        return cls.started(with_people(server))

    @classmethod
    def make_world(cls):
        [cls.feed] = {"/".join(key.split("/")[:2]) for key in cls.store.stored() if key.startswith("feeds/")}
        cls.other = cls.start_server("other")
        cls.administrator_folder = cls.side_folder("north")

    def test_sto_5_17_case_41_a_sign_out_whose_step_is_damaged(self):
        administrator = self.person("administrator", ADMINISTRATORS_GROUP)
        folder = f"/folders/{self.administrator_folder['id']}"
        reader = self.person("reader-north", group("north", "readers"))
        self.wait_for(lambda: reader.get(folder, self.other).status == 200, "the folder on the other server")
        before = {key for key in self.store.stored() if key.startswith(self.feed)}

        self.store.damaged = f"{self.feed}/"
        signed_out = time.monotonic()
        answer = self.server.api("POST", "/signout", reader.cookies)
        self.assertLess(answer.status, 400, answer.body)
        self.assertEqual(reader.get("/me").status, 401)
        time.sleep(max(0, signed_out + REFUSED_AFTER_SECONDS - time.monotonic()))

        self.assertEqual(reader.get("/me", self.other).status, 401)
        self.assertEqual(administrator.get(folder, self.other).status, 200)
        self.assertEqual(administrator.get("/folders", self.other).status, 200)
        self.assertEqual(self.other.request("GET", "/readyz").status, 200)

        step = min({key for key in self.store.stored() if key.startswith(self.feed)} - before)
        health = self.document(administrator.get("/admin/health", self.other))
        damage = [(found["sequence"], found["finding"]) for found in health["damage"]]
        self.assertEqual(damage, [(step, "CYX_STO_CORRUPT")])
        self.wait_for(lambda: "feed_not_followed" in self.other.printed(), "the record", 5)
        named = [(record["level"], record["code"], record["place"]) for record in self.other.records()
                 if record["message"] == "feed_not_followed"]
        self.assertEqual(named, [("warn", "CYX_STO_CORRUPT", step)])
