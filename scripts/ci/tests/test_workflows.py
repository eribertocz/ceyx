"""Tests of the workflow files and the `justfile` (CIN-1.3, CIN-1.4, CIN-1.5, CIN-3.4, CIN-3.6,
CIN-3.7, CIN-2.1, CIN-3.8, CIN-3.9, CIN-3.10, CIN-3.12 to CIN-3.17, CIN-3.19, TST-2.5, TST-2.7,
TST-1.9, ENG-5.8; testing-and-ci.md test cases 29 to 32), of the fuzz
targets and their runner `fuzz/run.py` (TST-2.5 kind 15; the checks `fuzz` and `garbage`), and
of the limit of booleans of `lint` (ENG-3.8; standards.md test case 15), and of `lint` and `types`
over the browser application (ENG-1.2, ENG-3.3, ENG-3.11; standards.md test case 1).

The workflows are read as text with the standard library: every job, every action, every
permission and every secret. The limit of booleans is proven by running clippy, with the
`clippy.toml`, the toolchain and the lints of the workspace, on an invented crate, so these
tests need the Rust toolchain, which the job `ci-scripts` installs. The fuzz checks are proven
by running `fuzz/run.py` on an invented target with a planted panic, so these tests also need
`cargo-fuzz`, which the job `ci-scripts` installs too. The checks of the browser application are proven by
running them on an invented one, with the packages of its lock file.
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
import types
import unittest

from scripts.ci.tests.support import SCRIPTS

import changed_paths
import ci_time
import nightly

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
             "npm --prefix browser ci --no-audit --no-fund", "npm --prefix browser run lint",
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
        "python3 scripts/ci/check_palette.py",
        "node browser/scripts/check-design-literals.mjs browser/src",
    ],
    "rule-coverage": ["python3 scripts/ci/check_rule_coverage.py --tests"],
    "error-registry": ["cargo test --locked -p ceyx-contracts --lib error::tests::"],
    "texts": ["python3 scripts/ci/check_texts.py"],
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
MATRIX_RUNNERS = {("ci.yml", "platforms"), ("full-matrix.yml", "platforms"),
                  ("release.yml", "build")}
LINTED_WORKFLOWS = tuple(sorted(path.name for path in WORKFLOWS.glob("*.yml")))
# CIN-3.17: the checks of CIN-1.4 that were each in a workflow of their own, now jobs of `ci`.
FORMER_WORKFLOWS = ("conformance.yml", "contracts.yml", "end-to-end.yml", "guards.yml",
                    "preview.yml", "security.yml")
PREVIEW_SECRETS = {"preview-publish.yml": {"CLOUDFLARE_API_TOKEN", "CLOUDFLARE_ACCOUNT_ID"}}
NO_PREVIEW_SECRET = '[ -z "${CLOUDFLARE_API_TOKEN}" ] || [ -z "${CLOUDFLARE_ACCOUNT_ID}" ]'
# CIN-3.17: one group for the whole repository; a run in progress is never cancelled.
ONE_GROUP = "concurrency:\n  group: ${{ github.repository }}\n  cancel-in-progress: false\n"
CONCURRENCY = "\n" + ONE_GROUP
# CIN-3.17: a measurement of one to two hours never holds the checks of a pull request.
STORAGE_LOAD_CONCURRENCY = CONCURRENCY.replace("${{ github.repository }}", "storage-load")
# CIN-3.17: only `ci` has two groups; a run for a branch `spec/` is in `specification`.
CI_CONCURRENCY = CONCURRENCY.replace(
    "${{ github.repository }}",
    "${{ startsWith(github.head_ref, 'spec/') && 'specification' || github.repository }}")
JOB_CONCURRENCY = "".join(f"    {line}\n" for line in ONE_GROUP.splitlines())
# These run on the end of another run: each is in the group through its job, so that a run whose
# job does not run takes no place in the wait.
JOB_CONCURRENCY_WORKFLOWS = {"red-main.yml": ["red-main"],
                             "outage.yml": ["outage"]}
# CIN-3.19: the two workflows outside the group of CIN-3.17, each in a group of its own.
PREVIEW_CONCURRENCY = CONCURRENCY.replace("${{ github.repository }}", "preview-publish")
# CIN-3.17: an edit of the description never waits for a run nor takes the place of one.
DESCRIPTION = "description.yml"
DESCRIPTION_HEAD = ("\non:\n  pull_request:\n    types: [edited]\n\n"
                    "permissions:\n  contents: read\n\n"
                    "concurrency:\n  group: description-${{ github.event.pull_request.number }}\n"
                    "  cancel-in-progress: false\n\njobs:\n")
DESCRIPTION_CONCURRENCY = CONCURRENCY.replace(
    "${{ github.repository }}", "description-${{ github.event.pull_request.number }}")
DESCRIPTION_CHECKS = ["scope", "issue-label", "language", "rule-coverage-issue"]
REQUEUE = "requeue.yml"
REQUEUE_HEAD = ("\non:\n  workflow_run:\n    workflows: [ci, release]\n    types: [completed]\n\n"
                "permissions:\n  actions: write\n\n"
                "concurrency:\n  group: requeue\n  cancel-in-progress: true\n\njobs:\n")
FULL_MATRIX_TRIGGERS = (
    "\non:\n"
    "  schedule:\n"
    '    - cron: "41 2 * * *"\n'
    "  workflow_dispatch:\n"
    "\npermissions:\n"
)
# CIN-3.13: the checks that run beside the full matrix, which waits for every other one.
BESIDE_FULL_MATRIX = {"security", "coverage", "fuzz", "test", "platforms"}
# CIN-3.13: the jobs of `ci` that wait for the other checks; CIN-3.18: the end-to-end leg runs in
# eight parts, and one last job keeps the name of the check.
FULL_MATRIX_LEGS = {"full-matrix-end-to-end-part":
                    "full-matrix end-to-end part ${{ matrix.part }} of 8",
                    "full-matrix-conformance": "full-matrix conformance"}
FULL_MATRIX_JOBS = ["full-matrix-end-to-end-part", "full-matrix-end-to-end",
                    "full-matrix-conformance"]
CI_TRIGGERS = ("\non:\n  pull_request:\n    types: [opened, synchronize, reopened]\n"
               "  push:\n    branches: [main]\n\npermissions:\n")
OTHER_CHECKS = ["contracts", "conformance", "security", "image", "interaction", "accessibility",
                "speed-budgets"]
GUARD_PERMISSIONS = ("    permissions:\n      contents: read\n      issues: read\n"
                     "      pull-requests: read\n")
PREVIEW_IF = ("    if: ${{ !cancelled() && needs.changes.outputs.kind != 'text' && "
              "github.event_name == 'pull_request' }}\n")
FULL_MATRIX_IF = ("    if: ${{ !cancelled() && github.event_name == 'pull_request' && "
                  "needs.changes.outputs.kind != 'text' && !contains(needs.*.result, 'failure') && "
                  "!contains(needs.*.result, 'cancelled') }}\n")
NIGHTLY_WORKFLOWS = {"full-matrix.yml": ["end-to-end-part", "end-to-end", "conformance",
                                         "platforms", "speed-absolute"],
                     "garbage.yml": ["garbage"],
                     "storage-load.yml": ["storage-load", "session-load", "library-load", "records",
                                          "chaos", "browser-speed", "upgrade"]}
# CIN-3.9, CIN-3.16: the server on macOS at night only, unless a push of the commit passed it.
PLATFORMS_AT_NIGHT = ("    needs: previous\n    if: ${{ github.event_name == 'schedule' && "
                      "needs.previous.outputs.passed != 'true' }}\n")
MACOS_AT_NIGHT = ("      - if: ${{ !cancelled() && runner.os == 'macOS' && "
                  "needs.previous.outputs.macos_passed != 'true' }}\n")
AFTER_PREVIOUS = "    needs: previous\n    if: ${{ needs.previous.outputs.passed != 'true' }}\n"
WATCH_IF = ("    needs: previous\n    if: ${{ github.event_name == 'schedule' && "
            "needs.previous.outputs.passed != 'true' }}\n")
CARGO_PATHS = ("          path: |\n            ~/.cargo/registry/index\n"
               "            ~/.cargo/registry/cache\n            ~/.cargo/git/db\n")
NPM_CACHE = ("          path: ~/.npm\n          key: ${{ runner.os }}-${{ runner.arch }}-npm-"
             "${{ hashFiles('browser/package-lock.json') }}\n")
# CIN-3.14: the jobs of `ci` that build with Cargo or install with npm, by the cache they restore.
CARGO_JOBS = {"lint": "Cargo.lock", "test": "Cargo.lock", "dependencies": "Cargo.lock",
              "coverage": "Cargo.lock", "dependency-graph": "Cargo.lock",
              "error-registry": "Cargo.lock", "ci-scripts": "Cargo.lock', 'fuzz/Cargo.lock', 'perf/Cargo.lock",
              "fuzz": "fuzz/Cargo.lock", "platforms": "Cargo.lock', 'perf/Cargo.lock", "conformance": "Cargo.lock",
              "security": "Cargo.lock", "speed-budgets": "Cargo.lock', 'perf/Cargo.lock"}
NPM_JOBS = ("format", "lint", "test", "coverage", "types", "size-budget", "image", "interaction",
            "accessibility", "preview", "full-matrix-end-to-end-part")
# CIN-3.18: the end-to-end cases run in eight parallel parts; the last job, which keeps the name
# of the check, passes only when the eight passed.
FULL_MATRIX_PARTS = (
    "    strategy:\n"
    "      fail-fast: false\n"
    "      matrix:\n"
    "        part: [1, 2, 3, 4, 5, 6, 7, 8]\n"
)
FULL_MATRIX_PART_COMMANDS = [
    "npm --prefix browser ci --no-audit --no-fund",
    'npm --prefix browser run full-matrix -- "--shard=${PART}/8"',
]
FULL_MATRIX_GATE = (
    "    needs: [previous, end-to-end-part]\n"
    "    if: ${{ !cancelled() && needs.previous.outputs.passed != 'true' }}\n"
)
CI_FULL_MATRIX_GATE = (
    "    needs: [changes, full-matrix-end-to-end-part]\n"
    "    if: ${{ !cancelled() && github.event_name == 'pull_request' && "
    "needs.changes.outputs.kind != 'text' }}\n"
)
# CIN-3.9: for the kind `text` each check is a step of `changes`; its own job runs unless that step
# is known to have passed, since a skipped job counts as passed.
IN_TEXT = "steps.kind.outputs.kind == 'text'"
JOB_IF = ("    needs: changes\n"
          "    if: ${{{{ always() && {event} && needs.changes.outputs.{check} != 'success' }}}}\n")
# CIN-3.17: no other job runs on a push whose tree passed in a pull request.
NOT_PASSED = "needs.changes.outputs.passed != 'true'"
ALWAYS_RUN = {"scope", "co-author", "issue-label", "language", "rule-coverage-issue",
              "spec-structure", "rule-coverage", "error-registry"}
CHANGES = "python3 scripts/ci/changed_paths.py"
UNLESS_TEXT = ("    if: ${{ !cancelled() && needs.changes.outputs.kind != 'text' && "
               f"{NOT_PASSED} }}}}\n")
ONLY_FULL = ("    if: ${{ !cancelled() && needs.changes.outputs.kind != 'text' && "
             f"needs.changes.outputs.kind != 'browser' && {NOT_PASSED} }}}}\n")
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
# TST-2.5 kind 16: a job of the nightly workflow `storage-load`, by its recipe.
UPGRADE = ["python3 conformance/upgrade/build.py target/upgrade",
           "python3 -m unittest discover -s conformance/upgrade -t ."]
# TST-2.5 kinds 3 to 5: one step of the job `security` runs every case of its folder.
SECURITY_CASES = "python -m unittest discover -s conformance/security -t ."
SECURITY_CHECKS = {
    "isolation": "test_isolation.py",
    "silence": "test_silence.py",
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


RECIPE = re.compile(r"^([a-z][a-z0-9-]*)(?: [a-z]+)*:((?: [a-z][a-z0-9-]*)*)$")
# The one recipe another may need first, and those that may.
LABORATORY = "laboratory"
AFTER_LABORATORY = {"test", "coverage", "format", "lint"}


def justfile():
    return (ROOT / "justfile").read_text(encoding="utf-8")


def recipes(text=None):
    """Return each recipe of the justfile, by name, with its command lines."""
    found = {}
    current = None
    for line in (justfile() if text is None else text).split("\n"):
        header = RECIPE.match(line)
        if header:
            current = header.group(1)
            found[current] = []
        elif current and line.startswith("    "):
            found[current].append(line.strip())
        elif line.strip() and not line.startswith(" "):
            current = None
    return found


def refused_prerequisites(text):
    """Return each prerequisite of a recipe of the justfile `text` that it may not have, as
    `recipe: prerequisite`. A recipe line of any other form with one is refused too."""
    refused = []
    for line in text.split("\n"):
        header = re.match(r"^([a-z][a-z0-9-]*)\b[^:=]*(?:=[^:]*)?:(?!=)(.*)$", line)
        for needed in header.group(2).split() if header else ():
            if needed != LABORATORY or header.group(1) not in AFTER_LABORATORY:
                refused.append(f"{header.group(1)}: {needed}")
    return refused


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


WRANGLER_INSTALL = "npm --prefix scripts/ci/wrangler ci --ignore-scripts --no-audit --no-fund"
# ENG-7.5: the caches of the tools of Cargo are keyed by their versions and SHA-256 and by the code
# that compares them.
TOOL_KEY = ("${{ hashFiles('scripts/ci/programs.toml', 'scripts/ci/cargo_tool.py', "
            "'scripts/ci/checked_download.py') }}")
TOOLCHAIN = "python3 scripts/ci/rust_toolchain.py"
REMOVE_PREVIEWS = ("      - if: ${{ !cancelled() }}\n"
                   "        name: Delete the deployments of the pull requests that are closed\n")
# Two pages of deployments: 7 and 12 are closed, 71 is open, and one branch is no pull request.
FAKE_CURL = r"""#!/usr/bin/env bash
address="${!#}"
case "$*" in
  *"--request DELETE"*) basename "${address%%\?*}" >> "${DELETED}" ;;
  *"page=1") echo '{"result_info": {"total_pages": 2}, "result": [
    {"id": "one", "deployment_trigger": {"metadata": {"branch": "pr-7"}}},
    {"id": "open", "deployment_trigger": {"metadata": {"branch": "pr-71"}}},
    {"id": "other", "deployment_trigger": {"metadata": {"branch": "trial"}}},
    {"id": "none", "deployment_trigger": {"metadata": {}}}]}' ;;
  *"page=2") echo '{"result_info": {"total_pages": 2}, "result": [
    {"id": "two", "deployment_trigger": {"metadata": {"branch": "pr-7"}}},
    {"id": "four", "deployment_trigger": {"metadata": {"branch": "pr-12"}}}]}' ;;
