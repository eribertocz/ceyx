"""The attack cases of the versions of an entry (threat-model.md, the acts on entries; CON-16.7,
CON-62.7, EXP-7.11): the level an act needs, an `edit` lost just before it, a draft that moved, a
version of another entry, two servers at once, a program, and the file of a definition.

Nobody has a catalog on these servers: what is published here names nothing of a model."""
import io
import json
import threading
import zipfile

from conformance.security.library import (
    ADMINISTRATORS_GROUP,
    ANY_VERSION,
    LIMITS,
    LibraryCase,
    empty_dashboard,
    group,
    request_document,
    with_people,
    without_request_identifier,
)
from conformance.security.object_store import ObjectStore
from conformance.security.test_library_acts import ObjectStoreLibraryServer

NOT_ALLOWED = "CYX_LIB_NOT_ALLOWED"
NOT_FOUND = "CYX_LIB_NOT_FOUND"
STATE_CHANGED = "CYX_LIB_STATE_CHANGED"
WRONG_STATE = "CYX_LIB_WRONG_STATE"
NOT_YET = "CYX_NOT_YET_AVAILABLE"
# A name that would end the header line or name another file, were it written as it is.
CROSSED_NAME = 'año"; filename="b.exe\\/:\u202e'


class PublishingCase(LibraryCase):
    """What the cases of publishing write and read."""

    @classmethod
    def make_world(cls):
        cls.shared = cls.side_folder("north")

    @classmethod
    def new_entry(cls, name, folder=None):
        """The entry of an empty dashboard imported as `name`."""
        folder = (folder or cls.shared)["id"]
        answer = cls.lead("north").import_dashboard(name, folder, empty_dashboard(name))
        return cls.document(answer, 201)

    def history(self, entry, person=None):
        """The items of the history of `entry`."""
        person = person or self.lead("north")
        return self.document(person.get(f"/entries/{entry['id']}/versions"))["items"]

    def outcomes(self, entry, act):
        """The outcomes the log delivers of `act` on `entry`, sorted."""
        items = self.document(self.administrator().get("/activity?limit=200"))["items"]
        return sorted(record["outcome"] for record in items
                      if record["act"] == act and record.get("object", {}).get("id") == entry["id"])


