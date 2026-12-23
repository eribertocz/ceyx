"""Tests of the check that every screen has its walk (UXQ-1.1, UXQ-1.7)."""
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import check_walks

ROOT = Path(__file__).resolve().parents[3]
ADDRESSES = """export const ADMINISTRATION_AREAS = ["people", "health"] as const;

export type Address =
  | { readonly screen: "home" }
  | { readonly screen: "administration"; readonly area?: AdministrationArea };

export type Other = { readonly screen: "none" };
"""


class WalksCheckTest(unittest.TestCase):
    """The check on an invented application of four screens."""

    def problems(self, *walked, acts="{}"):
        """The problems of the application whose walks are `walked`."""
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            (root / check_walks.ADDRESSES).parent.mkdir(parents=True)
            (root / check_walks.ADDRESSES).write_text(ADDRESSES, encoding="utf-8")
            (root / check_walks.WALKS).mkdir(parents=True)
            calls = "".join(f'walk("{screen}", async () => {{}});\n' for screen in walked)
            (root / check_walks.WALKS / "all.walk.end-to-end.ts").write_text(calls, encoding="utf-8")
            (root / check_walks.WALKS / "acts.json").write_text(acts, encoding="utf-8")
            return check_walks.problems(root)

    EVERY = ("home", "administration-people", "administration-health", "sign-in")

    def test_uxq_1_1_every_screen_with_its_walk_passes(self):
        self.assertEqual(self.problems(*self.EVERY, acts='{"home": []}'), [])

    def test_uxq_1_1_test_case_9_a_screen_without_a_walk_fails_and_is_named(self):
        for screen in self.EVERY:
            with self.subTest(screen=screen):
                others = [each for each in self.EVERY if each != screen]
                self.assertEqual(self.problems(*others), [
                    f"{check_walks.ADDRESSES}: the screen {screen} has no walk (UXQ-1.1)"])

    def test_uxq_1_1_a_walk_of_no_screen_or_twice_fails(self):
        found = self.problems(*self.EVERY, "home", "gone")
        self.assertEqual(len(found), 2)
        self.assertIn("gone is no screen", found[0])
        self.assertIn("home has 2 walks", found[1])

    def test_uxq_1_7_the_acts_of_a_screen_without_a_walk_fail(self):
        self.assertIn("gone has no walk", self.problems(*self.EVERY, acts='{"gone": []}')[0])

    def test_uxq_1_1_an_application_that_cannot_be_read_fails(self):
        self.assertEqual(check_walks.screens("export type Address = string;\n"), [])

    def test_uxq_1_1_every_screen_of_the_application_has_its_walk(self):
        self.assertEqual(check_walks.problems(ROOT), [])


if __name__ == "__main__":
    unittest.main()
