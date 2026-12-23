"""Tests of `checksums.py` and `platforms.py` (REL-1.1, REL-1.8): the files of a release, and
that none changed after its checksums. The files are invented (`releases.py`)."""
import hashlib
import pathlib
import tempfile
import unittest

from scripts.release import checksums, platforms
from scripts.release.tests import releases

VERSION = releases.VERSION
FILES = """ceyx-0.4.0-conformance.tgz
ceyx-0.4.0-contracts.tgz
ceyx-0.4.0-image-components.json
ceyx-0.4.0-linux-x86-64.cdx.json
ceyx-0.4.0-linux-x86-64.oci.tar
ceyx-0.4.0-linux-x86-64.tar.gz
ceyx-0.4.0-macos-arm64.cdx.json
ceyx-0.4.0-macos-arm64.tar.gz
ceyx-0.4.0-macos-x86-64.cdx.json
ceyx-0.4.0-macos-x86-64.tar.gz
ceyx-0.4.0-release.json
ceyx-0.4.0-traceability.md
ceyx-0.4.0-windows-x86-64.cdx.json
ceyx-0.4.0-windows-x86-64.zip
ceyx.design_tokens.json""".splitlines()
RESERVED = (".tar.gz", ".zip", ".cdx.json", ".oci.tar", "-release.json", "-sha256sums.txt")


class ChecksumsTest(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.folder = pathlib.Path(folder.name)
        releases.write(self.folder)
        (self.folder / platforms.sheet_name(VERSION)).write_text("{}\n", encoding="utf-8")

    def verify(self, bundles=False):
        """Return the problems of the invented release."""
        return checksums.verify(self.folder, VERSION, bundles)

    def test_rel_1_1_the_checksums_list_every_file_but_the_bundles_and_themselves(self):
        self.assertEqual(checksums.write(self.folder, VERSION), [])
        text = (self.folder / "ceyx-0.4.0-sha256sums.txt").read_text(encoding="utf-8")
        self.assertEqual(text, "".join(
            f"{hashlib.sha256((self.folder / name).read_bytes()).hexdigest()}  {name}\n"
            for name in FILES))
        self.assertEqual(self.verify(), [])

    def test_rel_1_1_files_that_are_not_of_c6_never_have_an_ending_it_reserves(self):
        for name in platforms.other_files(VERSION):
            self.assertFalse(name.endswith(RESERVED), name)
        for name in platforms.signed_files(VERSION):
            self.assertTrue(name.endswith(RESERVED), name)

    def test_rel_1_1_a_file_missing_or_unknown_stops_the_checksums(self):
        (self.folder / "ceyx-0.4.0-macos-arm64.tar.gz").rename(self.folder / "notes.txt")
        self.assertEqual(checksums.write(self.folder, VERSION), [
            "REL-1.1: ceyx-0.4.0-macos-arm64.tar.gz is missing",
            "REL-1.1: notes.txt is not a file of the release"])
        self.assertFalse((self.folder / "ceyx-0.4.0-sha256sums.txt").exists())

    def test_rel_1_8_a_file_changed_by_one_byte_after_the_checksums_is_found(self):
        checksums.write(self.folder, VERSION)
        for name in FILES:
            path = self.folder / name
            before = path.read_bytes()
            path.write_bytes(bytes([before[0] ^ 1]) + before[1:])
            with self.subTest(name=name):
                self.assertEqual(self.verify(), [
                    f"REL-1.8: {name} is not the file of ceyx-0.4.0-sha256sums.txt"])
            path.write_bytes(before)
        self.assertEqual(self.verify(), [])

    def test_rel_1_8_checksums_that_lack_a_line_are_refused(self):
        checksums.write(self.folder, VERSION)
        path = self.folder / "ceyx-0.4.0-sha256sums.txt"
        path.write_text("".join(path.read_text().splitlines(keepends=True)[:-1]))
        self.assertEqual(len(self.verify()), 1)

    def test_rel_1_5_what_is_attached_has_one_bundle_for_each_file_of_c6(self):
        checksums.write(self.folder, VERSION)
        signed = platforms.signed_files(VERSION)
        self.assertEqual(len(signed), 11)
        self.assertEqual(len(self.verify(bundles=True)), 11)
        for name in signed:
            (self.folder / f"{name}.sigstore.json").write_text("{}")
        self.assertEqual(self.verify(bundles=True), [])
        self.assertEqual(len(self.verify()), 11)


if __name__ == "__main__":
    unittest.main()
