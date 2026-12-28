"""Tests of `previous_release.py` (CIN-4.7, REL-1.9, STO-11.11): which release is the previous
one, and its program checked against its checksums, whose signature is verified first.

The tags and files are written by the test: no `gh`, no network.
"""
import hashlib
import io
import pathlib
import tarfile
import tempfile
import unittest

from scripts.release import checksums, previous_release, signature
from scripts.release.tests import signatures


CEYX = "eribertocz/ceyx"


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
        self.assertTrue(checksums.matches_sums(self.path, sums))

    def test_cin_4_7_a_different_digest_is_refused(self):
        sums = f"{'0' * 64}  {self.path.name}\n"
        self.assertFalse(checksums.matches_sums(self.path, sums))

    def test_cin_4_7_an_executable_its_sums_do_not_name_is_refused(self):
        sums = f"{self.digest}  ceyx-0.1.0-x86_64-apple-darwin\n"
        self.assertFalse(checksums.matches_sums(self.path, sums))


def refuse(command):
    """Fail: the release has no signature to verify."""
    raise AssertionError(command)


class ProgramTest(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.folder = pathlib.Path(folder.name)

    def release(self, version, content):
        """Write the file that holds the program of a release, and its checksums."""
        name, sums, *bundles = previous_release.files(version)
        (self.folder / name).write_bytes(content)
        digest = hashlib.sha256(content).hexdigest()
        (self.folder / sums).write_text(f"{digest}  {name}\n", encoding="utf-8")
        if bundles:
            signatures.write_bundle(self.folder / sums, signatures.signer(CEYX, version))

    @staticmethod
    def archive(name):
        """Return a compressed tar with one invented program called `name`."""
        raw = io.BytesIO()
        with tarfile.open(fileobj=raw, mode="w:gz") as written:
            entry = tarfile.TarInfo(name)
            entry.size = 7
            written.addfile(entry, io.BytesIO(b"program"))
        return raw.getvalue()

    def test_rel_1_9_the_program_of_0_3_0_is_its_executable_with_sha256sums(self):
        self.assertEqual(previous_release.files("0.3.0"),
                         ("ceyx-0.3.0-x86_64-unknown-linux-gnu", "SHA256SUMS"))
        self.release("0.3.0", b"program")
        self.assertEqual(previous_release.program("0.3.0", self.folder, refuse), b"program")

    def test_rel_1_9_the_program_from_0_4_0_is_in_the_archive_of_linux_with_its_checksums(self):
        for version in ("0.4.0", "0.10.0", "1.0.0"):
            self.assertEqual(previous_release.files(version),
                             (f"ceyx-{version}-linux-x86-64.tar.gz", f"ceyx-{version}-sha256sums.txt",
                              f"ceyx-{version}-sha256sums.txt.sigstore.json"))
        self.release("0.4.0", self.archive("ceyx"))
        previous_release.write_program("0.4.0", self.folder, self.folder / "ceyx",
                                       signatures.verify)
        self.assertEqual((self.folder / "ceyx").read_bytes(), b"program")
        self.assertTrue((self.folder / "ceyx").stat().st_mode & 0o100)

    def test_rel_1_9_a_file_that_its_checksums_do_not_match_is_refused(self):
        for version, content in (("0.3.0", b"program"), ("0.4.0", self.archive("ceyx"))):
            self.release(version, content)
            path = self.folder / previous_release.files(version)[0]
            path.write_bytes(content + b"x")
            with self.subTest(version=version), self.assertRaisesRegex(ValueError, "does not match"):
                previous_release.program(version, self.folder, signatures.verify)

    def test_rel_1_9_an_archive_without_the_program_is_refused(self):
        self.release("0.4.0", self.archive("other"))
        with self.assertRaisesRegex(ValueError, "does not hold"):
            previous_release.program("0.4.0", self.folder, signatures.verify)

    def assert_refused_before_the_checksums_are_read(self, reason):
        """The checksums no longer match the archive either: only the signature may say so."""
        with self.assertRaisesRegex(signature.CommandFailed, reason):
            previous_release.program("0.4.0", self.folder, signatures.verify)

    def test_rel_1_9_eng_7_5_checksums_with_the_bundle_of_another_file_stop_the_release(self):
        self.release("0.4.0", self.archive("ceyx"))
        archive, sums, bundle = (self.folder / name for name in previous_release.files("0.4.0"))
        signatures.write_bundle(archive, signatures.signer(CEYX, "0.4.0"), bundle)
        sums.write_text("changed\n", encoding="utf-8")
        self.assert_refused_before_the_checksums_are_read("another file")

    def test_rel_1_9_eng_7_5_checksums_without_a_bundle_stop_the_release(self):
        self.release("0.4.0", self.archive("ceyx"))
        _, sums, bundle = (self.folder / name for name in previous_release.files("0.4.0"))
        bundle.unlink()
        sums.write_text("changed\n", encoding="utf-8")
        self.assert_refused_before_the_checksums_are_read("no bundle")

    def test_rel_1_9_eng_7_5_checksums_signed_for_another_tag_stop_the_release(self):
        self.release("0.4.0", self.archive("ceyx"))
        sums = self.folder / previous_release.files("0.4.0")[1]
        signatures.write_bundle(sums, signatures.signer(CEYX, "0.3.9"))
        self.assert_refused_before_the_checksums_are_read("another workflow")


if __name__ == "__main__":
    unittest.main()