esac
"""
FAKE_GH = """#!/usr/bin/env bash
case "$2" in
  repos/example/example/pulls/7 | repos/example/example/pulls/12) echo closed ;;
  repos/example/example/pulls/71) echo open ;;
  *) exit 1 ;;
esac
"""


def remove_previews(test_case, secrets):
    """Run the last step of `preview-publish` with `secrets`, over an invented host and invented
    pull requests; return what it deleted, in order of pull request, and its summary."""
    folder = tempfile.TemporaryDirectory()
    test_case.addCleanup(folder.cleanup)
    root = pathlib.Path(folder.name)
    for name, source in (("curl", FAKE_CURL), ("gh", FAKE_GH)):
        (root / name).write_text(source, encoding="utf-8")
        (root / name).chmod(0o755)
    files = {"DELETED": root / "deleted", "GITHUB_STEP_SUMMARY": root / "summary"}
    for file in files.values():
        file.touch()
    step = run_blocks(jobs(workflow("preview-publish.yml"))["publish"])[-1]
    subprocess.run(["bash", "-c", step], check=True, capture_output=True, text=True, env={
        **secrets, **{name: str(file) for name, file in files.items()},
        "REPOSITORY": "example/example", "PATH": f"{root}{os.pathsep}{os.environ['PATH']}"})
    deleted = files["DELETED"].read_text(encoding="utf-8").split()
    return types.SimpleNamespace(deleted=sorted(deleted, key=["one", "two", "four"].index),
                                 summary=files["GITHUB_STEP_SUMMARY"].read_text(encoding="utf-8"))


BROWSER = ROOT / "browser"
DOOR_MESSAGE = "A library is imported only behind its door (ENG-1.2, technology 9.2)."
COMPONENT = """<script lang="ts">
  const { label }: { label: string } = $props();
</script>

<p>{label}</p>
"""
USE_OF_COMPONENT = """<script lang="ts">
  import Label from "./Label.svelte";
</script>

