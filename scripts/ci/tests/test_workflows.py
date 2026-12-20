"""Tests of the workflow files and the `justfile` (CIN-1.3, CIN-1.4, CIN-1.5, CIN-3.4, CIN-3.6,
CIN-3.7, CIN-2.1, CIN-3.8, CIN-3.9, CIN-3.10, TST-2.5, TST-2.7, TST-1.9, ENG-5.8), of the fuzz
targets and their runner `fuzz/run.py` (TST-2.5 kind 15; the checks `fuzz` and `garbage`), and
of the limit of booleans of `lint` (ENG-3.8; standards.md test case 15).

The workflows are read as text with the standard library: every job, every action, every
permission and every secret. The limit of booleans is proven by running clippy, with the
`clippy.toml`, the toolchain and the lints of the workspace, on an invented crate, so these
tests need the Rust toolchain, which the job `ci-scripts` installs. The fuzz checks are proven
by running `fuzz/run.py` on an invented target with a planted panic, so these tests also need
`cargo-fuzz` 0.13.2, which the job `ci-scripts` installs too.
"""
import importlib.util
import json
import os
import pathlib
import re
import shutil
import subprocess
import sys
import tempfile
import tomllib
import unittest

from scripts.ci.tests.support import SCRIPTS

import changed_paths

ROOT = SCRIPTS.parent.parent
WORKFLOWS = ROOT / ".github" / "workflows"
APPROVED_ACTIONS = {
    "actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1",
    "actions/setup-python@6d4fd22b20465ccc0f7354476588e8df7c9ca0e0 # v7.1.0",
    "actions/cache@55cc8345863c7cc4c66a329aec7e433d2d1c52a9 # v6.1.0",
    "actions/attest-build-provenance@4d101475d8b20a2381f78447822ac1eab6504dd8 # v4.2.2",
    "actions/upload-artifact@cf430e030ddbb5b0abf93d22962f4752f3646cd9 # v7.0.2",
    "actions/download-artifact@9000827ccba6bdab643e8b6fd33ac0654aef8333 # v8.0.2",
}
CHECKS = {
    "format": [
        "cargo fmt --check",
        "npm --prefix browser ci --no-audit --no-fund",
        "npm --prefix browser run format",
    ],
    "lint": ["cargo clippy --all-targets --locked -- -D warnings",
             "python3 scripts/ci/check_skips.py", "python3 scripts/ci/check_examples.py"],
    "unsafe": ["python3 scripts/ci/check_unsafe.py"],
    "size": ["python3 scripts/ci/check_size.py"],
    "test": ["cargo test --locked --all-targets", "cargo test --locked --doc", "npm --prefix browser ci --no-audit --no-fund", "npm --prefix browser test"],
    "dependencies": ["cargo deny --log-level error check",
                     "npm --prefix browser audit --package-lock-only --audit-level=low"],
    "coverage": ["mkdir -p target/coverage",
                 "cargo llvm-cov --workspace --locked --json --summary-only --ignore-filename-regex '(/tests/|/tests\\.rs$)' --output-path target/coverage/server.json",
                 "npm --prefix browser ci --no-audit --no-fund", "npm --prefix browser run coverage",
                 "python3 scripts/ci/check_coverage.py --base origin/main target/coverage/server.json target/coverage/browser/coverage-summary.json"],
    "dependency-graph": ["python3 scripts/ci/check_dependency_graph.py"],
    "doors": ["python3 scripts/ci/check_doors.py"],
    "boundaries": [
        "python3 scripts/ci/check_boundaries.py",
        "python3 scripts/ci/check_styles.py",
        "node browser/scripts/check-design-literals.mjs browser/src",
    ],
    "rule-coverage": ["python3 scripts/ci/check_rule_coverage.py --tests"],
    "error-registry": ["cargo test --locked -p ceyx-contracts --lib error::tests::"],
    "types": [
        "node --version",
        "npm --prefix browser ci --no-audit --no-fund",
        "npm --prefix browser run typecheck",
    ],
    "spec-structure": ["python3 scripts/build_index.py --check"],
    "ci-scripts": ["python3 -m unittest discover -s scripts/ci/tests -t ."],
    "size-budget": ["npm --prefix browser ci --no-audit --no-fund",
                    "npm --prefix browser run size-budget"],
}
GUARDS = {
    "scope": "python3 scripts/ci/check_scope.py",
    "co-author": "python3 scripts/ci/check_co_author.py",
    "issue-label": "python3 scripts/ci/check_issue_label.py",
    "language": "python3 scripts/ci/check_language.py",
    "rule-coverage-issue": "python3 scripts/ci/check_rule_coverage.py --pull-request",
}
MATRIX_RUNNERS = {("ci.yml", "platforms"), ("release.yml", "build")}
PULL_REQUEST_WORKFLOWS = ("ci.yml", "conformance.yml", "contracts.yml", "guards.yml",
                          "end-to-end.yml", "preview.yml", "security.yml")
PATH_WORKFLOWS = ("ci.yml", "conformance.yml", "contracts.yml", "end-to-end.yml", "preview.yml",
                  "security.yml")
LINTED_WORKFLOWS = ("ci.yml", "conformance.yml", "contracts.yml", "guards.yml", "red-main.yml",
                    "release.yml", "ci-time.yml", "end-to-end.yml", "full-matrix.yml",
                    "advisories.yml", "preview.yml", "preview-publish.yml", "garbage.yml",
                    "security.yml")
PREVIEW_SECRETS = {"preview-publish.yml": {"CLOUDFLARE_API_TOKEN", "CLOUDFLARE_ACCOUNT_ID"}}
NO_PREVIEW_SECRET = '[ -z "${CLOUDFLARE_API_TOKEN}" ] || [ -z "${CLOUDFLARE_ACCOUNT_ID}" ]'
CONCURRENCY = (
    "\nconcurrency:\n"
    "  group: ${{ github.workflow }}-${{ github.event.pull_request.number || github.run_id }}\n"
    "  cancel-in-progress: ${{ github.event_name == 'pull_request' }}\n"
)
ONE_AT_A_TIME = "\nconcurrency:\n  group: ${{ github.workflow }}\n"
ONE_AT_A_TIME_WORKFLOWS = ("advisories.yml",)
# CIN-3.12: `full-matrix` runs on a pull request beside CI, outside the budgets of CIN-1.2 and
# CIN-3.10, so it has no job `timing`; it reads the kind of change and cancels as CI does.
BESIDE_CI_WORKFLOWS = ("full-matrix.yml",)
FULL_MATRIX_TRIGGERS = (
    "\non:\n"
    "  schedule:\n"
    '    - cron: "41 2 * * *"\n'
    "  workflow_dispatch:\n"
    "  pull_request:\n"
    "    types: [opened, synchronize, reopened]\n"
    "\npermissions:\n"
)
FULL_MATRIX_NAMES = {"changes": "changes",
                     "end-to-end-part": "full-matrix end-to-end part ${{ matrix.part }} of 4",
                     "end-to-end": "full-matrix end-to-end",
                     "conformance": "full-matrix conformance"}