class Versions(PublishingCase):
    """Versions asked and changed by people of one side, on one server."""

    def test_rol_9_4_con_15_18_a_reader_publishes_restores_and_downloads_nothing(self):
        entry, reader = self.new_entry("Read only"), self.reader("north")
        draft = entry["draft"]["identity"]
        for request, fields in (("publish", {"draft": draft}), ("restore", {"version": draft}),
                                ("download_definition", {})):
            with self.subTest(request=request):
                self.assert_refused(reader.act(entry, request, **fields), NOT_ALLOWED)
                self.assertEqual(self.outcomes(entry, request), ["refused"])
        for path in ("draft", f"versions/{ANY_VERSION}"):
            with self.subTest(path=path):
                code = NOT_ALLOWED if path == "draft" else NOT_FOUND
                self.assert_refused(reader.get(f"/entries/{entry['id']}/{path}"), code)
        self.assert_refused(reader.check(entry, draft), NOT_ALLOWED)
        self.assertEqual(self.history(entry), [])

    def test_con_16_21_who_lost_edit_a_moment_before_does_not_publish(self):
        administrator, author = self.administrator(), self.author("north")
        folder = self.side_folder("north", "Taken back")
        entry = self.new_entry("Taken back", folder)
        folder = self.document(administrator.get(f"/folders/{folder['id']}"))
        grants = [{"group": group("north", kind), "level": level}
                  for kind, level in (("authors", "view"), ("leads", "manage"))]
        self.document(administrator.act(folder, "set_grants", grants=grants))
        self.assert_refused(author.publish(entry), NOT_ALLOWED)
        self.assertEqual(self.history(entry), [])

    def test_con_62_7_publish_and_restore_name_what_is_there(self):
        entry, author = self.new_entry("Moves"), self.author("north")
        self.assert_refused(author.publish(entry, draft=ANY_VERSION), STATE_CHANGED)
        self.assert_refused(author.publish(entry, on=ANY_VERSION), STATE_CHANGED)
        self.assert_refused(author.act(entry, "restore", version=entry["draft"]["identity"]), NOT_FOUND)
        published = self.document(author.publish(entry, note="First"))
        first = published["published"]["identity"]
        self.assertEqual(first, entry["draft"]["identity"])
        self.assert_refused(author.publish(entry), STATE_CHANGED)
        self.assert_refused(author.publish(published, draft=first), WRONG_STATE)
        self.assert_refused(author.act(published, "restore", version=first), WRONG_STATE)
        [version] = self.history(entry, self.reader("north"))
        self.assertEqual((version["number"], version["identity"], version["note"]), (1, first, "First"))
        self.assertEqual(version["by"]["subject"], "invented-author-north")

    def test_con_62_7_case_22_a_version_of_another_entry_is_as_one_of_nowhere(self):
        author, entry = self.author("north"), self.document(self.author("north").publish(self.new_entry("One")))
        other = self.document(author.publish(self.new_entry("Other")))["published"]["identity"]
        asks = (
            lambda version: author.get(f"/entries/{entry['id']}/versions/{version}"),
            lambda version: author.act(entry, "restore", version=version),
            lambda version: author.act(entry, "download_definition", version=version),
            lambda version: author.check(entry, version),
        )
        for index, ask in enumerate(asks):
            with self.subTest(ask=index):
                elsewhere, nowhere = ask(other), ask(ANY_VERSION)
                self.assert_refused(elsewhere, NOT_FOUND)
                self.assertEqual(without_request_identifier(elsewhere), without_request_identifier(nowhere))

    def test_con_16_20_a_program_publishes_nothing(self):
        entry = self.new_entry("By a program")
        body = request_document("publish", on=entry["identity"], draft=entry["draft"]["identity"])
        headers = {"Content-Type": "application/json", "Authorization": "Bearer invented-program-token"}
        target = f"/program/v1/entries/{entry['id']}/acts"
        self.assert_refused(self.server.request("POST", target, headers, body), NOT_YET)
        self.assertEqual(self.history(entry), [])

    def test_exp_7_11_exp_6_5_the_file_of_a_definition_and_its_name(self):
        author, entry = self.author("north"), self.new_entry("Named")
        entry = self.document(author.act(entry, "rename", name=CROSSED_NAME))
        answer = author.act(entry, "download_definition")
        self.assertEqual(answer.status, 200, answer.body[:400])
        self.assertEqual(answer.header("Content-Type"), "application/zip")
        self.assertEqual(answer.header("Cache-Control"), "no-store")
        self.assertEqual(answer.header("X-Content-Type-Options"), "nosniff")
        self.assertEqual(
            answer.header("Content-Disposition"),
            'attachment; filename="a_o__ filename__b_exe___.zip"; '
            "filename*=UTF-8''a%C3%B1o__%20filename__b_exe___.zip",
        )
        with zipfile.ZipFile(io.BytesIO(answer.body)) as archive:
            self.assertEqual(archive.namelist(), ["dashboard.json"])
            dashboard = json.loads(archive.read("dashboard.json"))
        self.assertEqual(dashboard["id"], entry["id"])
        self.assertEqual(self.outcomes(entry, "download_definition"), ["done"])
        again = author.act(entry, "download_definition")
        self.assertEqual(again.body, answer.body, "the same bytes twice")


class TwoServers(PublishingCase):
    """One draft published at once from two servers of one store."""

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
        super().make_world()

    def test_con_16_7_con_15_4_case_30_two_people_publish_one_draft_at_once(self):
        entry, lead, author = self.new_entry("At once"), self.lead("north"), self.author("north")
        self.wait_for(lambda: author.get(f"/entries/{entry['id']}", self.other).status == 200, "the entry")
        answers, gate = {}, threading.Barrier(2)

        def publish(person, server):
            gate.wait()
            answers[person.name] = person.publish(entry, server, note=person.name)
            server.close_connection()

        threads = [threading.Thread(target=publish, args=pair)
                   for pair in ((lead, self.server), (author, self.other))]
        for thread in threads:
            thread.start()
        for thread in threads:
            thread.join()
        done, refused = sorted(answers.values(), key=lambda answer: answer.status)
        self.assertEqual(done.status, 200, done.body[:400])
        self.assert_refused(refused, STATE_CHANGED)
        [version] = self.history(entry)
        self.assertEqual(answers[version["note"]].status, 200, "the version is of whoever was told it was done")
        outcomes = self.outcomes(entry, "publish")
        # The act that read the entry after the other was done writes no record.
        self.assertIn(outcomes, (["done"], ["done", "not_done"]))
