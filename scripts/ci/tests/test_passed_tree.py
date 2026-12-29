"""Tests of `passed_tree.py` (CIN-3.17): a push to `main` runs no check again only when a run of `ci`
of a pull request of this repository passed on its very tree, with every check: one of the kind `text`
or `browser` (CIN-3.9) counts only over a parent that passed. The commits are those of an invented
repository; the answers of GitHub are invented too.
"""
import contextlib
import io
import os
import pathlib
import re
import subprocess
import tempfile
import unittest
import unittest.mock
import urllib.error

import scripts.ci.tests.support  # Puts scripts/ci on the import path.

import passed_tree

REPOSITORY = "example/example"
ADDRESS = "https://github.example/runs/7"


TEXT, BROWSER, FULL = "text", "browser", "full"


def jobs_of_kind(kind):
    """Return the jobs of a run that passed, as GitHub names them: a matrix that did not run keeps
    the bare name."""
    ran = {"changes": True, "test": kind != TEXT,
           "platforms (windows-2025)" if kind == FULL else "platforms": kind == FULL}
    return [{"name": name, "conclusion": "success" if done else "skipped"}
            for name, done in ran.items()]


def run(head, kind=FULL, **changed):
    """Return the answer of GitHub for a run of `ci` that passed on `head`; `jobs` is what it
    answers for the jobs of that run."""
    return {"id": f"{kind}-{head}", "jobs": jobs_of_kind(kind), "head_sha": head, "event": "pull_request", "status": "completed",
            "conclusion": "success", "head_repository": {"full_name": REPOSITORY},
            "html_url": ADDRESS, **changed}