# CIN-3.18: the end-to-end cases run in four parallel parts; the last job, which keeps the name
# of the check, passes only when the four passed.
FULL_MATRIX_PARTS = (
    "    strategy:\n"
    "      fail-fast: false\n"
    "      matrix:\n"
    "        part: [1, 2, 3, 4]\n"
)
FULL_MATRIX_PART_COMMANDS = [
    "npm --prefix browser ci --no-audit --no-fund",
    'npm --prefix browser run full-matrix -- "--shard=${PART}/4"',
]
FULL_MATRIX_GATE = (
    "    needs: [changes, end-to-end-part]\n"
    "    if: ${{ !cancelled() && needs.changes.outputs.kind != 'text' }}\n"
)
ALWAYS_RUN = {"scope", "co-author", "issue-label", "language", "rule-coverage-issue",
              "spec-structure", "rule-coverage", "error-registry"}
CHANGES = "python3 scripts/ci/changed_paths.py"
UNLESS_TEXT = "    if: ${{ !cancelled() && needs.changes.outputs.kind != 'text' }}\n"
ONLY_FULL = ("    if: ${{ !cancelled() && needs.changes.outputs.kind != 'text' && "
             "needs.changes.outputs.kind != 'browser' }}\n")
RUN_SUMMARY = "python3 scripts/ci/ci_time.py --summary"
NIGHTLY = "python3 scripts/ci/ci_time.py --nightly"
TIMING_PERMISSIONS = "    permissions:\n      contents: read\n      actions: read\n"
PLAYWRIGHT_CONTAINER = (
    "mcr.microsoft.com/playwright:v1.66.0-noble"
    "@sha256:34fd38488e4367bb217f88795119f8f07eb2822ee8684d7f24d3430945319bbe"
)
IN_CONTAINER = (f"    container:\n      image: {PLAYWRIGHT_CONTAINER}\n"
                "      options: --user 1001\n")
END_TO_END = {
    kind: ["npm --prefix browser ci --no-audit --no-fund", f"npm --prefix browser run {kind}"]
    for kind in ("image", "interaction", "accessibility", "full-matrix")
}
END_TO_END_CONFIGURATION = "playwright test --config tests/end-to-end/playwright.config.ts"
UPLOAD_ARTIFACT = "actions/upload-artifact@cf430e030ddbb5b0abf93d22962f4752f3646cd9 # v7.0.2"
UPLOAD_IMAGES = (
    "      - if: ${{ failure() }}\n"
    f"        uses: {UPLOAD_ARTIFACT}\n"
    "        with:\n"
    "          name: image\n"
    "          path: target/end-to-end/**/*.png\n"
    "          retention-days: 7\n"
    "          if-no-files-found: ignore\n"
)
UPLOAD_PART_IMAGES = UPLOAD_IMAGES.replace("name: image\n",
                                           "name: image-part-${{ matrix.part }}\n")
RECIPES = {
    "rule-coverage-version": ["python3 scripts/ci/check_rule_coverage.py --version {{version}}"],
}


def workflow(name):
    return (WORKFLOWS / name).read_text(encoding="utf-8")


def jobs(text):
    """Return each job of a workflow, by its key, with the lines of its body."""
    body = text.split("\njobs:\n", 1)[1]
    found = {}
    for block in re.split(r"(?<=\n)(?=  [a-z][a-z0-9-]*:\n)", "\n" + body):
        header = re.match(r"\n?  ([a-z][a-z0-9-]*):\n", block)
        if header:
            found[header.group(1)] = block[header.end():]
    return found


def run_blocks(text):
    """Return the text of every `run:` of a workflow, one-line or block."""
    blocks = []
    lines = text.split("\n")
    for index, line in enumerate(lines):
        match = re.match(r"^(\s*(?:- )?)run: ?(.*)$", line)
        if not match:
            continue
        if match.group(2) not in ("|", ">"):
            blocks.append(match.group(2))
            continue
        key_column = len(match.group(1))
        following = []
        for next_line in lines[index + 1:]:
            if next_line.strip() and len(next_line) - len(next_line.lstrip()) <= key_column:
                break
            following.append(next_line)
        blocks.append("\n".join(following))
    return blocks


def job_key(body, key):
    """Tell whether a job body sets `key` at the level of the job, not of a step."""
    return re.search(rf"(^|\n)    {key}:", body) is not None


def recipes():
    """Return each recipe of the justfile, by name, with its command lines."""
    found = {}
    current = None
    for line in (ROOT / "justfile").read_text(encoding="utf-8").split("\n"):
        header = re.match(r"^([a-z][a-z0-9-]*)( [a-z]+)*:$", line)
        if header:
            current = header.group(1)
            found[current] = []
        elif current and line.startswith("    "):
            found[current].append(line.strip())
        elif line.strip() and not line.startswith(" "):
            current = None
    return found


def lint_of_crate(test_case, source):
    """Return the exit status and the output of clippy, as `lint` runs it, on a crate of
    `source`."""
    folder = tempfile.TemporaryDirectory()
    test_case.addCleanup(folder.cleanup)
    crate = os.path.join(folder.name, "crate")
    os.makedirs(os.path.join(crate, "src"))
    for name in ("clippy.toml", "rust-toolchain.toml"):
        shutil.copyfile(ROOT / name, os.path.join(crate, name))
    workspace = tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))["workspace"]
    lines = ["[package]", 'name = "boolean-fixture"',
             f'edition = "{workspace["package"]["edition"]}"', "", "[workspace]"]
    for group, lints in workspace["lints"].items():
        lines += ["", f"[lints.{group}]"]
        lines += [f"{name} = {toml_value(value)}" for name, value in lints.items()]
    with open(os.path.join(crate, "Cargo.toml"), "w", encoding="utf-8") as manifest:
        manifest.write("\n".join(lines) + "\n")
    with open(os.path.join(crate, "src", "lib.rs"), "w", encoding="utf-8") as library:
        library.write(source)
    environment = dict(os.environ, CARGO_TARGET_DIR=os.path.join(folder.name, "target"))
    result = subprocess.run(["cargo", "clippy", "--all-targets", "--quiet", "--", "-D", "warnings"],
                            cwd=crate, env=environment, capture_output=True, text=True, check=False)
    return result.returncode, result.stderr


