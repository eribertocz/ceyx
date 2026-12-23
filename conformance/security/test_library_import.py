"""The attack cases of `POST /entries` with a file (threat-model.md, "Routes of 0.3.0"; EXP-7.4,
EXP-7.8, CON-16.13): a file built to exhaust memory, names outside the format, and what a refused
import leaves, which is nothing."""
import http.client
import re
import zipfile
from pathlib import Path

from conformance.security.library import LibraryCase, dashboard_named, import_file
from conformance.security.pki import HOST
from conformance.security.server import Answer

TOO_LARGE = "CYX_EXP_IMPORT_TOO_LARGE"
INVALID = "CYX_EXP_IMPORT_INVALID"
MOST_FILE_BYTES = 20_000_000
MOST_EXPANDED_BYTES = 24_000_000
MOST_MEMBERS = 2_000
BOMB_BYTES = 400_000_000
BLOCK = bytes(1_000_000)
REFUSED_WITHIN_SECONDS = 10
PEAK_MEMORY = re.compile(r"^VmHWM:\s+(\d+) kB$", re.MULTILINE)
KILOBYTE = 1024
# The sequences and the content an import writes (EXP-7.2); the log and the feeds are not its.
WRITTEN_BY_AN_IMPORT = ("entries/", "names/", "content/", "folders/")


class Imports(LibraryCase):
    """Files sent by an author who may create in the folder they name."""

    @classmethod
    def make_world(cls):
        cls.shared = cls.side_folder("north")
        cls.path = f"/entries?way=import&folder={cls.shared['id']}"

    def written(self):
        """The names of the stored objects an import writes."""
        return {name for name in self.server.stored() if name.startswith(WRITTEN_BY_AN_IMPORT)}

    def assert_import_refused(self, answer, code, before):
        """`answer` is the refusal `code`, and nothing was written since `before`."""
        self.assert_refused(answer, code)
        self.assertEqual(self.written(), before, "a refused import wrote")

    def send(self, file):
        """The import of `file` by the author."""
        return self.author("north").post(self.path, file, "application/zip")

    def test_exp_7_8_a_file_over_20_mb_is_refused_before_its_body_is_read(self):
        """Only the header is sent: a server that read the body first would never answer."""
        author, before = self.author("north"), self.written()
        connection = http.client.HTTPSConnection(
            HOST, self.server.port, context=self.server.context, timeout=REFUSED_WITHIN_SECONDS
        )
        self.addCleanup(connection.close)
        connection.putrequest("POST", f"/api/v1{self.path}")
        cookie = "; ".join(f"{name}={value}" for name, value in author.cookies.items())
        for name, value in (("Ceyx-Request", "act"), ("Origin", self.server.origin), ("Cookie", cookie),
                            ("Content-Type", "application/zip"),
                            ("Content-Length", str(MOST_FILE_BYTES + 1))):
            connection.putheader(name, value)
        connection.endheaders()
        response = connection.getresponse()
        answer = Answer(response.status, response.getheaders(), response.read())
        self.assert_import_refused(answer, TOO_LARGE, before)

    def test_exp_7_4_a_file_that_expands_past_24_mb(self):
        before = self.written()
        members = {"dashboard.json": dashboard_named("Large"), "notes.txt": bytes(MOST_EXPANDED_BYTES)}
        self.assert_import_refused(self.send(import_file(members)), TOO_LARGE, before)

    def test_exp_7_4_the_reading_of_a_bomb_stops_at_the_limit(self):
        """The memory of the server never grows by what the file would expand to."""
        file = Path(self.folder) / "bomb.zip"
        with zipfile.ZipFile(file, "w", zipfile.ZIP_DEFLATED) as archive:
            archive.writestr("dashboard.json", dashboard_named("Bomb"))
            with archive.open("notes.txt", "w") as member:
                for _ in range(BOMB_BYTES // len(BLOCK)):
                    member.write(BLOCK)
        before, peak = self.written(), self.peak_memory()
        self.assert_import_refused(self.send(file.read_bytes()), TOO_LARGE, before)
        self.assertLess(self.peak_memory() - peak, BOMB_BYTES // 2)

    def peak_memory(self):
        """The most memory the server has held, in bytes, as Linux counts it (CIN-1.1)."""
        status = Path(f"/proc/{self.server.process.pid}/status").read_text(encoding="ascii")
        return int(PEAK_MEMORY.search(status)[1]) * KILOBYTE

    def test_exp_7_4_a_file_of_too_many_members(self):
        before = self.written()
        members = {f"notes/{number}.txt": b"" for number in range(MOST_MEMBERS)}
        members["dashboard.json"] = dashboard_named("Many")
        self.assert_import_refused(self.send(import_file(members)), TOO_LARGE, before)

    def test_exp_7_4_a_member_named_outside_the_file(self):
        for name in ("../x", "/x", "images/../../x", "..\\x", "C:x"):
            with self.subTest(name=name):
                before = self.written()
                members = {"dashboard.json": dashboard_named("Outside"), name: b"invented"}
                self.assert_import_refused(self.send(import_file(members)), INVALID, before)
        self.assertEqual([path for path in Path(self.folder).rglob("x")], [])

    def test_con_16_13_a_document_that_does_not_hold_creates_nothing(self):
        for what, file in (("no archive", b"invented"),
                           ("no dashboard", import_file({"notes.txt": b"invented"})),
                           ("no contract", import_file({"dashboard.json": b"{}"}))):
            with self.subTest(what=what):
                before = self.written()
                self.assert_import_refused(self.send(file), INVALID, before)

    def test_exp_7_8_the_same_file_within_its_limits_is_imported(self):
        """The cases above are refused for what they attack, not for the rest of the file."""
        members = {"dashboard.json": dashboard_named("Accepted"), "notes/one.txt": b"invented"}
        self.document(self.send(import_file(members)), 201)
