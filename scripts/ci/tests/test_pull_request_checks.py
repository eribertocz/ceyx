"""Tests of the checks `co-author`, `issue-label` and `language` (FLU-3.4, FLU-4.1, FLU-10.1).

Rows 2, 3 and 10 of the test cases of development-workflow.md; the issue's test cases 2, 3
and 10.
"""
import io
import json
import tempfile
import types
import unittest
from contextlib import redirect_stdout
from pathlib import Path

from scripts.ci.tests.support import SCRIPTS

import check_co_author
import check_issue_label
import check_language
import pull_request

TRAILER = "Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>"


class CoAuthorCheckTest(unittest.TestCase):
    def test_flu_3_4_commit_without_trailer_fails(self):
        commits = [("0123456789abcdef0123", "feat(text): fold (#7)\n\nBody.\n")]
        self.assertEqual(check_co_author.find_problems(commits), [
            "FLU-3.4: commit 0123456789ab has no line Co-Authored-By: Claude"
            " in the last paragraph of its message"
        ])

    def test_flu_3_4_lower_case_key_passes(self):
        message = "feat(text): fold (#7)\n\nBody.\n\nco-authored-by: Claude Opus 5.5 <x@y.z>\n"
        self.assertEqual(check_co_author.find_problems([("ab" * 20, message)]), [])

    def test_flu_3_4_trailer_among_other_trailers_passes(self):
        message = f"fix: x (#7)\n\n{TRAILER}\nClaude-Session: https://example.invalid/s\n"
        self.assertEqual(check_co_author.find_problems([("ab" * 20, message)]), [])

    def test_flu_3_4_trailer_not_in_last_paragraph_fails(self):
        message = f"fix: x (#7)\n\n{TRAILER}\n\nA later paragraph.\n"
        self.assertEqual(len(check_co_author.find_problems([("ab" * 20, message)])), 1)

    def test_flu_3_4_other_co_author_fails(self):
        message = "fix: x (#7)\n\nCo-Authored-By: Someone <x@y.z>\n"
        self.assertEqual(len(check_co_author.find_problems([("ab" * 20, message)])), 1)


class IssueLabelCheckTest(unittest.TestCase):
    def problems(self, branch, body, labels):
        return check_issue_label.find_problems(branch, body, lambda number: labels[number])

    def test_flu_4_1_issue_with_both_labels_fails(self):
        problems = self.problems("issue-7-x", "Closes #7", {7: ["spec", "impl", "approved"]})
        self.assertEqual(problems, [
            "FLU-4.1: issue #7 carries 2 of the labels spec and impl; it carries exactly one"
        ])

    def test_flu_4_1_issue_with_neither_label_fails(self):
        problems = self.problems("issue-7-x", "Closes #7", {7: ["approved"]})
        self.assertEqual(problems, [
            "FLU-4.1: issue #7 carries 0 of the labels spec and impl; it carries exactly one"
        ])

    def test_flu_4_1_label_must_match_the_branch(self):
        self.assertEqual(self.problems("issue-7-x", "Closes #7", {7: ["spec"]}), [
            "FLU-4.1: issue #7 carries spec; an issue- branch closes an issue labeled impl"
        ])
        self.assertEqual(self.problems("spec/x", "Closes #7", {7: ["impl"]}), [
            "FLU-4.1: issue #7 carries impl; a spec/ branch closes an issue labeled spec"
        ])

    def test_flu_4_1_matching_labels_pass(self):
        self.assertEqual(self.problems("issue-7-x", "Closes #7", {7: ["impl", "approved"]}), [])
        self.assertEqual(self.problems("spec/x", "Closes #7", {7: ["spec"]}), [])

    def test_flu_4_1_spec_branch_naming_no_issue_passes(self):
        self.assertEqual(self.problems("spec/x", "Nothing.", {}), [])

    def test_flu_4_1_issue_branch_naming_no_issue_fails(self):
        self.assertEqual(self.problems("issue-7-x", "Nothing.", {}), [
            "FLU-4.1: the description names no issue with Closes #<number>"
        ])


class LanguageCheckTest(unittest.TestCase):
    def test_flu_10_1_spanish_description_warns(self):
        warnings = check_language.find_warnings(
            "Add the fold", "Este cambio agrega una prueba para el usuario.", []
        )
        self.assertEqual(warnings, [
            '::warning::FLU-10.1: the description has words of another language:'
            ' "cambio", "este", "para", "prueba", "una", "usuario"'
        ])

    def test_flu_10_1_accented_characters_warn_in_title_and_commits(self):
        warnings = check_language.find_warnings(
            "¿Qué?", "English only.", [("0123456789abcdef", "fix: añadir\n")]
        )
        self.assertEqual(warnings, [
            '::warning::FLU-10.1: the title has characters of another language: "é", "¿"',
            '::warning::FLU-10.1: commit 0123456789ab has characters of another language: "ñ"',
        ])

    def test_flu_10_1_words_are_whole_words(self):
        self.assertEqual(check_language.find_warnings(
            "Update the paragraph", "Unaware of the parameter; esthetic.", []), [])

    def test_flu_10_1_language_exits_0_when_it_warns(self):
        with tempfile.TemporaryDirectory() as folder:
            event = Path(folder) / "event.json"
            event.write_text(json.dumps({"pull_request": {
                "title": "Nueva prueba", "body": None,
                "base": {"sha": "a"}, "head": {"sha": "b", "ref": "issue-7-x"},
            }}), encoding="utf-8")
            output = io.StringIO()
            with redirect_stdout(output):
                status = check_language.run(pull_request.load_event(event), lambda base, head: [])
        self.assertEqual(status, 0)
        self.assertIn("::warning::FLU-10.1: the title", output.getvalue())


class DescriptionTest(unittest.TestCase):
    """An edit of the description starts no run of `ci`: a run reads the one there is now."""

    CHECKS = ("check_scope", "check_issue_label", "check_rule_coverage")

    def test_cin_3_17_a_run_that_waited_reads_the_description_as_it_is_now(self):
        asked = []

        def rest(path):
            asked.append(path)
            return {"title": "Now", "body": "Closes #7"}

        with tempfile.TemporaryDirectory() as folder:
            event = Path(folder) / "event.json"
            event.write_text(json.dumps({"number": 12, "pull_request": {
                "title": "Before", "body": "Nothing.",
                "base": {"sha": "a"}, "head": {"sha": "b", "ref": "issue-7-x"},
            }}), encoding="utf-8")
            before = pull_request.load_event(event)
        client = types.SimpleNamespace(rest=rest)
        now = pull_request.described_now(before, client, "example", "ceyx")
        self.assertEqual(asked, ["repos/example/ceyx/pulls/12"])
        self.assertEqual((now.title, now.body), ("Now", "Closes #7"))
        self.assertEqual((now.branch, now.base, now.head), ("issue-7-x", "a", "b"))

    def test_cin_3_17_every_check_that_stops_on_the_description_reads_it_now(self):
        for check in self.CHECKS:
            with self.subTest(check=check):
                text = (SCRIPTS / f"{check}.py").read_text(encoding="utf-8")
                self.assertIn("pull = pull_request.described_now(pull, client, owner, name)", text)


if __name__ == "__main__":
    unittest.main()
