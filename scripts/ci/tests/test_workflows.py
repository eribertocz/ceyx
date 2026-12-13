"""Tests of the workflow files and the `justfile` (CIN-1.3, CIN-1.4, CIN-1.5, CIN-3.4, CIN-3.7).

The workflows are read as text with the standard library: every job, every action, every
permission and every secret.
"""
import re
import unittest

from scripts.ci.tests.support import SCRIPTS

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
    "format": ["cargo fmt --check"],
    "lint": ["cargo clippy --all-targets --locked -- -D warnings"],
    "unsafe": ["python3 scripts/ci/check_unsafe.py"],
    "size": ["python3 scripts/ci/check_size.py"],
    "test": ["cargo test --locked --all-targets", "npm --prefix browser ci --no-audit --no-fund", "npm --prefix browser test"],
    "dependencies": ["cargo deny --log-level error check"],
    "dependency-graph": ["python3 scripts/ci/check_dependency_graph.py"],
    "doors": ["python3 scripts/ci/check_doors.py"],
    "boundaries": ["python3 scripts/ci/check_boundaries.py"],
    "rule-coverage": ["python3 scripts/ci/check_rule_coverage.py --tests"],
    "error-registry": ["cargo test --locked -p ceyx-contracts --lib error::tests::"],
    "types": [
        "node --version",
        "npm --prefix browser ci --no-audit --no-fund",
        "npm --prefix browser run typecheck",
    ],
    "spec-structure": ["python3 scripts/build_index.py --check"],
    "ci-scripts": ["python3 -m unittest discover -s scripts/ci/tests -t ."],
}
GUARDS = {
    "scope": "python3 scripts/ci/check_scope.py",
    "co-author": "python3 scripts/ci/check_co_author.py",
    "issue-label": "python3 scripts/ci/check_issue_label.py",
    "language": "python3 scripts/ci/check_language.py",
    "rule-coverage-issue": "python3 scripts/ci/check_rule_coverage.py --pull-request",
}
MATRIX_RUNNERS = {("ci.yml", "platforms"), ("release.yml", "build")}
RECIPES = {
    "rule-coverage-version": ["python3 scripts/ci/check_rule_coverage.py --version {{version}}"],
}


def workflow(name):
    return (WORKFLOWS / name).read_text(encoding="utf-8")


def jobs(text):
    """Return each job of a workflow, by its key, with the lines of its body."""
    body = text.split("\njobs:\n", 1)[1]
    found = {}
    for block in re.split(r"\n(?=  [a-z][a-z0-9-]*:\n)", "\n" + body):
        header = re.match(r"\n?  ([a-z][a-z0-9-]*):\n", block)
        if header:
            found[header.group(1)] = block[header.end():]
    return found


def run_blocks(text):
    """Return the text of every `run:` of a workflow, one-line or block."""
    blocks = []
    lines = text.split("\n")
    for index, line in enumerate(lines):
        match = re.match(r"^(\s*)(?:- )?run: ?(.*)$", line)
        if not match:
            continue
        if match.group(2) not in ("|", ">"):
            blocks.append(match.group(2))
            continue
        indent = len(match.group(1))
        following = []
        for next_line in lines[index + 1:]:
            if next_line.strip() and len(next_line) - len(next_line.lstrip()) <= indent + 2:
                break
            following.append(next_line)
        blocks.append("\n".join(following))
    return blocks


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


