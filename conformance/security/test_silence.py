"""The check `silence` (TST-2.5 kind 5, ENG-5.9): every route up to 0.5.0 that names an item answers
a person who may not see it as if it did not exist. Each case asks twice, once with the `id` of
an item of the other side and once with an `id` that names nothing, and compares the answers."""
import unittest
from urllib.parse import quote

from conformance.security.library import (
    LibraryCase,
    dashboard_named,
    import_file,
    request_document,
)
from conformance.security.server import Answer
from conformance.security.silence import difference

ABSENT_FOLDER = "f_00000000000000000000000000000000"
ABSENT_ENTRY = "e_00000000000000000000000000000000"
ABSENT_PERSONAL_FOLDER = f"p_{'0' * 62}"
ABSENT_HANDLE = "0" * 64
ANY_STATE = f"sha256:{'4' * 64}"
FOLDER_ACTS = {
    "rename_folder": {"name": "Invented"},
    "move_folder": {},
    "delete_folder": {},
    "recover_folder": {},
    "set_grants": {"grants": []},
}
ENTRY_ACTS = {
    "rename": {"name": "Invented"},
    "set_tags": {"tags": ["invented"]},
    "delete": {},
    "recover": {},
    "endorse": {},
    "remove_endorsement": {},
}


def refusal(status=404, code="CYX_LIB_NOT_FOUND", request="1", headers=()):
    """An invented refusal of the request `request`."""
    identifier = f"01a29d38-0321-72ba-a11a-00000000000{request}"
    body = f'{{"code":"{code}","request_id":"{identifier}"}}'.encode("ascii")
    return Answer(status, [("Ceyx-Request-Id", identifier), *headers], body)


class ComparisonTests(unittest.TestCase):
    """The comparison finds what tells two answers apart; without these cases, a comparison that
    finds nothing would prove nothing."""

    def test_con_13_4_two_requests_differ_only_in_their_identifier(self):
        self.assertIsNone(difference(refusal(), refusal(request="2")))

    def test_con_13_4_another_status_is_found(self):
        self.assertEqual(difference(refusal(status=403), refusal()), "status")

    def test_con_13_4_another_header_line_is_found(self):
        self.assertEqual(difference(refusal(headers=[("ETag", '"a"')]), refusal()), "header lines")

    def test_con_13_4_another_code_is_found(self):
        self.assertEqual(difference(refusal(code="CYX_LIB_NOT_ALLOWED"), refusal()), "body")


