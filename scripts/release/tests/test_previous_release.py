"""Tests of `previous_release.py` (CIN-4.7, STO-11.11): which release is the previous one, and
its executable checked against its `SHA256SUMS`.

The tags and files are written by the test: no `gh`, no network.
"""
import hashlib
import pathlib
import tempfile
import unittest

from scripts.release import previous_release


class PreviousTagTest(unittest.TestCase):
    def test_cin_4_7_the_previous_release_is_the_highest_version_below_this_one(self):
        tags = ["v0.10.0", "v0.2.0", "v0.1.0", "v0.9.1", "v0.9.0"]
        self.assertEqual(previous_release.previous_tag(tags, "0.10.0"), "v0.9.1")
        self.assertEqual(previous_release.previous_tag(tags, "0.2.0"), "v0.1.0")

    def test_sto_11_11_the_release_of_0_3_0_restores_the_archive_of_0_2_0(self):
        tags = ["v0.1.0", "v0.3.0", "v0.2.0"]
        self.assertEqual(previous_release.previous_tag(tags, "0.3.0"), "v0.2.0")

    def test_cin_4_7_tags_that_are_not_versions_are_not_releases(self):
        tags = ["v0.1.0", "nightly", "v0.1", "0.1.5", "v0.1.9-rc.1"]
        self.assertEqual(previous_release.previous_tag(tags, "0.2.0"), "v0.1.0")

    def test_sto_11_11_without_a_previous_release_there_is_none(self):
        self.assertIsNone(previous_release.previous_tag(["v0.2.0", "v0.3.0"], "0.2.0"))
        self.assertIsNone(previous_release.previous_tag([], "0.2.0"))


class ChecksumTest(unittest.TestCase):
    def setUp(self):
        self.folder = tempfile.TemporaryDirectory()
        self.addCleanup(self.folder.cleanup)
        self.path = pathlib.Path(self.folder.name) / "ceyx-0.1.0-x86_64-unknown-linux-gnu"
        self.path.write_bytes(b"invented executable\n")
        self.digest = hashlib.sha256(b"invented executable\n").hexdigest()

    def test_cin_4_7_an_executable_its_sums_name_with_its_digest_is_accepted(self):
        sums = f"{'0' * 64}  SHA256SUMS.other\n{self.digest}  {self.path.name}\n"
        self.assertTrue(previous_release.matches_sums(self.path, sums))

    def test_cin_4_7_a_different_digest_is_refused(self):
        sums = f"{'0' * 64}  {self.path.name}\n"
        self.assertFalse(previous_release.matches_sums(self.path, sums))

    def test_cin_4_7_an_executable_its_sums_do_not_name_is_refused(self):
        sums = f"{self.digest}  ceyx-0.1.0-x86_64-apple-darwin\n"
        self.assertFalse(previous_release.matches_sums(self.path, sums))


if __name__ == "__main__":
    unittest.main()
