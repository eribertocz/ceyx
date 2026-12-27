"""Tests of `delivery_check.py` (REL-1.8): the checker is verified before it runs, and what its
answer means. The archive of the checker is invented: no `gh`, no network."""
import hashlib
import io
import pathlib
import tarfile
import tempfile
import unittest

from scripts.release import delivery_check, platforms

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
        self.commands = []

    def run_command(self, command):
        """Stand for `gh`: the download writes the invented archive."""
        self.commands.append(command)
        if command[1] == "release":
            (self.work / "ornis-9.8.7-linux-x86-64.tar.gz").write_bytes(self.content)

    def verified(self, sha256, run_command=None):
        """Verify and unpack the invented checker."""
        return delivery_check.verified_checker(self.work, "9.8.7", sha256,
                                               run_command or self.run_command)

    def test_rel_1_8_the_checker_is_unpacked_after_its_digest_and_its_signature(self):
        program = self.verified(hashlib.sha256(self.content).hexdigest())
        self.assertEqual(program.read_bytes(), b"checker")
        verify = self.commands[1]
        self.assertEqual(verify[:3], ["gh", "attestation", "verify"])
        self.assertEqual(verify[verify.index("--cert-identity") + 1],
                         "https://github.com/eribertocz/ornis/.github/workflows/release.yml"
                         "@refs/tags/v9.8.7")
        self.assertIn("--bundle", verify)
        self.assertIn("--deny-self-hosted-runners", verify)

    def test_rel_1_8_a_checker_with_another_digest_is_never_unpacked(self):
        with self.assertRaises(delivery_check.CheckStopped):
            self.verified("0" * 64)
        self.assertEqual(len(self.commands), 1)
        self.assertFalse((self.work / "program").exists())

    def test_rel_1_8_a_checker_whose_signature_fails_is_never_unpacked(self):
        def refused(command):
            self.run_command(command)
            if command[1] == "attestation":
                raise delivery_check.CheckStopped("refused")

        with self.assertRaises(delivery_check.CheckStopped):
            self.verified(hashlib.sha256(self.content).hexdigest(), refused)
        self.assertFalse((self.work / "program").exists())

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
