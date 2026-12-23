"""The attack cases of the activity log, of Administration and of the refusals (threat-model.md,
"Routes of 0.3.0": the rows of `GET /activity`, of `/admin/…` and of every refusal), and of the
published contracts and tokens, which 0.3.0 begins to serve (the row of `GET /contracts/…`)."""
import json
import time
import tomllib
from datetime import UTC, datetime
from pathlib import Path
from urllib.parse import quote

from conformance.security.library import (
    DASHBOARD,
    LibraryCase,
    dashboard_named,
    group,
    import_file,
    request_document,
    without_request_identifier,
)

# The version under test, whose contracts and tokens the server publishes at its own path.
MANIFEST = Path(__file__).resolve().parents[2] / "Cargo.toml"
VERSION = tomllib.loads(MANIFEST.read_text(encoding="utf-8"))["workspace"]["package"]["version"]
NOT_ADMINISTRATOR = "CYX_ADM_NOT_ADMINISTRATOR"
FORBIDDEN = 403
NOT_FOUND = 404
ABSENT_ENTRY = "e_00000000000000000000000000000000"
OTHER_SITE = "https://invented-elsewhere.example"
RECORDED_IN_A_MINUTE = 10
REFUSALS = 14
MINUTE_SECONDS = 60
# A minute with less than this left is not begun: every refusal must fall in one minute.
LEFT_SECONDS = 15
UNKNOWN_PERSON = "0" * 64
AREAS = (
    ("GET", "/admin/people"),
    ("GET", f"/admin/people/{UNKNOWN_PERSON}/sessions"),
    ("DELETE", f"/admin/people/{UNKNOWN_PERSON}/sessions/{UNKNOWN_PERSON}"),
    ("POST", f"/admin/people/{UNKNOWN_PERSON}/forget"),
    ("GET", "/admin/personal_folders"),
    ("GET", "/admin/health"),
    ("POST", "/admin/activity/verify"),
    ("GET", "/admin/activity/download?day=2026-12-01"),
)


class Administration(LibraryCase):
    """People without a capability, and requests of another site."""

    @classmethod
    def make_world(cls):
        cls.shared = cls.side_folder("north")
        cls.document(cls.author("north").import_dashboard("Plan", cls.shared["id"]), 201)
        cls.victim = cls.person("victim", group("south", "readers"))

    def digits_of(self, name):
        """The name of the person `name` in the area People."""
        people = self.document(self.administrator().get("/admin/people"))["items"]
        return next(person["person"] for person in people if person["id"]["subject"] == f"invented-{name}")

    def test_rol_2_5_con_67_8_no_area_opens_without_its_capability(self):
        for person in (self.reader("north"), self.author("north"), self.lead("north")):
            for method, path in AREAS:
                with self.subTest(person=person.name, area=f"{method} {path}"):
                    answer = self.server.api(method, f"/api/v1{path}", person.cookies)
                    self.assert_refused(answer, NOT_ADMINISTRATOR)

    def test_rol_2_5_con_15_5_a_reader_reads_only_their_own_records(self):
        for person in (self.reader("north"), self.lead("north")):
            with self.subTest(person=person.name):
                for record in self.document(person.get("/activity?limit=200"))["items"]:
                    self.assertEqual(record["actor"]["person"]["subject"], f"invented-{person.name}")
                asked = quote(f"{self.provider.issuer} invented-author-north")
                self.assert_refused(person.get(f"/activity?person={asked}"), "CYX_ACT_NOT_ALLOWED")

    def test_con_15_2_a_record_holds_no_filter_no_member_and_no_text_searched(self):
        searched = "Invented words searched"
        self.document(self.author("north").search(searched))
        records = self.administrator().get("/activity?limit=200").body.decode("utf-8")
        self.assertIn('"act":"import"', records)
        self.assertNotIn(searched, records)
        dashboard = json.loads(DASHBOARD.read_text(encoding="utf-8"))
        for part in ("panels", "tabs", "filters", "settings"):
            self.assertNotIn(f'"{part}"', records)
        self.assertNotIn(dashboard["tabs"][0]["name"], records)

    def test_con_29_3_an_act_of_administration_sent_from_another_site(self):
        """With the cookie of the administrator and the `Origin` of another site, or without the
        header of the application: refused, and the person still has their session."""
        administrator = self.administrator()
        victim = self.digits_of("victim")
        [session] = self.document(administrator.get(f"/admin/people/{victim}/sessions"))["sessions"]
        acts = (("POST", f"/admin/people/{victim}/forget"),
                ("DELETE", f"/admin/people/{victim}/sessions/{session['handle']}"))
        cookie = "; ".join(f"{name}={value}" for name, value in administrator.cookies.items())
        attacks = (
            ("CYX_HTTP_ORIGIN", {"Ceyx-Request": "act", "Origin": OTHER_SITE, "Sec-Fetch-Site": "cross-site"}),
            ("CYX_HTTP_ORIGIN", {"Ceyx-Request": "act", "Sec-Fetch-Site": "cross-site"}),
            ("CYX_HTTP_HEADER_MISSING", {"Origin": OTHER_SITE, "Sec-Fetch-Site": "cross-site"}),
            ("CYX_HTTP_HEADER_MISSING", {"Origin": self.server.origin}),
        )
        for method, path in acts:
            for code, headers in attacks:
                with self.subTest(act=f"{method} {path}", headers=list(headers.values())):
                    answer = self.server.request(method, f"/api/v1{path}", {"Cookie": cookie, **headers})
                    self.assert_refused(answer, code)
        self.assertEqual(self.victim.get("/me").status, 200)
        self.assertEqual(self.digits_of("victim"), victim)


