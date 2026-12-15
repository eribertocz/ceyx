"""Tests of the skips part of the check `lint` (TST-1.3; testing-and-ci.md test case 2)."""
import unittest

from scripts.ci.tests.support import SCRIPTS, TemporaryRepository

import check_skips

ROOT = SCRIPTS.parent.parent


class SkipsCheckTest(unittest.TestCase):
    def setUp(self):
        self.repository = TemporaryRepository(self)

    def problems(self):
        return check_skips.find_problems(self.repository.root)

    def test_tst_1_3_an_ignored_rust_test_fails_lint(self):
        self.repository.write("crates/index/src/tests.rs",
                              "#[test]\n#[ignore]\nfn slow() {}\n"
                              "#[ignore = \"later\"]\nfn b() {}\n")
        self.assertEqual(self.problems(), [
            "TST-1.3: crates/index/src/tests.rs:2: #[ignore",
            "TST-1.3: crates/index/src/tests.rs:4: #[ignore",
        ])

    def test_tst_1_3_each_skipped_browser_test_fails_lint(self):
        self.repository.write("browser/src/a.test.ts",
                              "it.skip(\"a\", () => {});\ntest.only(\"b\", () => {});\n"
                              "test.todo(\"c\");\nxit(\"d\", () => {});\nxtest(\"e\", () => {});\n"
                              "describe.skip(\"f\", () => {});\n")
        self.assertEqual(self.problems(), [
            "TST-1.3: browser/src/a.test.ts:1: .skip",
            "TST-1.3: browser/src/a.test.ts:2: .only",
            "TST-1.3: browser/src/a.test.ts:3: .todo",
            "TST-1.3: browser/src/a.test.ts:4: xit",
            "TST-1.3: browser/src/a.test.ts:5: xtest",
            "TST-1.3: browser/src/a.test.ts:6: .skip",
        ])

    def test_tst_1_3_a_rust_test_ignored_under_a_condition_fails_lint(self):
        self.repository.write("crates/index/src/tests.rs",
                              "#[test]\n#[cfg_attr(windows, ignore)]\nfn slow() {}\n"
                              "#[cfg_attr(test, derive(Debug))]\nstruct A;\n")
        self.assertEqual(self.problems(), ["TST-1.3: crates/index/src/tests.rs:2: cfg_attr ignore"])

    def test_tst_1_3_each_conditional_or_marked_browser_test_fails_lint(self):
        self.repository.write("browser/src/a.test.ts",
                              "test.skipIf(slow)(\"a\", () => {});\n"
                              "it.runIf(fast)(\"b\", () => {});\n"
                              "test.fixme(\"c\", () => {});\nxdescribe(\"d\", () => {});\n")
        self.assertEqual(self.problems(), [
            "TST-1.3: browser/src/a.test.ts:1: .skipIf",
            "TST-1.3: browser/src/a.test.ts:2: .runIf",
            "TST-1.3: browser/src/a.test.ts:3: .fixme",
            "TST-1.3: browser/src/a.test.ts:4: xdescribe",
        ])

    def test_tst_1_3_each_conditional_or_expected_python_skip_fails_lint(self):
        self.repository.write("scripts/ci/tests/test_b.py",
                              "@unittest.skipIf(A, \"a\")\n@unittest.skipUnless(B, \"b\")\n"
                              "def test_b(self):\n    self.skipTest(\"c\")\n"
                              "    raise unittest.SkipTest(\"d\")\n@unittest.expectedFailure\n"
                              "def test_c():\n    pass\n")
        self.assertEqual(self.problems(), [
            "TST-1.3: scripts/ci/tests/test_b.py:1: skipIf",
            "TST-1.3: scripts/ci/tests/test_b.py:2: skipUnless",
            "TST-1.3: scripts/ci/tests/test_b.py:4: skipTest",
            "TST-1.3: scripts/ci/tests/test_b.py:5: SkipTest",
            "TST-1.3: scripts/ci/tests/test_b.py:6: expectedFailure",
        ])

    def test_tst_1_3_a_retried_test_fails_lint(self):
        self.repository.write("browser/tests/end-to-end/playwright.config.ts",
                              "export default defineConfig({\n  retries: 2,\n});\n")
        self.repository.write("browser/vitest.config.mjs",
                              "const a = { retries: process.env.CI ? 1 : 0 };\n")
        self.assertEqual(self.problems(), [
            "TST-1.3: browser/tests/end-to-end/playwright.config.ts:2: retries",
            "TST-1.3: browser/vitest.config.mjs:1: retries",
        ])

    def test_tst_1_3_retries_of_zero_passes(self):
        self.repository.write("browser/tests/end-to-end/playwright.config.ts",
                              "export default defineConfig({\n  retries: 0,\n});\n")
        self.repository.write("browser/package.json",
                              '{"scripts": {"image": "playwright test --retries=0"}}\n')
        self.assertEqual(self.problems(), [])

    def test_tst_1_3_a_script_that_retries_fails_lint(self):
        self.repository.write("browser/package.json",
                              '{"scripts": {"image": "playwright test --retries=3",'
                              ' "test": "vitest run --retries 1"}}\n')
        self.assertEqual(self.problems(), [
            "TST-1.3: browser/package.json: script image: --retries",
            "TST-1.3: browser/package.json: script test: --retries",
        ])

    def test_tst_1_3_a_skipped_python_test_fails_lint(self):
        self.repository.write("scripts/ci/tests/test_a.py",
                              "import unittest\n\n\n@unittest.skip(\"later\")\n"
                              "def test_a():\n    pass\n")
        self.assertEqual(self.problems(), ["TST-1.3: scripts/ci/tests/test_a.py:4: .skip"])

    def test_tst_1_3_comments_strings_and_iterators_do_not_count(self):
        self.repository.write("crates/index/src/lib.rs",
                              "// #[ignore]\nfn f() {\n    let s = \"#[ignore]\";\n"
                              "    let rest = lines.iter().skip(1);\n}\n")
        self.repository.write("browser/src/b.ts",
                              "// it.skip(\"a\")\nconst text = \"test.only\";\n/* xit */\n"
                              "const exit = 1;\nif (retries === 0) {}\n")
        self.repository.write("scripts/a.py", "# unittest.skip\nTEXT = \"it.skip\"\n")
        self.assertEqual(self.problems(), [])

    def test_tst_1_3_the_repository_itself_passes(self):
        self.assertEqual(check_skips.find_problems(ROOT), [])


if __name__ == "__main__":
    unittest.main()
