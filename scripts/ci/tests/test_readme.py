"""Tests of the README of the repository (ADM-9.3, for its 0.2.0 part): every command it shows
is one the repository defines, spelled as the `justfile`, the manifests of the crates and the
table of commands of the executable spell it. They read the committed files; no network.
"""
import pathlib
import re
import shlex
import unittest

ROOT = pathlib.Path(__file__).resolve().parents[3]
README = ROOT / "README.md"
JUSTFILE = ROOT / "justfile"
ARGUMENTS = ROOT / "crates" / "commands" / "src" / "arguments.rs"
EXECUTABLE = "./target/release/ceyx"

FENCE = re.compile(r"^```(\w*)\n(.*?)^```$", re.MULTILINE | re.DOTALL)
RECIPE = re.compile(r"^([a-z][a-z0-9-]*)(?: [^:=]*)?:(?!=)", re.MULTILINE)
COMMAND_ENTRY = re.compile(r"words: &\[([^\]]*)\],\s*name: [^,]+,\s*options: &\[([^\]]*)\]")
OPTION_TEXT = re.compile(r"Self::(\w+) => \"(--[a-z-]+)\"")
PACKAGE_NAME = re.compile(r"^name = \"([a-z0-9-]+)\"", re.MULTILINE)
BINARY_NAME = re.compile(r"^\[\[bin\]\]\nname = \"([a-z0-9-]+)\"", re.MULTILINE)


def shell_commands(text):
    """Return each command of the `sh` blocks of `text`, as its words, comments left out."""
    commands = []
    for language, body in FENCE.findall(text):
        if language != "sh":
            continue
        for line in body.splitlines():
            if line.strip() and not line.lstrip().startswith("#"):
                commands.append(shlex.split(line))
    return commands


def recipes():
    """Return the names of the recipes of the `justfile`."""
    return set(RECIPE.findall(JUSTFILE.read_text(encoding="utf-8")))


def executable_commands():
    """Return each command of the table of the executable: its words and its options."""
    source = ARGUMENTS.read_text(encoding="utf-8")
    spelling = dict(OPTION_TEXT.findall(source))
    table = {}
    for words, options in COMMAND_ENTRY.findall(source):
        key = tuple(re.findall(r"\"([^\"]+)\"", words))
        names = re.findall(r"OptionName::(\w+)", options)
        table[key] = {spelling[name] for name in names}
    return table


def binaries():
    """Return the names of the packages that build an executable, with their executable."""
    found = {}
    for manifest in (ROOT / "crates").glob("*/Cargo.toml"):
        text = manifest.read_text(encoding="utf-8")
        package = PACKAGE_NAME.search(text)
        binary = BINARY_NAME.search(text)
        if package and binary:
            found[package.group(1)] = binary.group(1)
    return found


def problem_of_cargo(words):
    """Return what is wrong with a `cargo build` command, or None."""
    if words[1:3] != ["build", "--locked"] or "--release" not in words or "-p" not in words:
        return "a cargo command other than `cargo build --locked --release -p <package>`"
    position = words.index("-p") + 1
    package = words[position] if position < len(words) else ""
    if binaries().get(package) != "ceyx":
        return f"the package {package!r} does not build the executable `ceyx`"
    return None


def problem_of_executable(words):
    """Return what is wrong with a command of the executable, or None."""
    table = executable_commands()
    arguments = words[1:]
    for command, options in sorted(table.items(), key=lambda entry: -len(entry[0])):
        if tuple(arguments[: len(command)]) == command:
            given = [word for word in arguments[len(command):] if word.startswith("-")]
            unknown = [option for option in given if option not in options]
            if unknown:
                return f"the options {unknown} are not options of `ceyx {' '.join(command)}`"
            return None
    return f"`ceyx {' '.join(arguments)}` is not a command of the executable"


def problem_of(words):
    """Return what is wrong with one command of the README, or None when it exists."""
    if not words:
        return "an empty command"
    if words[0] == "just":
        if len(words) != 2 or words[1] not in recipes():
            return f"`{' '.join(words)}` is not a recipe of the justfile"
        return None
    if words[0] == "cargo":
        return problem_of_cargo(words)
    if words[0] == EXECUTABLE:
        return problem_of_executable(words)
    return f"`{' '.join(words)}` is a command the test does not know"


class ReadmeCommandsTest(unittest.TestCase):
    """ADM-9.3: each command of the README exists as the repository spells it."""

    def test_adm_9_3_every_command_of_the_readme_exists(self):
        commands = shell_commands(README.read_text(encoding="utf-8"))
        self.assertTrue(commands, "the README shows no command")
        problems = [problem for problem in map(problem_of, commands) if problem]
        self.assertEqual(problems, [])

    def test_adm_9_3_the_readme_builds_and_runs_ceyx_check(self):
        commands = shell_commands(README.read_text(encoding="utf-8"))
        self.assertIn("cargo", [words[0] for words in commands])
        self.assertIn(["check"], [words[1:2] for words in commands if words[0] == EXECUTABLE])
        self.assertIn(["just", "check"], commands)

    def test_adm_9_3_a_recipe_that_does_not_exist_is_found(self):
        self.assertIsNotNone(problem_of(["just", "chek"]))
        self.assertIsNone(problem_of(["just", "check"]))

    def test_adm_9_3_a_command_of_the_executable_misspelled_is_found(self):
        self.assertIsNotNone(problem_of([EXECUTABLE, "chek", "--config", "ceyx.toml"]))
        self.assertIsNotNone(problem_of([EXECUTABLE, "check", "--configuration", "ceyx.toml"]))
        self.assertIsNotNone(problem_of([EXECUTABLE, "schema", "--config", "ceyx.toml"]))
        self.assertIsNone(problem_of([EXECUTABLE, "check", "--config", "ceyx.toml"]))
        self.assertIsNone(problem_of([EXECUTABLE, "storage", "check", "--config", "c.toml"]))

    def test_adm_9_3_a_build_of_another_package_is_found(self):
        self.assertIsNotNone(problem_of(["cargo", "build", "--locked", "--release", "-p", "ceyx-x"]))
        self.assertIsNotNone(problem_of(["cargo", "run"]))
        self.assertIsNone(problem_of(["cargo", "build", "--locked", "--release", "-p", "ceyx"]))

    def test_adm_9_3_an_unknown_command_is_found(self):
        self.assertIsNotNone(problem_of(["make", "all"]))


if __name__ == "__main__":
    unittest.main()
