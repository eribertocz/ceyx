"""Tests of the check `size` (ENG-3.5; standards.md test case 4; issue test cases 11, 12, 14)."""
import unittest

from scripts.ci.tests.support import TemporaryRepository, code_lines

import check_size

FILE_EXCEPTION = """[[exception]]
path = "crates/example/src/lib.rs"
item = "file"
lines = {lines}
reason = "Invented for the test."
"""

FUNCTION_EXCEPTION = """[[exception]]
path = "crates/example/src/lib.rs"
item = "{name}"
lines = 70
reason = "Invented for the test."
"""

LONG_FUNCTION = """#[expect(clippy::too_many_lines, reason = "invented")]
fn {name}() {{}}
"""


class SizeCheckTest(unittest.TestCase):
    def setUp(self):
        self.repository = TemporaryRepository(self)

    def problems(self):
        return check_size.find_problems(self.repository.root)

    def test_eng_3_5_file_of_400_code_lines_passes(self):
        self.repository.write("crates/example/src/lib.rs", code_lines(400))
        self.assertEqual(self.problems(), [])

    def test_eng_3_5_file_of_401_code_lines_without_exception_fails(self):
        self.repository.write("crates/example/src/lib.rs", code_lines(401))
        self.assertEqual(
            self.problems(),
            ["ENG-3.5: crates/example/src/lib.rs has 401 lines of code, more than 400"],
        )

    def test_eng_3_5_file_of_450_code_lines_with_exception_of_500_passes(self):
        self.repository.write("crates/example/src/lib.rs", code_lines(450))
        self.repository.write("size-exceptions.toml", FILE_EXCEPTION.format(lines=500))
        self.assertEqual(self.problems(), [])

    def test_eng_3_5_file_of_601_lines_with_exception_of_650_fails(self):
        self.repository.write("crates/example/src/lib.rs", code_lines(601))
        self.repository.write("size-exceptions.toml", FILE_EXCEPTION.format(lines=650))
        self.assertEqual(
            self.problems(),
            ["ENG-3.5: crates/example/src/lib.rs has 601 lines, more than 600"],
        )

    def test_eng_3_5_file_of_380_code_lines_and_300_test_lines_fails(self):
        source = code_lines(380) + "#[cfg(test)]\n" + code_lines(300, start=380)
        self.repository.write("crates/example/src/lib.rs", source)
        self.assertEqual(
            self.problems(),
            ["ENG-3.5: crates/example/src/lib.rs has 681 lines, more than 600"],
        )

    def test_eng_3_5_test_code_is_not_counted_against_400(self):
        source = code_lines(380) + "#[cfg(test)]\n" + code_lines(100, start=380)
        self.repository.write("crates/example/src/lib.rs", source)
        self.repository.write("crates/example/tests/long.rs", code_lines(500))
        self.repository.write("crates/example/benches/long.rs", code_lines(500))
        self.assertEqual(self.problems(), [])

    def test_eng_3_5_test_folder_file_over_600_fails(self):
        self.repository.write("crates/example/tests/long.rs", code_lines(601))
        self.assertEqual(
            self.problems(),
            ["ENG-3.5: crates/example/tests/long.rs has 601 lines, more than 600"],
        )

    def test_eng_3_5_browser_files_are_measured(self):
        self.repository.write("browser/src/logic.ts", "export const a = 1;\n" * 401)
        self.repository.write("browser/src/view.svelte", "<p></p>\n" * 401)
        self.repository.write("browser/src/logic.test.ts", "export const a = 1;\n" * 500)
        self.repository.write("browser/other/ignored.ts", "export const a = 1;\n" * 700)
        self.assertEqual(
            self.problems(),
            [
                "ENG-3.5: browser/src/logic.ts has 401 lines of code, more than 400",
                "ENG-3.5: browser/src/view.svelte has 401 lines of code, more than 400",
            ],
        )

    def test_eng_3_5_too_many_lines_on_unlisted_function_fails(self):
        self.repository.write("crates/example/src/lib.rs", LONG_FUNCTION.format(name="build"))
        self.assertEqual(
            self.problems(),
            [
                "ENG-3.5: crates/example/src/lib.rs:1: clippy::too_many_lines allowed on `build`,"
                " which size-exceptions.toml does not list"
            ],
        )

    def test_eng_3_5_too_many_lines_on_listed_function_passes(self):
        self.repository.write("crates/example/src/lib.rs", LONG_FUNCTION.format(name="build"))
        self.repository.write("size-exceptions.toml", FUNCTION_EXCEPTION.format(name="build"))
        self.assertEqual(self.problems(), [])

    def test_eng_3_5_too_many_lines_allowed_for_a_whole_module_fails(self):
        self.repository.write("crates/example/src/lib.rs", "#![allow(clippy::too_many_lines)]\n")
        self.assertEqual(
            self.problems(),
            [
                "ENG-3.5: crates/example/src/lib.rs:1: clippy::too_many_lines allowed on no"
                " function listed in size-exceptions.toml"
            ],
        )

    def test_eng_3_5_too_many_lines_in_a_comment_passes(self):
        self.repository.write("crates/example/src/lib.rs", "// #[allow(clippy::too_many_lines)]\n")
        self.assertEqual(self.problems(), [])

    def test_eng_3_5_malformed_exception_fails(self):
        self.repository.write(
            "size-exceptions.toml",
            '[[exception]]\npath = "crates/example/Cargo.toml"\nitem = "file"\nlines = "many"\n'
            'reason = "Invented."\n',
        )
        problems = self.problems()
        self.assertEqual(len(problems), 1)
        self.assertTrue(problems[0].startswith("ENG-3.5: size-exceptions.toml: exception 1"))

    def test_eng_3_5_exception_for_missing_path_fails(self):
        self.repository.write(
            "size-exceptions.toml",
            FILE_EXCEPTION.format(lines=450).replace("lib.rs", "gone.rs"),
        )
        self.assertEqual(
            self.problems(),
            [
                "ENG-3.5: size-exceptions.toml: exception 1 names"
                " crates/example/src/gone.rs, which does not exist"
            ],
        )


if __name__ == "__main__":
    unittest.main()
