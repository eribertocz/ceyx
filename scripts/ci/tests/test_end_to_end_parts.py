"""Tests of `end_to_end_parts.py`, which gives the weights of the eight parts of `full-matrix
end-to-end` (CIN-3.18; testing-and-ci.md test case 34). The logs are invented."""
import contextlib
import io
import os
import tempfile
import unittest

import scripts.ci.tests.support  # Puts scripts/ci on the import path.

import end_to_end_parts

LINE = "2026-12-20T10:00:00.0000000Z   {} {:>4} [{}] \u203a tests/a.ts:25:5 \u203a nav_6_6_a (x) ({})\n"


def log(times, project="interaction-firefox-light-en"):
    """Return the log of a part whose cases took `times`, after the project of the icons."""
    lines = [LINE.format("\u2713", 1, "icons", "9.0s"), "Running 762 tests using 2 workers\n"]
    return "".join(lines + [LINE.format("\u2713", 2 + index, project, time)
                            for index, time in enumerate(times)])


class EndToEndPartsTest(unittest.TestCase):
    def test_cin_3_18_the_time_of_each_case_is_read_and_the_icons_are_of_no_part(self):
        self.assertEqual(end_to_end_parts.seconds_of(log(["500ms", "2.5s", "1.5m"])),
                         [0.5, 2.5, 90.0])

    def test_cin_3_18_the_parts_take_the_same_time_and_every_case_is_in_one(self):
        seconds = [1.0] * 800 + [4.0] * 200
        weights = end_to_end_parts.weights_of(seconds)
        self.assertEqual(weights, [200, 200, 200, 200, 50, 50, 50, 50])
        self.assertEqual(sum(weights), len(seconds))

    def run_script(self, logs):
        """Run the script on the texts `logs`; return its status and what it prints."""
        with tempfile.TemporaryDirectory() as folder:
            paths = []
            for index, text in enumerate(logs):
                paths.append(os.path.join(folder, f"{index}.txt"))
                with open(paths[-1], "w", encoding="utf-8") as file:
                    file.write(text)
            printed = io.StringIO()
            with contextlib.redirect_stdout(printed):
                status = end_to_end_parts.main(paths)
            return status, printed.getvalue()

    def test_cin_3_18_the_weights_are_those_of_the_mean_of_the_runs(self):
        first = [log(["1.0s"] * 4) for _ in range(8)]
        second = [log(["3.0s"] * 4) for _ in range(8)]
        self.assertEqual(self.run_script(first + second), (0, "4:4:4:4:4:4:4:4\n"))

    def test_cin_3_18_logs_of_other_cases_or_of_fewer_parts_give_no_weights(self):
        first = [log(["1.0s"] * 4) for _ in range(8)]
        self.assertEqual(self.run_script(first + [log(["1.0s"] * 5)] * 8)[0], 1)
        self.assertEqual(self.run_script([""] * 8)[0], 1)
        self.assertEqual(self.run_script(first[:7])[0], 2)
        self.assertEqual(self.run_script([])[0], 2)


if __name__ == "__main__":
    unittest.main()
