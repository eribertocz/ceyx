"""Tests of the job `changes`: which checks the paths of a pull request run (CIN-3.9)."""
import unittest

import scripts.ci.tests.support  # Puts scripts/ci on the import path.

from changed_paths import (
    BROWSER,
    FULL,
    TEXT,
    kind_of_change,
    platform_targets,
    platform_targets_output,
)

PULL_REQUEST = "pull_request"


class ChangedPathsTest(unittest.TestCase):
    def assert_kind(self, event, paths, expected):
        self.assertEqual(kind_of_change(event, paths), expected)

    def test_cin_3_9_case_1_specification_text_is_text(self):
        self.assert_kind(PULL_REQUEST, ["spec/interface/navigation.md", "spec/lessons.md"], TEXT)

    def test_cin_3_9_case_2_the_error_registry_is_read_by_code(self):
        self.assert_kind(PULL_REQUEST, ["spec/lessons.md", "spec/reference/error-codes.md"], FULL)

    def test_cin_3_9_case_3_the_contracts_of_the_specification_are_read_by_checks(self):
        self.assert_kind(PULL_REQUEST, ["spec/contracts/person.md"], FULL)

    def test_cin_3_9_case_4_a_schema_is_not_text(self):
        self.assert_kind(PULL_REQUEST, ["contracts/schemas/ceyx.person.schema.json"], FULL)

    def test_cin_3_9_case_5_agent_instructions_and_issue_templates_are_text(self):
        self.assert_kind(
            PULL_REQUEST, ["AGENTS.md", ".github/ISSUE_TEMPLATE/implementation.md"], TEXT
        )

    def test_cin_3_9_case_6_the_specification_scope_is_read_by_checks(self):
        self.assert_kind(PULL_REQUEST, [".github/specification-scope.txt"], FULL)

    def test_cin_3_9_case_33_the_list_of_approved_issues_with_the_status_is_text(self):
        self.assert_kind(PULL_REQUEST, ["spec/status.md", ".github/approved-issues.txt"], TEXT)

    def test_cin_3_9_case_33_the_list_of_paired_branches_alone_is_text(self):
        self.assert_kind(PULL_REQUEST, [".github/paired-branches.txt"], TEXT)

    def test_cin_3_9_case_7_a_push_to_main_runs_everything(self):
        self.assert_kind("push", ["spec/lessons.md"], FULL)

    def test_cin_3_9_case_7a_browser_and_text_skip_only_platforms(self):
        self.assert_kind(PULL_REQUEST, ["browser/src/app.ts", "spec/lessons.md"], BROWSER)

    def test_cin_3_9_case_7b_browser_and_server_run_everything(self):
        self.assert_kind(PULL_REQUEST, ["browser/src/app.ts", "crates/contracts/build.rs"], FULL)

    def test_cin_3_9_every_text_path_of_the_rule(self):
        for path in ("spec/README.md", "drafts/idea.md", "CLAUDE.md", "LICENSE",
                     ".claude/settings.json", ".github/CODEOWNERS",
                     ".github/PULL_REQUEST_TEMPLATE.md", ".github/approved-issues.txt",
                     ".github/paired-branches.txt"):
            with self.subTest(path=path):
                self.assert_kind(PULL_REQUEST, [path], TEXT)

    def test_cin_3_9_paths_read_by_code_or_checks_are_not_text(self):
        for path in ("spec/architecture/order.md", "spec/contracts/README.md",
                     ".github/workflows/ci.yml", ".claude", "AGENTS.md.orig", "specs/a.md",
                     "browser-dependencies.toml", "scripts/ci/changed_paths.py"):
            with self.subTest(path=path):
                self.assertNotEqual(kind_of_change(PULL_REQUEST, [path]), TEXT)

    def test_cin_3_9_browser_dependencies_alone_skip_only_platforms(self):
        self.assert_kind(PULL_REQUEST, ["browser-dependencies.toml"], BROWSER)

    def test_cin_3_9_nothing_changed_runs_everything(self):
        self.assert_kind(PULL_REQUEST, [], FULL)

    def test_cin_3_9_every_other_event_runs_everything(self):
        for event in ("push", "schedule", "workflow_dispatch", "merge_group"):
            with self.subTest(event=event):
                self.assert_kind(event, ["AGENTS.md"], FULL)


class PlatformTargetsTest(unittest.TestCase):
    def test_cin_3_9_case_27_a_pull_request_runs_platforms_on_windows_only(self):
        self.assertEqual(kind_of_change(PULL_REQUEST, ["crates/contracts/build.rs"]), FULL)
        self.assertEqual(platform_targets(PULL_REQUEST), ["windows-2025"])

    def test_cin_3_9_case_27_a_push_to_main_runs_platforms_on_macos_too(self):
        self.assertEqual(
            platform_targets("push"), ["macos-15-intel", "macos-15", "windows-2025"]
        )

    def test_cin_3_9_every_other_event_runs_platforms_on_every_target(self):
        for event in ("push", "schedule", "workflow_dispatch", "release", "merge_group"):
            with self.subTest(event=event):
                self.assertIn("macos-15", platform_targets(event))
                self.assertIn("macos-15-intel", platform_targets(event))

    def test_cin_3_9_case_27_the_output_excludes_macos_from_the_matrix_of_a_pull_request(self):
        self.assertEqual(
            platform_targets_output(PULL_REQUEST),
            'platforms_exclude=[{"os":"macos-15-intel"},{"os":"macos-15"}]',
        )

    def test_cin_3_9_case_27_the_output_excludes_nothing_on_main(self):
        self.assertEqual(platform_targets_output("push"), "platforms_exclude=[]")


if __name__ == "__main__":
    unittest.main()
