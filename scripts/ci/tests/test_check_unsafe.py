"""Tests of the check `unsafe` (ENG-3.1; standards.md test cases; issue test case 13)."""
import unittest

from scripts.ci.tests.support import CRATE_MANIFEST, TemporaryRepository

import check_unsafe


class UnsafeCheckTest(unittest.TestCase):
    def setUp(self):
        self.repository = TemporaryRepository(self)

    def problems(self):
        return check_unsafe.find_problems(self.repository.root)

    def test_eng_3_1_clean_repository_passes(self):
        self.repository.write("crates/example/src/lib.rs", "//! Example.\npub fn safe() {}\n")
        self.assertEqual(self.problems(), [])

    def test_eng_3_1_allow_unsafe_code_attribute_fails(self):
        self.repository.write("crates/example/src/lib.rs", "#![allow(unsafe_code)]\nfn f() {}\n")
        problems = self.problems()
        self.assertEqual(len(problems), 1)
        self.assertTrue(problems[0].startswith("ENG-3.1: crates/example/src/lib.rs:1:"))

    def test_eng_3_1_deny_and_cfg_attr_allow_fail(self):
        self.repository.write(
            "crates/example/src/lib.rs",
            "#![deny(unsafe_code)]\n#[cfg_attr(test, allow(dead_code, unsafe_code))]\nfn f() {}\n",
        )
        self.assertEqual(len(self.problems()), 2)

    def test_eng_3_1_forbid_unsafe_code_attribute_passes(self):
        self.repository.write("crates/example/src/lib.rs", "#![forbid(unsafe_code)]\nfn f() {}\n")
        self.assertEqual(self.problems(), [])

    def test_eng_3_1_unsafe_block_in_code_fails(self):
        self.repository.write("crates/example/src/lib.rs", "fn f() {\n    unsafe { }\n}\n")
        problems = self.problems()
        self.assertEqual(len(problems), 1)
        self.assertTrue(problems[0].startswith("ENG-3.1: crates/example/src/lib.rs:2:"))

    def test_eng_3_1_unsafe_in_test_folder_fails(self):
        self.repository.write("crates/example/tests/inside.rs", "unsafe fn f() {}\n")
        self.assertEqual(len(self.problems()), 1)

    def test_eng_3_1_word_unsafe_in_strings_and_comments_passes(self):
        source = (
            "// unsafe in a line comment\n"
            "/* unsafe in a /* nested */ block unsafe */\n"
            "/// unsafe in documentation\n"
            'const A: &str = "unsafe \\" unsafe";\n'
            'const B: &str = r#"unsafe "quoted" unsafe"#;\n'
            "const C: &[u8] = b\"unsafe\";\n"
            "const D: char = '\\'';\n"
            "fn e<'unsafe_life>(x: &'unsafe_life str) -> &'unsafe_life str { x }\n"
            "const F: &str = \"unsafe\"; // unsafe\n"
        )
        self.repository.write("crates/example/src/lib.rs", source)
        self.assertEqual(self.problems(), [])

    def test_eng_3_1_workspace_without_forbid_fails(self):
        self.repository.write("Cargo.toml", '[workspace]\n\n[workspace.lints.rust]\nunsafe_code = "deny"\n')
        self.assertEqual(
            self.problems(),
            ['ENG-3.1: Cargo.toml does not set unsafe_code = "forbid" under [workspace.lints.rust]'],
        )

    def test_eng_3_1_crate_without_workspace_lints_fails(self):
        self.repository.write("crates/other/Cargo.toml", '[package]\nname = "other"\n')
        self.assertEqual(
            self.problems(),
            ["ENG-3.1: crates/other/Cargo.toml lacks [lints] with workspace = true"],
        )

    def test_eng_3_1_crate_with_workspace_lints_passes(self):
        self.repository.write("crates/other/Cargo.toml", CRATE_MANIFEST)
        self.assertEqual(self.problems(), [])


if __name__ == "__main__":
    unittest.main()
