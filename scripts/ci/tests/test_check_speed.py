"""Tests of the budgets of speed, `check_speed.py` (PRF-7), of the reference machines (PRF-2.1 to
PRF-2.5) and of the fixtures and the laboratory of `perf/` (PRF-2.6 to PRF-2.13; performance.md
test cases 6, 7 and 35). `perf/` is a workspace of its own, outside `test`: its format, its lints
and its own tests run here."""
import io
import json
import os
import pathlib
import re
import subprocess
import tempfile
import tomllib
import unittest

from scripts.ci.tests.support import SCRIPTS, TemporaryRepository

import check_speed
from check_speed import BUDGETS, COUNTS, COUNTS_FILE, MACHINES_FILE, NOT_REFERENCE, Machine

ROOT = SCRIPTS.parent.parent
MACHINES = tomllib.loads((ROOT / MACHINES_FILE).read_text(encoding="utf-8"))
SERVER = MACHINES["reference_server"]
COMPUTER = MACHINES["reference_computer"]
PHONE = MACHINES["phone_profile"]
ON_THE_REFERENCE = Machine(SERVER["image_os"], SERVER["processors"][0], SERVER["cores"])
ELSEWHERE = Machine("", "An invented processor", 4)
COMMITTED = 1_000
FIXTURES_FILE = "perf/counts/fixtures.json"
IMAGE_TESTS = "browser/tests/end-to-end"
SPEED_TESTS = "browser/tests/speed"


def text_of(relative):
    """Return the text of the file at `relative` of this repository."""
    return (ROOT / relative).read_text(encoding="utf-8")


def recipe_of(name):
    """Return the lines of the recipe `name` of the justfile."""
    after = re.split(rf"\n{name}(?: [^\n]*)?:[^\n]*\n", text_of("justfile"), maxsplit=1)[1]
    return [line.strip() for line in after.split("\n\n")[0].split("\n")]


def lines_of(measurements, unit):
    """Return the text that measured `measurements`, a value by name, in `unit`."""
    return "".join(f"{name} {value} {unit} runs {value}\n" for name, value in measurements.items())


def at_their_bounds(over=None):
    """Return the text where every time is its budget, but that of `over`, 1 % more."""
    return "".join(
        lines_of({budget.name: budget.bound * (1.01 if budget.name == over else 1)}, budget.unit)
        for budget in BUDGETS)


