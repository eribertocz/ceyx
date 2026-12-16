"""Tests of the check `coverage` (TST-1.9): the lines and regions of each crate of the server and
the lines and branches of each module of the browser application, against their floors in
`coverage-floors.toml`, and floors that only rise.

The measurements are invented reports in the forms `cargo llvm-cov --json` and the
`json-summary` reporter of Vitest write.
"""
import json
import pathlib
import subprocess
import tempfile
import tomllib
import unittest

from scripts.ci.tests.support import SCRIPTS
from scripts.ci.tests.test_workflows import UNLESS_TEXT, jobs, run_blocks, workflow

import check_coverage

ROOT = pathlib.Path("/repository")
FLOORS = """[server]
sign_in = { lines = 100.0, regions = 91.5 }
storage = { lines = 96.11, regions = 91.58 }

[browser]
router = { lines = 100.0, branches = 100.0 }
texts = { lines = 97.66, branches = 88.13 }
"""


def server_file(path, lines, regions):
    """One file of a report of `cargo llvm-cov --json`: (covered, count) of lines and regions."""
    return {"filename": str(ROOT / path),
            "summary": {"lines": {"covered": lines[0], "count": lines[1]},
                        "regions": {"covered": regions[0], "count": regions[1]}}}


def server_report(*files):
    return {"type": "llvm.coverage.json.export", "data": [{"files": list(files)}]}


def browser_summary(entries):
    """A report of the `json-summary` reporter: `entries` maps a path of `browser/src/` to
    (covered, total) of lines and of branches."""
    summary = {"total": {"lines": {"covered": 0, "total": 0}, "branches": {"covered": 0, "total": 0}}}
    for path, (lines, branches) in entries.items():
        summary[str(ROOT / "browser" / "src" / path)] = {
            "lines": {"covered": lines[0], "total": lines[1]},
            "branches": {"covered": branches[0], "total": branches[1]}}
    return summary


PASSING_SERVER = server_report(
    server_file("crates/sign_in/src/session/create.rs", (60, 60), (90, 100)),
    server_file("crates/sign_in/src/lib.rs", (40, 40), (93, 100)),
    server_file("crates/storage/src/lib.rs", (9612, 10000), (9158, 10000)),
)
PASSING_BROWSER = browser_summary({
    "router/index.ts": ((18, 18), (10, 10)),
    "texts/format.ts": ((100, 100), (50, 50)),
    "texts/catalog.ts": ((109, 114), (54, 68)),
})