def toml_value(value):
    """Return `value`, a string or a table of strings and integers, written as TOML."""
    if isinstance(value, dict):
        return "{ " + ", ".join(f"{key} = {toml_value(item)}" for key, item in value.items()) + " }"
    return json.dumps(value)


BOOLEAN_FIXTURE = """//! An invented crate.

/// A choice of {count} flags.
#[must_use]
pub fn choose({parameters}) -> u8 {{
    {body}
}}

/// A record of {count} flags.
pub struct Flags {{
{fields}
}}
"""


def boolean_fixture(count):
    """Return the source of a function with `count` boolean parameters and a type of `count`."""
    names = [f"flag_{index}" for index in range(count)]
    return BOOLEAN_FIXTURE.format(
        count=count, body=" + ".join(f"u8::from({name})" for name in names),
        parameters=", ".join(f"{name}: bool" for name in names),
        fields="\n".join(f"    /// Flag {index}.\n    pub {name}: bool,"
                          for index, name in enumerate(names)))


class BooleanLimitTest(unittest.TestCase):
    def test_eng_3_8_a_function_with_three_boolean_parameters_fails_lint(self):
        status, output = lint_of_crate(self, boolean_fixture(3))
        self.assertNotEqual(status, 0)
        self.assertIn("clippy::fn_params_excessive_bools", output)
        self.assertIn("clippy::struct_excessive_bools", output)

    def test_eng_3_8_two_booleans_pass_lint(self):
        self.assertEqual(lint_of_crate(self, boolean_fixture(2)), (0, ""))


