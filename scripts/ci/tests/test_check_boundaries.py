"""Tests of the check `boundaries` (ENG-4.2, ENG-3.12, ENG-3.15; standards.md test cases 5, 6
and 18; issue #30, #225 and #362 cases)."""
import shutil
import subprocess
import unittest

from scripts.ci.tests.support import SCRIPTS, TemporaryRepository

import check_boundaries

ROOT = SCRIPTS.parent.parent


class BoundariesCheckTest(unittest.TestCase):
    def setUp(self):
        self.repository = TemporaryRepository(self)
        target = self.repository.root / "architecture" / "order.toml"
        target.parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(ROOT / "architecture" / "order.toml", target)

    def problems(self):
        return check_boundaries.find_problems(self.repository.root)

    def test_eng_4_2_tokio_timer_outside_the_port_fails(self):
        self.repository.write("crates/storage/src/lib.rs",
                              "async fn wait(d: Duration) {\n    tokio::time::sleep(d).await;\n}\n")
        self.assertEqual(self.problems(), [
            "ENG-4.2: crates/storage/src/lib.rs:2: tokio::time outside Clock and randomness"])

    def test_eng_4_2_uuid_generated_outside_the_port_fails(self):
        self.repository.write("crates/index/src/lib.rs",
                              "fn make() -> Uuid {\n    uuid::Uuid::now_v7()\n}\n")
        self.assertEqual(self.problems(), [
            "ENG-4.2: crates/index/src/lib.rs:2: Uuid::now_v7 outside Clock and randomness"])

    def test_eng_4_2_the_port_may_read_time_and_randomness(self):
        self.repository.write("crates/clock_and_randomness/src/clock.rs",
                              "async fn wait(d: Duration) {\n    tokio::time::sleep(d).await;\n"
                              "    let _ = uuid::Uuid::now_v7();\n}\n")
        self.assertEqual(self.problems(), [])

    def test_eng_4_2_comments_and_strings_do_not_count(self):
        self.repository.write("crates/index/src/lib.rs",
                              '// SystemTime is not used\nfn f() {\n    let s = "Instant::now";\n}\n')
        self.assertEqual(self.problems(), [])

    def test_eng_4_2_duration_is_allowed(self):
        self.repository.write("crates/index/src/lib.rs", "use std::time::Duration;\n")
        self.assertEqual(self.problems(), [])

    def test_eng_4_2_each_token_fails(self):
        lines = ["SystemTime::now()", "std::time::Instant", "getrandom(&mut b)",
                 "rand::random()", "thread_rng()", "uuid::Builder::new()",
                 "Uuid::new_v4()", "Uuid::new_v7(t)", "uuid::Timestamp::now(c)"]
        self.repository.write("crates/index/src/lib.rs", "\n".join(lines) + "\n")
        self.assertEqual(len(self.problems()), len(lines))

    def test_eng_4_2_aws_lc_rs_randomness_in_crypto_passes(self):
        self.repository.write("crates/crypto/src/x.rs",
                              "use aws_lc_rs::rand::{SecureRandom, SystemRandom};\n")
        self.assertEqual(self.problems(), [])

    def test_eng_4_2_aws_lc_rs_randomness_outside_crypto_fails(self):
        self.repository.write("crates/storage/src/x.rs",
                              "fn f() {\n    let r = aws_lc_rs::rand::SystemRandom::new();\n}\n")
        self.assertEqual(self.problems(), [
            "ENG-4.2: crates/storage/src/x.rs:2: aws_lc_rs::rand outside Clock and randomness"])

    def test_eng_4_2_rand_crate_counts_and_longer_names_do_not(self):
        self.repository.write("crates/storage/src/x.rs",
                              "fn f() {\n    let b = rand::random::<u8>();\n    my_rand::x();\n}\n")
        self.assertEqual(self.problems(), [
            "ENG-4.2: crates/storage/src/x.rs:2: rand:: outside Clock and randomness"])

    def test_eng_4_2_uuid_feature_outside_the_port_fails(self):
        self.repository.write("crates/index/Cargo.toml",
                              '[package]\nname = "ceyx-index"\n\n[dependencies]\n'
                              'uuid = { workspace = true, features = ["v4"] }\n')
        self.assertEqual(self.problems(), [
            "ENG-4.2: crates/index/Cargo.toml: uuid feature v4 outside Clock and randomness"])

    def test_eng_4_2_tokio_time_feature_outside_the_port_fails(self):
        self.repository.write("crates/index/Cargo.toml",
                              '[package]\nname = "ceyx-index"\n\n[dependencies]\n'
                              'tokio = { workspace = true, features = ["time"] }\n'
                              'uuid = { workspace = true, features = ["serde"] }\n')
        self.assertEqual(self.problems(), [
            "ENG-4.2: crates/index/Cargo.toml: tokio feature time outside Clock and randomness"])

    def test_eng_4_2_browser_randomness_fails(self):
        self.repository.write("browser/src/a.ts",
                              "// Math.random is not used here\nconst r = Math.random();\n")
        self.assertEqual(self.problems(), [
            "ENG-4.2: browser/src/a.ts:2: Math.random outside the Shell and the Server client"])

    def test_eng_4_2_browser_time_fails(self):
        self.repository.write("browser/src/a.ts",
                              "const a = Date.now();\nconst b = new Date(0);\n"
                              "const c = performance.now();\n"
                              "const d = crypto.getRandomValues(x);\nconst e = crypto.randomUUID();\n")
        self.assertEqual(len(self.problems()), 5)

    def test_eng_4_2_browser_time_outside_the_shell_and_the_server_client_fails(self):
        self.repository.write("browser/src/state/a.ts", "const a = Date.now();\n")
        self.repository.write("browser/src/router/b.ts", "const b = new Date(0);\n")
        self.repository.write("browser/src/main.ts", "const c = Math.random();\n")
        self.assertEqual(self.problems(), [
            "ENG-4.2: browser/src/main.ts:1: Math.random outside the Shell and the Server client",
            "ENG-4.2: browser/src/router/b.ts:1: new Date( outside the Shell and the Server client",
            "ENG-4.2: browser/src/state/a.ts:1: Date.now outside the Shell and the Server client",
        ])

    def test_eng_4_2_the_shell_and_the_server_client_may_read_time_and_randomness(self):
        self.repository.write("browser/src/shell/a.ts", "const a = Date.now();\n")
        self.repository.write("browser/src/server_client/b.ts",
                              "const b = performance.now();\nconst c = crypto.randomUUID();\n")
        self.repository.write("browser/src/shell/notices/c.svelte",
                              "<script lang=\"ts\">\nconst d = new Date(0);\n</script>\n")
        self.assertEqual(self.problems(), [])

    def test_eng_4_2_a_folder_that_only_starts_like_the_shell_does_not_count(self):
        self.repository.write("browser/src/shell_extra/a.ts", "const a = Date.now();\n")
        self.assertEqual(len(self.problems()), 1)

    def test_eng_3_12_a_string_set_as_markup_fails(self):
        self.repository.write("browser/src/panels/a.ts",
                              "// innerHTML is not used here\nnode.innerHTML = text;\n")
        self.assertEqual(self.problems(), [
            "ENG-3.12: browser/src/panels/a.ts:2: innerHTML reads a string as markup or code"])

    def test_eng_3_12_each_markup_api_fails_even_in_the_shell(self):
        self.repository.write("browser/src/shell/a.svelte",
                              "<p>{@html text}</p>\n<script lang=\"ts\">\nnode.outerHTML = t;\n"
                              "node.insertAdjacentHTML(\"beforeend\", t);\ndocument.write(t);\n"
                              "eval(t);\nconst f = new Function(t);\nwindow.eval(t);\n"
                              "globalThis.eval(t);\nglobalThis.Function(t)();\n</script>\n")
        self.assertEqual(self.problems(), [
            f"ENG-3.12: browser/src/shell/a.svelte:{line}: {token} reads a string as markup or code"
            for line, token in [(1, "{@html"), (3, "outerHTML"), (4, "insertAdjacentHTML"),
                                (5, "document.write"), (6, "eval"), (7, "Function"),
                                (8, "eval"), (9, "eval"), (10, "Function")]])

    def test_eng_3_12_longer_names_and_text_do_not_count(self):
        self.repository.write("browser/src/panels/a.ts",
                              "const evaluate = 1;\nnode.textContent = text;\n"
                              "type Handler = Function;\nconst html = myinnerHTML;\n")
        self.assertEqual(self.problems(), [])

    def test_eng_3_15_a_literal_color_in_a_style_fails(self):
        self.repository.write("browser/src/panels/a.svelte",
                              "<p>a</p>\n<style>\n  p {\n    color: #ff0000;\n  }\n</style>\n")
        result = subprocess.run(
            ["node", str(ROOT / "browser" / "scripts" / "check-design-literals.mjs"), "browser/src"],
            cwd=self.repository.root, capture_output=True, text=True, check=False)
        self.assertEqual((result.returncode, result.stderr),
                         (1, "browser/src/panels/a.svelte:4: #ff0000\n"))

    def test_eng_3_15_a_style_of_design_tokens_passes(self):
        self.repository.write("browser/src/panels/a.svelte",
                              "<p>a</p>\n<style>\n  p {\n    color: var(--color-text);\n  }\n"
                              "</style>\n")
        result = subprocess.run(
            ["node", str(ROOT / "browser" / "scripts" / "check-design-literals.mjs"), "browser/src"],
            cwd=self.repository.root, capture_output=True, text=True, check=False)
        self.assertEqual((result.returncode, result.stderr), (0, ""))

    def test_uxq_3_1_the_test_case_10_a_type_whose_folder_has_no_sheet_fails(self):
        self.repository.write("browser/src/engines/types/gauge/index.ts", "export {};\n")
        self.assertEqual(self.problems(), [
            "UXQ-3.1: browser/src/engines/types/gauge: the type has no sheet, sheet.ts"])

    def test_uxq_3_5_the_test_case_10_a_type_named_outside_its_folder_and_the_catalog_fails(self):
        self.repository.write("browser/src/engines/types/gauge/sheet.ts", 'const a = "gauge";\n')
        self.repository.write("browser/src/engines/catalog.ts",
                              'const T = {\n  gauge: () => import("./types/gauge"),\n};\n')
        self.assertEqual(self.problems(), [])
        self.repository.write("browser/src/dashboard/a.ts",
                              'if (type === "gauge") {}\nconst of = {\n  gauge: 1,\n};\n'
                              'import { x } from "../engines/types/gauge/index";\n')
        place = "is a type named outside its folder and the catalog"
        self.assertEqual(self.problems(), [
            f"UXQ-3.5: browser/src/dashboard/a.ts:{line}: gauge {place}" for line in (1, 3, 5)])

    def test_uxq_3_5_a_longer_name_a_text_key_and_a_comment_do_not_name_a_type(self):
        self.repository.write("browser/src/engines/types/gauge/sheet.ts", "export {};\n")
        self.repository.write("browser/src/dashboard/a.ts",
                              '// "gauge"\nconst a = "gauge.title";\nimport "./gauge_line";\n')
        self.assertEqual(self.problems(), [])

    def test_rct_1_1_only_receipt_makes_a_verified_figure(self):
        makes = ("const a = verifiedFigure(text);\nconst b = VerifiedFigure.ofReceipt(exact);\n"
                 "const c = {} as unknown as VerifiedFigure;\nconst d: VerifiedFigure = a;\n")
        for module in ("receipt", "chart_format"):
            self.repository.write(f"browser/src/{module}/a.ts", makes)
        self.assertEqual(self.problems(), [])
        self.repository.write("browser/src/dashboard/a.ts", makes)
        place = "makes a verified figure outside Receipt"
        self.assertEqual(self.problems(), [
            f"PRI-4: browser/src/dashboard/a.ts:1: verifiedFigure {place}",
            f"PRI-4: browser/src/dashboard/a.ts:2: VerifiedFigure.ofReceipt {place}",
            f"PRI-4: browser/src/dashboard/a.ts:3: as VerifiedFigure {place}"])

    def test_eng_4_2_the_repository_itself_passes(self):
        self.assertEqual(check_boundaries.find_problems(ROOT), [])


if __name__ == "__main__":
    unittest.main()
