"""The attack cases of reading and finding in the library (threat-model.md, "Routes of 0.3.0":
the rows of `GET /folders` and `GET /entries`, of the cursor of a list and of `POST /search`).
That an item a person may not see answers as one that does not exist is the check `silence`."""
from conformance.security.library import LibraryCase

CURSOR_INVALID = "CYX_HTTP_CURSOR_INVALID"
WITHOUT_GRANT = ("grants", "effective")
# The title of a panel of the example dashboard: a text of the draft, which only who holds `edit` reads.
TEXT_OF_THE_DRAFT = "Sales by region"


class Reading(LibraryCase):
    """What each level receives of a folder and of a personal folder."""

    @classmethod
    def make_world(cls):
        cls.shared = cls.side_folder("north")
        cls.entry = cls.document(cls.author("north").import_dashboard("Plan", cls.shared["id"]), 201)
        cls.own = cls.document(cls.author("north").import_dashboard("Note"), 201)

    def test_rol_9_6_con_17_6_the_grants_are_received_only_with_grant(self):
        path = f"/folders/{self.shared['id']}"
        for person in (self.reader("north"), self.author("north")):
            with self.subTest(person=person.name):
                listed = self.document(person.get("/folders"))["items"]
                [in_list] = [folder for folder in listed if folder["id"] == self.shared["id"]]
                for folder in (self.document(person.get(path)), in_list):
                    self.assertFalse(set(WITHOUT_GRANT) & set(folder), folder)
        self.assertLessEqual(set(WITHOUT_GRANT), set(self.document(self.lead("north").get(path))))

    def test_con_17_5_an_administrator_reads_only_the_existence_and_the_last_use_of_a_personal_folder(self):
        administrator = self.administrator()
        personal = self.own["folder"]
        folder = self.document(administrator.get(f"/folders/{personal}"))
        self.assertEqual(folder["may"], ["library_admin"])
        self.assertEqual(self.document(administrator.get(f"/entries?folder={personal}"))["items"], [])
        self.assertEqual(self.document(administrator.get(f"/folders?parent={personal}"))["items"], [])
        self.wait_for(
            lambda: self.document(administrator.get("/admin/personal_folders"))["items"], "the personal folder"
        )
        [listed] = self.document(administrator.get("/admin/personal_folders"))["items"]
        self.assertEqual(
            set(listed), {"contract", "contract_version", "folder", "last_used", "owner", "unused"}
        )
        for answer in (administrator.get("/entries"), administrator.get("/admin/personal_folders")):
            self.assertNotIn(self.own["id"].encode("ascii"), answer.body)

    def test_con_16_15_con_65_2_a_text_of_a_draft_finds_it_only_for_who_may_edit_it(self):
        found_by = {
            self.reader("north"): [],
            self.author("north"): sorted([self.entry["id"], self.own["id"]]),
            self.reader("south"): [],
        }
        for person, expected in found_by.items():
            with self.subTest(person=person.name):
                found = self.document(person.search(TEXT_OF_THE_DRAFT))["items"]
                self.assertEqual(sorted(entry["id"] for entry in found), expected)
        for person in (self.reader("north"), self.author("north")):
            with self.subTest(person=person.name):
                self.assertEqual(len(self.document(person.search("Plan"))["items"]), 1)


class Cursors(LibraryCase):
    """A cursor altered, of another person or of another list."""

    LIMIT = "limit=1"

    @classmethod
    def make_world(cls):
        cls.shared = cls.side_folder("north")
        lead = cls.lead("north")
        for name in ("First", "Second", "Third"):
            cls.new_folder(lead, name, cls.shared["id"])
            cls.document(lead.import_dashboard(name, cls.shared["id"]), 201)

    def cursor(self, person, path):
        """The cursor of the first page of the list `path` of one item."""
        return self.document(person.get(f"{path}?{self.LIMIT}"))["after"]

    def after(self, person, path, cursor):
        """The page of `path` after `cursor`."""
        return person.get(f"{path}?{self.LIMIT}&after={cursor}")

    def test_con_31_2_a_cursor_with_one_byte_changed(self):
        lead = self.lead("north")
        for path in ("/folders", "/entries", "/activity"):
            cursor = self.cursor(lead, path)
            self.document(self.after(lead, path, cursor))
            for place in (0, len(cursor) // 2, len(cursor) - 1):
                with self.subTest(path=path, place=place):
                    other = "0" if cursor[place] != "0" else "1"
                    altered = cursor[:place] + other + cursor[place + 1:]
                    self.assert_refused(self.after(lead, path, altered), CURSOR_INVALID)

    def test_con_31_2_a_cursor_of_the_list_of_another_person(self):
        for path in ("/folders", "/entries", "/activity"):
            with self.subTest(path=path):
                cursor = self.cursor(self.administrator(), path)
                self.assert_refused(self.after(self.lead("north"), path, cursor), CURSOR_INVALID)

    def test_con_31_2_a_cursor_of_another_list(self):
        lead = self.lead("north")
        for path, other in (("/folders", "/entries"), ("/entries", "/folders"), ("/entries", "/activity")):
            with self.subTest(path=path, other=other):
                self.assert_refused(self.after(lead, other, self.cursor(lead, path)), CURSOR_INVALID)

    def test_con_31_2_a_cursor_of_a_search_for_another_text(self):
        lead = self.lead("north")
        for name in ("Alike one", "Alike two"):
            self.document(lead.import_dashboard(name, self.shared["id"]), 201)
        cursor = self.document(lead.search("Alike", limit=1))["after"]
        self.document(lead.search("Alike", limit=1, after=cursor))
        self.assert_refused(lead.search("First", limit=1, after=cursor), CURSOR_INVALID)
        self.assert_refused(self.administrator().search("Alike", limit=1, after=cursor), CURSOR_INVALID)