class WorkflowsTest(unittest.TestCase):
    def test_cin_1_3_every_action_is_pinned_by_hash_and_approved(self):
        for name in LINTED_WORKFLOWS:
            for used in re.findall(r"uses: (.*)", workflow(name)):
                with self.subTest(workflow=name, action=used):
                    self.assertIn(used.strip(), APPROVED_ACTIONS)

    def test_cin_1_3_least_permissions_and_no_persisted_credentials(self):
        for name in ("ci.yml", "release.yml"):
            self.assertIn("\npermissions:\n  contents: read\n", workflow(name))
        guards = workflow("guards.yml")
        self.assertIn("\npermissions:\n  contents: read\n  issues: read\n"
                      "  pull-requests: read\n", guards)
        for name in LINTED_WORKFLOWS:
            text = workflow(name)
            self.assertEqual(text.count("uses: actions/checkout@"),
                             text.count("persist-credentials: false"))

    def test_cin_1_3_every_job_has_a_runner_and_a_time_limit(self):
        for name in LINTED_WORKFLOWS:
            for job, body in jobs(workflow(name)).items():
                with self.subTest(workflow=name, job=job):
                    self.assertRegex(body, r"\n    timeout-minutes: \d+\n")
                    if (name, job) not in MATRIX_RUNNERS:
                        self.assertIn("    runs-on: ubuntu-24.04\n", body)

    def test_cin_3_4_no_secret_but_the_automatic_token(self):
        for name in LINTED_WORKFLOWS:
            text = workflow(name)
            for secret in re.findall(r"secrets\.([A-Za-z_]+)", text):
                self.assertIn(secret, {"GITHUB_TOKEN"} | PREVIEW_SECRETS.get(name, set()))
            for block in run_blocks(text):
                self.assertNotIn("${{", block)

    def test_cin_1_4_ci_has_one_job_per_check_running_its_recipe(self):
        found = jobs(workflow("ci.yml"))
        self.assertEqual(list(found), ["changes"] + list(CHECKS) + ["fuzz", "platforms", "timing"])
        for check in CHECKS:
            with self.subTest(check=check):
                self.assertIn(f"    name: {check}\n", found[check])
                self.assertIn(f"just {check}", run_blocks(found[check]))
        platforms = found["platforms"]
        for runner in ("macos-15-intel", "macos-15", "windows-2025"):
            self.assertIn(runner, platforms)
        self.assertIn("cargo build --locked", platforms)
        self.assertIn("cargo test --locked --all-targets", platforms)

    def test_cin_1_4_cin_1_5_justfile_recipes_run_exactly_the_commands(self):
        found = recipes()
        for check, commands in CHECKS.items():
            with self.subTest(check=check):
                self.assertEqual(found[check], commands)
        check_lines = "\n".join(found["check"])
        positions = [check_lines.index(f'run "{check}"') for check in CHECKS]
        self.assertEqual(positions, sorted(positions))

    def test_eng_3_3_format_runs_prettier_with_its_svelte_plugin_over_the_browser_code(self):
        browser = ROOT / "browser"
        scripts = json.loads((browser / "package.json").read_text(encoding="utf-8"))["scripts"]
        self.assertEqual(scripts["format"], "prettier --check .")
        configuration = (browser / "prettier.config.js").read_text(encoding="utf-8")
        self.assertIn('plugins: ["prettier-plugin-svelte"]', configuration)
        ignored = (browser / ".prettierignore").read_text(encoding="utf-8").split("\n")
        for folder in ("src/", "scripts/", "tests/", "tests/components/"):
            with self.subTest(folder=folder):
                self.assertNotIn(folder, ignored)

    def test_cin_1_4_guards_have_one_job_per_check(self):
        found = jobs(workflow("guards.yml"))
        self.assertEqual(list(found), list(GUARDS) + ["timing"])
        for check, command in GUARDS.items():
            with self.subTest(check=check):
                self.assertIn(command, run_blocks(found[check]))

    def test_cin_1_4_rule_coverage_issue_reads_the_whole_history_with_the_token(self):
        body = jobs(workflow("guards.yml"))["rule-coverage-issue"]
        self.assertIn("          fetch-depth: 0\n", body)
        self.assertIn("          GITHUB_TOKEN: ${{ secrets.GITHUB_TOKEN }}\n", body)

    def test_cin_2_1_two_runs_of_advisories_never_overlap(self):
        text = workflow("advisories.yml")
        self.assertIn(ONE_AT_A_TIME + "\njobs:\n", text)
        self.assertNotIn("cancel-in-progress", text)

    def test_tst_1_1_the_release_gate_recipe_checks_a_version(self):
        found = recipes()
        for recipe, commands in RECIPES.items():
            with self.subTest(recipe=recipe):
                self.assertEqual(found[recipe], commands)
        self.assertNotIn("rule-coverage-version", "\n".join(found["check"]))

    def test_cin_3_7_red_main_opens_or_comments_an_issue(self):
        text = workflow("red-main.yml")
        self.assertIn("workflow_run:\n    workflows: [ci, storage-load, full-matrix]\n"
                      "    types: [completed]", text)
        for condition in ("(github.event.workflow_run.name == 'ci' && "
                          "github.event.workflow_run.event == 'push')",
                          "(github.event.workflow_run.name == 'storage-load' && "
                          "github.event.workflow_run.event == 'schedule')",
                          "(github.event.workflow_run.name == 'full-matrix' && "
                          "github.event.workflow_run.event == 'schedule')",
                          "github.event.workflow_run.head_branch == 'main'",
                          "github.event.workflow_run.conclusion == 'failure'"):
            self.assertIn(condition, text)
        self.assertIn("    permissions:\n      issues: write\n      actions: read\n", text)
        self.assertNotIn("actions/checkout", text)
        self.assertIn("main is red", text)
        self.assertIn("name: ci\n", workflow("ci.yml"))
        self.assertIn("name: full-matrix\n", workflow("full-matrix.yml"))

    def test_cin_4_1_cin_4_5_publish_attaches_to_the_release_of_the_maintainer(self):
        for path in sorted(WORKFLOWS.glob("*.yml")):
            for command in ("gh release create", "git tag", "git push"):
                with self.subTest(workflow=path.name, command=command):
                    self.assertFalse(command in path.read_text(encoding="utf-8"))
        publish = jobs(workflow("release.yml"))["publish"]
        positions = [publish.find(command) for command in ('gh release view "$GITHUB_REF_NAME"',
                     'gh release edit "$GITHUB_REF_NAME"', 'gh release upload "$GITHUB_REF_NAME"')]
        self.assertNotIn(-1, positions, publish)
        self.assertEqual(positions, sorted(positions))
        edit = publish[positions[1]:positions[2]]
        self.assertIn("--notes-file", edit)
        upload = publish[positions[2]:].split("\n", 1)[0]
        self.assertNotIn("--clobber", upload)

    def test_cin_3_8_pull_requests_cancel_superseded_runs_and_nothing_else_does(self):
        for path in sorted(WORKFLOWS.glob("*.yml")):
            text = path.read_text(encoding="utf-8")
            with self.subTest(workflow=path.name):
                if path.name in PULL_REQUEST_WORKFLOWS + BESIDE_CI_WORKFLOWS:
                    self.assertEqual(text.count("concurrency:"), 1)
                    self.assertIn(CONCURRENCY + "\njobs:\n", text)
                elif path.name in ONE_AT_A_TIME_WORKFLOWS:
                    self.assertEqual(text.count("concurrency:"), 1)
                    self.assertIn(ONE_AT_A_TIME + "\njobs:\n", text)
                    self.assertNotIn("cancel-in-progress", text)
                else:
                    self.assertNotIn("concurrency:", text)
                    self.assertNotIn("cancel-in-progress", text)

    def test_cin_3_9_the_first_job_reads_the_changed_paths(self):
        for name in PATH_WORKFLOWS + BESIDE_CI_WORKFLOWS:
            with self.subTest(workflow=name):
                found = jobs(workflow(name))
                self.assertEqual(list(found)[0], "changes")
                changes = found["changes"]
                self.assertIn(CHANGES, run_blocks(changes))
                self.assertIn("          fetch-depth: 0\n", changes)
                self.assertIn("    outputs:\n      kind: ${{ steps.kind.outputs.kind }}\n",
                              changes)
                self.assertFalse(job_key(changes, "needs"))
                self.assertFalse(job_key(changes, "if"))

    def test_cin_3_9_every_check_outside_the_list_needs_changes_and_skips_on_text(self):
        for name in PATH_WORKFLOWS + BESIDE_CI_WORKFLOWS:
            for job, body in jobs(workflow(name)).items():
                if job in ("changes", "timing"):
                    continue
                with self.subTest(workflow=name, job=job):
                    if job in ALWAYS_RUN:
                        self.assertFalse(job_key(body, "needs"))
                        self.assertFalse(job_key(body, "if"))
                        continue
                    self.assertRegex(body, r"\n    needs: (changes|\[changes, [a-z-]+\])\n")
                    self.assertIn(ONLY_FULL if job == "platforms" else UNLESS_TEXT, body)

    def test_cin_3_9_guards_always_run_in_full(self):
        found = jobs(workflow("guards.yml"))
        self.assertNotIn("changes", found)
        for job, body in found.items():
            if job != "timing":
                with self.subTest(job=job):
                    self.assertFalse(job_key(body, "needs"))
                    self.assertFalse(job_key(body, "if"))

    def test_cin_3_9_no_pull_request_workflow_filters_paths(self):
        for name in PULL_REQUEST_WORKFLOWS + BESIDE_CI_WORKFLOWS:
            with self.subTest(workflow=name):
                triggers = workflow(name).split("\non:\n", 1)[1].split("\njobs:\n", 1)[0]
                self.assertNotRegex(triggers, r"\n\s+paths(-ignore)?:")

    def test_cin_3_10_every_pull_request_workflow_ends_with_its_timing(self):
        for name in PULL_REQUEST_WORKFLOWS:
            with self.subTest(workflow=name):
                found = jobs(workflow(name))
                self.assertEqual(list(found)[-1], "timing")
                timing = found["timing"]
                others = ", ".join(job for job in found if job != "timing")
                self.assertIn(f"    needs: [{others}]\n    if: always()\n", timing)
                self.assertIn(TIMING_PERMISSIONS, timing)
                self.assertIn(RUN_SUMMARY, run_blocks(timing))
                self.assertIn("          GITHUB_TOKEN: ${{ secrets.GITHUB_TOKEN }}\n", timing)

    def test_cin_3_10_the_nightly_job_compares_the_medians_with_the_budgets(self):
        text = workflow("ci-time.yml")
        self.assertIn("\non:\n  schedule:\n    - cron: ", text)
        self.assertIn("\n  workflow_dispatch:\n", text)
        self.assertIn("\npermissions:\n  contents: read\n", text)
        [nightly] = jobs(text).values()
        self.assertIn("    permissions:\n      contents: read\n      actions: read\n"
                      "      issues: write\n", nightly)
        self.assertIn(NIGHTLY, run_blocks(nightly))
        self.assertIn("          GITHUB_TOKEN: ${{ secrets.GITHUB_TOKEN }}\n", nightly)

    def test_tst_2_5_cin_1_4_end_to_end_runs_each_check_in_the_pinned_container(self):
        found = jobs(workflow("end-to-end.yml"))
        self.assertEqual(list(found), ["changes", "image", "interaction", "accessibility",
                                       "timing"])
        found_recipes = recipes()
        for check in ("image", "interaction", "accessibility"):
            with self.subTest(check=check):
                body = found[check]
                self.assertIn(f"    name: {check}\n", body)
                self.assertIn(IN_CONTAINER, body)
                self.assertEqual(found_recipes[check], END_TO_END[check])
                self.assertEqual([block for block in run_blocks(body)], END_TO_END[check])
                self.assertNotIn(f'run "{check}"', "\n".join(found_recipes["check"]))

    def test_tst_2_5_cin_1_4_pull_requests_run_chromium_in_english(self):
        scripts = json.loads((ROOT / "browser" / "package.json").read_text(encoding="utf-8"))["scripts"]
        generate = "npm run generate && "
        for kind in ("image", "interaction", "accessibility", "full-matrix"):
            with self.subTest(kind=kind):
                self.assertTrue(scripts[kind].startswith(generate), scripts[kind])
        for kind in ("image", "interaction", "accessibility"):
            with self.subTest(kind=kind):
                script = scripts[kind].removeprefix(generate)
                self.assertTrue(script.startswith(END_TO_END_CONFIGURATION + " "))
                self.assertIn(f"--project '{kind}-chromium-*-en'", script)
                self.assertNotIn("--retries", script)
                self.assertEqual("--pass-with-no-tests" in script, kind == "image")
        self.assertEqual(scripts["full-matrix"].removeprefix(generate), END_TO_END_CONFIGURATION)

    def test_tst_2_5_image_comparison_is_exact_and_nothing_is_retried(self):
        configuration = (ROOT / "browser" / "tests" / "end-to-end" /
                         "playwright.config.ts").read_text(encoding="utf-8")
        for setting in ("retries: 0", "forbidOnly: true", 'updateSnapshots: "none"',
                        "maxDiffPixels: 0", "threshold: 0"):
            with self.subTest(setting=setting):
                self.assertIn(setting, configuration)
        matrix = (ROOT / "browser" / "tests" / "end-to-end" / "matrix.ts").read_text(
            encoding="utf-8")
        for name in ('"chromium"', '"firefox"', '"webkit"', '"light"', '"dark"',
                     '"high-contrast"', '"forced-colors"', '"en"', '"es"'):
            with self.subTest(name=name):
                self.assertIn(name, matrix)

    def test_tst_2_7_image_uploads_what_it_drew_only_when_it_fails(self):
        image = jobs(workflow("end-to-end.yml"))["image"]
        self.assertTrue(image.endswith(UPLOAD_IMAGES), image)
        self.assertEqual(image.count("upload-artifact"), 1)
        self.assertIn(UPLOAD_ARTIFACT, APPROVED_ACTIONS)
        self.assertRegex(UPLOAD_ARTIFACT, r"@[0-9a-f]{40} # v")

    def test_tst_2_7_the_images_drawn_and_the_differences_go_to_the_folder_uploaded(self):
        configuration = (ROOT / "browser" / "tests" / "end-to-end" /
                         "playwright.config.ts").read_text(encoding="utf-8")
        self.assertIn('new URL("../../../target/end-to-end", import.meta.url)', configuration)
        self.assertIn("outputDir: resultsFolder", configuration)

    def test_tst_2_7_no_other_job_uploads_anything(self):
        for name in ("end-to-end.yml", "full-matrix.yml"):
            for job, body in jobs(workflow(name)).items():
                uploads = {("end-to-end.yml", "image"): UPLOAD_IMAGES,
                           ("full-matrix.yml", "end-to-end-part"): UPLOAD_PART_IMAGES}
                if (name, job) in uploads:
                    with self.subTest(workflow=name, job=job):
                        self.assertTrue(body.endswith(uploads[(name, job)]), body)
                        self.assertEqual(body.count("upload-artifact"), 1)
                    continue
                with self.subTest(workflow=name, job=job):
                    self.assertNotIn("upload-artifact", body)

    def test_tst_2_5_cin_2_1_full_matrix_runs_every_case_nightly_in_the_pinned_container(self):
        text = workflow("full-matrix.yml")
        self.assertIn("\non:\n  schedule:\n    - cron: ", text)
        self.assertIn("\n  workflow_dispatch:\n", text)
        self.assertIn("\npermissions:\n  contents: read\n", text)
        found = jobs(text)
        self.assertEqual(list(found), ["changes", "end-to-end-part", "end-to-end", "conformance"])
        self.assertIn(IN_CONTAINER, found["end-to-end-part"])
        self.assertEqual(recipes()["full-matrix"], END_TO_END["full-matrix"])
        self.assertEqual(run_blocks(found["end-to-end-part"]), FULL_MATRIX_PART_COMMANDS)
        self.assertIn("conformance/run --check", run_blocks(found["conformance"]))
        self.assertIn('conformance/run "${case}"', "\n".join(run_blocks(found["conformance"])))

    def test_cin_3_12_full_matrix_also_runs_on_every_push_to_a_pull_request(self):
        text = workflow("full-matrix.yml")
        self.assertIn(FULL_MATRIX_TRIGGERS, text)
        triggers = text.split("\non:\n", 1)[1].split("\npermissions:\n", 1)[0]
        self.assertNotRegex(triggers, r"\n\s+(branches|paths)(-ignore)?:")
        self.assertNotIn("\n  push:", triggers)

    def test_cin_3_12_the_matrix_skips_on_text_and_runs_in_full_otherwise(self):
        found = jobs(workflow("full-matrix.yml"))
        self.assertEqual(list(found)[0], "changes")
        self.assertIn(CHANGES, run_blocks(found["changes"]))
        self.assertFalse(job_key(found["changes"], "if"))
        for job in ("end-to-end-part", "end-to-end", "conformance"):
            with self.subTest(job=job):
                body = found[job]
                needs = FULL_MATRIX_GATE if job == "end-to-end" else "    needs: changes\n" + UNLESS_TEXT
                self.assertIn(needs, body)
                self.assertEqual(len(re.findall(r"(^|\n)\s+(- )?if:", body)),
                                 2 if job == "end-to-end-part" else 1)
                self.assertNotIn("event_name", body)
        for event in ("schedule", "workflow_dispatch"):
            with self.subTest(event=event):
                self.assertEqual(changed_paths.kind_of_change(event, ["spec/02-principles.md"]),
                                 changed_paths.FULL)

    def test_cin_3_18_the_end_to_end_matrix_runs_in_four_parts_and_one_last_job(self):
        found = jobs(workflow("full-matrix.yml"))
        part = found["end-to-end-part"]
        self.assertIn(FULL_MATRIX_PARTS, part)
        self.assertEqual(part.count("--shard="), 1)
        self.assertIn('"--shard=${PART}/4"', run_blocks(part)[1])
        self.assertIn("          PART: ${{ matrix.part }}\n", part)
        self.assertIn("    timeout-minutes: 60\n", part)
        self.assertNotIn("--grep", part)
        self.assertNotIn("--project", part)
        last = found["end-to-end"]
        self.assertIn("    name: full-matrix end-to-end\n" + FULL_MATRIX_GATE, last)
        self.assertEqual(run_blocks(last), ['test "${PARTS}" = success'])
        self.assertIn("          PARTS: ${{ needs.end-to-end-part.result }}\n", last)
        self.assertNotIn("container:", last)

    def test_cin_3_12_cin_3_8_a_push_cancels_the_run_of_the_earlier_commit_only_on_a_pull_request(
            self):
        text = workflow("full-matrix.yml")
        self.assertEqual(text.count("concurrency:"), 1)
        self.assertEqual(text.count("cancel-in-progress:"), 1)
        self.assertIn(CONCURRENCY + "\njobs:\n", text)

    def test_cin_3_12_the_checks_a_person_sees_differ_from_those_of_ci(self):
        found = jobs(workflow("full-matrix.yml"))
        self.assertEqual(list(found), list(FULL_MATRIX_NAMES))
        others = set()
        for name in PULL_REQUEST_WORKFLOWS:
            for body in jobs(workflow(name)).values():
                others.update(re.findall(r"(?:^|\n)    name: (.+)\n", body))
        for job, name in FULL_MATRIX_NAMES.items():
            with self.subTest(job=job):
                self.assertIn(f"    name: {name}\n", found[job])
                if job != "changes":
                    self.assertNotIn(name, others)

    def test_cin_3_12_cin_3_7_a_failure_on_a_pull_request_opens_no_red_main_issue(self):
        text = workflow("red-main.yml")
        condition = text.split("    if: >-\n", 1)[1].split("\n    runs-on:", 1)[0]
        self.assertEqual(condition.count("'full-matrix'"), 1)
        self.assertIn("(github.event.workflow_run.name == 'full-matrix' && "
                      "github.event.workflow_run.event == 'schedule')", condition)
        self.assertIn("github.event.workflow_run.head_branch == 'main'", condition)
        self.assertNotIn("pull_request", condition)
        self.assertNotIn("||\n      github.event.workflow_run.head_branch", condition)

    def test_cin_3_12_cin_1_3_least_permissions_pinned_actions_and_no_secret(self):
        text = workflow("full-matrix.yml")
        self.assertIn("\npermissions:\n  contents: read\n\n", text)
        self.assertEqual(text.count("permissions:"), 1)
        self.assertNotIn("secrets.", text)
        for action in re.findall(r"uses: (.+)", text):
            with self.subTest(action=action):
                self.assertIn(action, APPROVED_ACTIONS)
        self.assertEqual(text.count("persist-credentials: false"), text.count("actions/checkout@"))

    def test_cin_1_4_dependencies_audits_the_npm_lock_file_on_every_pull_request(self):
        commands = recipes()["dependencies"]
        self.assertIn("cargo deny --log-level error check", commands)
        self.assertIn("npm --prefix browser audit --package-lock-only --audit-level=low",
                      commands)
        body = jobs(workflow("ci.yml"))["dependencies"]
        self.assertIn(UNLESS_TEXT, body)
        self.assertIn("just dependencies", run_blocks(body))

    def test_cin_2_1_advisories_runs_daily_against_main_and_only_writes_issues(self):
        text = workflow("advisories.yml")
        self.assertIn("\non:\n  schedule:\n    - cron: ", text)
        self.assertRegex(text, r'\n    - cron: "\d+ \d+ \* \* \*"\n')
        self.assertIn("\n  workflow_dispatch:\n", text)
        self.assertIn("\npermissions:\n  contents: read\n", text)
        self.assertNotIn("pull_request", text)
        found = jobs(text)
        self.assertEqual(list(found), ["advisories"])
        body = found["advisories"]
        self.assertIn("    if: ${{ github.ref == 'refs/heads/main' }}\n", body)
        self.assertIn("    permissions:\n      contents: read\n      issues: write\n", body)
        self.assertIn("python3 scripts/ci/advisories.py", run_blocks(body))
        self.assertIn("cargo install --locked cargo-deny --version 0.22.3", run_blocks(body))
        self.assertIn("          GITHUB_TOKEN: ${{ secrets.GITHUB_TOKEN }}\n", body)

    def test_cin_3_4_cin_3_6_the_pull_request_builds_the_preview_without_any_secret(self):
        found = jobs(workflow("preview.yml"))
        self.assertEqual(list(found), ["changes", "preview", "timing"])
        body = found["preview"]
        self.assertNotIn("secrets.", body)
        self.assertIn(UNLESS_TEXT, body)
        self.assertEqual(run_blocks(body)[-1], "npx vite build --config preview/vite.config.ts")
        self.assertIn(f"      - uses: {UPLOAD_ARTIFACT}\n        with:\n          name: preview\n"
                      "          path: target/preview/\n", body)

    def test_cin_3_6_main_publishes_the_artifact_as_pr_n_and_runs_nothing_of_the_pull_request(self):
        text = workflow("preview-publish.yml")
        self.assertIn("\non:\n  workflow_run:\n    workflows: [preview]\n    types: [completed]\n"
                      "  pull_request_target:\n    types: [closed]\n\npermissions: {}\n", text)
        for absent in ("actions/checkout", "npm ", "pull_request.head", "head_ref", "cache"):
            self.assertNotIn(absent, text)
        found = jobs(text)
        self.assertEqual(list(found), ["publish", "remove"])
        self.assertIn("    permissions:\n      actions: read\n      pull-requests: write\n",
                      found["publish"])
        publish = "\n".join(run_blocks(found["publish"]))
        steps = ['map(select(.name == "preview"', NO_PREVIEW_SECRET,
                 "npx --yes wrangler@4.173.1 pages deploy preview --project-name ceyx-preview",
                 '--branch "pr-${NUMBER}"', "issues/comments/${comment}"]
        positions = [publish.find(step) for step in steps]
        self.assertNotIn(-1, positions)
        self.assertEqual(positions, sorted(positions))
        remove = "\n".join(run_blocks(found["remove"]))
        for step in ("select(.deployment_trigger.metadata.branch == $branch)", "--request DELETE"):
            self.assertIn(step, remove)

    def test_cin_3_6_without_the_secrets_of_the_environment_nothing_is_published(self):
        for job, body in jobs(workflow("preview-publish.yml")).items():
            with self.subTest(job=job):
                self.assertIn("    environment: preview\n", body)
                self.assertIn(NO_PREVIEW_SECRET, body)
                self.assertIn("GITHUB_STEP_SUMMARY", body)

    def test_cin_3_6_the_preview_is_an_empty_document_until_the_shell_mounts_a_screen(self):
        preview = ROOT / "browser" / "preview"
        document = (preview / "index.html").read_text(encoding="utf-8")
        self.assertIn('<script type="module" src="./main.ts"></script>', document)
        self.assertIn("<body></body>", document)
        entry = (preview / "main.ts").read_text(encoding="utf-8")
        self.assertIn('import "../src/main";', entry)
        self.assertIn("new ServerCalls(testServerPorts())", entry)