class BudgetsTest(unittest.TestCase):
    """The comparison of invented measurements with an invented repository, whose committed counts
    are all 1 000 and whose reference machines are the real ones."""

    def setUp(self):
        self.repository = TemporaryRepository(self)
        self.repository.write(MACHINES_FILE, text_of(MACHINES_FILE))
        self.repository.write(COUNTS_FILE, json.dumps({count.name: COMMITTED for count in COUNTS}))

    def compare(self, kind, text, machine=ON_THE_REFERENCE):
        """Return the exit status and the output of the comparison of `text`."""
        path = self.repository.write("measured.txt", text)
        output = io.StringIO()
        status = check_speed.main(self.repository.root, ["compare", kind, str(path)], output,
                                  machine)
        return status, output.getvalue()

    def counts(self, value, **others):
        """Return the text of every count at `value`, but those of `others`."""
        return lines_of({count.name: value for count in COUNTS} | others, "instructions")

    def test_prf_7_2_test_case_35_a_count_11_percent_above_its_committed_value_fails(self):
        self.assertEqual(self.compare("counts", self.counts(1_100))[0], 0)
        status, output = self.compare("counts", self.counts(1_110))
        self.assertEqual(status, 1)
        for count in COUNTS:
            self.assertIn(f"PRF-7.2: {count.name} is 11.0% over its committed count 1000", output)

    def test_prf_7_2_a_count_that_was_not_measured_or_not_committed_fails(self):
        first = COUNTS[0].name
        others = lines_of({count.name: 1_000 for count in COUNTS[1:]}, "instructions")
        status, output = self.compare("counts", others)
        self.assertEqual((status, f"{first} was not measured" in output), (1, True))
        for committed, problem in (({}, f"{first} has no committed count"),
                                   ({"another": 5}, "has another, which nothing counts"),
                                   ({first: 0}, "does not hold a positive integer"),
                                   ([], "does not hold a positive integer")):
            with self.subTest(committed=committed):
                self.repository.write(COUNTS_FILE, json.dumps(committed))
                status, output = self.compare("counts", self.counts(1_000))
                self.assertEqual((status, problem in output), (1, True), output)

    def test_prf_7_3_a_time_over_its_budget_fails_on_the_reference_machine(self):
        self.assertEqual(self.compare("absolute", at_their_bounds())[0], 0)
        for budget in BUDGETS:
            with self.subTest(budget=budget.name):
                status, output = self.compare("absolute", at_their_bounds(budget.name))
                self.assertEqual(status, 1)
                took = re.findall(r"PRF-7.3: (\S+) took", output)
                self.assertEqual(took, [budget.name], output)
        status, output = self.compare("absolute", "")
        self.assertEqual((status, "was not measured" in output), (1, True))

    def test_prf_2_1_test_case_6_a_measurement_on_another_machine_says_so_and_gates_nothing(self):
        slow = lines_of({budget.name: budget.bound * 100 for budget in BUDGETS}, "ms")
        for machine in (ELSEWHERE,
                        Machine("ubuntu22", ON_THE_REFERENCE.processor, 4),
                        Machine(SERVER["image_os"], ON_THE_REFERENCE.processor, 2),
                        Machine(SERVER["image_os"], "An invented processor", 4)):
            for text in (slow, ""):
                with self.subTest(machine=machine, text=text):
                    status, output = self.compare("absolute", text, machine)
                    self.assertEqual(status, 0)
                    self.assertEqual(output.count(NOT_REFERENCE), len(BUDGETS))

    def test_prf_2_1_the_machine_is_read_from_the_runner_and_its_processor(self):
        processors = self.repository.write(
            "cpuinfo", f"processor : 0\nmodel name\t: {ON_THE_REFERENCE.processor}\n\n" * 4)
        hosted = {"RUNNER_ENVIRONMENT": "github-hosted", "ImageOS": SERVER["image_os"]}
        machine = check_speed.this_machine(hosted, processors)
        self.assertEqual(machine, ON_THE_REFERENCE)
        said = check_speed.describe_machine(MACHINES, machine)
        self.assertEqual(said[0], "reference_server: this machine")
        self.assertIn(NOT_REFERENCE, said[1])
        own = check_speed.this_machine({**hosted, "RUNNER_ENVIRONMENT": "self-hosted"}, processors)
        self.assertEqual(own.image_os, "")
        nowhere = check_speed.this_machine({}, pathlib.Path("/nothing/cpuinfo"))
        self.assertEqual(nowhere, Machine("", "", 0))

    def test_prf_7_6_a_measurement_twice_is_refused_and_nothing_measures_again(self):
        name = BUDGETS[0].name
        text = lines_of({name: 9.0}, "ms") + lines_of({name: 0.1}, "ms")
        status, output = self.compare("absolute", text)
        self.assertEqual((status, f"{name} was measured twice" in output), (1, True))
        for recipe in ("speed-budgets", "speed-absolute"):
            commands = recipe_of(recipe)
            self.assertEqual(len(commands), len(set(commands)))
            for command in commands:
                self.assertNotRegex(command, r"\|\||\bretry\b|\bfor\b|\bwhile\b|\buntil\b")
        self.assertIn("  retries: 0,\n", text_of(f"{SPEED_TESTS}/playwright.config.ts"))

    def test_prf_7_6_the_committed_counts_change_only_with_the_yes_of_the_maintainer(self):
        owners = text_of(".github/CODEOWNERS")
        self.assertRegex(owners, r"(?m)^/perf/counts/\s+@\w+$")
        path = self.repository.write("measured.txt", self.counts(1_234))
        self.assertEqual(check_speed.main(self.repository.root, ["write-counts", str(path)]), 0)
        self.assertEqual(self.compare("counts", self.counts(1_234))[0], 0)


