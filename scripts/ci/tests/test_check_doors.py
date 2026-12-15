"""Tests of the check `doors` (ENG-1.2; standards.md test cases 13 and 25; issue #30 and #225 cases)."""
import shutil
import unittest

from scripts.ci.tests.support import SCRIPTS, TemporaryRepository

import check_doors

ROOT = SCRIPTS.parent.parent
DOOR_FILES = ["deny.toml", "browser-dependencies.toml", "architecture/order.toml",
              "spec/engineering/technology.md"]


def crate_manifest(name, dependencies, table="dependencies"):
    """Return an invented crate manifest that declares `dependencies` under `table`."""
    return f'[package]\nname = "{name}"\n\n[lints]\nworkspace = true\n\n[{table}]\n{dependencies}'


class DoorsCheckTest(unittest.TestCase):
    def setUp(self):
        self.repository = TemporaryRepository(self)
        for relative in DOOR_FILES:
            target = self.repository.root / relative
            target.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(ROOT / relative, target)

    def crate(self, folder, dependencies, table="dependencies"):
        self.repository.write(f"crates/{folder}/Cargo.toml",
                              crate_manifest(f"ceyx-{folder}", dependencies, table))

    def problems(self):
        return check_doors.find_problems(self.repository.root)

    def test_eng_1_2_libraries_behind_their_own_doors_pass(self):
        self.crate("text", "ceyx-contracts.workspace = true\nicu_normalizer.workspace = true\n")
        self.crate("contracts", "serde_json.workspace = true\nserde.workspace = true\n")
        self.assertEqual(self.problems(), [])

    def test_eng_1_2_serde_json_outside_contracts_fails(self):
        self.crate("storage", "serde.workspace = true\nserde_json.workspace = true\n")
        self.assertEqual(self.problems(), [
            "ENG-1.2: crates/storage/Cargo.toml: serde_json is behind the door Contracts"])

    def test_eng_1_2_aws_lc_rs_outside_crypto_fails(self):
        self.crate("storage", 'aws-lc-rs = "1"\n')
        self.assertEqual(self.problems(), [
            "ENG-1.2: crates/storage/Cargo.toml: aws-lc-rs is behind the door Crypto"])

    def test_eng_1_2_composition_root_declares_foundation_libraries_only(self):
        self.crate("ceyx", "tokio.workspace = true\ntoml.workspace = true\n")
        self.assertEqual(self.problems(), [
            "ENG-1.2: crates/ceyx/Cargo.toml: toml is behind the door Configuration"])

    def test_eng_1_2_hyper_in_the_wrong_role_fails(self):
        self.crate("http_server", 'hyper = { workspace = true, features = ["client"] }\n')
        self.crate("http_client", 'hyper-util = { workspace = true, features = ["server-auto"] }\n')
        problems = self.problems()
        self.assertEqual(len(problems), 2)
        self.assertTrue(problems[0].startswith("ENG-1.2: crates/http_client/Cargo.toml: hyper-util"))
        self.assertIn("server-auto", problems[0])
        self.assertTrue(problems[1].startswith("ENG-1.2: crates/http_server/Cargo.toml: hyper "))
        self.assertIn("client", problems[1])

    def test_eng_1_2_hyper_in_its_own_role_passes(self):
        self.crate("http_server", 'hyper = { workspace = true, features = ["server", "http1"] }\n')
        self.crate("http_client", 'hyper-util = { workspace = true, features = ["client-legacy"] }\n')
        self.assertEqual(self.problems(), [])

    def test_eng_1_2_workspace_feature_counts_for_the_crate(self):
        self.repository.write("Cargo.toml", '[workspace]\nmembers = ["crates/*"]\n\n'
                              '[workspace.dependencies]\nhyper = { version = "1", '
                              'features = ["client"] }\n')
        self.crate("http_server", "hyper.workspace = true\n")
        problems = self.problems()
        self.assertEqual(len(problems), 1)
        self.assertTrue(problems[0].startswith("ENG-1.2: crates/http_server/Cargo.toml: hyper "))

    def test_eng_1_2_unapproved_dev_dependency_fails(self):
        self.crate("index", 'rand = "0.9"\n', table="dev-dependencies")
        self.assertEqual(self.problems(), [
            "ENG-1.2: crates/index/Cargo.toml: rand is not in the approved list"])

    def test_eng_1_2_door_that_names_no_module_fails(self):
        path = self.repository.root / "deny.toml"
        text = path.read_text(encoding="utf-8").replace(
            "# approved-direct-dependencies-end",
            "# - toml: Configurations: x\n# approved-direct-dependencies-end")
        path.write_text(text, encoding="utf-8")
        problems = self.problems()
        self.assertEqual(len(problems), 1)
        self.assertTrue(problems[0].startswith("ENG-1.2: deny.toml: toml"))

    def test_eng_1_2_line_of_another_form_fails(self):
        path = self.repository.root / "deny.toml"
        text = path.read_text(encoding="utf-8").replace(
            "# approved-direct-dependencies-end",
            "# toml is approved\n# approved-direct-dependencies-end")
        path.write_text(text, encoding="utf-8")
        problems = self.problems()
        self.assertEqual(len(problems), 1)
        self.assertTrue(problems[0].startswith("ENG-1.2: deny.toml: "))

    def approve(self, line):
        path = self.repository.root / "deny.toml"
        text = path.read_text(encoding="utf-8").replace(
            "# approved-direct-dependencies-end", f"{line}\n# approved-direct-dependencies-end")
        path.write_text(text, encoding="utf-8")

    def test_eng_1_2_test_library_under_dev_dependencies_passes(self):
        self.crate("contracts", 'proptest = { version = "1", default-features = false }\n',
                   table="dev-dependencies")
        self.crate("ceyx", "proptest.workspace = true\n", table="dev-dependencies")
        self.repository.write("crates/crypto/Cargo.toml",
                              '[package]\nname = "ceyx-crypto"\n\n'
                              '[target.x86_64-unknown-linux-gnu.dev-dependencies]\n'
                              'proptest = "1"\n')
        self.assertEqual(self.problems(), [])

    def test_eng_1_2_test_library_under_dependencies_fails(self):
        self.crate("contracts", 'proptest = "1"\n')
        self.assertEqual(self.problems(), [
            "ENG-1.2: crates/contracts/Cargo.toml: proptest is a test library, declared under"
            " [dependencies] instead of [dev-dependencies]"])

    def test_eng_1_2_test_library_under_build_dependencies_fails(self):
        self.crate("crypto", 'proptest = "1"\n', table="build-dependencies")
        self.assertEqual(self.problems(), [
            "ENG-1.2: crates/crypto/Cargo.toml: proptest is a test library, declared under"
            " [build-dependencies] instead of [dev-dependencies]"])

    def test_eng_1_2_door_tests_only_of_another_library_fails(self):
        self.approve("# - rand: tests only: random values")
        self.crate("index", 'rand = "0.9"\n', table="dev-dependencies")
        self.assertEqual(self.problems(), [
            'ENG-1.2: deny.toml: rand has the door tests only, but is not a library of the row'
            ' "Tests of the server" of 9.3',
            "ENG-1.2: crates/index/Cargo.toml: rand is not in the approved list"])

    def test_eng_1_2_test_libraries_are_those_of_the_row_tests_of_the_server(self):
        technology = (ROOT / "spec/engineering/technology.md").read_text(encoding="utf-8")
        self.assertEqual(check_doors.server_test_libraries(technology),
                         {"proptest", "cargo-fuzz", "libfuzzer-sys", "cargo-llvm-cov"})
        self.assertEqual(check_doors.server_test_libraries("| Language | `rust` |\n"), set())

    def test_eng_1_2_browser_relative_imports_and_comments_pass(self):
        self.repository.write("browser/src/a.ts",
                              'import { x } from "./b";\n// import x from "y"\n'
                              '/* import z from "w" */\nexport { x };\n')
        self.assertEqual(self.problems(), [])

    def test_eng_1_2_browser_library_outside_its_door_fails(self):
        self.repository.write("browser/src/router/a.ts", 'import { mount } from "svelte";\n')
        self.repository.write("browser/src/state/b.ts", 'const m = await import("echarts");\n')
        self.repository.write("browser/src/main.ts", 'export * from "@ark-ui/svelte/menu";\n')
        self.assertEqual(self.problems(), [
            "ENG-1.2: browser/src/main.ts: imports @ark-ui/svelte, behind the door base_components",
            "ENG-1.2: browser/src/router/a.ts: imports svelte, behind the door base_components",
            "ENG-1.2: browser/src/state/b.ts: imports echarts, behind the door engines",
        ])

    def test_eng_1_2_browser_libraries_behind_their_own_doors_pass(self):
        self.repository.write("browser/src/base_components/a.ts",
                              'import { mount } from "svelte";\nimport "@ark-ui/svelte/menu";\n')
        self.repository.write("browser/src/design_layer/b.ts", 'import "@fontsource/inter/400.css";\n')
        self.repository.write("browser/src/engines/own/c.ts", 'import { scaleLinear } from "d3-scale";\n')
        self.assertEqual(self.problems(), [])

    def test_eng_1_4_component_files_may_import_svelte_and_nothing_else_of_a_door(self):
        self.repository.write("browser/src/shell/a.svelte",
                              '<script lang="ts">\nimport { onMount } from "svelte";\n'
                              'import "@ark-ui/svelte";\n</script>\n')
        self.repository.write("browser/src/shell/b.svelte.ts", 'import { untrack } from "svelte";\n')
        self.assertEqual(self.problems(), [
            "ENG-1.2: browser/src/shell/a.svelte: imports @ark-ui/svelte, behind the door base_components",
            "ENG-1.2: browser/src/shell/b.svelte.ts: imports svelte, behind the door base_components",
        ])

    def test_eng_1_2_browser_unapproved_package_and_tool_imports_fail(self):
        self.repository.write("browser/src/state/a.ts", 'import * as x from "left-pad";\n')
        self.repository.write("browser/src/state/b.ts", 'import { defineConfig } from "vite";\n')
        self.repository.write("browser/src/state/c.ts", 'import { readFile } from "node:fs";\n')
        self.assertEqual(self.problems(), [
            "ENG-1.2: browser/src/state/a.ts: imports left-pad, which is not in the approved list",
            "ENG-1.2: browser/src/state/b.ts: imports vite, a tool that no module imports",
            "ENG-1.2: browser/src/state/c.ts: imports node:fs, which is not in the approved list",
        ])

    def test_eng_7_1_images_naming_a_crate_outside_the_approved_list_fails(self):
        self.crate("images", "image.workspace = true\nresvg.workspace = true\n")
        self.assertEqual(self.problems(), [
            "ENG-1.2: crates/images/Cargo.toml: resvg is not in the approved list"])

    def test_eng_1_2_images_libraries_behind_their_door_pass(self):
        self.crate("images", "image.workspace = true\nbrotli-decompressor.workspace = true\n"
                   "read-fonts.workspace = true\n")
        self.crate("web_door", "ceyx-images.workspace = true\n")
        self.assertEqual(self.problems(), [])

    def test_eng_1_2_read_fonts_outside_images_fails(self):
        self.crate("web_door", "read-fonts.workspace = true\n")
        self.assertEqual(self.problems(), [
            "ENG-1.2: crates/web_door/Cargo.toml: read-fonts is behind the door Images"])

    def test_eng_1_2_browser_door_that_names_no_module_fails(self):
        self.repository.write("browser-dependencies.toml",
                              '[[package]]\nname = "x"\ndoor = "charts"\n\n'
                              '[[package]]\nname = "y"\ndoor = "tool"\n')
        self.assertEqual(self.problems(), [
            "ENG-1.2: browser-dependencies.toml: x has the door charts, which names no module"])

    def test_eng_1_2_the_repository_itself_passes(self):
        self.assertEqual(check_doors.find_problems(ROOT), [])


if __name__ == "__main__":
    unittest.main()