FUZZ = ROOT / "fuzz"
FUZZ_INSTALL = "cargo install --locked cargo-fuzz --version 0.13.2"
FUZZ_CACHE = "          path: ~/.cargo/bin/cargo-fuzz\n          key: ${{ runner.os }}-cargo-fuzz-0.13.2\n"
PLANTED_PANIC = """//! An invented parser with a planted panic.
#![no_main]

libfuzzer_sys::fuzz_target!(|input: &[u8]| {
    if let [b'c', rest @ ..] = input
        && let [b'e', rest @ ..] = rest
        && let [b'y', rest @ ..] = rest
        && let [b'x', ..] = rest
    {
        panic!("planted");
    }
});
"""
NO_PANIC = """//! An invented parser that reads nothing.
#![no_main]

libfuzzer_sys::fuzz_target!(|input: &[u8]| {
    let _ = input.len();
});
"""
FIXTURE_MANIFEST = """[package]
name = "ceyx-fuzz-fixture"
version = "0.1.0"
edition = "2024"
publish = false

[package.metadata]
cargo-fuzz = true

[workspace]

[dependencies]
libfuzzer-sys = "=0.4.13"

[[bin]]
name = "planted_panic"
path = "targets/planted_panic.rs"
test = false
doc = false
bench = false
"""


