"""The check `upgrade` (TST-2.5 kind 16, ADM-11.4): the last release writes every kind of item it
has; the version under test starts beside it on the same store; each reads what the other
writes; then the last release stops and the version under test goes on alone.

The last release of 0.3.0 is 0.2.0, whose items are people with their preferences, sessions and
started sign-ins. The files of the browser application of another version and the reload offer
begin with 0.3.0 (ADM-11.1, ADM-11.2), so they are asked of the last release from the version
whose last release is 0.3.0, by its version and never by what it answers."""
import json

from conformance.security.library import dashboard_named, import_file, request_document
from conformance.upgrade.documents import numbers, refused, stored_documents, validators
from conformance.upgrade.servers import VERSION_0_3_0, Build, UpgradeCase

VERSION_HEADER = "Ceyx-Version"
LAYOUT_LINE = r"(?m)^ok storage\.layout( changes \d+ \d+)?$"
# The one failure of `ceyx check` here: the Accipiter of these tests does not exist (ADM-2.3).
NO_ACCIPITER = "FAIL accipiter.ready CYX_ADM_NEIGHBOR_UNAVAILABLE /accipiter/address"


class BothServe(UpgradeCase):
    """The two versions alive on one store."""

    @classmethod
    def setUpClass(cls):
        super().setUpClass()
        cls.of_last = cls.sign_in(cls.last, "of-last")
        cls.change_theme(cls.of_last, cls.last, "dark")
        cls.begun_on_last = cls.begin(cls.last)
        cls.current = cls.started(Build("current"))
        cls.pairs = ((cls.last, cls.current), (cls.current, cls.last))

    def each_way(self, check):
        """Runs `check(one, other)` with the two versions in both orders, each a subtest: the one
        that writes and the one that reads."""
        for one, other in self.pairs:
            with self.subTest(writes=one.build.version, reads=other.build.version):
                check(one, other)

    def test_adm_11_4_what_the_last_release_wrote_before_is_read(self):
        self.assertEqual(self.theme_of(self.of_last, self.current), "dark")
        sessions = json.loads(self.of_last.get("/me/sessions", self.current).body)["sessions"]
        self.assertEqual([session["current"] for session in sessions], [True])
        self.finish(self.current, self.begun_on_last, "begun-before")

    def test_adm_11_4_a_person_and_a_session_of_each_are_read_by_the_other(self):
        def check(one, other):
            person = self.sign_in(one, f"reads-{one.build.version}")
            read = [json.loads(person.get("/me", server).body) for server in (one, other)]
            self.assertEqual(read[0]["name"], person_name(person))
            self.assertEqual(read[0], read[1])

        self.each_way(check)

    def test_adm_11_4_a_change_of_a_person_on_each_is_seen_by_the_other(self):
        def check(one, other):
            person = self.sign_in(one, f"changes-{one.build.version}")
            self.theme_of(person, other)
            for theme in ("dark", "light"):
                self.change_theme(person, one, theme)
                self.assert_seen(lambda: self.theme_of(person, other) == theme, "the change")

        self.each_way(check)

    def test_adm_11_4_a_sign_in_begun_on_each_ends_on_the_other(self):
        def check(one, other):
            self.finish(other, self.begin(one), f"begun-{one.build.version}")

        self.each_way(check)

    def test_adm_11_4_a_session_ended_on_each_is_refused_by_the_other(self):
        def check(one, other):
            person = self.sign_in(one, f"ends-{one.build.version}")
            self.assertEqual(person.get("/me", other).status, 200)
            answer = one.request("POST", "/signout", {
                "Cookie": "; ".join(f"{name}={value}" for name, value in person.cookies.items()),
                "Origin": one.origin, "Sec-Fetch-Site": "same-origin",
            })
            self.assertLess(answer.status, 400, answer.body[:300])
            self.assert_seen(lambda: person.get("/me", other).status == 401, "the end of the session")

        self.each_way(check)

    def test_adm_11_4_the_items_the_last_release_does_not_have_do_not_stop_it(self):
        """The version under test writes a folder, its grants and an entry, and the last release
        still follows it: it sees a change made after them."""
        administrator = self.administrator(self.current)
        self.assert_seen(lambda: administrator.get("/folders").status == 200, "the index")
        folder = json.loads(administrator.post("/folders", request_document("create_folder", name="New")).body)
        self.assertEqual(administrator.act(folder, "set_grants", grants=[]).status, 200)
        file = import_file({"dashboard.json": dashboard_named("New")})
        path = f"/entries?way=import&folder={folder['id']}"
        self.assertEqual(administrator.post(path, file, "application/zip").status, 201)
        self.change_theme(administrator, self.current, "dark")
        self.assert_seen(lambda: self.theme_of(administrator, self.last) == "dark", "the change")
        self.assertEqual(self.last.request("GET", "/readyz").status, 200)

    def test_adm_11_4_sto_11_7_each_document_is_written_in_the_oldest_version_both_read(self):
        self.change_theme(self.sign_in(self.current, "writes"), self.current, "dark")
        objects = self.store.stored()
        self.assertTrue([name for name in stored_documents(objects) if name.startswith("people/")])
        self.assertEqual(refused(objects, validators(self.last.build.folder)), [])

    def serving(self):
        """The pairs (server, build whose files it must serve) of ADM-11.1."""
        pairs = [(server, server.build) for server in (self.last, self.current)]
        if numbers(self.last.build.version) >= VERSION_0_3_0:
            pairs += [(one, other.build) for one, other in self.pairs]
        return pairs

    def test_adm_11_4_adm_11_1_the_hashed_files_of_each_application(self):
        for server, build in self.serving():
            with self.subTest(server=server.build.version, files=build.version):
                files = build.hashed_files()
                self.assertTrue(files)
                for name, data in files.items():
                    answer = server.request("GET", f"/assets/{name}", keep=False)
                    self.assertEqual((name, answer.status), (name, 200))
                    self.assertEqual(answer.body, data, name)

    def test_adm_11_4_sto_11_7_the_version_under_test_stores_its_files(self):
        documents = stored_documents(self.store.stored())
        steps = sorted(name for name in documents if name.startswith("bundles/"))
        listed = [version["version"] for version in documents[steps[-1]]["body"]["versions"]]
        expected = [self.current.build.version]
        if numbers(self.last.build.version) >= VERSION_0_3_0:
            expected.append(self.last.build.version)
        self.assertEqual(sorted(listed), sorted(expected))

    def test_adm_11_4_adm_11_2_every_answer_carries_the_version_that_offers_the_reload(self):
        servers = [self.current]
        if numbers(self.last.build.version) >= VERSION_0_3_0:
            servers.append(self.last)
        self.assertNotEqual(self.current.build.version, self.last.build.version)
        for server in servers:
            answers = {
                "an answer": self.of_last.get("/me", server),
                "a failure": self.of_last.get("/invented", server),
                "the entry document": server.navigate("/"),
            }
            for what, answer in answers.items():
                with self.subTest(server=server.build.version, answer=what):
                    self.assertEqual(answer.header(VERSION_HEADER), server.build.version)

    def test_adm_11_3_health_shows_two_versions_without_a_fault(self):
        """The servers alive are those that write their sign of life, which begins with 0.3.0."""
        administrator = self.administrator(self.current)
        versions = [self.current.build.version]
        if numbers(self.last.build.version) >= VERSION_0_3_0:
            versions.append(self.last.build.version)

        def health():
            return json.loads(administrator.get("/admin/health").body)

        self.assert_seen(
            lambda: sorted(server["version"] for server in health().get("servers", [])) == sorted(versions),
            "each server alive",
        )
        self.assertFalse(health()["configurations_differ"])


