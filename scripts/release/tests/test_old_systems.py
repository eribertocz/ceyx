"""Tests of `old_systems.py` and `program_file.py` (REL-1.7): what a program needs of its system,
and its commands in the three oldest Linux systems. The programs are invented (`programs.py`)."""
import contextlib
import io
import pathlib
import tempfile
import unittest

from scripts.release import old_systems, rehearsal
from scripts.release.tests import programs

PLATFORMS = old_systems.platforms.BY_IDENTIFIER
LINUX = PLATFORMS["linux-x86-64"]
MACOS = PLATFORMS["macos-arm64"]
WINDOWS = PLATFORMS["windows-x86-64"]
REFUSED = old_systems.Answer(2, b"FAIL arguments CYX_ADM_ARGUMENTS_INVALID\nnot run\n")


class LinuxProgramTest(unittest.TestCase):
    def test_rel_1_7_a_symbol_of_glibc_2_34_passes(self):
        program = programs.linux_program({"GLIBC_2.2.5": ["free"], "GLIBC_2.34": ["dlsym"]})
        self.assertEqual(old_systems.problems_of(LINUX, program), [])

    def test_rel_1_7_a_symbol_of_glibc_2_35_stops_the_release_and_is_named(self):
        program = programs.linux_program({"GLIBC_2.2.5": ["free"], "GLIBC_2.35": ["hypot"]})
        self.assertEqual(old_systems.problems_of(LINUX, program),
                         ["it needs GLIBC_2.35 of libc.so.6 (hypot)"])

    def test_rel_1_7_a_version_of_glibc_without_a_number_stops_the_release(self):
        for version in ("GLIBC_ABI_DT_RELR", "GLIBC_PRIVATE", "GLIBC_3.0"):
            with self.subTest(version=version):
                program = programs.linux_program({version: []})
                self.assertEqual(old_systems.problems_of(LINUX, program),
                                 [f"it needs {version} of libc.so.6 (no symbol)"])

    def test_rel_1_7_a_library_that_a_minimal_system_lacks_stops_the_release(self):
        program = programs.linux_program({"GLIBC_2.34": []}, ["libc.so.6", "libssl.so.3"])
        self.assertEqual(old_systems.problems_of(LINUX, program),
                         ["it loads libssl.so.3, which a minimal system lacks"])

    def test_rel_1_7_a_file_that_cannot_be_read_is_not_proved(self):
        whole = programs.linux_program({"GLIBC_2.34": ["dlsym"]})
        for platform, content in ((LINUX, b"#!/bin/sh\n"), (LINUX, whole[:-80]), (LINUX, whole[:50]),
                                  (MACOS, whole), (MACOS, b""), (WINDOWS, whole), (WINDOWS, b"MZ")):
            with self.subTest(platform=platform.identifier, size=len(content)):
                self.assertEqual(len(old_systems.problems_of(platform, content)), 1)


class OtherProgramTest(unittest.TestCase):
    def test_rel_1_7_a_program_for_macos_14_passes_and_one_for_a_later_system_stops(self):
        for major, minor in ((11, 0), (14, 0)):
            self.assertEqual(old_systems.problems_of(MACOS, programs.macos_program(major, minor)), [])
        for major, minor in ((14, 1), (15, 0)):
            self.assertEqual(old_systems.problems_of(MACOS, programs.macos_program(major, minor)),
                             [f"it is built for macOS {major}.{minor}, later than macOS 14"])

    def test_rel_1_7_a_program_for_a_windows_later_than_10_0_stops(self):
        self.assertEqual(old_systems.problems_of(WINDOWS, programs.windows_program((10, 0))), [])
        self.assertEqual(old_systems.problems_of(WINDOWS, programs.windows_program((10, 1))),
                         ["it is built for Windows 10.1, later than 10.0"])

    def test_rel_1_7_a_runtime_that_windows_does_not_have_stops(self):
        program = programs.windows_program(libraries=["KERNEL32.dll", "VCRUNTIME140.dll"])
        self.assertEqual(old_systems.problems_of(WINDOWS, program),
                         ["it loads VCRUNTIME140.dll, which Windows does not have by itself"])


class RunTest(unittest.TestCase):
    def problems(self, answers, rehearsal=False):
        """Return what `run_problems` finds when `answers` answers each command line."""
        return old_systems.run_problems("/built/ceyx", rehearsal, answers)

    def test_rel_1_7_both_commands_run_in_the_three_systems_pinned_by_digest(self):
        commands = []

        def answers(command):
            commands.append(command)
            return old_systems.Answer(0, b"")

        self.assertEqual(self.problems(answers), ([], []))
        self.assertEqual(len(commands), 8)
        for image in old_systems.OLD_LINUX:
            self.assertRegex(image, r":[a-z0-9.-]+@sha256:[0-9a-f]{64}$")
            for command in ("version", "schema"):
                self.assertIn(old_systems.in_image(image, "/built/ceyx", command), commands)

    def test_rel_1_7_a_command_that_fails_in_one_system_stops_the_release(self):
        def answers(command):
            broken = any("debian" in word for word in command) and command[-1] == "schema"
            return old_systems.Answer(1, b"") if broken else old_systems.Answer(0, b"")

        for rehearsal in (False, True):
            problems, _ = self.problems(answers, rehearsal)
            self.assertEqual(len(problems), 1)
            self.assertIn("debian:12", problems[0])

    def test_rel_1_7_only_a_pull_request_tolerates_a_command_the_program_does_not_have(self):
        def answers(command):
            return REFUSED if command[-1] == "version" else old_systems.Answer(0, b"")

        problems, notes = self.problems(answers, rehearsal=True)
        self.assertEqual((problems, len(notes)), ([], 1))
        self.assertIn("`ceyx version`", notes[0])
        self.assertEqual(self.problems(answers), (["`ceyx version` ended with 2 on this machine"], []))

    def test_rel_1_7_a_pull_request_does_not_tolerate_another_failure(self):
        def answers(_):
            return old_systems.Answer(2, b"FAIL schema CYX_INTERNAL\n")

        self.assertEqual(len(self.problems(answers, rehearsal=True)[0]), 2)

    def test_rel_1_7_what_is_tolerated_is_named_in_the_summary_of_the_run(self):
        with tempfile.TemporaryDirectory() as folder:
            summary = pathlib.Path(folder) / "summary.md"
            with contextlib.redirect_stdout(io.StringIO()):
                rehearsal.write_notes(["REL-1.7: a note"], str(summary))
            self.assertEqual(summary.read_text(encoding="utf-8"), "- REL-1.7: a note\n")


if __name__ == "__main__":
    unittest.main()