class CoverageCheckTest(unittest.TestCase):
    def problems(self, server=PASSING_SERVER, browser=PASSING_BROWSER, floors=FLOORS,
                 base=None):
        floors_read = tomllib.loads(floors)
        base_read = None if base is None else tomllib.loads(base)
        return check_coverage.find_problems(
            check_coverage.server_measures(server, ROOT),
            check_coverage.browser_measures(browser, ROOT), floors_read, base_read)

    def test_tst_1_9_every_crate_and_module_at_or_over_its_floor_passes(self):
        self.assertEqual(self.problems(), [])

    def test_tst_1_9_sign_in_one_line_short_of_100_percent_fails(self):
        server = server_report(
            server_file("crates/sign_in/src/session/create.rs", (59, 60), (90, 100)),
            server_file("crates/sign_in/src/lib.rs", (40, 40), (93, 100)),
            server_file("crates/storage/src/lib.rs", (9612, 10000), (9158, 10000)))
        self.assertEqual(self.problems(server=server), [
            "TST-1.9: server sign_in: lines 99.000 % (99 of 100), under its floor of 100.0 %",
        ])

    def test_tst_1_9_regions_of_a_crate_under_their_floor_fail_and_equal_ones_pass(self):
        server = server_report(
            server_file("crates/sign_in/src/lib.rs", (100, 100), (183, 200)),
            server_file("crates/storage/src/lib.rs", (9612, 10000), (9157, 10000)))
        self.assertEqual(self.problems(server=server), [
            "TST-1.9: server storage: regions 91.570 % (9157 of 10000), under its floor of 91.58 %",
        ])

    def test_tst_1_9_lines_and_branches_of_a_browser_module_under_their_floor_fail(self):
        browser = browser_summary({
            "router/index.ts": ((17, 18), (10, 10)),
            "texts/catalog.ts": ((209, 214), (103, 118)),
        })
        self.assertEqual(self.problems(browser=browser), [
            "TST-1.9: browser router: lines 94.444 % (17 of 18), under its floor of 100.0 %",
            "TST-1.9: browser texts: branches 87.288 % (103 of 118), under its floor of 88.13 %",
        ])

    def test_tst_1_9_a_module_with_nothing_to_measure_is_at_100_percent(self):
        browser = browser_summary({
            "router/index.ts": ((0, 0), (0, 0)),
            "texts/format.ts": ((214, 214), (118, 118)),
        })
        self.assertEqual(self.problems(browser=browser), [])

    def test_tst_1_9_a_crate_or_a_module_without_a_floor_fails(self):
        server = server_report(*PASSING_SERVER["data"][0]["files"],
                               server_file("crates/telemetry/src/sink.rs", (0, 6), (0, 6)))
        browser = browser_summary({"router/index.ts": ((18, 18), (10, 10)),
                                   "texts/format.ts": ((1, 1), (1, 1)),
                                   "main.ts": ((0, 0), (0, 0))})
        self.assertEqual(self.problems(server=server, browser=browser), [
            "TST-1.9: server telemetry: no floor in coverage-floors.toml",
            "TST-1.9: browser main.ts: no floor in coverage-floors.toml",
        ])

    def test_tst_1_9_a_floor_of_a_crate_that_is_not_measured_fails(self):
        floors = FLOORS.replace("[browser]", 'telemetrics = { lines = 1.0, regions = 1.0 }\n\n'
                                             "[browser]")
        self.assertEqual(self.problems(floors=floors), [
            "TST-1.9: server telemetrics: a floor, but nothing measured",
        ])

    def test_tst_1_9_a_floor_without_its_two_measures_or_outside_0_to_100_fails(self):
        floors = FLOORS.replace("regions = 91.5 }", "branches = 91.5 }").replace(
            "lines = 97.66", "lines = 101")
        self.assertEqual(self.problems(floors=floors), [
            "TST-1.9: server sign_in: a floor holds exactly lines and regions, each from 0 to 100",
            "TST-1.9: browser texts: a floor holds exactly lines and branches, each from 0 to 100",
        ])

    def test_tst_1_9_a_floor_only_rises(self):
        base = FLOORS.replace("lines = 96.11", "lines = 96.12").replace(
            "[browser]", 'telemetry = { lines = 93.95, regions = 92.17 }\n\n[browser]')
        self.assertEqual(self.problems(base=base), [
            "TST-1.9: server storage: floor of lines lowered from 96.12 to 96.11",
            "TST-1.9: server telemetry: floor removed",
        ])

    def test_tst_1_9_a_floor_that_rises_or_a_new_one_passes(self):
        base = FLOORS.replace("lines = 96.11", "lines = 95.0").replace(
            'texts = { lines = 97.66, branches = 88.13 }\n', "")
        self.assertEqual(self.problems(base=base), [])

    def test_tst_1_9_sign_in_crypto_and_contracts_have_100_percent_of_lines(self):
        floors = tomllib.loads((SCRIPTS.parent.parent / "coverage-floors.toml").read_text(
            encoding="utf-8"))
        for crate in ("sign_in", "crypto", "contracts"):
            with self.subTest(crate=crate):
                self.assertEqual(floors["server"][crate]["lines"], 100.0)

    def test_tst_1_9_the_check_reads_both_reports_and_prints_each_problem(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        repository = pathlib.Path(folder.name)
        (repository / "coverage-floors.toml").write_text(FLOORS, encoding="utf-8")
        server = repository / "server.json"
        browser = repository / "browser.json"
        report = server_report(server_file("crates/sign_in/src/lib.rs", (1, 2), (1, 1)))
        for file in report["data"][0]["files"]:
            file["filename"] = str(repository / "crates" / "sign_in" / "src" / "lib.rs")
        server.write_text(json.dumps(report), encoding="utf-8")
        browser.write_text('{"total": {}}', encoding="utf-8")
        result = subprocess.run(
            ["python3", str(SCRIPTS / "check_coverage.py"), "--root", str(repository),
             str(server), str(browser)], capture_output=True, text=True, check=False)
        self.assertEqual(result.returncode, 1)
        self.assertEqual(result.stdout.splitlines(), [
            "TST-1.9: server sign_in: lines 50.000 % (1 of 2), under its floor of 100.0 %",
            "TST-1.9: server storage: a floor, but nothing measured",
            "TST-1.9: browser router: a floor, but nothing measured",
            "TST-1.9: browser texts: a floor, but nothing measured",
        ])


    def test_tst_1_9_floors_are_compared_with_those_of_the_base_revision(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        repository = pathlib.Path(folder.name)
        git = ["git", "-C", str(repository), "-c", "user.name=Example",
               "-c", "user.email=example@example.invalid"]
        subprocess.run(git + ["init", "--quiet"], check=True)
        subprocess.run(git + ["commit", "--quiet", "--allow-empty", "-m", "Empty"], check=True)
        self.assertIsNone(check_coverage.base_floors_at(repository, "HEAD"))
        (repository / "coverage-floors.toml").write_text(FLOORS, encoding="utf-8")
        subprocess.run(git + ["add", "coverage-floors.toml"], check=True)
        subprocess.run(git + ["commit", "--quiet", "-m", "Floors"], check=True)
        self.assertEqual(check_coverage.base_floors_at(repository, "HEAD"), tomllib.loads(FLOORS))
        with self.assertRaises(LookupError):
            check_coverage.base_floors_at(repository, "missing")


    def test_tst_1_9_coverage_reads_main_with_the_llvm_tools_and_pinned_versions(self):
        body = jobs(workflow("ci.yml"))["coverage"]
        self.assertIn(UNLESS_TEXT, body)
        self.assertIn("          fetch-depth: 0\n", body)
        self.assertIn("rustup component add llvm-tools-preview", "\n".join(run_blocks(body)))
        self.assertIn("cargo install --locked cargo-llvm-cov --version 0.6.21", run_blocks(body))
        package = SCRIPTS.parent.parent / "browser" / "package.json"
        scripts = json.loads(package.read_text(encoding="utf-8"))["scripts"]
        self.assertEqual(scripts["coverage"], scripts["test"] + " --coverage")


if __name__ == "__main__":
    unittest.main()
