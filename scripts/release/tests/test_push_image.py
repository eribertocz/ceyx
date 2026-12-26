"""Tests of `push_image.py` (REL-1.6): one push of one tag, of the image of the sheet. The
registry is invented: no `skopeo`, no network."""
import pathlib
import tempfile
import unittest

from scripts.release import push_image
from scripts.release.tests import releases

MANIFEST = releases.MANIFEST
DIGEST = releases.IMAGE_DIGEST
REFERENCE = "docker://ghcr.io/eribertocz/ceyx:0.4.0"
ABSENT = push_image.Answer(1, b"", "reading manifest 0.4.0 in ghcr.io/eribertocz/ceyx: manifest unknown")


class PushTest(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.archive = pathlib.Path(folder.name) / "image.oci.tar"
        self.archive.write_bytes(releases.image())
        self.held = ABSENT
        self.stored = MANIFEST
        self.copies = []

    def registry(self, command):
        """Stand for `skopeo`: a copy makes the registry hold `self.stored`."""
        if command[1] == "copy":
            self.copies.append(command)
            self.held = push_image.Answer(0, self.stored, "")
            return push_image.Answer(0, b"", "")
        self.assertEqual(command[-1], REFERENCE)
        return self.held

    def push(self, digest=DIGEST):
        """Push the invented image."""
        push_image.push("0.4.0", self.archive, digest, self.registry)

    def test_rel_1_6_the_image_is_pushed_under_the_version_and_no_other_tag(self):
        self.push()
        self.assertEqual(self.copies, [["skopeo", "copy", "--preserve-digests",
                                        f"oci-archive:{self.archive}", REFERENCE]])

    def test_rel_1_6_a_tag_is_never_pushed_twice(self):
        self.push()
        self.push()
        self.assertEqual(len(self.copies), 1)
        self.held = push_image.Answer(0, b"another image", "")
        with self.assertRaisesRegex(push_image.PushStopped, "exists"):
            self.push()
        self.assertEqual(len(self.copies), 1)

    def test_rel_1_6_a_registry_with_another_manifest_after_the_push_stops_the_release(self):
        self.stored = b"another image"
        with self.assertRaisesRegex(push_image.PushStopped, "in the registry"):
            self.push()

    def test_rel_1_6_an_image_that_is_not_the_one_of_the_sheet_is_not_pushed(self):
        with self.assertRaises(push_image.PushStopped):
            self.push(f"sha256:{'0' * 64}")
        self.assertEqual(self.copies, [])

    def test_rel_1_6_a_push_the_registry_refuses_stops_the_release(self):
        denied = push_image.Answer(1, b"", "requesting bearer token: denied")
        with self.assertRaisesRegex(push_image.PushStopped, "the push of .* failed\n.*denied"):
            push_image.push("0.4.0", self.archive, DIGEST, lambda command: denied)

    def test_rel_1_6_a_digest_that_cannot_be_read_back_stops_the_release(self):
        for errors in ("requesting bearer token: denied", "manifest unknown",
                       "invalid status code from registry 500"):
            with self.subTest(errors=errors):
                self.copies, self.held = [], ABSENT
                unread = push_image.Answer(1, b"", errors)

                def registry(command):
                    answer = self.registry(command)
                    return unread if self.copies and command[1] == "inspect" else answer

                with self.assertRaises(push_image.PushStopped):
                    push_image.push("0.4.0", self.archive, DIGEST, registry)
                self.assertEqual(len(self.copies), 1)

    def test_rel_1_6_a_package_that_does_not_exist_yet_is_made_by_the_push(self):
        for errors in ("manifest unknown", "name unknown", "requesting bearer token: denied",
                       "invalid status code from registry 403 (Forbidden)"):
            with self.subTest(errors=errors):
                self.copies, self.held = [], push_image.Answer(1, b"", errors)
                self.push()
                self.assertEqual(len(self.copies), 1)

    def test_rel_1_6_a_registry_that_does_not_say_whether_the_tag_exists_stops_the_push(self):
        self.held = push_image.Answer(1, b"", "invalid status code from registry 500")
        with self.assertRaisesRegex(push_image.PushStopped, "could not be read"):
            self.push()
        self.assertEqual(self.copies, [])


if __name__ == "__main__":
    unittest.main()
