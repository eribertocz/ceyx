"""The attack cases of the acts of the library (threat-model.md, "Routes of 0.3.0": the row of
`POST /folders` and the acts on folders and entries): the level an act needs, the state it is made
on, two servers at once, an act only tried, and a program."""
import threading

from conformance.security.library import (
    ADMINISTRATORS_GROUP,
    LIMITS,
    KeptConnection,
    LibraryCase,
    group,
    request_document,
    with_people,
)
from conformance.security.object_store import ObjectStore, ObjectStoreServer

NOT_ALLOWED = "CYX_LIB_NOT_ALLOWED"
STATE_CHANGED = "CYX_LIB_STATE_CHANGED"
FOLDER_CYCLE = "CYX_LIB_FOLDER_CYCLE"
NAME_TAKEN = "CYX_LIB_NAME_TAKEN"
NOT_YET = "CYX_NOT_YET_AVAILABLE"
OLD_STATE = f"sha256:{'4' * 64}"


class Acts(LibraryCase):
    """Acts of people without the level, on an old state or only tried, on one server."""

    @classmethod
    def make_world(cls):
        cls.shared = cls.side_folder("north")
        cls.entry = cls.document(cls.lead("north").import_dashboard("Plan", cls.shared["id"]), 201)
        cls.inside = cls.new_folder(cls.lead("north"), "Inside", cls.shared["id"])

    def state(self):
        """The entry and the folders as the lead reads them, and the records of the log that
        were done."""
        lead = self.lead("north")
        folders = [self.document(lead.get(f"/folders/{item['id']}")) for item in (self.shared, self.inside)]
        return self.document(lead.get(f"/entries/{self.entry['id']}")), folders

    def records(self):
        """The identifiers of the records of the log."""
        items = self.document(self.administrator().get("/activity?limit=200"))["items"]
        return [record["record_id"] for record in items]

    def test_rol_9_2_rol_9_4_an_act_without_its_level(self):
        """`view` where `edit` is needed, and `edit` where `manage` is."""
        reader, author = self.reader("north"), self.author("north")
        grants = [{"group": group("north", "readers"), "level": "manage"}]
        attempts = [
            (reader, self.entry, "rename", {"name": "Taken"}),
            (reader, self.entry, "set_tags", {"tags": ["taken"]}),
            (reader, self.entry, "delete", {}),
            (author, self.entry, "delete", {}),
            (author, self.entry, "endorse", {}),
            (author, self.shared, "rename_folder", {"name": "Taken"}),
            (author, self.shared, "set_grants", {"grants": grants}),
            (author, self.shared, "set_grants", {"grants": grants, "try": True}),
            (author, self.inside, "rename_folder", {"name": "Taken"}),
            (author, self.inside, "move_folder", {}),
            (author, self.inside, "delete_folder", {}),
        ]
        before = self.state()
        for person, item, request, fields in attempts:
            with self.subTest(person=person.name, request=request):
                self.assert_refused(person.act(item, request, **fields), NOT_ALLOWED)
        for person in (reader, author):
            with self.subTest(person=person.name, request="create_folder"):
                body = request_document("create_folder", name="Taken", parent=self.shared["id"])
                self.assert_refused(person.post("/folders", body), NOT_ALLOWED)
                body = request_document("create_folder", name="Taken")
                self.assert_refused(person.post("/folders", body), NOT_ALLOWED)
        with self.subTest(person=reader.name, request="import"):
            self.assert_refused(reader.import_dashboard("Taken", self.shared["id"]), NOT_ALLOWED)
        self.assertEqual(self.state(), before)

    def test_con_16_9_an_act_on_a_state_that_is_not_the_last(self):
        lead = self.lead("north")
        before = self.state()
        self.assert_refused(lead.act(self.entry, "rename", on=OLD_STATE, name="Lost"), STATE_CHANGED)
        self.assert_refused(lead.act(self.inside, "rename_folder", on=OLD_STATE, name="Lost"), STATE_CHANGED)
        self.assertEqual(self.state(), before)

    def test_con_17_4_con_62_3_an_act_only_tried_shows_who_gains_and_changes_nothing(self):
        """A move into a folder whose grants widen the access: `try` says which group gains."""
        lead = self.lead("north")
        wide = self.new_folder(self.administrator(), "Wide")
        grants = [{"group": group("south", "readers"), "level": "view"},
                  {"group": group("north", "leads"), "level": "manage"}]
        wide = self.document(self.administrator().act(wide, "set_grants", grants=grants))
        state, records = self.state(), self.records()
        for item, request, fields in ((self.entry, "move", {"folder": wide["id"]}),
                                      (self.inside, "move_folder", {"parent": wide["id"]})):
            with self.subTest(request=request):
                preview = self.document(lead.act(item, request, **{**fields, "try": True}))
                self.assertEqual(preview["contract"], "ceyx.access_preview")
                gained = {change["group"] for change in preview["changes"] if "before" not in change}
                self.assertIn(group("south", "readers"), gained)
        self.assertEqual(self.state(), state)
        self.assertEqual(self.records(), records, "an act only tried wrote a record")

    def test_con_16_20_a_program_finds_no_door(self):
        """The program door enters in 0.15.0: until then a program acts on nothing, whatever it
        brings."""
        lead = self.lead("north")
        before = self.state()
        body = request_document("delete", on=self.entry["identity"])
        cookie = "; ".join(f"{name}={value}" for name, value in lead.cookies.items())
        for proof in ({"Authorization": "Bearer invented-program-token"}, {"Cookie": cookie}, {}):
            with self.subTest(proof=list(proof)):
                headers = {"Content-Type": "application/json", **proof}
                target = f"/program/v1/entries/{self.entry['id']}/acts"
                self.assert_refused(self.server.request("POST", target, headers, body), NOT_YET)
        self.assertEqual(self.state(), before)