def fuzz_runner():
    """Return the module `fuzz/run.py`."""
    specification = importlib.util.spec_from_file_location("fuzz_run", FUZZ / "run.py")
    module = importlib.util.module_from_spec(specification)
    specification.loader.exec_module(module)
    return module


def git(folder, *arguments):
    """Run git in `folder` with an invented author."""
    subprocess.run(["git", "-c", "user.name=Fixture", "-c", "user.email=fixture@example.com",
                    *arguments], cwd=folder, check=True, capture_output=True)


class FuzzFixture:
    """A repository of one invented fuzz target, `planted_panic`, with the lock file of `fuzz/`
    narrowed to `libfuzzer-sys`; its base branch `main` is `origin/main`."""

    def __init__(self):
        self.folder = tempfile.TemporaryDirectory()
        self.root = pathlib.Path(self.folder.name)
        self.fuzz = self.root / "fuzz"
        (self.fuzz / "targets").mkdir(parents=True)
        (self.fuzz / "corpus" / "planted_panic").mkdir(parents=True)
        (self.fuzz / "corpus" / "planted_panic" / "seed").write_text("seed", encoding="utf-8")
        (self.fuzz / "Cargo.toml").write_text(FIXTURE_MANIFEST, encoding="utf-8")
        (self.fuzz / "targets.toml").write_text(
            '[targets.planted_panic]\npaths = ["crates/parser/src/lib.rs"]\n', encoding="utf-8")
        shutil.copyfile(ROOT / "rust-toolchain.toml", self.root / "rust-toolchain.toml")
        shutil.copyfile(FUZZ / "Cargo.lock", self.fuzz / "Cargo.lock")
        self.write(NO_PANIC)
        subprocess.run(["cargo", "metadata", "--format-version", "1", "--manifest-path",
                        str(self.fuzz / "Cargo.toml")], cwd=self.root, check=True,
                       capture_output=True)
        git(self.root, "init", "--quiet", "--initial-branch", "main")
        git(self.root, "add", ".")
        git(self.root, "commit", "--quiet", "-m", "base")
        git(self.root, "update-ref", "refs/remotes/origin/main", "HEAD")

    def write(self, source):
        """Write the target with `source`."""
        (self.fuzz / "targets" / "planted_panic.rs").write_text(source, encoding="utf-8")

    def commit(self, source):
        """Write the target with `source` and commit it after the base branch."""
        self.write(source)
        git(self.root, "commit", "--quiet", "--all", "-m", "change")

    def run(self, *arguments):
        """Run `fuzz/run.py` on the fixture; return its exit status and its output."""
        result = subprocess.run([sys.executable, str(FUZZ / "run.py"), *arguments, "--fuzz-dir",
                                 str(self.fuzz)], cwd=self.root, capture_output=True, text=True,
                                check=False)
        return result.returncode, result.stdout + result.stderr


