"""The checks that a tool runs and that have no script of Ceyx fail on a violation (TST-1.8): each
test plants one in an invented crate, or in the result a job reads, and runs the command the
check runs. `scripts/ci/enforcement.toml` names them."""
import pathlib
import re
import shutil
import subprocess
import tempfile
import tomllib
import unittest

from scripts.ci.tests.test_workflows import CHECKS, jobs, run_blocks, workflow

ROOT = pathlib.Path(__file__).resolve().parents[3]
PASSING = '''//! An invented crate.

/// The bytes the crate writes.
#[must_use]
pub fn written() -> Vec<u8> {
    b"one\\n".to_vec()
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_bytes_are_the_expected_ones() {
        assert_eq!(super::written(), b"one\\n");
    }
}
'''
# What a platform that ends its lines another way would write (ENG-4.1).
OTHER_BYTES = PASSING.replace('b"one\\n".to_vec()', 'b"one\\r\\n".to_vec()')
BADLY_FORMATTED = PASSING.replace("pub fn written() -> Vec<u8> {", "pub fn written()->Vec<u8>{")
MANIFEST = '[package]\nname = "check-fixture"\nversion = "0.1.0"\nedition = "2024"\n\n[workspace]\n'


class CrateCase(unittest.TestCase):
    """Commands of the checks on an invented crate without dependencies."""

    def outcome(self, source, commands):
        """Whether every one of `commands` passes on a crate of `source`."""
        with tempfile.TemporaryDirectory() as folder:
            crate = pathlib.Path(folder)
            (crate / "src").mkdir()
            (crate / "src" / "lib.rs").write_text(source, encoding="utf-8")
            (crate / "Cargo.toml").write_text(MANIFEST, encoding="utf-8")
            for name in ("rust-toolchain.toml", "rustfmt.toml"):
                shutil.copyfile(ROOT / name, crate / name)
            self.run_in(crate, "cargo generate-lockfile --offline", check=True)
            return all(self.run_in(crate, command).returncode == 0 for command in commands)

    @staticmethod
    def run_in(crate, command, check=False):
        """Runs `command` in the folder `crate`."""
        return subprocess.run(command.split(), cwd=crate, capture_output=True, text=True, check=check)

    def assert_fails_only_on(self, violation, commands):
        """`commands` fail on the crate `violation`, and pass on the crate without it."""
        self.assertTrue(commands)
        self.assertTrue(self.outcome(PASSING, commands))
        self.assertFalse(self.outcome(violation, commands))


class ToolChecksTest(CrateCase):
    def test_tst_1_8_eng_3_3_a_badly_formatted_crate_fails_format(self):
        self.assert_fails_only_on(BADLY_FORMATTED, [CHECKS["format"][0]])

    def test_tst_1_8_cin_1_4_a_test_that_fails_fails_test(self):
        self.assert_fails_only_on(OTHER_BYTES, [CHECKS["test"][0]])

    def test_tst_1_8_eng_4_1_a_platform_that_writes_other_bytes_fails_platforms(self):
        commands = [block for block in run_blocks(jobs(workflow("ci.yml"))["platforms"])
                    if re.match(r"cargo (build|test) ", block)]
        self.assertIn("cargo test --locked --all-targets --no-fail-fast", commands)
        self.assert_fails_only_on(OTHER_BYTES, commands)


class FullMatrixTest(unittest.TestCase):
    def test_tst_1_8_cin_3_18_a_part_that_did_not_pass_fails_full_matrix(self):
        for name, job in (("full-matrix.yml", "end-to-end"), ("ci.yml", "full-matrix-end-to-end")):
            [gate] = run_blocks(jobs(workflow(name))[job])
            for result, passes in (("success", True), ("failure", False), ("cancelled", False),
                                   ("skipped", False)):
                with self.subTest(workflow=name, result=result):
                    finished = subprocess.run(["bash", "-e", "-c", gate], env={"PARTS": result}, check=False)
                    self.assertEqual(finished.returncode == 0, passes)


class DependencyPolicyTest(unittest.TestCase):
    """`cargo deny` is not in the job that runs these tests: what is proven is that the policy it
    reads, and the commands of the check, refuse what ENG-7 refuses."""

    # Technology 9.3: what `arrow` 60 brings, and nothing else.
    IGNORED = {"RUSTSEC-2026-0543": "9.3: chrono only through arrow and parquet"}
    LICENCES = {"aws-lc-rs": ["OpenSSL"], "aws-lc-sys": ["OpenSSL"], "tiny-keccak": ["CC0-1.0"]}

    def assert_only_the_accepted(self, policy):
        """Fail unless the policy ignores that advisory alone, with its reason, and lets each crate
        have the licence written here and no other crate have one."""
        ignored = policy["advisories"]["ignore"]
        self.assertEqual(ignored, [{"id": identifier, "reason": reason}
                                   for identifier, reason in self.IGNORED.items()])
        exceptions = policy["licenses"]["exceptions"]
        self.assertEqual(sorted(exceptions, key=lambda entry: entry["crate"]),
                         [{"crate": crate, "allow": allow}
                          for crate, allow in sorted(self.LICENCES.items())])

    def test_tst_1_8_eng_7_1_one_more_exception_in_the_policy_fails(self):
        text = (ROOT / "deny.toml").read_text(encoding="utf-8")
        self.assert_only_the_accepted(tomllib.loads(text))
        advisory = '    { id = "RUSTSEC-2026-0543", reason = "9.3: chrono only through arrow and parquet" },\n'
        crate = '    { crate = "tiny-keccak", allow = ["CC0-1.0"] },\n'
        for old, new in ((advisory, advisory.replace("0543", "0544")),
                         (advisory, advisory + advisory.replace("0543", "0544")),
                         (advisory, advisory.replace("9.3: chrono only", "chrono")),
                         (advisory, '    "RUSTSEC-2026-0543",\n'), (advisory, ""),
                         (crate, crate + crate.replace("tiny-keccak", "other")),
                         (crate, crate.replace("tiny-keccak", "other")),
                         (crate, crate.replace('"CC0-1.0"', '"CC0-1.0", "GPL-3.0"'))):
            with self.subTest(new=new):
                self.assertEqual(text.count(old), 1)
                with self.assertRaises(AssertionError):
                    self.assert_only_the_accepted(tomllib.loads(text.replace(old, new)))

    def test_tst_1_8_eng_7_1_the_policy_refuses_what_is_not_on_its_lists(self):
        policy = tomllib.loads((ROOT / "deny.toml").read_text(encoding="utf-8"))
        self.assert_only_the_accepted(policy)
        self.assertEqual(policy["advisories"]["yanked"], "deny")
        for kind in ("unmaintained", "unsound"):
            self.assertEqual(policy["advisories"][kind], "all")
        self.assertEqual(policy["bans"]["wildcards"], "deny")
        for kind in ("unknown-registry", "unknown-git"):
            self.assertEqual(policy["sources"][kind], "deny")
        self.assertEqual(policy["sources"]["allow-git"], [])
        self.assertEqual(policy["sources"]["allow-registry"], ["https://github.com/rust-lang/crates.io-index"])
        self.assertFalse([name for name in policy["licenses"]["allow"] if "GPL" in name])
        self.assertEqual(CHECKS["dependencies"][0], "cargo deny --log-level error check")
        self.assertIn("--audit-level=low", CHECKS["dependencies"][1])


if __name__ == "__main__":
    unittest.main()