class Silence(LibraryCase):
    """The people of the south ask for the items of the north."""

    @classmethod
    def make_world(cls):
        cls.folder_of_north = cls.side_folder("north")
        cls.folder_of_south = cls.side_folder("south")
        cls.askers = [cls.reader("south"), cls.author("south"), cls.lead("south")]
        author, lead = cls.author("north"), cls.lead("north")
        north = cls.folder_of_north["id"]
        cls.entry = cls.document(author.import_dashboard("Hidden plan", north), 201)
        cls.personal_entry = cls.document(author.import_dashboard("Hidden note"), 201)
        trashed = cls.document(author.import_dashboard("Hidden waste", north), 201)
        cls.trashed_entry = cls.document(lead.act(trashed, "delete"))
        inside = cls.new_folder(lead, "Hidden box", north)
        cls.trashed_folder = cls.document(lead.act(inside, "delete_folder"))
        cls.folders = {
            "a folder without a grant": (cls.folder_of_north, ABSENT_FOLDER),
            "a folder in the trash bin": (cls.trashed_folder, ABSENT_FOLDER),
            "a personal folder": (
                {"id": cls.personal_entry["folder"], "identity": ANY_STATE},
                ABSENT_PERSONAL_FOLDER,
            ),
        }
        cls.entries = {
            "an entry without a grant": cls.entry,
            "an entry in the trash bin": cls.trashed_entry,
            "an entry of a personal folder": cls.personal_entry,
        }

    def assert_silent(self, ask, hidden, absent, expected=404):
        """`ask(id)` answers `expected` for both identifiers, with nothing between them."""
        about_hidden, about_absent = ask(hidden), ask(absent)
        self.assertEqual(about_absent.status, expected, about_absent.body[:400])
        self.assertIsNone(difference(about_hidden, about_absent), about_hidden.body[:400])

    def each(self, items, check):
        """Runs `check(asker, item)` for every asker and every item of `items`, each a subtest."""
        for asker in self.askers:
            for what, item in items.items():
                with self.subTest(asker=asker.name, item=what):
                    check(asker, item)

    def test_con_17_5_a_folder_read(self):
        def check(asker, item):
            hidden, absent = item
            self.assert_silent(lambda folder: asker.get(f"/folders/{folder}"), hidden["id"], absent)

        self.each(self.folders, check)

    def test_con_13_4_an_entry_read(self):
        def check(asker, hidden):
            self.assert_silent(lambda entry: asker.get(f"/entries/{entry}"), hidden["id"], ABSENT_ENTRY)

        self.each(self.entries, check)

    def test_con_62_7_the_versions_and_the_draft_of_an_entry(self):
        def check(asker, hidden):
            draft = hidden.get("draft", {}).get("identity", ANY_STATE)
            for path in ("versions", "versions?limit=1", f"versions/{draft}", "draft"):
                self.assert_silent(
                    lambda entry: asker.get(f"/entries/{entry}/{path}"), hidden["id"], ABSENT_ENTRY
                )
            for fields in ({}, {"tab": "t_summary"}, {"panel": "p_region"}):
                body = request_document("check", version=draft, **fields)
                self.assert_silent(
                    lambda entry: asker.post(f"/entries/{entry}/check", body), hidden["id"], ABSENT_ENTRY
                )

        self.each(self.entries, check)

    def test_con_62_7_every_act_on_a_version_of_an_entry(self):
        def check(asker, hidden):
            draft = hidden.get("draft", {}).get("identity", ANY_STATE)
            for request, fields in (
                ("publish", {"draft": draft}), ("restore", {"version": draft}),
                ("download_definition", {}), ("download_definition", {"version": draft}),
            ):
                body = request_document(request, on=hidden["identity"], **fields)
                self.assert_silent(
                    lambda entry: asker.post(f"/entries/{entry}/acts", body), hidden["id"], ABSENT_ENTRY
                )

        self.each(self.entries, check)

    def test_con_26_7_the_views_of_an_entry_come_later(self):
        def check(asker, hidden):
            self.assert_silent(
                lambda entry: asker.get(f"/entries/{entry}/views"), hidden["id"], ABSENT_ENTRY, 501
            )

        self.each(self.entries, check)

    def test_con_17_10_every_act_on_a_folder(self):
        def check(asker, item):
            hidden, absent = item
            for request, fields in FOLDER_ACTS.items():
                body = request_document(request, on=hidden["identity"], **fields)
                self.assert_silent(
                    lambda folder: asker.post(f"/folders/{folder}/acts", body), hidden["id"], absent
                )

        self.each(self.folders, check)

    def test_rol_10_5_a_personal_folder_reassigned(self):
        owner = {"issuer": self.provider.issuer, "subject": "invented-author-south"}
        body = request_document("reassign_personal_folder", on=ANY_STATE, owner=owner)
        hidden = self.personal_entry["folder"]
        for asker in self.askers:
            with self.subTest(asker=asker.name):
                self.assert_silent(
                    lambda folder: asker.post(f"/folders/{folder}/acts", body), hidden, ABSENT_PERSONAL_FOLDER
                )

    def test_con_16_12_every_act_on_an_entry(self):
        south = self.folder_of_south["id"]
        acts = {**ENTRY_ACTS, "move": {"folder": south}}
        def check(asker, hidden):
            for request, fields in acts.items():
                body = request_document(request, on=hidden["identity"], **fields)
                self.assert_silent(
                    lambda entry: asker.post(f"/entries/{entry}/acts", body), hidden["id"], ABSENT_ENTRY
                )

        self.each(self.entries, check)

    def test_con_62_3_an_act_only_tried(self):
        south = self.folder_of_south["id"]
        for asker in self.askers:
            with self.subTest(asker=asker.name):
                body = request_document("move", on=self.entry["identity"], folder=south, **{"try": True})
                self.assert_silent(
                    lambda entry: asker.post(f"/entries/{entry}/acts", body), self.entry["id"], ABSENT_ENTRY
                )
                body = request_document(
                    "set_grants", on=self.folder_of_north["identity"], grants=[], **{"try": True}
                )
                self.assert_silent(
                    lambda folder: asker.post(f"/folders/{folder}/acts", body),
                    self.folder_of_north["id"], ABSENT_FOLDER,
                )

    def test_con_17_10_a_place_named_by_an_act(self):
        """A hidden folder named as the place of a new folder, of a moved one, of a moved entry
        and of an import."""
        lead = self.lead("south")
        folder = self.new_folder(lead, "Moved about", self.folder_of_south["id"])
        entry = self.document(lead.import_dashboard("Moved about", self.folder_of_south["id"]), 201)
        file = import_file({"dashboard.json": dashboard_named("Moved about")})
        asks = {
            "create_folder": lambda place: lead.post(
                "/folders", request_document("create_folder", name="Invented", parent=place)),
            "move_folder": lambda place: lead.act(folder, "move_folder", parent=place),
            "move": lambda place: lead.act(entry, "move", folder=place),
            "import": lambda place: lead.post(f"/entries?way=import&folder={place}", file, "application/zip"),
        }
        for what, (hidden, absent) in self.folders.items():
            for request, ask in asks.items():
                with self.subTest(place=what, request=request):
                    self.assert_silent(ask, hidden["id"], absent)

    def test_con_64_4_the_lists_of_a_place(self):
        def check(asker, item):
            hidden, absent = item
            self.assert_silent(lambda folder: asker.get(f"/entries?folder={folder}"), hidden["id"], absent)
            self.assert_silent(lambda folder: asker.get(f"/folders?parent={folder}"), hidden["id"], absent, 200)
            self.assert_silent(
                lambda folder: asker.get(f"/entries?folder={folder}&trash=true"), hidden["id"], absent, 200
            )

        self.each(self.folders, check)

    def test_con_16_15_a_search_that_matches_only_what_is_hidden(self):
        for asker in self.askers:
            for text in ("Hidden plan", "Hidden waste", "Hidden note"):
                with self.subTest(asker=asker.name, text=text):
                    self.assert_silent(asker.search, text, "Matches nothing", 200)

    def test_con_44_3_a_session_of_another_person(self):
        sessions = self.document(self.author("north").get("/me/sessions"))["sessions"]
        for asker in self.askers:
            with self.subTest(asker=asker.name):
                self.assert_silent(
                    lambda handle: asker.server.api("DELETE", f"/api/v1/me/sessions/{handle}", asker.cookies),
                    sessions[0]["handle"], ABSENT_HANDLE,
                )

    def test_con_15_5_the_records_of_another_person(self):
        for asker in self.askers:
            with self.subTest(asker=asker.name):
                self.assert_silent(
                    lambda subject: asker.get(f"/activity?person={quote(f'{self.provider.issuer} {subject}')}"),
                    "invented-author-north", "invented-nobody", 403,
                )

    def test_con_67_8_a_person_named_to_an_area_of_administration(self):
        known = self.document(self.administrator().get("/admin/people"))["items"][0]["person"]
        for asker in self.askers:
            with self.subTest(asker=asker.name):
                self.assert_silent(
                    lambda person: asker.get(f"/admin/people/{person}/sessions"), known, ABSENT_HANDLE, 403
                )
                self.assert_silent(
                    lambda person: asker.post(f"/admin/people/{person}/forget"), known, ABSENT_HANDLE, 403
                )

    def test_rol_9_6_an_entry_of_a_personal_folder_asked_by_an_administrator(self):
        administrator = self.administrator()
        self.assert_silent(
            lambda entry: administrator.get(f"/entries/{entry}"), self.personal_entry["id"], ABSENT_ENTRY
        )
        body = request_document("delete", on=self.personal_entry["identity"])
        self.assert_silent(
            lambda entry: administrator.post(f"/entries/{entry}/acts", body),
            self.personal_entry["id"], ABSENT_ENTRY,
        )
        self.assert_silent(administrator.search, "Hidden note", "Matches nothing", 200)