class FuzzTest(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.fixture = FuzzFixture()

    @classmethod
    def tearDownClass(cls):
        cls.fixture.folder.cleanup()

    def test_tst_2_5_cin_2_1_a_planted_panic_fails_garbage(self):
        self.fixture.write(PLANTED_PANIC)
        status, output = self.fixture.run("all", "60")
        self.assertNotEqual(status, 0, output)
        self.assertIn("FAIL  planted_panic", output)
        self.assertIn("planted", output)
        self.assertRegex(output, r"input crash-[0-9a-f]+ \(base64\): Y2V5e")

    def test_tst_2_5_cin_1_4_a_planted_panic_in_a_changed_target_fails_fuzz(self):
        self.fixture.commit(PLANTED_PANIC)
        status, output = self.fixture.run("changed", "main")
        self.assertNotEqual(status, 0, output)
        self.assertIn("FAIL  planted_panic", output)
        self.assertRegex(output, r"input crash-[0-9a-f]+ \(base64\): Y2V5e")

    def test_tst_2_5_cin_2_1_a_target_without_a_crash_passes_and_writes_no_corpus(self):
        self.fixture.write(NO_PANIC)
        status, output = self.fixture.run("all", "2")
        self.assertEqual((status, output), (0, "ok    planted_panic\n"))
        corpus = self.fixture.fuzz / "corpus" / "planted_panic"
        self.assertEqual([path.name for path in corpus.iterdir()], ["seed"])

    def test_cin_1_4_outside_a_pull_request_fuzz_runs_nothing(self):
        self.assertEqual(self.fixture.run("changed", ""), (0, "ok    fuzz: no target to run\n"))

    def test_cin_1_4_a_pull_request_runs_the_targets_of_the_paths_it_changes(self):
        runner = fuzz_runner()
        targets = runner.read_targets(FUZZ)
        self.assertEqual(runner.PULL_REQUEST_SECONDS, 300)
        cases = [
            (["crates/storage/src/store/xml_reader.rs"], ["s3_store_list"]),
            (["crates/images/src/typeface/woff2.rs"], ["check_typeface_file"]),
            (["fuzz/targets/clean_logo.rs", "fuzz/corpus/request_cookie/session"],
             ["request_cookie", "clean_logo"]),
            (["fuzz/Cargo.lock"], list(targets)),
            (["README.md", "crates/storage/src/store/s3_store_list.rs"], []),
            (["crates/contracts/src/document/read.rs"],
             ["read_document", "json_web_key_set_read", "verify_compact_jws"]),
        ]
        for changed, expected in cases:
            with self.subTest(changed=changed):
                self.assertEqual(runner.selected(targets, changed), expected)

    def test_tst_2_5_every_target_has_its_function_file_corpus_and_paths(self):
        targets = fuzz_runner().read_targets(FUZZ)
        manifest = tomllib.loads((FUZZ / "Cargo.toml").read_text(encoding="utf-8"))
        bins = {entry["name"]: entry["path"] for entry in manifest["bin"]}
        self.assertEqual(sorted(bins), sorted(targets))
        self.assertGreaterEqual(len(targets), 10)
        for name, paths in targets.items():
            with self.subTest(target=name):
                self.assertEqual(bins[name], f"targets/{name}.rs")
                self.assertTrue((FUZZ / bins[name]).is_file())
                self.assertTrue(any((FUZZ / "corpus" / name).iterdir()))
                for path in paths:
                    self.assertTrue((ROOT / path).exists(), path)
        self.assertEqual(sorted(path.name for path in (FUZZ / "corpus").iterdir()), sorted(targets))

    def test_tst_2_5_libfuzzer_sys_is_declared_only_in_fuzz_outside_the_workspace(self):
        manifest = tomllib.loads((FUZZ / "Cargo.toml").read_text(encoding="utf-8"))
        self.assertEqual(manifest["dependencies"]["libfuzzer-sys"], "=0.4.13")
        self.assertEqual(manifest["workspace"], {})
        self.assertTrue((FUZZ / "Cargo.lock").is_file())
        workspace = tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))["workspace"]
        self.assertEqual(workspace["members"], ["crates/*"])
        for path in [ROOT / "Cargo.toml", *sorted((ROOT / "crates").glob("*/Cargo.toml"))]:
            with self.subTest(manifest=str(path.relative_to(ROOT))):
                self.assertNotIn("libfuzzer", path.read_text(encoding="utf-8"))

    def test_cin_1_4_fuzz_runs_its_recipe_against_the_base_branch_with_cargo_fuzz_pinned(self):
        body = jobs(workflow("ci.yml"))["fuzz"]
        self.assertIn("    name: fuzz\n", body)
        self.assertIn(UNLESS_TEXT, body)
        self.assertIn("          fetch-depth: 0\n", body)
        self.assertIn(FUZZ_CACHE, body)
        self.assertEqual(run_blocks(body)[-2:], [FUZZ_INSTALL, 'just fuzz "${GITHUB_BASE_REF}"'])
        self.assertIn(FUZZ_INSTALL, run_blocks(jobs(workflow("ci.yml"))["ci-scripts"]))
        found = recipes()
        self.assertEqual(found["fuzz"], ['python3 fuzz/run.py changed "{{base}}"'])
        self.assertNotIn('run "fuzz"', "\n".join(found["check"]))

    def test_cin_2_1_garbage_runs_every_target_nightly_for_30_minutes_in_all(self):
        text = workflow("garbage.yml")
        self.assertIn("\non:\n  schedule:\n    - cron: ", text)
        self.assertRegex(text, r'\n    - cron: "\d+ \d+ \* \* \*"\n')
        self.assertIn("\n  workflow_dispatch:\n", text)
        self.assertIn("\npermissions:\n  contents: read\n", text)
        self.assertNotIn("pull_request", text)
        found = jobs(text)
        self.assertEqual(list(found), ["garbage"])
        self.assertIn(FUZZ_CACHE, found["garbage"])
        self.assertEqual(run_blocks(found["garbage"])[-2:], [FUZZ_INSTALL, "just garbage"])
        self.assertEqual(recipes()["garbage"], ["python3 fuzz/run.py all 1800"])
        self.assertNotIn('run "garbage"', "\n".join(recipes()["check"]))


if __name__ == "__main__":
    unittest.main()
