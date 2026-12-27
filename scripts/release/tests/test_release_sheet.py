"""Tests of `release_sheet.py`, `advisories.py` and `oci_image.py` (REL-2.1, REL-2.2, REL-2.3,
REL-2.5, REL-1.6). The files of the release are invented; the schema is the copy of C6 1.0."""
import hashlib
import json
import pathlib
import tarfile
import tempfile
import unittest

from scripts.release import advisories, oci_image, platforms, release_sheet
from scripts.release.tests import releases

VERSION = releases.VERSION
COMMIT = "0123456789" * 4
ROOT = release_sheet.ROOT
KNOWN = "GHSA-2345-6789-cfgh"


def rows(rule, text):
    """Return the cells of the rows of the table under a rule of the specification."""
    after = text.split(f"- **{rule}.**", 1)[1].split("\n- **REL-", 1)[0]
    lines = [line for line in after.splitlines() if line.startswith("| ")]
    return [[cell.strip() for cell in line.strip("|").split(" | ")] for line in lines[1:]]


class SheetTest(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.folder = pathlib.Path(folder.name)
        releases.write(self.folder)

    def sheet(self, version=VERSION):
        """Return the sheet of the invented release."""
        return release_sheet.sheet(version, COMMIT, self.folder, release_sheet.contracts(ROOT), [])

    def test_rel_2_1_the_sheet_is_valid_and_the_same_files_give_the_same_sheet(self):
        document = self.sheet()
        release_sheet.validate(document)
        self.assertEqual(json.dumps(document), json.dumps(self.sheet()))

    def test_rel_2_1_a_sheet_the_schema_refuses_stops_the_release_and_names_the_place(self):
        changes = {"$.stop_seconds": {"stop_seconds": 301}, "$.version": {"version": "0.4"},
                   "$": {"homepage": "https://example.com"}}
        for place, change in changes.items():
            with self.subTest(place=place), self.assertRaisesRegex(ValueError, f"\\{place}: "):
                release_sheet.validate(self.sheet() | change)

    def test_rel_2_1_each_file_of_c6_is_listed_with_its_digest_and_size(self):
        found = {entry["name"]: entry for entry in self.sheet()["files"]}
        self.assertEqual(list(found), platforms.described_files(VERSION))
        for name, entry in found.items():
            content = (self.folder / name).read_bytes()
            self.assertEqual((entry["sha256"], entry["size"]),
                             (hashlib.sha256(content).hexdigest(), len(content)))
        self.assertEqual([entry["role"] for entry in found.values()].count("bill_of_materials"), 4)
        archive = found["ceyx-0.4.0-windows-x86-64.zip"]
        self.assertEqual((archive["role"], archive["platform"]), ("archive", "windows-x86-64"))
        image = found["ceyx-0.4.0-linux-x86-64.oci.tar"]
        self.assertEqual((image["role"], image["program_path"], image["user"]),
                         ("image", "/ceyx", "65532:65532"))

    def test_rel_2_1_a_sheet_with_a_wrong_digest_of_its_image_is_never_written(self):
        path = self.folder / platforms.image_name(VERSION)
        for content in (releases.image(changed=True), releases.image(manifests=2),
                        releases.image(manifests=0)):
            path.write_bytes(content)
            with self.assertRaises(ValueError):
                self.sheet()

    def test_rel_2_2_the_commands_and_constants_are_those_of_the_specification(self):
        text = (ROOT / "spec" / "behavior" / "delivery.md").read_text(encoding="utf-8")
        written = {field.strip("`"): value.strip("`")
                   for field, value in rows("REL-2.2", text) if "`, `" not in field}
        document = self.sheet()
        for name, line in document["commands"].items():
            self.assertEqual(" ".join(line), written[f"commands.{name}"])
        self.assertEqual(document["stop_seconds"], int(written["stop_seconds"].split()[0]))
        self.assertEqual(document["configuration"]["reference"],
                         written["configuration.reference"].replace("<version>", VERSION))
        self.assertEqual(document["upgrade"]["reads_state_from"], ">=0.1.0, <=0.4.0")
        self.assertEqual(document["advisories"], written["advisories"])
        for code in document["exit_codes"]:
            self.assertIn(f"{code['code']} `{code['meaning']}`", written["exit_codes"])

    def test_rel_2_2_the_keys_that_change_are_those_of_0_4_0_and_none_later(self):
        changes = self.sheet()["upgrade"]["configuration_changes"]
        text = (ROOT / "spec" / "behavior" / "delivery.md").read_text(encoding="utf-8")
        gone = [key.strip("`") for row in rows("REL-3.9", text) for key in row[0].split(", ")]
        self.assertEqual(list(dict.fromkeys(change["key"] for change in changes)), gone)
        self.assertEqual([change["replacement"] for change in changes][:3],
                         ["server.listen_address", "server.listen_port", "identity.issuers.issuer"])
        self.assertEqual(release_sheet.upgrade("0.4.1")["configuration_changes"], [])

    def test_rel_2_2_every_contract_is_provided_with_its_version_by_name(self):
        provided = self.sheet()["provides"]
        schemas = (ROOT / "contracts" / "schemas").glob("ceyx.*.schema.json")
        self.assertEqual([entry["name"] for entry in provided],
                         sorted(path.name.removesuffix(".schema.json") for path in schemas))
        self.assertTrue(all(entry["version"].startswith("1.") for entry in provided))

    def test_rel_2_3_the_bindings_name_the_keys_of_the_specification(self):
        bindings = self.sheet()["configuration"]["bindings"]
        text = (ROOT / "spec" / "behavior" / "delivery.md").read_text(encoding="utf-8")
        pairs = {}
        for names, values in rows("REL-2.3", text):
            pairs.update(zip(names.split(", "), values.split(", ")))
        for name, value in pairs.items():
            name, value = name.strip("`"), value.strip("`")
            if isinstance(bindings[name], str):
                self.assertEqual(bindings[name], value)
        self.assertEqual({name.strip("`") for name in pairs}, set(bindings))
        self.assertEqual([secret["key"] for secret in bindings["generated_secrets"]],
                         ["keys.sessions", "keys.signing"])
        self.assertEqual(bindings["peers"], {"accipiter": "accipiter.address"})
        self.assertEqual(bindings["role_mapping"],
                         {"key": "roles.mapping", "roles": ["administrator", "author", "reader"]})

    def test_rel_2_1_only_a_pull_request_may_lack_the_release_notes(self):
        self.assertEqual(release_sheet.release_notes("99.0.0", rehearsal=True), "")
        with self.assertRaisesRegex(ValueError, "spec/releases/99.0.0.md"):
            release_sheet.release_notes("99.0.0", rehearsal=False)


class ImageTest(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.path = pathlib.Path(folder.name) / "image.oci.tar"

    def digest(self, *links):
        """Return the digest of an invented image whose layer holds `links`."""
        self.path.write_bytes(releases.image(links))
        return oci_image.manifest_digest(self.path)

    def test_rel_1_6_the_digest_is_that_of_the_manifest_the_index_names(self):
        self.assertEqual(self.digest(), releases.IMAGE_DIGEST)

    def test_rel_1_6_no_layer_holds_a_link_that_leaves_the_image(self):
        self.digest(("etc/os-release", "../usr/lib/os-release", tarfile.SYMTYPE),
                    ("lib/libz.so.1", "libz.so.1.3.1", tarfile.SYMTYPE),
                    ("program", "ceyx", tarfile.LNKTYPE))
        for link in (("usr/share/zoneinfo/localtime", "/etc/localtime", tarfile.SYMTYPE),
                     ("etc/other", "../../other", tarfile.SYMTYPE),
                     ("other", "../ceyx", tarfile.LNKTYPE)):
            with self.subTest(link=link), self.assertRaisesRegex(oci_image.ImageRefused, link[0]):
                self.digest(link)

    def test_rel_1_6_no_layer_holds_a_record_c6_does_not_allow(self):
        """The storage of podman without root writes the first two of its own disk."""
        self.digest(("bin/ping", b"program", {"SCHILY.xattr.security.capability": "1"}),
                    ("a" * 200, b"a long name"))
        for record in ("SCHILY.xattr.user.overlay.origin", "SCHILY.xattr.user.overlay.impure",
                       "SCHILY.xattr.user.other", "comment"):
            with (self.subTest(record=record),
                  self.assertRaisesRegex(oci_image.ImageRefused, f"{record} of usr/share/doc")):
                self.digest(("usr/share/doc", b"", {record: "1"}))


class AdvisoriesTest(unittest.TestCase):
    def fixed(self, notes):
        """Return the advisories of `notes`, when only `KNOWN` is published."""
        return advisories.fixed(notes, lambda identifier: identifier == KNOWN)

    def test_rel_2_5_the_advisories_are_those_named_under_security(self):
        notes = (f"# Ceyx\n\nSee GHSA-9999-9999-9999.\n\n## Security\n\n- {KNOWN}: a fault.\n\n"
                 f"### Detail\n\n{KNOWN} again.\n\n## Coverage\n\nGHSA-9999-9999-9999\n")
        self.assertEqual(self.fixed(notes), [KNOWN])
        self.assertEqual(self.fixed("# Ceyx\n\n## Coverage\n"), [])

    def test_rel_2_5_an_advisory_that_does_not_exist_stops_the_release(self):
        for written in ("GHSA-3333-3333-3333", "GHSA-1", KNOWN.lower(), f"{KNOWN}-x"):
            with self.subTest(written=written):
                with self.assertRaisesRegex(advisories.AdvisoryRefused, written):
                    self.fixed(f"## Security\n\n{KNOWN} and {written}.\n")


if __name__ == "__main__":
    unittest.main()