class KindsOfTestTest(unittest.TestCase):
    """The kinds of test of speed of this repository (PRF-7.1)."""

    def test_prf_7_1_speed_is_tested_by_its_recipes_and_by_no_other_test(self):
        self.assertIn("python3 scripts/ci/check_speed.py compare counts target/speed/counts.txt",
                      recipe_of("speed-budgets"))
        self.assertIn(
            "python3 scripts/ci/check_speed.py compare absolute target/speed/absolute.txt",
            recipe_of("speed-absolute"))
        # The tests of the server have no clock but its port (ENG-4.2). In the browser, a time is
        # taken from its trace, on a processor slowed for it: only the tests of speed have either.
        for path in sorted((ROOT / "browser/tests").rglob("*.ts")):
            relative = path.relative_to(ROOT).as_posix()
            if relative.startswith(SPEED_TESTS):
                continue
            with self.subTest(path=relative):
                self.assertNotRegex(path.read_text(encoding="utf-8"),
                                    r"startTracing|setCPUThrottlingRate")

    def test_prf_7_5_an_image_test_never_measures_speed_nor_a_speed_test_compares_images(self):
        for path in sorted((ROOT / SPEED_TESTS).rglob("*.ts")):
            with self.subTest(path=path.name):
                self.assertNotRegex(path.read_text(encoding="utf-8"),
                                    r"toHaveScreenshot|toMatchSnapshot|\.screenshot\(")
        for path in sorted((ROOT / IMAGE_TESTS).rglob("*.image.end-to-end.ts")):
            with self.subTest(path=path.name):
                self.assertNotRegex(path.read_text(encoding="utf-8"),
                                    r"performance\.|Date\.now|startTracing")

    def test_prf_7_2_the_counts_are_of_the_fixtures_and_of_the_functions_that_hold_the_work(self):
        files = sorted((ROOT / "crates/ceyx/examples/speed").glob("*.rs"))
        source = "".join(path.read_text(encoding="utf-8") for path in files)
        recipe = "\n".join(recipe_of("speed-budgets"))
        for count in COUNTS:
            with self.subTest(count=count.name):
                self.assertIn(f"#[inline(never)]\nfn {count.function}(", source)
                self.assertIn(f'"{count.work}"', source)
                self.assertIn(f"> target/speed/{count.definition}", recipe)
        self.assertIn("records counts", recipe)


class ReferenceMachinesTest(unittest.TestCase):
    """The file of the reference machines, against PRF-2.2 to PRF-2.5 and what CI pins."""

    def test_prf_2_2_the_file_has_the_three_machines_and_an_owner(self):
        self.assertEqual(set(MACHINES), {"reference_server", "reference_computer", "phone_profile"})
        self.assertRegex(text_of(".github/CODEOWNERS"),
                         r"(?m)^/perf/reference-machine\.toml\s+@\w+$")

    def test_prf_2_3_the_reference_computer_needs_a_graphics_adapter_no_runner_has(self):
        self.assertFalse(COMPUTER["is_available"])
        self.assertEqual((COMPUTER["cores"], COMPUTER["memory_gb"], COMPUTER["window"]),
                         (4, 8, [1920, 1080]))
        self.assertEqual(COMPUTER["network"], {"megabits_per_second": 50, "round_trip_ms": 20})
        self.assertNotIn("reference_computer", {budget.machine for budget in BUDGETS})
        browser = COMPUTER["browser"]
        lock = json.loads(text_of("browser/package-lock.json"))
        installed = lock["packages"]["node_modules/@playwright/test"]["version"]
        self.assertEqual(browser["playwright"], installed)
        self.assertIn(f"playwright:v{installed}-", COMPUTER["images"]["browser"])

    def test_prf_2_4_the_phone_is_the_computer_slowed_with_its_window_and_network(self):
        self.assertEqual((PHONE["machine"], PHONE["processor_slowdown"], PHONE["window"],
                          PHONE["touch"]), ("reference_computer", 4, [390, 844], True))
        self.assertEqual(PHONE["network"], {"megabits_per_second": 9, "round_trip_ms": 170})

    def test_prf_2_5_the_reference_server_is_a_runner_of_today(self):
        self.assertTrue(SERVER["is_available"])
        self.assertEqual((SERVER["cores"], SERVER["server_memory_gb"]), (4, 8))
        measured_on = text_of("records/records.json")
        for processor in SERVER["processors"]:
            self.assertIn(f"GitHub {SERVER['runner']}, {SERVER['cores']} cores, {processor}",
                          measured_on)

    def test_prf_2_1_the_images_are_those_the_workflows_pin(self):
        workflows = "".join(path.read_text(encoding="utf-8")
                            for path in sorted((ROOT / ".github/workflows").glob("*.yml")))
        for image in (SERVER["images"]["object_store"], COMPUTER["images"]["browser"]):
            with self.subTest(image=image):
                self.assertRegex(image, r"@sha256:[0-9a-f]{64}$")
                self.assertIn(image, workflows)


