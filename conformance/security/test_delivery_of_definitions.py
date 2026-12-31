"""The attack cases of what a definition tells (CON-1.25, ROL-4.1, PRI-6; threat-model.md, the
versions and the draft of an entry): nobody has a catalog on this server, so no draft, version,
report or file names a metric or a field, and nothing that names one is published."""
import io
import json
import zipfile

from conformance.security.library import DASHBOARD, LibraryCase

NOT_PUBLISHABLE = "CYX_LIB_NOT_PUBLISHABLE"
# The items the example dashboard names.
NAMED = ("SALES", "REGION")


class Definitions(LibraryCase):
    """The example dashboard, which names a metric and a field, asked by those who may edit it."""

    @classmethod
    def make_world(cls):
        cls.shared = cls.side_folder("north")
        cls.entry = cls.document(cls.lead("north").import_dashboard("Plan", cls.shared["id"]), 201)
        cls.editors = [cls.author("north"), cls.lead("north"), cls.administrator()]

    def assert_names_nothing(self, text):
        """`text` names no item of a model."""
        for name in NAMED:
            self.assertNotIn(name, text)

    def test_con_1_25_the_example_names_what_is_searched_for(self):
        """Without this case, a search that finds nothing would prove nothing."""
        text = DASHBOARD.read_text(encoding="utf-8")
        for name in NAMED:
            self.assertIn(name, text)

    def test_con_1_25_rol_4_1_the_draft_its_report_and_its_file_name_nothing(self):
        draft = self.entry["draft"]["identity"]
        for person in self.editors:
            with self.subTest(person=person.name):
                answer = person.get(f"/entries/{self.entry['id']}/draft")
                self.assertEqual(self.document(answer)["id"], self.entry["id"])
                self.assert_names_nothing(answer.text())
                self.assertNotIn(draft.removeprefix("sha256:"), answer.header("ETag"))
                report = person.check(self.entry, draft)
                self.assertFalse(self.document(report)["publishable"])
                self.assert_names_nothing(report.text())
                file = person.act(self.entry, "download_definition")
                self.assertEqual(file.status, 200, file.body[:400])
                with zipfile.ZipFile(io.BytesIO(file.body)) as archive:
                    for member in archive.namelist():
                        self.assert_names_nothing(archive.read(member).decode("utf-8"))

    def test_con_16_7_pri_6_what_names_the_model_is_not_published(self):
        for person in self.editors:
            with self.subTest(person=person.name):
                refused = person.publish(self.entry)
                self.assert_refused(refused, NOT_PUBLISHABLE)
                self.assert_names_nothing(json.dumps(json.loads(refused.body)))
        entry = self.document(self.lead("north").get(f"/entries/{self.entry['id']}"))
        self.assertNotIn("published", entry)
        self.assertEqual(entry["identity"], self.entry["identity"])
