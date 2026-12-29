"""Tests of `delivery_check.py` (REL-1.8): the checker is verified before it runs, and what its
answer means. The archive of the checker is invented: no `gh`, no network."""
import hashlib
import io
import pathlib
import tarfile
import tempfile
import unittest

from scripts.release import delivery_check, platforms
from scripts.release.tests import signatures

VERSION = "0.4.0"
UNSIGNED = [{"code": "ORN_DLV_SIGNATURE_MISSING", "file": f"{name}.sigstore.json"}
            for name in platforms.signed_files(VERSION)]


class VerdictTest(unittest.TestCase):
    def test_rel_1_8_a_tag_passes_only_with_exit_code_0_and_no_finding(self):
        self.assertEqual(delivery_check.verdict(0, [], VERSION, False), [])
        for code, findings in ((1, UNSIGNED), (1, []), (2, []), (0, UNSIGNED[:1])):
            with self.subTest(code=code, findings=len(findings)):
                self.assertNotEqual(delivery_check.verdict(code, findings, VERSION, False), [])

    def test_rel_1_1_rel_1_8_a_pull_request_lacks_one_signature_for_each_file_of_c6(self):
        self.assertEqual(delivery_check.verdict(1, UNSIGNED, VERSION, True), [])
        other = {"code": "ORN_DLV_CHECKSUM_MISMATCH", "file": "ceyx-0.4.0-linux-x86-64.tar.gz"}
        for code, findings in ((1, [*UNSIGNED, other]), (1, UNSIGNED[1:]), (1, UNSIGNED + UNSIGNED[:1]),
                               (0, []), (0, UNSIGNED), (2, UNSIGNED)):
            with self.subTest(code=code, findings=len(findings)):
                self.assertNotEqual(delivery_check.verdict(code, findings, VERSION, True), [])


ARCHIVE = "ornis-9.8.7-linux-x86-64.tar.gz"
LIST = "ornis-9.8.7-sha256sums.txt"
ORNIS = signatures.signer("eribertocz/ornis", "9.8.7")


class CheckerTest(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.work = pathlib.Path(folder.name)
        raw = io.BytesIO()
        with tarfile.open(fileobj=raw, mode="w:gz") as archive:
            entry = tarfile.TarInfo("ornis-delivery")
            entry.size = 7
            archive.addfile(entry, io.BytesIO(b"checker"))
        self.content = raw.getvalue()
        self.sha256 = hashlib.sha256(self.content).hexdigest()
        self.listed = f"{self.sha256}  {ARCHIVE}\n"
        self.signers = {ARCHIVE: ORNIS, LIST: ORNIS}
        self.commands = []

    def run_command(self, command):
        """Stand for `gh`: the download writes the invented release of `ornis`."""
        self.commands.append(command)
        if command[1] == "attestation":
            signatures.verify(command)
            return
        (self.work / ARCHIVE).write_bytes(self.content)
        (self.work / LIST).write_text(self.listed, encoding="utf-8")
        for name, signer in self.signers.items():
            signatures.write_bundle(self.work / name, signer)

    def verified(self):
        """Verify and unpack the invented checker."""
        return delivery_check.verified_checker(self.work, "9.8.7", self.sha256, self.run_command)

    def assert_never_unpacked(self, reason):
        with self.assertRaisesRegex(ValueError, reason):
            self.verified()
        self.assertFalse((self.work / "program").exists())

    def test_rel_1_8_the_checker_is_unpacked_after_its_digest_and_its_signature(self):
        self.assertEqual(self.verified().read_bytes(), b"checker")
        download, *verified = self.commands
        patterns = [download[index + 1] for index, word in enumerate(download) if word == "--pattern"]
        self.assertEqual(patterns, [ARCHIVE, f"{ARCHIVE}.sigstore.json", LIST,
                                    f"{LIST}.sigstore.json"])
        self.assertEqual([pathlib.Path(command[3]).name for command in verified], [LIST, ARCHIVE])
        for verify in verified:
            self.assertEqual(verify[:3], ["gh", "attestation", "verify"])
            self.assertEqual(verify[verify.index("--cert-identity") + 1],
                             "https://github.com/eribertocz/ornis/.github/workflows/release.yml"
                             "@refs/tags/v9.8.7")
            self.assertIn("--deny-self-hosted-runners", verify)

    def test_rel_1_8_a_checker_with_another_digest_is_never_unpacked(self):
        self.content += b"x"
        self.assert_never_unpacked("does not have the SHA-256")

    def test_eng_7_5_the_signature_of_another_workflow_stops_before_it_is_unpacked(self):
        """standards.md test case 25a: the archive has the SHA-256 the repository pins."""
        for name in (ARCHIVE, LIST):
            with self.subTest(file=name):
                self.signers = {ARCHIVE: ORNIS, LIST: ORNIS, name: signatures.signer(
                    "eribertocz/ornis", "9.8.7", ".github/workflows/other.yml")}
                self.assert_never_unpacked("another workflow")

    def test_eng_7_5_a_signed_list_that_does_not_give_the_pinned_digest_stops_the_check(self):
        for listed in (f"{'0' * 64}  {ARCHIVE}\n", f"{self.sha256}  other.tar.gz\n", ""):
            with self.subTest(listed=listed):
                self.listed = listed
                self.assert_never_unpacked(f"{LIST} does not give")

    def test_rel_1_8_a_pin_without_a_version_or_a_digest_stops_the_check(self):
        self.assertEqual(delivery_check.read_pin(f'version = "1.2.3"\nsha256 = "{"a" * 64}"\n'),
                         ("1.2.3", "a" * 64))
        for text in ('version = "1.2.3"\nsha256 = ""\n', f'version = "v1"\nsha256 = "{"a" * 64}"\n'):
            with self.assertRaises(delivery_check.CheckStopped):
                delivery_check.read_pin(text)

    def test_rel_1_8_the_repository_pins_a_version_and_a_digest(self):
        version, _ = delivery_check.read_pin(delivery_check.PIN.read_text(encoding="utf-8"))
        self.assertEqual(version, "0.2.2")


if __name__ == "__main__":
    unittest.main()