class LaboratoryTest(unittest.TestCase):
    """The programs of `perf/`, built once as `just laboratory` builds them."""

    @classmethod
    def setUpClass(cls):
        [cls.build] = recipe_of("laboratory")
        subprocess.run(cls.build.split(), cwd=ROOT, check=True, capture_output=True)
        cls.programs = ROOT / "target/perf/release"

    def cargo(self, *arguments):
        """Run cargo on `perf/`, and fail with its output when it fails."""
        command = ["cargo", *arguments[:1], "--manifest-path", "perf/Cargo.toml", *arguments[1:]]
        run = subprocess.run(command, cwd=ROOT, capture_output=True, text=True, check=False)
        self.assertEqual(run.returncode, 0, run.stdout[-4_000:] + run.stderr[-4_000:])

    def test_eng_3_3_the_format_of_perf(self):
        self.cargo("fmt", "--all", "--check")

    def test_eng_3_2_eng_3_3_the_lints_and_the_tests_of_perf(self):
        same = ("--locked", "--release", "--target-dir", "target/perf")
        self.cargo("clippy", *same, "--all-targets", "--", "-D", "warnings")
        self.cargo("test", *same)

    def test_eng_3_5_no_file_of_perf_has_more_than_400_lines_and_none_allows_a_long_function(self):
        for path in sorted((ROOT / "perf").rglob("*.rs")):
            source = path.read_text(encoding="utf-8")
            with self.subTest(path=path.relative_to(ROOT).as_posix()):
                self.assertLessEqual(len(source.splitlines()), 400)
                self.assertNotIn("too_many_lines", source)

    def described(self):
        """Return what two runs of the program say of each fixture, all run at once."""
        names = list(json.loads(text_of(FIXTURES_FILE)))
        running = [(name, subprocess.Popen([self.programs / "fixtures", "describe", name],
                                           stdout=subprocess.PIPE, text=True))
                   for name in names for _ in range(2)]
        found = {name: [] for name in names}
        for name, process in running:
            found[name].append(json.loads(process.communicate()[0]))
        return found

    def test_prf_2_6_prf_2_13_test_case_7_two_runs_and_every_platform_give_the_same_bytes(self):
        # The digests are committed, so any platform that runs this is compared with the others,
        # and a fixture changes only with them, in a folder of the maintainer.
        committed = json.loads(text_of(FIXTURES_FILE))
        found = self.described()
        for name, (first, second) in found.items():
            with self.subTest(fixture=name):
                self.assertEqual(first, second)
                self.assertEqual(first["sha256"], committed[name])
        self.assertEqual(self.sizes_of(found), {
            "dashboard_a": (30, None, None), "dashboard_b": (50, None, None),
            "reference_table": (1_000, 50, 2_000_000), "reference_pivot": (1, 6, 50_000),
            "reference_map": (3, 4, 1_300_000)})

    @staticmethod
    def sizes_of(found):
        """Return the questions of each fixture, with the columns and the rows of the large ones."""
        sizes = {}
        for name, (said, _) in found.items():
            is_large = name.startswith("reference_")
            sizes[name] = (said["questions"], said["columns"] if is_large else None,
                           said["rows"] if is_large else None)
        return sizes

    def definition(self, name):
        """Return the definition of the dashboard `name`."""
        run = subprocess.run([self.programs / "fixtures", "definition", name], check=True,
                             capture_output=True, text=True)
        return json.loads(run.stdout)

    def test_prf_2_7_dashboard_a_shows_8_of_its_12_panels_first(self):
        [tab] = self.definition("dashboard_a")["tabs"]
        placements = tab["placements"]
        self.assertEqual(len(placements), 12)
        first_rows = sorted({place["row"] for place in placements})[:2]
        self.assertEqual(sum(place["row"] in first_rows for place in placements), 8)

    def test_prf_2_8_dashboard_b_has_25_panels_3_filters_and_cross_filter(self):
        definition = self.definition("dashboard_b")
        self.assertEqual((len(definition["panels"]), len(definition["filters"])), (25, 3))
        self.assertEqual(definition["interactions"], {"cross_filter_mode": "filter"})

    def test_prf_2_9_prf_2_10_prf_2_11_a_large_fixture_is_named_by_its_questions(self):
        said = {name: subprocess.run([self.programs / "fixtures", "describe", name], check=True,
                                     capture_output=True, text=True).stdout
                for name in ("reference_pivot", "reference_map")}
        self.assertEqual(json.loads(said["reference_pivot"])["names"], ["reference_pivot/cells"])
        self.assertEqual(json.loads(said["reference_map"])["names"], [
            "reference_map/every_point", "reference_map/250_000_points",
            "reference_map/50_000_points"])

    def test_prf_2_12_a_test_starts_the_laboratory_by_the_path_of_the_justfile(self):
        self.assertIn('export CEYX_LABORATORY := justfile_directory()'
                      ' / "target/perf/release/laboratory"\n', text_of("justfile"))
        for recipe in ("test", "coverage"):
            self.assertRegex(text_of("justfile"), rf"(?m)^{recipe}: laboratory$")
        for recipe in ("speed-budgets", "speed-absolute"):
            self.assertTrue(recipe_of(recipe)[0].endswith(" laboratory"))
        process = subprocess.Popen([self.programs / "laboratory", "--with-parent"],
                                   stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True)
        addresses = json.loads(process.stdout.readline())
        self.assertEqual(set(addresses), {"address", "control"})
        process.communicate()
        self.assertEqual(process.returncode, 0)

    def test_prf_2_6_prf_2_12_nothing_of_perf_is_in_the_server_or_the_image(self):
        self.assertNotIn("ceyx-perf", text_of("Cargo.lock"))
        for path in ("Cargo.toml", "crates/ceyx/build.rs", ".github/workflows/release.yml"):
            self.assertNotRegex(text_of(path), r"perf/|laboratory")
        tracked = subprocess.run(["git", "ls-files", "perf"], cwd=ROOT, check=True,
                                 capture_output=True, text=True).stdout.split()
        self.assertFalse([path for path in tracked if path.endswith((".arrow", ".pem", ".key"))])

    def test_prf_7_2_the_count_of_a_program_is_that_of_its_work_alone(self):
        with tempfile.TemporaryDirectory() as folder:
            valgrind = pathlib.Path(folder) / "valgrind"
            valgrind.write_text("#!/bin/sh\necho \"$@\" >> \"$0.asked\"\n"
                                "echo '==7== Collected : 4321' >&2\n", encoding="utf-8")
            valgrind.chmod(0o755)
            path = os.environ["PATH"]
            self.addCleanup(os.environ.__setitem__, "PATH", path)
            os.environ["PATH"] = f"{folder}{os.pathsep}{path}"
            output = io.StringIO()
            status = check_speed.main(ROOT, ["count", "the-program", "the-folder"], output)
            asked = (pathlib.Path(folder) / "valgrind.asked").read_text(encoding="utf-8")
        self.assertEqual(status, 0)
        measured = check_speed.read_measurements(output.getvalue())
        self.assertEqual(measured, {count.name: (4321.0, "instructions") for count in COUNTS})
        for work in ("canonical_form", "plan", "calculations"):
            self.assertIn(f"--collect-atstart=no --toggle-collect=*counted_{work}*", asked)


if __name__ == "__main__":
    unittest.main()