<Label label={VALUE} />
"""


class BrowserChecksTest(unittest.TestCase):
    """The commands of `lint` and `types` for the browser application, run on an invented
    application with the configuration and the packages of the real one."""

    @classmethod
    def setUpClass(cls):
        folder = tempfile.TemporaryDirectory()
        cls.addClassCleanup(folder.cleanup)
        cls.browser = pathlib.Path(folder.name)
        for name in ("package.json", "package-lock.json", ".oxlintrc.json", "tsconfig.json"):
            shutil.copyfile(BROWSER / name, cls.browser / name)
        subprocess.run(["npm", "ci", "--no-audit", "--no-fund", "--ignore-scripts"],
                       cwd=cls.browser, check=True, capture_output=True)

    def outcome(self, script, files):
        """Return the exit status and the output of `npm run <script>` on the source `files`."""
        source = self.browser / "src"
        shutil.rmtree(source, ignore_errors=True)
        for relative, text in files.items():
            path = source / relative
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text, encoding="utf-8")
        result = subprocess.run(["npm", "run", "--silent", script], cwd=self.browser,
                                capture_output=True, text=True, check=False)
        return result.returncode, result.stdout + result.stderr

    def assert_refused(self, script, files, reason):
        status, output = self.outcome(script, files)
        self.assertNotEqual(status, 0, output)
        self.assertIn(reason, output)

    def assert_passes(self, script, files):
        status, output = self.outcome(script, files)
        self.assertEqual(status, 0, output)

    def test_eng_3_3_eng_3_11_clean_code_passes_lint(self):
        self.assert_passes("lint", {"state/a.ts": "export const one: number = 1;\n",
                                    "shell/Label.svelte": COMPONENT})

    def test_eng_3_11_an_any_fails_lint(self):
        for name, source in (("state/a.ts", "export const one: any = 1;\n"),
                             ("shell/A.svelte", COMPONENT.replace("label: string", "label: any"))):
            with self.subTest(file=name):
                self.assert_refused("lint", {name: source}, "no-explicit-any")

    def test_eng_3_11_a_non_null_assertion_fails_lint(self):
        source = "export const size = (text?: string): number => text!.length;\n"
        self.assert_refused("lint", {"state/a.ts": source}, "no-non-null-assertion")

    def test_eng_3_11_a_suppression_without_a_reason_fails_lint(self):
        for comment in ("// @ts-ignore", "// @ts-ignore: a reason", "// @ts-nocheck: a reason",
                        "// @ts-expect-error"):
            with self.subTest(comment=comment):
                self.assert_refused("lint", {"state/a.ts": f"{comment}\nexport const a = 1;\n"},
                                    "ban-ts-comment")

    def test_eng_3_3_a_broken_rule_on_correctness_fails_lint(self):
        self.assert_refused("lint", {"state/a.ts": "const one = 1;\nexport {};\n"}, "no-unused-vars")

    def test_eng_1_2_an_import_that_goes_around_a_door_fails_lint(self):
        used = 'export { value } from "NAME";\n'
        for name, package in (("state/a.ts", "svelte"), ("state/a.ts", "@ark-ui/svelte"),
                              ("shell/a.ts", "@ark-ui/svelte/dialog"), ("shell/a.ts", "unknown"),
                              ("shell/a.ts", "../../node_modules/svelte/src/index.js"),
                              ("base_components/a.ts", "@fontsource/inter/400.css"),
                              ("design_layer/a.ts", "@tanstack/virtual-core")):
            with self.subTest(file=name, package=package):
                self.assert_refused("lint", {name: used.replace("NAME", package)}, DOOR_MESSAGE)
        for name, package in (("base_components/a.ts", "@ark-ui/svelte/dialog"),
                              ("design_layer/a.ts", "@fontsource/inter/400.css"),
                              ("state/a.ts", "../router")):
            with self.subTest(file=name, package=package):
                self.assert_passes("lint", {name: used.replace("NAME", package)})

    def test_eng_1_2_the_doors_of_lint_are_those_of_the_approved_packages(self):
        approved = tomllib.loads((ROOT / "browser-dependencies.toml").read_text(encoding="utf-8"))
        doors = {package["name"]: package["door"] for package in approved["package"]}
        used = json.loads((BROWSER / "package.json").read_text(encoding="utf-8"))["dependencies"]
        expected = {"src/**": set(), "src/**/*.svelte": {"svelte"}}
        for name in used:
            expected.setdefault(f"src/{doors[name]}/**", set()).add(name)
        for files in [files for files in expected if files.count("/") == 2 and "*." not in files]:
            if "svelte" not in expected[files]:
                expected[f"{files}/*.svelte"] = expected[files] | {"svelte"}
        found = {}
        for override in json.loads((BROWSER / ".oxlintrc.json").read_text(encoding="utf-8"))["overrides"]:
            [files] = override["files"]
            self.assertEqual(list(override["rules"]), ["no-restricted-imports"])
            level, options = override["rules"]["no-restricted-imports"]
            [pattern] = options["patterns"]
            self.assertEqual((level, pattern["message"]), ("error", DOOR_MESSAGE))
            self.assertEqual(pattern["group"][:4], ["*", "!./**", "!../**", "**/node_modules/**"])
            allowed = {name.removeprefix("!").removesuffix("/**") for name in pattern["group"][4:]}
            self.assertEqual(sorted(pattern["group"][4:]),
                             sorted(entry for name in allowed for entry in (f"!{name}", f"!{name}/**")))
            found[files] = allowed
        self.assertEqual(found, expected)

    def test_eng_3_3_lint_turns_no_rule_off(self):
        configuration = json.loads((BROWSER / ".oxlintrc.json").read_text(encoding="utf-8"))
        self.assertEqual(configuration["categories"], {"correctness": "error"})
        self.assertEqual(configuration["ignorePatterns"], ["generated/**", "node_modules/**"])
        levels = [rule if isinstance(rule, str) else rule[0]
                  for rule in configuration["rules"].values()]
        self.assertEqual(set(levels), {"error"})

    def test_tst_1_8_eng_3_11_a_wrong_property_of_a_component_fails_types(self):
        files = {"Label.svelte": COMPONENT, "Use.svelte": USE_OF_COMPONENT.replace("VALUE", '"one"')}
        self.assert_passes("components", files)
        files["Use.svelte"] = USE_OF_COMPONENT.replace("VALUE", "1")
        self.assert_refused("components", files,
                            "Type 'number' is not assignable to type 'string'")

    def test_eng_3_11_a_warning_of_a_component_fails_types(self):
        files = {"Image.svelte": '<img src="/one.png" />\n'}
        self.assert_refused("components", files, "a11y_missing_attribute")

    def test_eng_3_11_a_declaration_that_does_not_compile_fails_types(self):
        declaration = 'declare module "one" {\n  export const one: TYPE;\n}\n'
        self.assert_passes("declarations", {"one.d.ts": declaration.replace("TYPE", "string")})
        self.assert_refused("declarations", {"one.d.ts": declaration.replace("TYPE", "Missing")},
                            "Cannot find name 'Missing'")

    def test_eng_3_11_types_reads_the_sources_and_the_tests_in_a_browser(self):
        scripts = json.loads((BROWSER / "package.json").read_text(encoding="utf-8"))["scripts"]
        self.assertTrue(scripts["typecheck"].endswith(
            " && npm run declarations && npm run components"
            " && npm run components -- --tsconfig tests/end-to-end/tsconfig.json"))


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
        found = jobs(workflow("ci.yml"))
        for job in ("scope", "issue-label", "rule-coverage-issue"):
            with self.subTest(job=job):
                self.assertIn(GUARD_PERMISSIONS, found[job])
        for job in ("co-author", "language"):
            with self.subTest(job=job):
                self.assertFalse(job_key(found[job], "permissions"))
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
        self.assertEqual(list(found), ["changes"] + list(CHECKS) + ["fuzz", "platforms"]
                         + OTHER_CHECKS + ["preview"] + list(GUARDS) + ["timing"]
                         + FULL_MATRIX_JOBS)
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

    def test_cin_1_4_a_recipe_needs_no_other_but_the_laboratory_in_four_of_them(self):
        self.assertEqual(refused_prerequisites(justfile()), [])
        allowed = "".join(f"{name}: laboratory\n    run {name}\n\n"
                          for name in sorted(AFTER_LABORATORY))
        self.assertEqual(refused_prerequisites(allowed), [])
        self.assertEqual(recipes(allowed), {name: [f"run {name}"] for name in AFTER_LABORATORY})
        for line, refused in (("size: laboratory", ["size: laboratory"]),
                              ("test: other", ["test: other"]),
                              ("test: laboratory other", ["test: other"]),
                              ("test: other laboratory", ["test: other"]),
                              ('records run="every": laboratory', ["records: laboratory"]),
                              ("chaos *arguments: laboratory", ["chaos: laboratory"]),
                              ("fuzz base: laboratory", ["fuzz: laboratory"])):
            with self.subTest(line=line):
                self.assertEqual(refused_prerequisites(f"{line}\n    run it\n"), refused)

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

    def test_tst_2_5_cin_1_4_isolation_and_silence_are_cases_of_the_job_security(self):
        body = jobs(workflow("ci.yml"))["security"]
        self.assertEqual(run_blocks(body)[-2:], ["cargo build --locked -p ceyx", SECURITY_CASES])
        for check, file in SECURITY_CHECKS.items():
            with self.subTest(check=check):
                self.assertTrue((ROOT / "conformance" / "security" / file).is_file())

    def test_tst_2_5_cin_2_1_upgrade_is_a_job_of_storage_load_against_the_last_release(self):
        text = workflow("storage-load.yml")
        self.assertIn("\non:\n  schedule:\n    - cron: ", text)
        self.assertIn("      - conformance/upgrade/**\n", text)
        body = jobs(text)["upgrade"]
        self.assertIn("    name: upgrade\n", body)
        self.assertIn("          fetch-depth: 0\n", body)
        self.assertEqual(run_blocks(body)[-1], "just upgrade")
        self.assertEqual(recipes()["upgrade"], UPGRADE)
        self.assertNotIn('run "upgrade"', "\n".join(recipes()["check"]))

    def test_prf_8_2_the_records_generate_what_the_application_is_built_from(self):
        # A clean checkout has no generated files: without them the build fails.
        text = (ROOT / "justfile").read_text(encoding="utf-8")
        recipe = text.split('\nrecords run="every":\n')[1].split("\n\n")[0]
        lines = [line.strip() for line in recipe.split("\n")]
        start = lines.index("npm --prefix browser ci --no-audit --no-fund")
        self.assertEqual(lines[start + 1:start + 3], ["npm --prefix browser run generate",
                                                      "npm --prefix browser run build"])

    def test_prf_8_3_prf_9_1_the_records_the_chaos_and_the_browser_run_at_night(self):
        text = workflow("storage-load.yml")
        for path in ("crates/ceyx/examples/**", "browser/tests/speed/**", "records/**"):
            self.assertIn(f"      - {path}\n", text)
        found = jobs(text)
        records = run_blocks(found["records"])
        self.assertIn("just records server", records)
        self.assertIn("python3 scripts/ci/check_records.py compare night target/records.txt", records)
        self.assertIn("just chaos", run_blocks(found["chaos"]))
        self.assertIn("just chaos --only slow --minutes 10", run_blocks(found["chaos"]))
        self.assertIn(IN_CONTAINER, found["browser-speed"])
        self.assertEqual(run_blocks(found["browser-speed"])[-1], "npm --prefix browser run speed")
        scripts = json.loads((ROOT / "browser" / "package.json").read_text(encoding="utf-8"))
        self.assertIn("playwright test --config tests/speed/playwright.config.ts",
                      scripts["scripts"]["speed"])

    def test_sto_11_17_the_night_runs_the_archive_of_a_store_of_2_gib_at_its_full_size(self):
        self.assertIn("        if: ${{ !cancelled() }}\n        run: cargo test --locked --release "
                      "-p ceyx --test large_store --no-fail-fast\n",
                      jobs(workflow("storage-load.yml"))["records"])

    def test_prf_9_4_prf_8_3_a_failure_at_night_is_a_red_main(self):
        red = workflow("red-main.yml")
        self.assertRegex(red, r"workflows: \[.*\bstorage-load\b.*\]")
        found = jobs(workflow("storage-load.yml"))
        for job in ("records", "chaos", "browser-speed"):
            with self.subTest(job=job):
                self.assertNotIn("continue-on-error", found[job])
                self.assertNotIn("|| true", "\n".join(
                    run for run in run_blocks(found[job]) if "just " in run or "npm " in run
                    or "check_records.py" in run))

    def test_prf_7_2_prf_8_3_a_pull_request_compares_the_counts_with_the_committed_ones(self):
        """Those of the instructions and those of the records, which the recipe runs last."""
        body = jobs(workflow("ci.yml"))["speed-budgets"]
        self.assertEqual(run_blocks(body)[-1], "just speed-budgets")
        self.assertIn("sudo apt-get install --yes --no-install-recommends valgrind", body)
        self.assertNotIn("continue-on-error", body)
        self.assertTrue(recipes()["speed-budgets"][-1].endswith(" records counts"))

    def test_prf_7_3_the_night_judges_the_times_on_the_reference_server(self):
        body = jobs(workflow("full-matrix.yml"))["speed-absolute"]
        self.assertEqual(run_blocks(body)[-2:],
                         ["just speed-absolute", "cat target/speed/absolute.txt"])
        self.assertIn("      - name: The times\n        if: ${{ !cancelled() }}\n", body)
        self.assertNotIn("continue-on-error", body)
        machines = tomllib.loads(
            (ROOT / "perf/reference-machine.toml").read_text(encoding="utf-8"))
        self.assertIn(f"    runs-on: {machines['reference_server']['runner']}\n", body)

    def test_prf_2_6_eng_4_1_the_night_makes_the_fixtures_on_macos_and_on_windows(self):
        body = jobs(workflow("full-matrix.yml"))["platforms"]
        self.assertIn("        os: [macos-15-intel, macos-15, windows-2025]\n", body)
        [step] = [part for part in body.split("\n      - ")
                  if " -- compare perf/counts/fixtures.json" in part]
        self.assertIn("--package ceyx-perf-fixtures", step)
        self.assertNotIn("if:", step)
        # The server is built and tested only on macOS, and not when a push already passed it.
        for command in ("cargo build --locked", "cargo test --locked --all-targets --no-fail-fast"):
            self.assertIn(f"{MACOS_AT_NIGHT}        run: {command}\n", body + "\n")

    def test_prf_2_12_no_job_tests_the_workspace_without_the_laboratory(self):
        """The tests of the server start it by the path in `CEYX_LABORATORY`, on every platform,
        and the program `fixtures` beside it."""
        build = ("cargo build --locked --release --manifest-path perf/Cargo.toml"
                 " --target-dir target/perf ")
        programs = ("--package ceyx-perf-laboratory", "--package ceyx-perf-fixtures")
        path = ("          CEYX_LABORATORY: ${{ github.workspace }}/target/perf/release/laboratory"
                "${{ runner.os == 'Windows' && '.exe' || '' }}\n")
        found = set()
        for workflow_file in sorted(WORKFLOWS.glob("*.yml")):
            for job, body in jobs(workflow_file.read_text(encoding="utf-8")).items():
                steps = [" ".join(step.split()) for step in re.split(r"\n      - ", body)]
                raw = re.split(r"\n      - ", body)
                for place, step in enumerate(steps):
                    if not re.search(r"cargo test (?!.*(-p|--package) )", step):
                        continue
                    found.add((workflow_file.name, job))
                    with self.subTest(workflow=workflow_file.name, job=job):
                        built = " ".join(before for before in steps[:place] if build in before)
                        for program in programs:
                            self.assertRegex(built, rf"{program}(?![\w-])")
                        self.assertIn(path, raw[place] + "\n")
                        self.assertIn("            target\n", body)
                        self.assertIn("'perf/Cargo.lock') }}\n", body)
        self.assertEqual(found, {("ci.yml", "platforms"), ("full-matrix.yml", "platforms")})
        for recipe, commands in recipes().items():
            if any(re.match(r"cargo (test|llvm-cov) (?!.*-p )", command) for command in commands):
                with self.subTest(recipe=recipe):
                    self.assertRegex(justfile(), rf"(?m)^{recipe}: laboratory$")

    def test_cin_1_4_guards_have_one_job_per_check(self):
        found = jobs(workflow("ci.yml"))
        for check, command in GUARDS.items():
            with self.subTest(check=check):
                self.assertIn(f"    name: {check}\n", found[check])
                self.assertIn(command, run_blocks(found[check]))

    def test_cin_1_4_rule_coverage_issue_reads_the_whole_history_with_the_token(self):
        body = jobs(workflow("ci.yml"))["rule-coverage-issue"]
        self.assertIn("          fetch-depth: 0\n", body)
        self.assertIn("          GITHUB_TOKEN: ${{ secrets.GITHUB_TOKEN }}\n", body)

    def test_cin_2_1_two_runs_of_advisories_never_overlap(self):
        text = workflow("advisories.yml")
        self.assertIn(CONCURRENCY + "\njobs:\n", text)
        self.assertEqual(text.count("cancel-in-progress"), 1)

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
        self.assertIn(JOB_CONCURRENCY, jobs(text)["red-main"])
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
                     'gh release edit "$GITHUB_REF_NAME"', 'attach_files.py --tag "$GITHUB_REF_NAME"')]
        self.assertNotIn(-1, positions, publish)
        self.assertEqual(positions, sorted(positions))
        edit = publish[positions[1]:positions[2]]
        self.assertIn("--notes-file", edit)
        for path in (WORKFLOWS / "release.yml", ROOT / "scripts" / "release" / "attach_files.py"):
            self.assertNotIn("--clobber", path.read_text(encoding="utf-8"))

    def test_cin_3_17_cin_3_8_every_workflow_is_in_one_group_and_nothing_is_cancelled(self):
        """Test case 32: with a run in progress a second run waits and a third replaces it; the
        run in progress is never cancelled, and every workflow is in the same group but
        `storage-load`, `description`, `preview-publish` (CIN-3.19) and `requeue`, which have
        their own."""
        for path in sorted(WORKFLOWS.glob("*.yml")):
            if path.name == REQUEUE:
                continue
            text = path.read_text(encoding="utf-8")
            with self.subTest(workflow=path.name):
                self.assertNotIn("cancel-in-progress: true", text)
                self.assertNotIn("github.event_name == 'pull_request' }}\n\njobs:", text)
                if path.name in JOB_CONCURRENCY_WORKFLOWS:
                    found = jobs(text)
                    self.assertEqual(text.count("concurrency:"), len(found))
                    self.assertEqual(list(found), JOB_CONCURRENCY_WORKFLOWS[path.name])
                    for job, body in found.items():
                        self.assertIn(JOB_CONCURRENCY, body, job)
                else:
                    self.assertEqual(text.count("concurrency:"), 1)
                    expected = {"ci.yml": CI_CONCURRENCY,
                                "preview-publish.yml": PREVIEW_CONCURRENCY,
                                DESCRIPTION: DESCRIPTION_CONCURRENCY,
                                "storage-load.yml": STORAGE_LOAD_CONCURRENCY}.get(
                                    path.name, CONCURRENCY)
                    self.assertIn(expected + "\njobs:\n", text)

    def test_cin_3_17_a_specification_branch_queues_apart_only_in_ci(self):
        self.assertIn("'specification'", workflow("ci.yml"))
        for name in LINTED_WORKFLOWS:
            if name != "ci.yml":
                with self.subTest(workflow=name):
                    self.assertNotIn("'specification'", workflow(name))

    def test_cin_3_19_requeue_starts_when_ci_or_release_ends_in_a_group_of_its_own(self):
        text = workflow(REQUEUE)
        self.assertIn(REQUEUE_HEAD, text)
        self.assertEqual(text.count("concurrency:"), 1)
        self.assertNotIn(ONE_GROUP, text)
        self.assertEqual(text.count("permissions:"), 1)

    def test_cin_3_19_requeue_runs_its_script_in_5_minutes_and_never_on_a_fork(self):
        found = jobs(workflow(REQUEUE))
        self.assertEqual(list(found), ["requeue"])
        body = found["requeue"]
        self.assertIn("    if: ${{ !github.event.repository.fork }}\n", body)
        self.assertIn("    timeout-minutes: 5\n", body)
        self.assertEqual(run_blocks(body), ["python3 scripts/ci/requeue.py"])
        self.assertNotIn("secrets.", body.replace("secrets.GITHUB_TOKEN", ""))

    def test_cin_3_17_the_checks_of_a_commit_run_in_one_workflow(self):
        for name in FORMER_WORKFLOWS:
            with self.subTest(workflow=name):
                self.assertFalse((WORKFLOWS / name).exists())
        self.assertIn(CI_TRIGGERS, workflow("ci.yml"))
        others = []
        for path in sorted(WORKFLOWS.glob("*.yml")):
            triggers = "\n" + path.read_text(encoding="utf-8").split("\non:\n", 1)[1].split(
                "\n\npermissions:", 1)[0]
            if path.name != "ci.yml" and re.search(r"\n  (pull_request|push):", triggers):
                others.append(path.name)
                with self.subTest(workflow=path.name):
                    self.assertRegex(triggers, r"\n    (paths:|tags:|types: \[edited\]$)")
        self.assertEqual(others, [DESCRIPTION, "release.yml", "storage-load.yml"])
        names = [re.search(r"    name: (.+)\n", body).group(1)
                 for body in jobs(workflow("ci.yml")).values()]
        self.assertEqual(len(names), len(set(names)))
        for check in list(CHECKS) + OTHER_CHECKS + list(GUARDS) + ["fuzz", "platforms"]:
            with self.subTest(check=check):
                self.assertIn(check, names)

    def test_cin_3_17_an_edit_runs_only_the_checks_that_read_the_description(self):
        """In a workflow and a group of its own: it neither waits for a run nor takes its place."""
        text = workflow(DESCRIPTION)
        self.assertIn(DESCRIPTION_HEAD, text)
        self.assertNotIn("edited", CI_TRIGGERS)
        found, whole = jobs(text), jobs(workflow("ci.yml"))
        self.assertEqual(list(found), DESCRIPTION_CHECKS)
        for check, body in found.items():
            with self.subTest(check=check):
                ci = re.sub(r"    (needs|if): .*\n", "", whole[check])
                self.assertEqual(body.rstrip("\n"), ci.rstrip("\n"))

    def test_cin_3_17_the_checks_that_read_the_description_are_those_an_edit_runs(self):
        reading = {check for check, command in GUARDS.items()
                   if re.search(r"\bpull\.(body|title)\b",
                                (ROOT / command.split()[1]).read_text(encoding="utf-8"))}
        self.assertEqual(reading, set(DESCRIPTION_CHECKS))

    def test_cin_3_17_a_push_whose_tree_passed_runs_no_job_but_changes(self):
        found = jobs(workflow("ci.yml"))
        changes = found["changes"]
        self.assertIn("      passed: ${{ steps.passed.outputs.passed }}\n", changes)
        self.assertIn("        id: passed\n        if: ${{ github.event_name == 'push' }}\n"
                      "        run: python3 scripts/ci/passed_tree.py\n        env:\n"
                      "          GITHUB_TOKEN: ${{ secrets.GITHUB_TOKEN }}\n", changes)
        for job, body in found.items():
            if job == "changes":
                continue
            [condition] = re.findall(r"(?:^|\n)    if: \$\{\{ (.+) \}\}\n", body)
            for event, passed, runs in (("push", "true", False), ("push", "false", True),
                                        ("push", "", True), ("pull_request", "", True)):
                if event == "push" and "github.event_name == 'pull_request'" in condition:
                    runs = False
                written = condition
                for name, value in (("!cancelled()", "True"), ("always()", "True"),
                                    ("github.event_name", repr(event)),
                                    ("needs.changes.outputs.passed", repr(passed)),
                                    ("needs.changes.outputs.kind", "'full'"),
                                    ("!contains(needs.*.result, 'failure')", "True"),
                                    ("!contains(needs.*.result, 'cancelled')", "True"),
                                    (f"needs.changes.outputs.{job}", "''"), ("&&", "and")):
                    written = written.replace(name, value)
                with self.subTest(job=job, event=event, passed=passed):
                    self.assertNotIn("needs.", written)
                    self.assertEqual(eval(written, {"__builtins__": {}}), runs)

    def test_cin_3_17_only_a_push_to_main_uses_the_tree_that_passed(self):
        for name in LINTED_WORKFLOWS:
            with self.subTest(workflow=name):
                self.assertEqual("passed_tree" in workflow(name), name == "ci.yml")

    def test_eng_7_5_every_job_installs_its_programs_by_the_scripts_that_compare_them(self):
        for name in LINTED_WORKFLOWS:
            text = workflow(name)
            for refused in ("rustup toolchain install", "cargo install", "npx --yes", "npm install",
                            "pip install -r"):
                with self.subTest(workflow=name, refused=refused):
                    self.assertNotIn(refused, text)
            for tool in re.findall(r"cargo_tool\.py (\S+)", text):
                cache = (f"          path: ~/.cargo/bin/{tool}\n"
                         f"          key: ${{{{ runner.os }}}}-{tool}-{TOOL_KEY}\n")
                with self.subTest(workflow=name, tool=tool):
                    self.assertEqual(text.count(cache),
                                     len(re.findall(rf"cargo_tool\.py {tool}\n", text)))
            for job, body in jobs(text).items():
                if re.search(r"\b(cargo (build|test|run)|just [a-z]|cargo_tool\.py)", "\n".join(
                        run_blocks(body))):
                    with self.subTest(workflow=name, job=job):
                        self.assertRegex("\n".join(run_blocks(body)),
                                         r"python3? scripts/ci/rust_toolchain\.py")

    def test_eng_7_5_a_version_of_a_tool_is_written_once(self):
        programs = tomllib.loads((SCRIPTS / "programs.toml").read_text(encoding="utf-8"))["cargo"]
        for name in LINTED_WORKFLOWS:
            for tool, pinned in programs.items():
                with self.subTest(workflow=name, tool=tool):
                    self.assertNotIn(pinned["version"], workflow(name))

    def test_sto_12_7_library_load_times_the_start_beside_the_reference(self):
        body = jobs(workflow("storage-load.yml"))["library-load"]
        blocks = run_blocks(body)
        self.assertEqual(blocks[-2], "just library-load")
        build = blocks[-3]
        for part in ('rm -rf "reference/${measurement}"',
                     'cp -R "${measurement}" "reference/${measurement}"',
                     "--manifest-path reference/Cargo.toml", "exit 1",
                     'echo "CEYX_LOAD_REFERENCE=${RUNNER_TEMP}/reference" >> "${GITHUB_ENV}"'):
            with self.subTest(part=part):
                self.assertIn(part, build)
        # The reference is asked only for its start: it keeps its own rows of the index, whose search
        # may have had another signature, and every other file is that of the commit measured.
        copied = build.index('cp -R "${measurement}"')
        kept = build.index('git -C reference checkout -- "${measurement}/index_rows.rs"')
        self.assertLess(copied, kept)
        self.assertLess(kept, build.index("cargo build"))
        self.assertEqual(build.count("git -C reference checkout"), 1)
        self.assertIn("check_records.py reference", blocks[-4])
        self.assertIn("          ref: ${{ steps.reference.outputs.commit }}\n"
                      "          path: reference\n", body)
        self.assertNotIn("continue-on-error", body)

    def test_cin_3_9_the_first_job_reads_the_changed_paths(self):
        found = jobs(workflow("ci.yml"))
        self.assertEqual(list(found)[0], "changes")
        changes = found["changes"]
        self.assertIn(CHANGES, run_blocks(changes))
        self.assertIn("          fetch-depth: 0\n", changes)
        self.assertIn("    outputs:\n      kind: ${{ steps.kind.outputs.kind }}\n", changes)
        self.assertFalse(job_key(changes, "needs"))
        self.assertFalse(job_key(changes, "if"))

    def test_cin_3_9_every_check_outside_the_list_needs_changes_and_skips_on_text(self):
        for job, body in jobs(workflow("ci.yml")).items():
            if job in ("changes", "timing", *FULL_MATRIX_JOBS):
                continue
            with self.subTest(job=job):
                if job in ALWAYS_RUN:
                    event = "github.event_name == 'pull_request'" if job in GUARDS else NOT_PASSED
                    self.assertIn(JOB_IF.format(event=event, check=job), body)
                    continue
                self.assertIn("    needs: changes\n", body)
                expected = {"platforms": ONLY_FULL, "preview": PREVIEW_IF}.get(job, UNLESS_TEXT)
                self.assertIn(expected, body)

    def test_cin_3_9_case_33_a_text_pull_request_runs_every_check_as_a_step_of_one_job(self):
        """Test case 33: no step stops another, and each runs what its job runs."""
        found = jobs(workflow("ci.yml"))
        changes = found["changes"]
        self.assertEqual(set(ci_time.TEXT_CHECKS), ALWAYS_RUN)
        positions = []
        for check in ci_time.TEXT_CHECKS:
            with self.subTest(check=check):
                command = run_blocks(found[check])[-1]
                step = (f"      - name: {check}\n        id: {check}\n"
                        f"        if: ${{{{ !cancelled() && {IN_TEXT} }}}}\n"
                        f"        run: {command}\n")
                self.assertIn(step, changes)
                positions.append(changes.index(step))
                self.assertIn(f"      {check}: ${{{{ steps.{check}.outcome }}}}\n", changes)
                token = "          GITHUB_TOKEN: ${{ secrets.GITHUB_TOKEN }}\n"
                if token in found[check]:
                    self.assertIn(step + "        env:\n" + token, changes)
        self.assertEqual(positions, sorted(positions))
        after = changes.split(f"run: {CHANGES}\n")[1]
        self.assertEqual(len(re.findall(r"(?:^|\n)      - ", after)),
                         after.count(f"if: ${{{{ !cancelled() && {IN_TEXT}"))
        self.assertIn(RUN_SUMMARY, run_blocks(changes))
        self.assertNotRegex(changes, r"\n      [a-z-]+: write")

    def test_cin_3_9_the_job_of_a_text_check_is_skipped_only_when_its_step_passed(self):
        """A skipped job counts as passed, so whatever is not known to have passed runs."""
        found = jobs(workflow("ci.yml"))
        for check in ci_time.TEXT_CHECKS:
            body = found[check]
            self.assertIn(f"    name: {check}\n", body)
            [condition] = re.findall(r"(?:^|\n)    if: \$\{\{ (.+) \}\}\n", body)
            for case, output, runs in (("its step passed", "success", False),
                                       ("its step failed", "failure", True),
                                       ("its step was cancelled", "cancelled", True),
                                       ("its step did not run: another kind", "skipped", True),
                                       ("`changes` ended with no output", "", True)):
                with self.subTest(check=check, case=case):
                    written = condition.replace("always()", "True").replace("&&", "and")
                    written = written.replace("github.event_name", "'pull_request'")
                    written = written.replace("needs.changes.outputs.passed", "''")
                    written = written.replace(f"needs.changes.outputs.{check}", repr(output))
                    self.assertNotIn("needs.", written)
                    self.assertEqual(eval(written, {"__builtins__": {}}), runs)

    def test_cin_3_9_no_pull_request_workflow_filters_paths(self):
        triggers = workflow("ci.yml").split("\non:\n", 1)[1].split("\njobs:\n", 1)[0]
        self.assertNotRegex(triggers, r"\n\s+paths(-ignore)?:")

    def test_cin_3_10_ci_times_every_check_before_the_full_matrix(self):
        found = jobs(workflow("ci.yml"))
        self.assertEqual(list(found)[-4:], ["timing", *FULL_MATRIX_JOBS])
        timing = found["timing"]
        others = ", ".join(job for job in found if job not in ("timing", *FULL_MATRIX_JOBS))
        self.assertIn(f"    needs: [{others}]\n    if: ${{{{ always() && needs.changes.outputs.kind != 'text' && {NOT_PASSED} }}}}\n", timing)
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
        found = jobs(workflow("ci.yml"))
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
        image = jobs(workflow("ci.yml"))["image"]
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
        for name in ("ci.yml", "full-matrix.yml"):
            for job, body in jobs(workflow(name)).items():
                if (name, job) == ("ci.yml", "preview"):
                    continue
                uploads = {("ci.yml", "image"): UPLOAD_IMAGES,
                           ("ci.yml", "full-matrix-end-to-end-part"): UPLOAD_PART_IMAGES,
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
        self.assertEqual(list(found), ["previous", "runners", "end-to-end-part", "end-to-end",
                                       "conformance", "platforms", "speed-absolute"])
        self.assertIn(IN_CONTAINER, found["end-to-end-part"])
        self.assertEqual(recipes()["full-matrix"], END_TO_END["full-matrix"])
        self.assertEqual(run_blocks(found["end-to-end-part"]), FULL_MATRIX_PART_COMMANDS)
        self.assertIn("conformance/run --check", run_blocks(found["conformance"]))
        self.assertIn('conformance/run "${case}"', "\n".join(run_blocks(found["conformance"])))

    def test_cin_3_12_full_matrix_runs_nightly_and_on_every_push_to_a_pull_request(self):
        text = workflow("full-matrix.yml")
        self.assertIn(FULL_MATRIX_TRIGGERS, text)
        triggers = text.split("\non:\n", 1)[1].split("\npermissions:\n", 1)[0]
        self.assertNotRegex(triggers, r"\n\s+(branches|paths)(-ignore)?:")
        self.assertNotIn("pull_request", triggers)
        self.assertNotIn("\n  push:", triggers)
        found = jobs(workflow("ci.yml"))
        nightly = jobs(text)
        for job, leg in (("full-matrix-end-to-end-part", "end-to-end-part"),
                         ("full-matrix-end-to-end", "end-to-end"),
                         ("full-matrix-conformance", "conformance")):
            with self.subTest(job=job):
                self.assertEqual(run_blocks(found[job]), run_blocks(nightly[leg]))

    def test_cin_3_12_the_matrix_skips_on_text_and_on_main(self):
        found = jobs(workflow("ci.yml"))
        for job in FULL_MATRIX_LEGS:
            with self.subTest(job=job):
                body = found[job]
                self.assertIn(FULL_MATRIX_IF, body)
                self.assertEqual(len(re.findall(r"(^|\n)\s+(- )?if:", body)),
                                 2 if job == "full-matrix-end-to-end-part" else 1)
        self.assertIn(CI_FULL_MATRIX_GATE, found["full-matrix-end-to-end"])
        for event in ("schedule", "workflow_dispatch"):
            with self.subTest(event=event):
                self.assertEqual(changed_paths.kind_of_change(event, ["spec/02-principles.md"]),
                                 changed_paths.FULL)

    def test_cin_3_13_the_full_matrix_starts_after_every_check_but_the_five_slowest(self):
        """Test case 29: a pull request whose `lint` fails does not start `full-matrix`."""
        found = jobs(workflow("ci.yml"))
        self.assertLessEqual(BESIDE_FULL_MATRIX, set(found))
        others = ", ".join(job for job in found if job not in BESIDE_FULL_MATRIX
                           and job not in ("timing", *FULL_MATRIX_JOBS))
        for job in FULL_MATRIX_LEGS:
            with self.subTest(job=job):
                self.assertIn(f"    needs: [{others}]\n" + FULL_MATRIX_IF, found[job])
        self.assertIn("lint", others.split(", "))
        self.assertNotIn("always()", FULL_MATRIX_IF)

    def test_cin_3_18_the_end_to_end_matrix_runs_in_eight_parts_and_one_last_job(self):
        """Test case 34: the check passes only when the eight parts passed."""
        for name, prefix, gate in (("full-matrix.yml", "", FULL_MATRIX_GATE),
                                   ("ci.yml", "full-matrix-", CI_FULL_MATRIX_GATE)):
            found = jobs(workflow(name))
            with self.subTest(workflow=name):
                part = found[prefix + "end-to-end-part"]
                self.assertIn(FULL_MATRIX_PARTS, part)
                self.assertIn("    name: full-matrix end-to-end part ${{ matrix.part }} of 8\n",
                              part)
                self.assertEqual(part.count("--shard="), 1)
                self.assertEqual(run_blocks(part)[-2:], FULL_MATRIX_PART_COMMANDS)
                self.assertIn("          PART: ${{ matrix.part }}\n", part)
                limit = 40 if name == "ci.yml" else 60
                self.assertIn(f"    timeout-minutes: {limit}\n", part)
                self.assertNotIn("--grep", part)
                self.assertNotIn("--project", part)
                last = found[prefix + "end-to-end"]
                self.assertIn("    name: full-matrix end-to-end\n" + gate, last)
                self.assertEqual(run_blocks(last), ['test "${PARTS}" = success'])
                self.assertIn(f"          PARTS: ${{{{ needs.{prefix}end-to-end-part.result }}}}\n",
                              last)
                self.assertIn("    timeout-minutes: 5\n", last)
                self.assertNotIn("container:", last)

    def test_cin_3_18_each_matrix_shares_out_its_cases_by_eight_weights(self):
        """Each has its own: a night does the walks at every width and in every browser."""
        for name, job in (("full-matrix.yml", "end-to-end-part"),
                          ("ci.yml", "full-matrix-end-to-end-part")):
            with self.subTest(workflow=name):
                [found] = re.findall(r'\n          PWTEST_SHARD_WEIGHTS: "([0-9:]+)"\n',
                                     jobs(workflow(name))[job])
                weights = [int(weight) for weight in found.split(":")]
                self.assertEqual(len(weights), 8)
                self.assertGreater(min(weights), 0)

    def test_tst_1_1_a_job_that_runs_tests_names_every_failure_in_one_run(self):
        for path in sorted(WORKFLOWS.glob("*.yml")):
            for command in run_blocks(path.read_text(encoding="utf-8")):
                if "cargo test" in command:
                    with self.subTest(workflow=path.name, command=command):
                        self.assertIn(" --no-fail-fast", command)
        found = jobs(workflow("ci.yml"))
        self.assertIn("cargo test --locked --all-targets --no-fail-fast",
                      run_blocks(found["platforms"]))
        also = "        if: ${{ !cancelled() && steps.packages.outcome == 'success' }}\n"
        for job, commands in (
                ("contracts", ["python scripts/contracts/check_contracts.py",
                               "python scripts/contracts/compatibility.py"]),
                ("conformance", ["conformance/run --check", "conformance/run --smoke",
                                 "python -m unittest discover -s conformance/identity -t ."])):
            self.assertEqual(found[job].count("        id: packages\n"), 1)
            for command in commands:
                with self.subTest(job=job, command=command):
                    self.assertIn(f"{also}        run: {command}\n", found[job])
        # The released Menura is verified by `gh`, which asks for the automatic token (ENG-7.5).
        self.assertIn(f"{also}        env:\n          GH_TOKEN: ${{{{ github.token }}}}\n"
                      "        run: python -m unittest discover -s conformance/planner -t .\n",
                      found["conformance"])

    def test_tst_1_8_every_pull_request_runs_the_tests_of_the_release_scripts(self):
        body = jobs(workflow("ci.yml"))["ci-scripts"]
        self.assertIn("      - name: Tests of the release scripts\n"
                      "        if: ${{ !cancelled() }}\n", body)
        self.assertIn(".venv/bin/python -m unittest discover -s scripts/release/tests -t .",
                      run_blocks(body)[-1])

    def test_cfs_1_3_every_case_of_the_suite_runs_though_one_fails(self):
        for name, job in (("full-matrix.yml", "conformance"),
                          ("ci.yml", "full-matrix-conformance")):
            step = run_blocks(jobs(workflow(name))[job])[-1]
            for failing, status in (("con_1_1_01", 1), ("none", 0)):
                with self.subTest(workflow=name, failing=failing), \
                        tempfile.TemporaryDirectory() as folder:
                    cases = pathlib.Path(folder, "conformance", "cases", "con")
                    cases.mkdir(parents=True)
                    for case in ("con_1_1_01", "con_1_1_02"):
                        (cases / f"{case}.json").touch()
                    runner = pathlib.Path(folder, "conformance", "run")
                    runner.write_text('#!/usr/bin/env bash\necho "$1"\n'
                                      f'[ "$1" != {failing} ]\n', encoding="utf-8")
                    runner.chmod(0o755)
                    result = subprocess.run(["bash", "-c", step], cwd=folder, capture_output=True,
                                            text=True, check=False)
                    self.assertEqual((result.returncode, result.stdout.split()),
                                     (status, ["con_1_1_01", "con_1_1_02"]))

    def test_cin_3_12_the_checks_a_person_sees_differ_from_those_of_ci(self):
        found = jobs(workflow("ci.yml"))
        nightly = jobs(workflow("full-matrix.yml"))
        others = set()
        for job, body in found.items():
            if job not in FULL_MATRIX_JOBS:
                others.update(re.findall(r"(?:^|\n)    name: (.+)\n", body))
        legs = {**FULL_MATRIX_LEGS, "full-matrix-end-to-end": "full-matrix end-to-end"}
        for (job, name), leg in zip(legs.items(), ("end-to-end-part", "conformance", "end-to-end")):
            with self.subTest(job=job):
                self.assertIn(f"    name: {name}\n", found[job])
                self.assertIn(f"    name: {name}\n", nightly[leg])
                self.assertNotIn(name, others)

    def test_cin_3_12_cin_3_7_a_failure_on_a_pull_request_opens_no_red_main_issue(self):
        text = workflow("red-main.yml")
        condition = text.split("    if: >-\n", 1)[1].split("\n    # CIN-3.17", 1)[0]
        self.assertEqual(condition.count("'full-matrix'"), 1)
        self.assertIn("(github.event.workflow_run.name == 'full-matrix' && "
                      "github.event.workflow_run.event == 'schedule')", condition)
        self.assertIn("(github.event.workflow_run.name == 'ci' && "
                      "github.event.workflow_run.event == 'push')", condition)
        self.assertIn("github.event.workflow_run.head_branch == 'main'", condition)
        self.assertNotIn("pull_request", condition)
        self.assertNotIn("||\n      github.event.workflow_run.head_branch", condition)

    def test_cin_3_12_cin_1_3_least_permissions_pinned_actions_and_no_secret(self):
        text = workflow("full-matrix.yml")
        self.assertIn("\npermissions:\n  contents: read\n\n", text)
        found = jobs(text)
        self.assertIn("    permissions:\n      contents: read\n      actions: read\n",
                      found["previous"])
        self.assertIn("    permissions:\n      contents: read\n      actions: write\n",
                      found["runners"])
        for leg in ("end-to-end-part", "end-to-end", "conformance"):
            with self.subTest(leg=leg):
                self.assertFalse(job_key(found[leg], "permissions"))
                self.assertNotIn("secrets.", found[leg])
        for action in re.findall(r"uses: (.+)", text):
            with self.subTest(action=action):
                self.assertIn(action, APPROVED_ACTIONS)
        self.assertEqual(text.count("persist-credentials: false"), text.count("actions/checkout@"))

    def test_cin_3_14_every_build_restores_its_caches_keyed_by_lock_toolchain_and_platform(self):
        found = jobs(workflow("ci.yml"))
        for job, lock in CARGO_JOBS.items():
            with self.subTest(job=job):
                body = found[job]
                self.assertIn(CARGO_PATHS, body)
                key = ("${{ runner.os }}-${{ runner.arch }}-cargo-" + job + "-${{ hashFiles("
                       f"'rust-toolchain.toml', '{lock}') }}}}")
                self.assertIn(f"          key: {key}\n", body)
        # `changes` builds only for `error-registry`, whose cache a run of `main` wrote.
        self.assertIn("-cargo-error-registry-${{ hashFiles(", found["changes"])
        for job in NPM_JOBS:
            with self.subTest(job=job):
                self.assertIn(NPM_CACHE, found[job])
        for job, body in found.items():
            uses_cargo = re.search(r"cargo (build|test)|just (lint|test|coverage|dependencies|"
                                   r"dependency-graph|error-registry|ci-scripts|fuzz|records|"
                                   r"speed-budgets)", body)
            uses_npm = re.search(r"npm --prefix browser (ci|run)|"
                                 r"just (format|lint|types|size-budget|test|coverage)", body)
            with self.subTest(job=job):
                self.assertEqual(job in CARGO_JOBS or job == "changes", bool(uses_cargo))
                self.assertEqual(job in NPM_JOBS, bool(uses_npm))
        self.assertNotIn("restore-keys", workflow("ci.yml"))

    def test_cin_3_14_the_nightly_runs_start_from_empty_caches_once_a_week(self):
        for name, legs in NIGHTLY_WORKFLOWS.items():
            text = workflow(name)
            self.assertNotIn("restore-keys", text)
            for job, body in jobs(text).items():
                for key in re.findall(r"\n          key: (.+)\n", body):
                    if "hashFiles" in key and "programs.toml" not in key:
                        with self.subTest(workflow=name, job=job, key=key):
                            self.assertIn("-${{ needs.previous.outputs.week }}-", key)
            self.assertIn("      week: ${{ steps.previous.outputs.week }}\n",
                          jobs(text)["previous"])
        self.assertEqual(nightly.week_of({"created_at": "2026-12-20T02:41:00Z"}), "2026-W51")
        self.assertEqual(nightly.week_of({"created_at": "2026-12-21T02:41:00Z"}), "2026-W52")
        self.assertEqual(nightly.week_of({"created_at": "2027-01-01T02:41:00Z"}), "2026-W53")

    def test_cin_3_15_every_check_has_its_time_limit(self):
        """Test case 30: a job that runs past its limit fails and its runner is freed."""
        found = jobs(workflow("ci.yml"))
        for job, body in found.items():
            limit = {"timing": 5, "full-matrix-end-to-end": 5}.get(job, 40)
            with self.subTest(job=job):
                self.assertIn(f"\n    timeout-minutes: {limit}\n", body)
                self.assertNotIn("continue-on-error", body)
        for leg in ("end-to-end-part", "conformance"):
            with self.subTest(leg=leg):
                self.assertIn("\n    timeout-minutes: 60\n", jobs(workflow("full-matrix.yml"))[leg])

    def test_cin_3_16_a_nightly_run_whose_commit_passed_the_night_before_runs_no_job(self):
        """Test case 31: it reports that result and runs no job."""
        for name, checks in NIGHTLY_WORKFLOWS.items():
            found = jobs(workflow(name))
            with self.subTest(workflow=name):
                self.assertEqual(list(found)[:2], ["previous", "runners"])
                self.assertIn("python3 scripts/ci/nightly.py --previous",
                              run_blocks(found["previous"]))
                self.assertFalse(job_key(found["previous"], "needs"))
                self.assertFalse(job_key(found["previous"], "if"))
                self.assertIn(WATCH_IF, found["runners"])
                self.assertIn("python3 scripts/ci/nightly.py --watch", run_blocks(found["runners"]))
                self.assertIn("\n    timeout-minutes: 75\n", found["runners"])
                self.assertEqual(list(found)[2:], checks)
                for check in checks:
                    gate = (name, check) == ("full-matrix.yml", "end-to-end")
                    at_night = (name, check) == ("full-matrix.yml", "platforms")
                    self.assertIn(FULL_MATRIX_GATE if gate else PLATFORMS_AT_NIGHT if at_night
                                  else AFTER_PREVIOUS, found[check])
        run = {"id": 9, "event": "schedule", "head_sha": "abc",
               "created_at": "2026-12-20T02:41:00Z"}
        night_before = {"id": 8, "head_sha": "abc", "conclusion": "success",
                        "created_at": "2026-12-19T02:41:00Z", "html_url": "run-8"}
        self.assertEqual(nightly.previous_result(run, [run, night_before]), night_before)
        self.assertIsNone(nightly.previous_result(dict(run, head_sha="def"), [night_before]))
        self.assertIsNone(nightly.previous_result(
            run, [dict(night_before, conclusion="failure")]))
        self.assertIsNone(nightly.previous_result(dict(run, event="workflow_dispatch"),
                                                  [night_before]))
        self.assertIsNone(nightly.previous_result(run, []))

    def test_cin_3_16_a_job_without_a_runner_in_60_minutes_runs_again_once(self):
        text = workflow("outage.yml")
        self.assertIn("\non:\n  workflow_run:\n"
                      "    workflows: [full-matrix, garbage, storage-load]\n"
                      "    types: [completed]\n", text)
        body = jobs(text)["outage"]
        for condition in ("github.event.workflow_run.event == 'schedule'",
                          "github.event.workflow_run.conclusion == 'cancelled'",
                          "github.event.workflow_run.run_attempt == 1"):
            self.assertIn(condition, body)
        self.assertIn("python3 scripts/ci/nightly.py --outage", run_blocks(body))
        self.assertIn("    permissions:\n      contents: read\n      actions: write\n", body)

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
        self.assertIn("python3 scripts/ci/cargo_tool.py cargo-deny", run_blocks(body))
        self.assertIn("          GITHUB_TOKEN: ${{ secrets.GITHUB_TOKEN }}\n", body)

    def test_cin_3_4_cin_3_6_the_pull_request_builds_the_preview_without_any_secret(self):
        body = jobs(workflow("ci.yml"))["preview"]
        self.assertNotIn("secrets.", body)
        self.assertIn(PREVIEW_IF, body)
        self.assertEqual(run_blocks(body)[-1], "npx vite build --config preview/vite.config.ts")
        self.assertIn(f"      - uses: {UPLOAD_ARTIFACT}\n        with:\n          name: preview\n"
                      "          path: target/preview/\n", body)

    def test_cin_3_6_main_publishes_the_artifact_as_pr_n_and_runs_nothing_of_the_pull_request(self):
        text = workflow("preview-publish.yml")
        self.assertIn("\non:\n  workflow_run:\n    workflows: [ci]\n    types: [completed]\n"
                      "\npermissions: {}\n", text)
        for absent in ("pull_request_target", "npx", "pull_request.head", "head_ref", "cache",
                       "\n          ref:"):
            self.assertNotIn(absent, text)
        self.assertEqual(text.count("actions/checkout@"), 1)
        found = jobs(text)
        self.assertEqual(list(found), ["publish"])
        self.assertIn("    permissions:\n      actions: read\n      pull-requests: write\n",
                      found["publish"])
        publish = "\n".join(run_blocks(found["publish"]))
        steps = ['map(select(.name == "preview"', NO_PREVIEW_SECRET,
                 WRANGLER_INSTALL, "scripts/ci/wrangler/node_modules/.bin/wrangler pages deploy preview",
                 '--project-name ceyx-preview --branch "pr-${NUMBER}"', "issues/comments/${comment}"]
        positions = [publish.find(step) for step in steps]
        self.assertNotIn(-1, positions)
        self.assertEqual(positions, sorted(positions))
        self.assertIn(REMOVE_PREVIEWS, found["publish"])

    def test_eng_7_5_cin_3_6_wrangler_comes_from_main_by_its_lock_file_in_a_step_without_secrets(self):
        steps = re.split(r"\n(?=      - )", jobs(workflow("preview-publish.yml"))["publish"])
        [install] = [step for step in steps if WRANGLER_INSTALL in step]
        self.assertNotIn("secrets.", install)
        self.assertNotIn("env:", install)
        [checkout] = [step for step in steps if "actions/checkout@" in step]
        self.assertIn("          sparse-checkout: scripts/ci/wrangler\n", checkout + "\n")
        self.assertLess(steps.index(checkout), steps.index(install))
        [deploy] = [step for step in steps if "pages deploy" in step]
        self.assertLess(steps.index(install), steps.index(deploy))

    def test_cin_3_6_the_end_of_ci_removes_the_previews_of_closed_pull_requests_only(self):
        outcome = remove_previews(self, {"CLOUDFLARE_API_TOKEN": "t", "CLOUDFLARE_ACCOUNT_ID": "a"})
        self.assertEqual(outcome.deleted, ["one", "two", "four"])
        self.assertEqual(outcome.summary, "Previews removed: those of 2 closed pull requests.\n")

    def test_cin_3_6_without_the_secrets_no_preview_is_removed(self):
        outcome = remove_previews(self, {"CLOUDFLARE_API_TOKEN": "", "CLOUDFLARE_ACCOUNT_ID": ""})
        self.assertEqual(outcome.deleted, [])
        self.assertIn("No preview removed", outcome.summary)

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
        self.assertIn("startShell(document, document.body, {", entry)
        self.assertIn("ports: previewPorts(", entry)


FUZZ = ROOT / "fuzz"
FUZZ_INSTALL = "python3 scripts/ci/cargo_tool.py cargo-fuzz"
FUZZ_CACHE = ("          path: ~/.cargo/bin/cargo-fuzz\n"
              f"          key: ${{{{ runner.os }}}}-cargo-fuzz-{TOOL_KEY}\n")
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
             ["read_document", "json_web_key_set_read", "verify_compact_jws",
              "check_receipt"]),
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
        self.assertEqual(list(found), ["previous", "runners", "garbage"])
        self.assertIn(FUZZ_CACHE, found["garbage"])
        self.assertEqual(run_blocks(found["garbage"])[-2:], [FUZZ_INSTALL, "just garbage"])
        self.assertEqual(recipes()["garbage"], ["python3 fuzz/run.py all 1800"])
        self.assertNotIn('run "garbage"', "\n".join(recipes()["check"]))


if __name__ == "__main__":
    unittest.main()
