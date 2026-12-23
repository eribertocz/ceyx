"""Tests of the examples part of the check `lint` (ENG-5.8): every public function of the
modules ENG-5.8 names has an example in its documentation, and `test` runs the examples.

That a failing example fails `test` is proven by running `cargo test --doc`, as `test` runs it,
on an invented crate, so this test needs the Rust toolchain, which the job `ci-scripts` installs.
"""
import os
import shutil
import subprocess
import tempfile
import unittest

from scripts.ci.tests.support import SCRIPTS, TemporaryRepository

import check_examples

ROOT = SCRIPTS.parent.parent
WITH_EXAMPLE = '''/// Doubles `value`.
///
/// ```
/// assert_eq!(ceyx_contracts::double(2), 4);
/// ```
#[must_use]
pub const fn double(value: u32) -> u32 {
    value * 2
}
'''
WITHOUT_EXAMPLE = '''/// Halves `value`.
#[must_use]
pub fn half(value: u32) -> u32 {
    value / 2
}
'''
FAILING_EXAMPLE = '''//! An invented crate.

/// Doubles `value`.
///
/// ```
/// assert_eq!(example_crate::double(2), 5);
/// ```
#[must_use]
pub const fn double(value: u32) -> u32 {
    value * 2
}
'''


class ExamplesCheckTest(unittest.TestCase):
    def setUp(self):
        self.repository = TemporaryRepository(self)

    def problems(self):
        return check_examples.find_problems(self.repository.root)

    def test_eng_5_8_a_public_function_of_contracts_without_an_example_fails_lint(self):
        self.repository.write("crates/contracts/src/lib.rs", WITH_EXAMPLE + WITHOUT_EXAMPLE)
        self.repository.write("crates/contracts/src/document/read.rs",
                              "impl Reader {\n    /// Reads.\n    pub async fn read(&self) {}\n}\n")
        self.assertEqual(self.problems(), [
            "ENG-5.8: crates/contracts/src/document/read.rs:3: read has no example in its "
            "documentation",
            "ENG-5.8: crates/contracts/src/lib.rs:12: half has no example in its documentation",
        ])

    def test_eng_5_8_a_public_function_with_an_example_passes(self):
        self.repository.write("crates/contracts/src/lib.rs", WITH_EXAMPLE)
        self.assertEqual(self.problems(), [])

    def test_eng_5_8_an_example_after_the_function_or_in_a_comment_does_not_count(self):
        self.repository.write("crates/contracts/src/lib.rs",
                              "// ```\n// half(2);\n// ```\n" + WITHOUT_EXAMPLE
                              + "/// ```\n/// half(2);\n/// ```\nconst X: u8 = 1;\n")
        self.assertEqual(self.problems(), [
            "ENG-5.8: crates/contracts/src/lib.rs:6: half has no example in its documentation",
        ])

    def test_eng_5_8_functions_that_are_not_public_tests_and_other_crates_are_not_read(self):
        private = ("/// Private.\nfn a() {}\n/// Crate.\npub(crate) fn b() {}\n"
                   "/// Parent.\npub(super) fn c() {}\n")
        self.repository.write("crates/contracts/src/lib.rs", private)
        self.repository.write("crates/contracts/src/tests.rs", WITHOUT_EXAMPLE)
        self.repository.write("crates/contracts/src/document/tests/mod.rs", WITHOUT_EXAMPLE)
        self.repository.write("crates/contracts/tests/reading.rs", WITHOUT_EXAMPLE)
        self.repository.write("crates/storage/src/lib.rs", WITHOUT_EXAMPLE)
        self.assertEqual(self.problems(), [])

    def test_eng_5_8_a_public_function_without_an_example_fails_in_every_module_of_the_rule(self):
        modules = ("contracts", "text", "crypto", "configuration", "roles", "limits", "images",
                   "archive")
        for module in modules:
            self.repository.write(f"crates/{module}/src/lib.rs", WITHOUT_EXAMPLE)
        self.assertEqual(self.problems(), [
            f"ENG-5.8: crates/{module}/src/lib.rs:3: half has no example in its documentation"
            for module in modules])

    def test_eng_5_8_an_example_that_does_not_run_does_not_count(self):
        for mark in ("ignore", "no_run", "compile_fail", "text", "rust,ignore-windows"):
            with self.subTest(mark=mark):
                self.repository.write("crates/text/src/lib.rs",
                                      WITH_EXAMPLE.replace("/// ```\n", f"/// ```{mark}\n", 1))
                self.assertEqual(self.problems(), [
                    "ENG-5.8: crates/text/src/lib.rs:7: double has no example in its "
                    "documentation"])

    def test_eng_5_8_every_public_function_of_the_modules_has_an_example(self):
        self.assertEqual(check_examples.find_problems(ROOT), [])

    def test_eng_5_8_a_failing_example_fails_test(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        crate = os.path.join(folder.name, "crate")
        os.makedirs(os.path.join(crate, "src"))
        with open(os.path.join(crate, "Cargo.toml"), "w", encoding="utf-8") as manifest:
            manifest.write('[package]\nname = "example_crate"\nedition = "2024"\n\n[workspace]\n')
        with open(os.path.join(crate, "src", "lib.rs"), "w", encoding="utf-8") as library:
            library.write(FAILING_EXAMPLE)
        shutil.copyfile(ROOT / "rust-toolchain.toml", os.path.join(crate, "rust-toolchain.toml"))
        environment = dict(os.environ, CARGO_TARGET_DIR=os.path.join(folder.name, "target"))
        result = subprocess.run(["cargo", "test", "--doc", "--quiet"], cwd=crate,
                                env=environment, capture_output=True, text=True, check=False)
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("src/lib.rs - double (line 5)", result.stdout)


if __name__ == "__main__":
    unittest.main()