class TheLastStops(UpgradeCase):
    """The order of an upgrade (ADM-11.3): the new file checked, the new server ready, the last
    release stopped in order, the version under test alone."""

    def test_adm_11_4_the_version_under_test_goes_on_alone(self):
        person = self.sign_in(self.last, "goes-on")
        self.change_theme(person, self.last, "dark")
        waiting = self.configured(Build("current"))
        code, output = waiting.command("check")
        failures = [line for line in output.splitlines() if line.startswith("FAIL")]
        self.assertEqual((code, failures), (1, [NO_ACCIPITER]), output)
        self.assertRegex(output, LAYOUT_LINE)
        current = self.stack.enter_context(waiting)
        other = self.sign_in(current, "comes-in")
        self.assertEqual(self.last.stop_in_order(), 0, self.last.printed())
        for held in (person, other):
            self.change_theme(held, current, "light")
            self.assertEqual(self.theme_of(held, current), "light")
        self.sign_in(current, "comes-later")
        self.assertEqual(current.request("GET", "/readyz").status, 200)
        self.assertEqual(current.stop_in_order(), 0, current.printed())
        code, output = current.command("storage", "check")
        self.assertEqual(code, 0, output)
        self.assertRegex(output, r"(?m)^ok storage\.sequences$")


def person_name(person):
    """The name the provider gives `person`."""
    return f"Invented {person.name}"
