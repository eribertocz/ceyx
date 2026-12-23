"""Tests of `restore_previous.py` (CIN-4.7, STO-11.11): the archive of the previous release made
by its executable, restored and checked by the new one.

The executables are replaced by a function the test writes: no process, no network.
"""
import pathlib
import tempfile
import unittest

from scripts.release import restore_previous


class Recorder:
    """Records each command and answers with the exit code of `codes`, 0 by default."""

    def __init__(self, codes=None):
        self.codes = codes or {}
        self.commands = []

    def __call__(self, command):
        self.commands.append(command)
        name = " ".join(command[1:3])
        return self.codes.get(name, 0), f"output of {name}\n"


class RestorePreviousTest(unittest.TestCase):
    def setUp(self):
        self.folder = tempfile.TemporaryDirectory()
        self.addCleanup(self.folder.cleanup)
        self.work = pathlib.Path(self.folder.name)

    def plan(self):
        return restore_previous.plan("old/ceyx", "0.1.0", "new/ceyx", self.work)

    def test_cin_4_7_backup_by_the_previous_then_restore_and_storage_check_by_the_new(self):
        steps = self.plan()
        recorder = Recorder()
        self.assertIsNone(restore_previous.execute(steps, recorder))
        previous = str(self.work / "previous.toml")
        current = str(self.work / "current.toml")
        archive = str(self.work / "previous.zip")
        self.assertEqual(
            recorder.commands,
            [
                ["old/ceyx", "backup", "--config", previous, "--archive", archive],
                ["new/ceyx", "restore", "--config", current, "--archive", archive, "--confirm"],
                ["new/ceyx", "storage", "check", "--config", current],
            ],
        )

    def test_cin_4_7_both_stores_are_empty_folders(self):
        self.plan()
        for name in ("previous-store", "current-store"):
            folder = self.work / name
            self.assertTrue(folder.is_dir())
            self.assertEqual(list(folder.iterdir()), [])

    def test_sto_11_11_the_previous_store_is_configured_as_its_version_reads_it(self):
        self.plan()
        previous = (self.work / "previous.toml").read_text(encoding="utf-8")
        folder = self.work / "previous-store"
        self.assertEqual(previous, f"[storage]\nfolder = '{folder}'\n")
        current = (self.work / "current.toml").read_text(encoding="utf-8")
        self.assertTrue(current.startswith(f"[storage]\nfolder = '{self.work / 'current-store'}'\n"))
        for table in ("[server]", "[[identity.issuers]]", "[keys]", "[accipiter]"):
            self.assertIn(table, current)
        self.assertIn('tls_certificate = { env = "TLS_CERTIFICATE" }', current)
        self.assertIn('signing = { env = "SIGNING_KEY" }', current)

    def test_rel_3_9_sto_11_11_an_archive_of_0_3_0_is_restored_by_0_4_0(self):
        """0.4.0 refuses the keys that left, and 0.3.0 those that replace them, so each reads its
        own configuration."""
        steps = restore_previous.plan("old/ceyx", "0.3.0", "new/ceyx", self.work)
        self.assertEqual([step.name for step in steps], ["ceyx backup", "ceyx restore", "ceyx storage check"])
        previous = (self.work / "previous.toml").read_text(encoding="utf-8")
        current = (self.work / "current.toml").read_text(encoding="utf-8")
        for left in ('listen = "127.0.0.1:8443"', "[identity]\n", "resource = "):
            self.assertIn(left, previous)
            self.assertNotIn(left, current)
        for entered in ("listen_port = 8443", "[[identity.issuers]]\n", "[accipiter]\naddress = "):
            self.assertIn(entered, current)
            self.assertNotIn(entered, previous)

    def test_sto_11_11_an_archive_of_0_2_0_is_restored_by_this_version(self):
        """0.2.0 refuses the key that 0.3.0 requires, so each reads its own configuration."""
        steps = restore_previous.plan("old/ceyx", "0.2.0", "new/ceyx", self.work)
        self.assertEqual([step.name for step in steps], ["ceyx backup", "ceyx restore", "ceyx storage check"])
        previous = (self.work / "previous.toml").read_text(encoding="utf-8")
        current = (self.work / "current.toml").read_text(encoding="utf-8")
        self.assertIn('sessions = [{ env = "SESSION_KEY" }]', previous)
        self.assertNotIn("signing", previous)
        self.assertIn('signing = { env = "SIGNING_KEY" }', current)

    def test_sto_11_11_a_restore_that_fails_fails_and_stops(self):
        recorder = Recorder({"restore --config": 1})
        failure = restore_previous.execute(self.plan(), recorder)
        self.assertIn("ceyx restore", failure)
        self.assertIn("output of restore --config", failure)
        self.assertEqual(len(recorder.commands), 2)

    def test_sto_11_11_a_storage_check_that_fails_fails(self):
        recorder = Recorder({"storage check": 1})
        failure = restore_previous.execute(self.plan(), recorder)
        self.assertIn("ceyx storage check", failure)

    def test_cin_4_7_a_backup_that_fails_runs_nothing_more(self):
        recorder = Recorder({"backup --config": 2})
        failure = restore_previous.execute(self.plan(), recorder)
        self.assertIn("ceyx backup", failure)
        self.assertEqual(len(recorder.commands), 1)

    def test_cin_4_7_a_previous_version_this_script_does_not_know_is_refused(self):
        with self.assertRaises(ValueError):
            restore_previous.plan("old/ceyx", "0.0.9", "new/ceyx", self.work)


if __name__ == "__main__":
    unittest.main()