class WorkflowsTest(unittest.TestCase):
    def test_cin_1_3_every_action_is_pinned_by_hash_and_approved(self):
        for name in ("ci.yml", "guards.yml", "red-main.yml", "release.yml"):
            for used in re.findall(r"uses: (.*)", workflow(name)):
                with self.subTest(workflow=name, action=used):
                    self.assertIn(used.strip(), APPROVED_ACTIONS)

    def test_cin_1_3_least_permissions_and_no_persisted_credentials(self):
        for name in ("ci.yml", "release.yml"):
            self.assertIn("\npermissions:\n  contents: read\n", workflow(name))
        guards = workflow("guards.yml")
        self.assertIn("\npermissions:\n  contents: read\n  issues: read\n"
                      "  pull-requests: read\n", guards)
        for name in ("ci.yml", "guards.yml", "release.yml"):
            text = workflow(name)
            self.assertEqual(text.count("uses: actions/checkout@"),
                             text.count("persist-credentials: false"))

    def test_cin_1_3_every_job_has_a_runner_and_a_time_limit(self):
        for name in ("ci.yml", "guards.yml", "red-main.yml", "release.yml"):
            for job, body in jobs(workflow(name)).items():
                with self.subTest(workflow=name, job=job):
                    self.assertRegex(body, r"\n    timeout-minutes: \d+\n")
                    if (name, job) not in MATRIX_RUNNERS:
                        self.assertIn("    runs-on: ubuntu-24.04\n", body)

    def test_cin_3_4_no_secret_but_the_automatic_token(self):
        for name in ("ci.yml", "guards.yml", "red-main.yml", "release.yml"):
            text = workflow(name)
            for secret in re.findall(r"secrets\.([A-Za-z_]+)", text):
                self.assertEqual(secret, "GITHUB_TOKEN")
            for block in run_blocks(text):
                self.assertNotIn("${{", block)

    def test_cin_1_4_ci_has_one_job_per_check_running_its_recipe(self):
        found = jobs(workflow("ci.yml"))
        self.assertEqual(list(found), list(CHECKS) + ["platforms"])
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

    def test_cin_1_4_guards_have_one_job_per_check(self):
        found = jobs(workflow("guards.yml"))
        self.assertEqual(list(found), list(GUARDS))
        for check, command in GUARDS.items():
            with self.subTest(check=check):
                self.assertIn(command, run_blocks(found[check]))

    def test_cin_1_4_rule_coverage_issue_reads_the_whole_history_with_the_token(self):
        body = jobs(workflow("guards.yml"))["rule-coverage-issue"]
        self.assertIn("          fetch-depth: 0\n", body)
        self.assertIn("          GITHUB_TOKEN: ${{ secrets.GITHUB_TOKEN }}\n", body)

    def test_tst_1_1_the_release_gate_recipe_checks_a_version(self):
        found = recipes()
        for recipe, commands in RECIPES.items():
            with self.subTest(recipe=recipe):
                self.assertEqual(found[recipe], commands)
        self.assertNotIn("rule-coverage-version", "\n".join(found["check"]))

    def test_cin_3_7_red_main_opens_or_comments_an_issue(self):
        text = workflow("red-main.yml")
        self.assertIn("workflow_run:\n    workflows: [ci, storage-load]\n    types: [completed]",
                      text)
        for condition in ("(github.event.workflow_run.name == 'ci' && "
                          "github.event.workflow_run.event == 'push')",
                          "(github.event.workflow_run.name == 'storage-load' && "
                          "github.event.workflow_run.event == 'schedule')",
                          "github.event.workflow_run.head_branch == 'main'",
                          "github.event.workflow_run.conclusion == 'failure'"):
            self.assertIn(condition, text)
        self.assertIn("    permissions:\n      issues: write\n      actions: read\n", text)
        self.assertNotIn("actions/checkout", text)
        self.assertIn("main is red", text)
        self.assertIn("name: ci\n", workflow("ci.yml"))

    def test_cin_4_1_cin_4_5_publish_attaches_to_the_release_of_the_maintainer(self):
        for path in sorted(WORKFLOWS.glob("*.yml")):
            for command in ("gh release create", "git tag", "git push"):
                with self.subTest(workflow=path.name, command=command):
                    self.assertFalse(command in path.read_text(encoding="utf-8"))
        publish = jobs(workflow("release.yml"))["publish"]
        positions = [publish.find(command) for command in
                     ('gh release view "$GITHUB_REF_NAME"', 'gh release edit "$GITHUB_REF_NAME"',
                      'gh release upload "$GITHUB_REF_NAME"')]
        self.assertNotIn(-1, positions, publish)
        self.assertEqual(positions, sorted(positions))
        edit = publish[positions[1]:positions[2]]
        self.assertIn("--notes-file", edit)
        upload = publish[positions[2]:].split("\n", 1)[0]
        self.assertNotIn("--clobber", upload)


if __name__ == "__main__":
    unittest.main()
