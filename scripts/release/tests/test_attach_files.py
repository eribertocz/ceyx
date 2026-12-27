"""Tests of `attach_files.py` (CIN-4.4, REL-1.8): every file attached once, and a job that runs
again attaches only what is missing. The release is invented: no `gh`, no network."""
import json
import pathlib
import tempfile
import unittest

from scripts.release import attach_files

TAG = "v0.4.0"
FILES = {"a.tar.gz": b"archive", "b.json": b"sheet", "c.txt": b"checksums"}


class AttachTest(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.folder = pathlib.Path(folder.name)
        for name, content in FILES.items():
            (self.folder / name).write_bytes(content)
        self.held = {}
        self.states = {}
        self.uploads = []

    def release(self, command):
        """Stand for `gh`: it holds `self.held`, and refuses a file that is already attached."""
        self.assertEqual(command[:2], ["gh", "release"])
        self.assertEqual(command[3], TAG)
        if command[2] == "view":
            return json.dumps({"assets": [
                {"name": name, "state": self.states.get(name, "uploaded")} for name in self.held]})
        if command[2] == "download":
            name, downloads = command[command.index("--pattern") + 1], command[-1]
            (pathlib.Path(downloads) / name).write_bytes(self.held[name])
            return ""
        self.assertEqual(command[2], "upload")
        paths = [pathlib.Path(path) for path in command[4:]]
        self.uploads.append([path.name for path in paths])
        for path in paths:
            self.assertNotIn(path.name, self.held)
            self.held[path.name] = path.read_bytes()
        return ""

    def attach(self):
        """Attach the files to the invented release."""
        return attach_files.attach(TAG, self.folder, self.release)

    def test_cin_4_4_with_none_attached_every_file_goes_in_one_command(self):
        self.held = {"of-the-maintainer.txt": b"another file"}
        self.assertEqual(self.attach(), sorted(FILES))
        self.assertEqual(self.uploads, [sorted(FILES)])
        self.assertEqual(self.held, {"of-the-maintainer.txt": b"another file", **FILES})

    def test_cin_4_4_with_some_attached_and_equal_only_the_missing_ones_go(self):
        self.held = {"b.json": FILES["b.json"]}
        self.assertEqual(self.attach(), ["a.tar.gz", "c.txt"])
        self.assertEqual(self.uploads, [["a.tar.gz", "c.txt"]])
        self.assertEqual(self.held, FILES)

    def test_cin_4_4_one_attached_with_other_bytes_stops_it_and_nothing_is_replaced(self):
        self.held = {"a.tar.gz": FILES["a.tar.gz"], "b.json": b"another sheet"}
        with self.assertRaisesRegex(attach_files.AttachStopped, "b.json is attached .* other bytes"):
            self.attach()
        self.assertEqual(self.uploads, [])
        self.assertEqual(self.held["b.json"], b"another sheet")

    def test_cin_4_4_with_all_attached_nothing_is_uploaded(self):
        self.held = dict(FILES)
        self.assertEqual(self.attach(), [])
        self.assertEqual(self.uploads, [])

    def test_cin_4_4_an_upload_that_did_not_end_stops_it(self):
        self.held, self.states = {"b.json": b""}, {"b.json": "starter"}
        with self.assertRaisesRegex(attach_files.AttachStopped, "b.json did not end"):
            self.attach()
        self.assertEqual(self.uploads, [])

    def test_cin_4_4_a_command_that_fails_stops_it(self):
        with self.assertRaisesRegex(attach_files.AttachStopped, "CIN-4.4: false x y failed"):
            attach_files.execute(["false", "x", "y"])


if __name__ == "__main__":
    unittest.main()