class PassedTreeTest(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.root = pathlib.Path(folder.name)
        self.addCleanup(os.chdir, os.getcwd())
        os.chdir(self.root)
        self.git("init", "--quiet", "--initial-branch", "main")
        self.commit("base", "one\n")
        self.git("switch", "--quiet", "--create", "issue-1-one")
        self.head = self.commit("change", "two\n")

    def git(self, *arguments):
        """Run git with an invented author; return what it prints."""
        return subprocess.run(["git", "-c", "user.name=Fixture", "-c",
                               "user.email=fixture@example.com", *arguments], cwd=self.root,
                              check=True, capture_output=True, text=True).stdout.strip()

    def commit(self, name, text):
        """Commit the file `name` with `text`; return the commit."""
        (self.root / name).write_text(text, encoding="utf-8")
        self.git("add", ".")
        self.git("commit", "--quiet", "--message", name)
        return self.git("rev-parse", "HEAD")

    def merge_next(self, name):
        """Merge a new pull request that has the last commit of `main`; return its head and the
        commit of the merge."""
        self.git("switch", "--quiet", "--create", f"spec/{name}", "main")
        head = self.commit(name, f"{name}\n")
        self.git("switch", "--quiet", "main")
        self.git("merge", "--quiet", "--no-ff", "--message", f"merge {name}", f"spec/{name}")
        return head, self.git("rev-parse", "HEAD")

    def merge(self, *options):
        """Merge the branch into `main`, as the code host does; return the commit."""
        self.git("switch", "--quiet", "main")
        self.git("merge", "--quiet", "--no-ff", *options, "--message", "merge", "issue-1-one")
        return self.git("rev-parse", "HEAD")

    def outcome(self, pushed, answer):
        """Run the script on the push of a commit when GitHub answers `answer`, runs or an error;
        return its output of the step, its summary and the addresses it asked for."""
        asked = []

        def rest(path):
            asked.append(path)
            if isinstance(answer, Exception):
                raise answer
            jobs = re.search(r"/actions/runs/([^/]+)/jobs\?", path)
            if jobs:
                return {"jobs": next(run["jobs"] for run in answer if run["id"] == jobs[1])}
            event, head = re.search(r"\?event=(\w+)&head_sha=(\w+)&", path).groups()
            return {"workflow_runs": [run for run in answer if run["head_sha"] == head
                                      and run["event"] == event]}

        client = unittest.mock.Mock(rest=rest)
        files = {name: self.root / ".git" / name for name in ("GITHUB_OUTPUT", "GITHUB_STEP_SUMMARY")}
        for file in files.values():
            file.write_text("", encoding="utf-8")
        variables = {**{name: str(file) for name, file in files.items()}, "GITHUB_SHA": pushed,
                     "GITHUB_REPOSITORY": REPOSITORY}
        with unittest.mock.patch.dict(os.environ, variables), \
                unittest.mock.patch("github_api.client_from_environment", return_value=client), \
                contextlib.redirect_stdout(io.StringIO()):
            self.assertEqual(passed_tree.main(), 0)
        return (*(file.read_text(encoding="utf-8") for file in files.values()), asked)

    def assert_every_check_runs(self, pushed, answer):
        self.assertEqual(self.outcome(pushed, answer)[:2], ("passed=false\n", ""))

    def test_cin_3_17_the_tree_of_a_pull_request_that_passed_runs_no_check_and_names_the_run(self):
        output, summary, asked = self.outcome(self.merge(), [run(self.head)])
        self.assertEqual(output, "passed=true\n")
        self.assertIn(ADDRESS, summary)
        self.assertEqual(asked[0], f"repos/{REPOSITORY}/actions/workflows/ci.yml/runs"
                                   f"?event=pull_request&head_sha={self.head}&per_page=100")

    def test_cin_3_17_a_tree_that_differs_in_one_byte_runs_every_check(self):
        self.merge("--no-commit")
        (self.root / "change").write_text("twO\n", encoding="utf-8")
        self.git("add", ".")
        self.git("commit", "--quiet", "--message", "merge")
        self.assert_every_check_runs(self.git("rev-parse", "HEAD"), [run(self.head)])

    def test_cin_3_17_a_main_that_moved_after_the_pull_request_runs_every_check(self):
        self.git("switch", "--quiet", "main")
        self.commit("other", "three\n")
        self.assert_every_check_runs(self.merge(), [run(self.head)])

    def test_cin_3_17_a_change_of_main_undone_since_the_run_runs_every_check(self):
        """The tree of the merge is that of the head, but a run may have checked another one."""
        self.git("switch", "--quiet", "main")
        self.commit("other", "three\n")
        self.git("revert", "--no-edit", "HEAD")
        pushed = self.merge()
        self.assertEqual(passed_tree.tree_of(pushed), passed_tree.tree_of(self.head))
        self.assert_every_check_runs(pushed, [run(self.head)])

    def test_cin_3_17_a_main_that_gained_only_what_the_head_already_has_runs_no_check(self):
        """A paired `spec/` branch (CIN-3.11), merged first: the head carries its commit."""
        self.git("branch", "spec/one", self.head)
        self.head = self.commit("more", "four\n")
        self.git("switch", "--quiet", "main")
        self.git("merge", "--quiet", "--no-ff", "--message", "merge spec", "spec/one")
        self.assertEqual(self.outcome(self.merge(), [run(self.head)])[0], "passed=true\n")

    def test_cin_3_17_only_a_run_of_ci_of_this_repository_that_passed_on_the_head_counts(self):
        pushed = self.merge()
        for changed in ({"head_repository": {"full_name": "fork/example"}},
                        {"head_repository": None}, {"conclusion": "failure"},
                        {"conclusion": "cancelled"}, {"conclusion": "skipped"},
                        {"status": "in_progress", "conclusion": None}, {"event": "push"},
                        {"head_sha": pushed}):
            with self.subTest(changed=changed):
                self.assert_every_check_runs(pushed, [run(self.head, **changed)])
        self.assert_every_check_runs(pushed, [])

    def test_cin_3_17_code_whose_push_was_dropped_is_checked_by_the_next_push(self):
        """A, of code, merges after `main` moved, and its push waits; B, of text or of the browser,
        merges and takes its place. The run of B did not check the code of A."""
        self.git("switch", "--quiet", "main")
        self.commit("other", "three\n")
        merged = self.merge()
        for kind in (TEXT, BROWSER):
            with self.subTest(kind=kind):
                head, pushed = self.merge_next(kind)
                dropped = run(merged, event="push", conclusion="cancelled")
                self.assert_every_check_runs(pushed, [run(self.head), run(head, kind), dropped])
                self.git("reset", "--quiet", "--hard", merged)

    def test_cin_3_17_a_run_of_text_counts_over_a_push_that_ran_every_check(self):
        self.git("switch", "--quiet", "main")
        self.commit("other", "three\n")
        merged = self.merge()
        for kind in (TEXT, BROWSER):
            with self.subTest(kind=kind):
                head, pushed = self.merge_next(kind)
                answer = [run(head, kind), run(merged, event="push")]
                self.assertEqual(self.outcome(pushed, answer)[0], "passed=true\n")
                self.git("reset", "--quiet", "--hard", merged)

    def test_cin_3_17_a_push_that_ran_only_changes_counts_as_nothing_by_itself(self):
        self.git("switch", "--quiet", "main")
        self.commit("other", "three\n")
        merged = self.merge()
        head, pushed = self.merge_next("one")
        self.assert_every_check_runs(pushed, [run(head, TEXT), run(merged, TEXT, event="push")])

    def test_cin_3_17_texts_one_over_another_count_down_to_a_run_that_checked_everything(self):
        self.merge()
        answer = [run(self.head)]
        for index in range(passed_tree.STEPS_BACK):
            head, pushed = self.merge_next(f"text-{index}")
            answer.append(run(head, TEXT))
            if index == 1:
                self.assertEqual(self.outcome(pushed, answer)[0], "passed=true\n")
                self.assert_every_check_runs(pushed, answer[1:])
                self.assert_every_check_runs(pushed, [answer[0], answer[2]])
        self.assertEqual(self.outcome(pushed, answer)[0], "passed=true\n")
        head, pushed = self.merge_next("one-too-many")
        self.assert_every_check_runs(pushed, [*answer, run(head, TEXT)])

    def test_cin_3_17_a_commit_that_is_no_merge_runs_every_check(self):
        self.git("switch", "--quiet", "main")
        self.assert_every_check_runs(self.commit("change", "two\n"), [run(self.head)])

    def test_cin_3_17_when_github_does_not_answer_every_check_runs(self):
        self.assert_every_check_runs(self.merge(), urllib.error.URLError("no answer"))


if __name__ == "__main__":
    unittest.main()