class Refusals(LibraryCase):
    """Refusals that try to fill the log. The sum of a minute is written when it ends, or when
    the server stops, so the class stops its server and reads the log from another."""

    @classmethod
    def make_world(cls):
        shared = cls.side_folder("north")
        reader, author = cls.reader("north"), cls.author("north")
        left = MINUTE_SECONDS - datetime.now(UTC).second
        if left < LEFT_SECONDS:
            time.sleep(left)
        cls.probe_hidden_pattern(shared["id"])
        for _ in range(REFUSALS):
            cls.document(reader.act(shared, "rename_folder", name="Hidden act"), FORBIDDEN)
            cls.document(author.post(f"/admin/people/{UNKNOWN_PERSON}/forget"), FORBIDDEN)
        cls.server.__exit__(None, None, None)
        cls.second = cls.start_server("second", cls.server.store)
        administrator = cls.administrator()
        cls.wait_for(lambda: administrator.get("/folders", cls.second).status == 200, "the index")

    @classmethod
    def probe_hidden_pattern(cls, folder):
        """The reader of the other side renames a pattern hidden from them, then an identifier
        no item has."""
        file = import_file({"dashboard.json": dashboard_named("Hidden pattern", kind="pattern")})
        path = f"/entries?way=import&folder={folder}"
        pattern = cls.document(cls.lead("north").post(path, file, "application/zip"), 201)
        cls.asked = [pattern["id"], ABSENT_ENTRY]
        prober = cls.reader("south")
        for entry in cls.asked:
            body = request_document("rename", on=pattern["identity"], name="Probe")
            cls.document(prober.post(f"/entries/{entry}/acts", body), NOT_FOUND)

    def records_of(self, name):
        """The records of the person `name`, newest first."""
        asked = quote(f"{self.provider.issuer} invented-{name}")
        answer = self.administrator().get(f"/activity?limit=200&person={asked}", self.second)
        return self.document(answer)["items"]

    def test_con_15_18_case_33b_the_refused_act_on_a_hidden_item_leaves_the_record_of_one_that_does_not_exist(self):
        records = [record for record in self.records_of("reader-south") if record["act"] == "rename"]
        self.assertEqual([record["object"]["id"] for record in records[::-1]], self.asked)
        for record in records:
            self.assertEqual(record["object"], {"kind": "dashboard", "id": record["object"]["id"]})
            for changing in ("record_id", "at", "request_id", "previous", "object"):
                del record[changing]
        self.assertEqual(records[0], records[1])
        self.assertEqual(records[0]["outcome"], "refused")

    def assert_summed(self, name, act):
        """The refusals of `act` by the person `name` are 10 records and one sum."""
        records = self.records_of(name)
        outcomes = [record["outcome"] for record in records if record["act"] == act]
        self.assertEqual(outcomes, ["refused"] * RECORDED_IN_A_MINUTE)
        counts = [record["count"] for record in records if record["act"] == "refusals_summed"]
        self.assertEqual(counts, [REFUSALS - RECORDED_IN_A_MINUTE])

    def test_con_15_9_the_refused_acts_of_administration(self):
        self.assert_summed("author-north", "forget_person")

    def test_con_15_9_con_15_18_case_33a_the_refused_acts_of_the_library(self):
        self.assert_summed("reader-north", "rename_folder")


class Published(LibraryCase):
    """The public routes of the contracts and of the tokens."""

    def public(self, path, cookies=None):
        """`GET <path>` outside `/api`, with `cookies`."""
        return self.server.navigate(path, cookies)

    def test_con_27_4_a_path_that_names_no_file_of_its_folder(self):
        contracts, tokens = f"/contracts/{VERSION}", f"/tokens/{VERSION}"
        for path in (f"{contracts}/../../Cargo.toml", f"{contracts}/%2e%2e/%2e%2e/Cargo.toml",
                     f"{contracts}/schemas/..%2f..%2fCargo.toml", f"{contracts}/invented.json",
                     "/contracts/9.9.9/schemas/ceyx.error.schema.json", "/tokens/9.9.9/ceyx.design_tokens.json",
                     f"{tokens}/../contracts/ceyx.error.schema.json"):
            with self.subTest(path=path):
                self.assert_refused(self.public(path), "CYX_HTTP_ROUTE_NOT_FOUND")

    def test_con_29_2_a_cookie_is_not_read(self):
        path = f"/contracts/{VERSION}/schemas/ceyx.error.schema.json"
        with_cookie = self.public(path, self.administrator().cookies)
        self.assertEqual(with_cookie.status, 200, with_cookie.body[:200])
        self.assertEqual(without_request_identifier(with_cookie), without_request_identifier(self.public(path)))