class ObjectStoreLibraryServer(KeptConnection, ObjectStoreServer):
    """`ceyx serve` of the cases of the library, over the stand-in object store."""

    def __init__(self, *arguments):
        self.kept = threading.local()
        super().__init__(*arguments)


class TwoServers(LibraryCase):
    """Acts sent at once to two servers of one store."""

    @classmethod
    def start_server(cls, name, store=None):
        if not cls.servers:
            cls.store = cls.stack.enter_context(ObjectStore(cls.certificates))
        folder = f"{cls.folder}/{name}"
        server = ObjectStoreLibraryServer(folder, cls.certificates, cls.provider, LIMITS, cls.store)
        return cls.started(with_people(server))

    @classmethod
    def make_world(cls):
        cls.other = cls.start_server("other")
        cls.person("administrator", ADMINISTRATORS_GROUP)
        cls.shared = cls.side_folder("north")
        lead = cls.lead("north")
        cls.wait_for(lambda: lead.get(f"/folders/{cls.shared['id']}", cls.other).status == 200, "the folder")

    def at_once(self, *asks):
        """The answers of `asks`, each sent from a thread of its own at the same time."""
        answers = [None] * len(asks)
        gate = threading.Barrier(len(asks))

        def send(index, ask):
            gate.wait()
            answers[index] = ask()
            for server in self.servers:
                server.close_connection()

        threads = [threading.Thread(target=send, args=pair) for pair in enumerate(asks)]
        for thread in threads:
            thread.start()
        for thread in threads:
            thread.join()
        return answers

    def test_con_17_9_two_moves_that_make_a_cycle_together(self):
        lead = self.lead("north")
        first = self.new_folder(lead, "First", self.shared["id"])
        second = self.new_folder(lead, "Second", self.shared["id"])
        answers = self.at_once(
            lambda: lead.act(first, "move_folder", self.server, parent=second["id"]),
            lambda: lead.act(second, "move_folder", self.other, parent=first["id"]),
        )
        done, refused = sorted(answers, key=lambda answer: answer.status)
        self.assertEqual(done.status, 200, done.body[:400])
        self.assert_refused(refused, FOLDER_CYCLE)

    def test_con_16_14_sto_3_13_two_folders_renamed_to_one_name(self):
        lead = self.lead("north")
        first = self.new_folder(lead, "Third", self.shared["id"])
        second = self.new_folder(lead, "Fourth", self.shared["id"])
        answers = self.at_once(
            lambda: lead.act(first, "rename_folder", self.server, name="One name"),
            lambda: lead.act(second, "rename_folder", self.other, name="ONE NAME"),
        )
        done, refused = sorted(answers, key=lambda answer: answer.status)
        self.assertEqual(done.status, 200, done.body[:400])
        self.assert_refused(refused, NAME_TAKEN)

    def test_con_16_14_an_entry_renamed_to_a_name_taken_on_another_server(self):
        lead = self.lead("north")
        first = self.document(lead.import_dashboard("Plan", self.shared["id"]), 201)
        second = self.document(lead.import_dashboard("Draft", self.shared["id"]), 201)
        self.document(lead.act(first, "rename", self.server, name="One plan"))
        self.assert_refused(lead.act(second, "rename", self.other, name="ONE PLAN"), NAME_TAKEN)
