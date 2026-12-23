"""Tests of `package.py` (REL-1.2, REL-1.3): the archive of a platform, byte for byte."""
import io
import stat
import tarfile
import unittest
import zipfile

from scripts.release import components, package, platforms

COMMIT_TIME = 1_790_000_001
ENTRIES = [("LICENSE", b"License\n", 0o644), ("NOTICES", b"Notices\n", 0o644),
           ("ceyx", b"program", 0o755), ("ceyx.config.schema.json", b"{}", 0o644)]


class ArchiveTest(unittest.TestCase):
    def test_rel_1_2_two_archives_of_one_commit_are_the_same_bytes(self):
        for platform in platforms.PLATFORMS:
            with self.subTest(platform=platform.identifier):
                self.assertEqual(package.archive(platform, ENTRIES, COMMIT_TIME),
                                 package.archive(platform, ENTRIES, COMMIT_TIME))

    def test_rel_1_2_the_archive_holds_its_files_at_its_root_in_order_and_owned_by_nobody(self):
        content = package.archive(platforms.LINUX, ENTRIES, COMMIT_TIME)
        self.assertEqual(content[4:8], bytes(4))
        with tarfile.open(fileobj=io.BytesIO(content), mode="r:gz") as archive:
            found = archive.getmembers()
            self.assertEqual([entry.name for entry in found], [name for name, _, _ in ENTRIES])
            self.assertEqual([entry.mode for entry in found], [0o644, 0o644, 0o755, 0o644])
            for entry in found:
                self.assertTrue(entry.isreg())
                self.assertEqual((entry.uid, entry.gid, entry.uname, entry.gname, entry.mtime),
                                 (0, 0, "", "", COMMIT_TIME))
            self.assertEqual(archive.extractfile("ceyx").read(), b"program")

    def test_rel_1_2_the_archive_of_windows_is_a_zip_with_the_same_files(self):
        content = package.archive(platforms.BY_IDENTIFIER["windows-x86-64"], ENTRIES, COMMIT_TIME)
        with zipfile.ZipFile(io.BytesIO(content)) as archive:
            found = archive.infolist()
            self.assertEqual([entry.filename for entry in found], [name for name, _, _ in ENTRIES])
            self.assertEqual([stat.S_IMODE(entry.external_attr >> 16) for entry in found],
                             [0o644, 0o644, 0o755, 0o644])
            self.assertEqual({entry.date_time for entry in found}, {(2026, 9, 21, 14, 13, 20)})


class ContentTest(unittest.TestCase):
    def test_rel_1_2_the_schema_is_the_one_ceyx_schema_prints(self):
        printed = '{"ceyx.a.schema.json":{},"ceyx.config.schema.json":{"b":["ñ",1]}}\n'
        self.assertEqual(package.configuration_schema(printed), '{"b":["ñ",1]}'.encode("utf-8"))
        with self.assertRaises(ValueError):
            package.configuration_schema('{"ceyx.config.schema.json": {"b": 1}}\n')

    def test_rel_1_3_notices_give_the_name_version_license_and_texts_of_each_component(self):
        found = [
            components.Component("a", "1.0.0", "", "MIT", (components.Text("LICENSE", "First\n"),
                                                           components.Text("NOTICE", "Second\n"))),
            components.Component("b", "2.0.0", "", "ISC", (components.Text("LICENSE", "Third\n"),)),
        ]
        text = package.notices("0.4.0", platforms.LINUX, found)
        positions = [text.index(part) for part in (
            "ceyx 0.4.0 for linux-x86-64", "\na 1.0.0\nLicense: MIT\n", "--- LICENSE\n\nFirst\n",
            "--- NOTICE\n\nSecond\n", "\nb 2.0.0\nLicense: ISC\n", "--- LICENSE\n\nThird\n")]
        self.assertEqual(positions, sorted(positions))
        self.assertTrue(text.endswith("Third\n"))


if __name__ == "__main__":
    unittest.main()
