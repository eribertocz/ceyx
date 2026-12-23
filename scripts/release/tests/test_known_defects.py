"""Tests of `known_defects.py` (CIN-4.2): no release while `records/defects.json` has a line. The
defects are invented, in a temporary folder."""
import contextlib
import io
import os
import pathlib
import tempfile
import unittest
from unittest import mock

from scripts.release import known_defects

DEFECT = ('{"browser.press.Folders.answered":'
          ' {"issue": 822, "value": 118.4, "fixed_work": 200.0}}\n')
NAMED = "CIN-4.2: the known defect browser.press.Folders.answered (#822) in records/defects.json"


class KnownDefectsTest(unittest.TestCase):
    def run_script(self, defects, rehearsal=False):
        """Return the status, what is printed and the summary, with `defects` as the file."""
        with tempfile.TemporaryDirectory() as folder:
            root, printed = pathlib.Path(folder), io.StringIO()
            summary = root / "summary.md"
            summary.touch()
            (root / "records").mkdir()
            if defects is not None:
                (root / "records" / "defects.json").write_text(defects, encoding="utf-8")
            with (mock.patch.dict(os.environ, {"GITHUB_STEP_SUMMARY": str(summary)}),
                  contextlib.redirect_stdout(printed)):
                status = known_defects.run(root, rehearsal)
            return status, printed.getvalue(), summary.read_text(encoding="utf-8")

    def test_cin_4_2_one_line_stops_the_release_and_is_named(self):
        self.assertEqual(self.run_script(DEFECT), (1, NAMED + "\n", ""))

    def test_cin_4_2_no_line_passes(self):
        for rehearsal in (False, True):
            with self.subTest(rehearsal=rehearsal):
                self.assertEqual(self.run_script("{}\n", rehearsal), (0, "", ""))

    def test_cin_4_2_a_rehearsal_lists_the_defects_in_its_summary_and_goes_on(self):
        note = f"{NAMED}; a tag stops here until it is repaired"
        self.assertEqual(self.run_script(DEFECT, rehearsal=True),
                         (0, f"::warning::{note}\n", f"- {note}\n"))

    def test_cin_4_2_a_file_that_cannot_be_read_stops_a_tag_and_a_rehearsal(self):
        for defects in (None, "{", '{"browser.press.Folders.answered": 1}\n'):
            for rehearsal in (False, True):
                with self.subTest(defects=defects, rehearsal=rehearsal):
                    status, printed, _ = self.run_script(defects, rehearsal)
                    self.assertEqual(status, 1)
                    self.assertIn("CIN-4.2: records/defects.json", printed)


if __name__ == "__main__":
    unittest.main()
