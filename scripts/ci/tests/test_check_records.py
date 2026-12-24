"""Tests of the comparison with the records, `check_records.py` (PRF-8.1 to PRF-8.4, PRF-8.6;
records.md test cases 1 to 3, 2a excepted: it is of the browser,
`browser/tests/speed/verdict.test.ts`), on invented measurements."""
import io
import json
import re
import unittest

from scripts.ci.tests.support import SCRIPTS, TemporaryRepository

import check_records
from records_catalog import BROWSER_PROGRAM, CATALOG, COUNTS, MEMORY_BOUND, REFERENCE

ROOT = SCRIPTS.parent.parent
PROPOSED = ["--commit", "0123456789abcdef", "--day", "2026-12-23", "--machine", "An invented one"]
COUNT = "requests.rename"
TIME = "act.rename"


def printed(changes=None, reference=None):
    """Return what the program prints when every value is 10 but those of `changes`, and every time
    of the reference is 10 but those of `reference`; a value None is not printed."""
    lines = ["the heaviest search finds 7 items"]
    for prefix, given in ((REFERENCE, reference or {}), ("", changes or {})):
        for entry in CATALOG:
            value = given.get(entry.name, 10.0)
            if value is not None and (entry.is_time or not prefix):
                lines.append(f"{prefix}{entry.name} {value:.3f} {entry.unit} runs {value:.3f}")
    return "\n".join(lines) + "\n"


def without_reference(text):
    """Return `text` as a run without a reference prints it."""
    return "".join(line for line in text.splitlines(True) if not line.startswith(REFERENCE))


class RecordsTest(unittest.TestCase):
    """Each case has records of 10 for every entry of the catalog, proposed by a first run."""

    def setUp(self):
        self.repository = TemporaryRepository(self)
        self.repository.write("records/records.json", '{"records": []}\n')
        self.repository.write("records/defects.json", "{}\n")
        self.repository.write("measured.txt", printed())
        self.assertEqual(self.run_check("propose", *PROPOSED)[0], 0)

    def read(self, relative):
        """Return the text of the file at `relative` of the invented repository."""
        return (self.repository.root / relative).read_text(encoding="utf-8")

    def run_check(self, command, *arguments, measured=None):
        """Return the exit status and the output of the check."""
        root = self.repository.root
        if measured is not None:
            self.repository.write("measured.txt", measured)
        files = {"show": 0, "propose": 0, "compare": 1}
        given = list(arguments)
        if command in files:
            given.insert(files[command], str(root / "measured.txt"))
        output = io.StringIO()
        status = check_records.main(root, [command, *given], output)
        return status, output.getvalue()

    def test_prf_8_3_test_case_1_a_count_2_percent_above_its_record_fails_and_is_named(self):
        status, output = self.run_check("compare", COUNTS, measured=printed({COUNT: 10.2}))
        self.assertEqual(status, 1)
        self.assertIn("requests.rename is 2.0% worse than its record 10", output)

    def test_prf_8_3_test_case_1_a_count_half_a_percent_above_its_record_passes(self):
        status, output = self.run_check("compare", COUNTS, measured=printed({COUNT: 10.05}))
        self.assertEqual(status, 0, output)

    def test_prf_8_3_test_case_2_a_time_20_percent_above_the_reference_fails_the_night(self):
        status, output = self.run_check("compare", "night", measured=printed({TIME: 12.0}))
        self.assertEqual(status, 1)
        self.assertIn("act.rename is 20.0% worse than the reference in this run, 10.0 ms", output)
        status, output = self.run_check("compare", "night", measured=printed({TIME: 11.4}))
        self.assertEqual(status, 0, output)

    def test_prf_8_3_test_case_2_both_40_percent_above_the_record_pass_within_the_bound(self):
        both = printed({TIME: 14.0}, {TIME: 14.0})
        status, output = self.run_check("compare", "night", measured=both)
        self.assertEqual(status, 0, output)
        self.assertIn("act.rename: 14.0 ms, record 10.0 ms (+40.0%), reference 14.0 ms (+0.0%)",
                      output)
        fast = printed({TIME: 9.9}, {TIME: 8.0})
        self.assertEqual(self.run_check("compare", "night", measured=fast)[0], 1,
                         "better than the record of another machine, and worse than the reference")

    def test_prf_8_3_test_case_2b_one_program_as_both_passes_within_15_percent(self):
        for value, expected in ((11.49, 0), (11.51, 1), (8.7, 0)):
            measured = printed({TIME: value})
            self.assertEqual(self.run_check("compare", "night", measured=measured)[0], expected)

    def test_prf_8_3_a_night_without_its_reference_is_not_measured_and_fails(self):
        status, output = self.run_check("compare", "night",
                                        measured=without_reference(printed()))
        self.assertEqual((status, output), (1, "PRF-8.3: the reference was not measured, so no time"
                                               " of the server is compared\n"))
        status, output = self.run_check("compare", "night", measured=printed({}, {TIME: None}))
        self.assertEqual(status, 1)
        self.assertIn("act.rename was not measured: its reference was not", output)
        status, output = self.run_check("compare", "night", measured=printed({}, {TIME: 0.0}))
        self.assertEqual(status, 1, output)

    def test_prf_8_3_a_count_is_compared_with_its_record_and_never_with_a_reference(self):
        bytes_of_memory = printed({"index.memory_per_item": 10.2})
        status, output = self.run_check("compare", "night", measured=bytes_of_memory)
        self.assertEqual(status, 1)
        self.assertIn("index.memory_per_item is 2.0% worse than its record", output)

    def test_prf_8_6_a_slower_machine_never_raises_a_bound(self):
        self.repository.write("records/records.json", '{"records": []}\n')
        self.run_check("propose", *PROPOSED, measured=printed({TIME: 299.0}))
        over = printed({TIME: 301.0}, {TIME: 400.0})
        status, output = self.run_check("compare", "night", measured=over)
        self.assertEqual(status, 1)
        self.assertIn("act.rename is over its bound 300.0 ms", output)

    def values_after(self, measured):
        """Return the value and the commit of each record once `measured` was proposed."""
        self.run_check("propose", "--commit", "fedcba", *PROPOSED[2:], measured=measured)
        records = json.loads(self.read("records/records.json"))["records"]
        return {record["name"]: (record["value"], record["commit"]) for record in records}

    def test_prf_8_3_a_faster_machine_makes_no_record_by_itself(self):
        for measured in (printed({TIME: 5.0}, {TIME: 5.0}), printed({TIME: 8.6}),
                         without_reference(printed({TIME: 5.0})),
                         printed({TIME: 5.0, "act.move": 12.0}),
                         printed({TIME: 5.0, "act.move": None})):
            self.assertEqual(self.values_after(measured)[TIME], (10.0, "0123456789abcdef"))

    def test_prf_8_3_a_better_time_moves_the_reference_with_every_time(self):
        values = self.values_after(printed({TIME: 8.4, "act.move": 11.0}))
        self.assertEqual((values[TIME], values["act.move"], values["start.empty"]),
                         ((8.4, "fedcba"), (11.0, "fedcba"), (10.0, "fedcba")))
        self.assertEqual(values[COUNT], (10.0, "0123456789abcdef"))
        self.assertEqual(self.run_check("reference"), (0, "fedcba\n"))

    def test_prf_8_3_the_times_of_the_server_are_of_one_commit_the_reference(self):
        path = "records/records.json"
        records = json.loads(self.read(path))
        records["records"][0]["commit"] = "another"
        self.repository.write(path, json.dumps(records))
        for command in (["reference"], ["page"]):
            status, output = self.run_check(*command)
            self.assertEqual(status, 1)
            self.assertIn("are not all of one commit", output)
        self.repository.write(path, '{"records": []}\n')
        status, output = self.run_check("reference")
        self.assertEqual(status, 1)
        self.assertIn("no time of the server names the commit of the reference", output)

    def test_prf_8_3_a_pull_request_compares_the_counts_alone(self):
        status, output = self.run_check("compare", COUNTS, measured=printed({TIME: 90.0}))
        self.assertEqual(status, 0, output)
        self.assertNotIn("ms", output)

    def test_prf_8_1_test_case_3_records_changed_without_their_page_fail(self):
        path = "records/records.json"
        records = json.loads(self.read(path))
        records["records"][0]["value"] = 9.0
        self.repository.write(path, json.dumps(records))
        for command in (["page"], ["compare", COUNTS]):
            status, output = self.run_check(*command)
            self.assertEqual(status, 1)
            self.assertIn("PRF-8.1: records/README.md is not written from", output)
        self.assertEqual(self.run_check("write-page")[0], 0)
        self.assertEqual(self.run_check("page"), (0, ""))

    def test_prf_8_1_a_record_holds_its_data_its_program_its_machine_its_commit_and_its_day(self):
        records = json.loads(self.read("records/records.json"))["records"]
        self.assertEqual([record["name"] for record in records], [entry.name for entry in CATALOG])
        self.assertEqual(records[0], {
            "name": "folder.first_page", "rule": "PRF-8.4", "unit": "ms", "better": "lower",
            "data": {"items": 100000, "folders": 10000, "seed": 20261222},
            "program": "crates/ceyx/examples/records", "arguments": [],
            "machine": "An invented one", "value": 10.0,
            "commit": "0123456789abcdef", "day": "2026-12-23"})

    def test_prf_8_1_a_record_that_is_not_what_the_catalog_says_fails(self):
        path = "records/records.json"
        whole = json.loads(self.read(path))["records"]
        for wrong in ({"unit": "s"}, {"name": "invented"}, {"value": "fast"}, {"note": "a word"},
                      {"fixed_work": 200.0}):
            self.repository.write(path, json.dumps({"records": [{**whole[0], **wrong}]}))
            status, output = self.run_check("page")
            self.assertEqual(status, 1, wrong)
            self.assertIn("records/records.json", output)

    def test_prf_8_2_showing_puts_each_value_beside_its_record_and_judges_none(self):
        alone = without_reference(printed({TIME: 90.0}))
        status, output = self.run_check("show", measured=alone)
        self.assertEqual(status, 0, output)
        self.assertIn("act.rename: 90.0 ms, record 10.0 ms (+800.0%)\n", output)
        self.assertEqual(len(output.splitlines()), len(CATALOG))

    def test_prf_8_3_a_value_not_measured_or_measured_twice_fails(self):
        status, output = self.run_check("compare", COUNTS, measured=printed({COUNT: None}))
        self.assertEqual(status, 1)
        self.assertIn("requests.rename was not measured", output)
        self.assertEqual(self.run_check("show", measured=printed({COUNT: None}))[0], 1)
        status, output = self.run_check("compare", COUNTS, measured=printed() + printed())
        self.assertEqual(status, 1)
        self.assertIn("was measured twice", output)

    def test_prf_8_3_a_value_in_another_unit_or_without_a_record_fails(self):
        other = printed().replace("requests.rename 10.000 requests", "requests.rename 10.000 bytes")
        self.assertIn("not requests", self.run_check("compare", COUNTS, measured=other)[1])
        self.repository.write("records/records.json", '{"records": []}\n')
        self.run_check("write-page")
        status, output = self.run_check("compare", COUNTS, measured=printed())
        self.assertEqual(status, 1)
        self.assertIn("requests.rename has no record", output)

    def test_prf_8_6_a_value_over_its_bound_fails_until_its_defect_is_open(self):
        slow = printed({TIME: 400.0}, {TIME: 400.0})
        self.repository.write("records/records.json", '{"records": []}\n')
        self.run_check("propose", *PROPOSED, measured=slow)
        status, output = self.run_check("compare", "night")
        self.assertEqual(status, 1)
        self.assertIn("act.rename is over its bound 300.0 ms", output)
        self.repository.write("records/defects.json", json.dumps(
            {"act.rename": {"issue": 796, "value": 400.0, "fixed_work": None}}))
        self.run_check("write-page")
        status, output = self.run_check("compare", "night")
        self.assertEqual(status, 0, output)
        self.assertIn("over its bound 300.0 ms (defect #796, found at 400.0 ms)", output)
        self.assertIn("300.0 ms, not reached: #796", self.read("records/README.md"))

    def test_prf_8_3_prf_8_6_an_open_defect_more_than_15_percent_worse_fails(self):
        name = "index.memory_per_item"
        for value, expected in ((6_890.0, 0), (6_910.0, 1)):
            self.repository.write("records/records.json", '{"records": []}\n')
            self.repository.write("records/defects.json", json.dumps(
                {name: {"issue": 796, "value": 6_000.0, "fixed_work": None}}))
            self.run_check("propose", *PROPOSED, measured=printed({name: value}))
            status, output = self.run_check("compare", "night")
            self.assertEqual(status, expected, output)
        self.assertIn(f"{name} is more than 15 % worse than its open defect, 6000.0 bytes", output)

    def test_prf_8_3_prf_8_6_a_time_of_an_open_defect_is_compared_with_the_reference(self):
        self.repository.write("records/defects.json", json.dumps(
            {"act.rename": {"issue": 796, "value": 400.0, "fixed_work": None}}))
        self.run_check("write-page")
        for value, reference, expected in ((600.0, 590.0, 0), (450.0, 380.0, 1)):
            measured = printed({TIME: value}, {TIME: reference})
            status, output = self.run_check("compare", "night", measured=measured)
            self.assertEqual(status, expected, output)

    def test_prf_8_6_the_page_says_what_is_not_reached_and_a_defect_names_a_measurement(self):
        self.repository.write("records/defects.json", json.dumps(
            {"browser.press.Home, a search.answered":
             {"issue": 795, "value": 120, "fixed_work": 90.0}}))
        self.assertEqual(self.run_check("page")[0], 1)
        self.run_check("write-page")
        self.assertIn("## Not reached yet", self.read("records/README.md"))
        page = self.read("records/README.md")
        self.assertIn("No version is released while this list has a line.", page)
        self.assertIn("- `browser.press.Home, a search.answered`: 120, #795\n", page)
        held = {"issue": 796, "value": 1.0, "fixed_work": None}
        for wrong in ({"invented": held}, {"browser.scroll.*.rows": held}, {"browser.press": held},
                      {"act.rename": 796}, {"act.rename": {"issue": 796}},
                      {"act.rename": {**held, "fixed_work": 200.0}},
                      {"browser.scroll.People.rows": {**held, "fixed_work": 200.0}},
                      {"act.rename": {"issue": "soon", "value": 1.0}}):
            self.repository.write("records/defects.json", json.dumps(wrong))
            status, output = self.run_check("page")
            self.assertEqual(status, 1)
            self.assertRegex(output, "is no measurement|does not hold its issue, its first")

    def test_prf_8_3_only_a_better_value_enters_the_records(self):
        values = self.values_after(printed({COUNT: 12.0, "requests.move": 9.0}))
        self.assertEqual((values[COUNT][0], values["requests.move"]), (10.0, (9.0, "fedcba")))
        self.assertEqual(self.run_check("page"), (0, ""))

    def test_prf_8_4_the_catalog_holds_every_record_of_0_4_0_with_its_bound(self):
        bounds = {entry.name: entry.bound for entry in CATALOG if entry.bound is not None}
        self.assertEqual(bounds, {
            "folder.first_page": 100, "search.heaviest": 100, "activity.page": 100,
            "act.rename": 300, "act.move": 300, "act.share": 300,
            "start.index_with_snapshot": 30_000, "start.index_without_snapshot": 600_000,
            "start.empty": 1_000, "index.memory_per_item": MEMORY_BOUND,
            "tenth.index.memory_per_item": MEMORY_BOUND})
        self.assertEqual(sum(entry.unit == "requests" for entry in CATALOG), 14)
        without = {entry.name for entry in CATALOG if entry.bound is None and entry.unit == "ms"}
        self.assertEqual(without, {"activity.day_close"})

    def test_uxq_6_2_prf_8_1_the_whole_memory_of_each_screen_is_a_record_of_the_browser(self):
        screens = (ROOT / "browser/tests/speed/screens.ts").read_text(encoding="utf-8")
        walked = re.findall(r'^  \{ name: "([^"]+)", address: [^,]+ \},$',
                            screens.split("export const LISTS")[0], re.MULTILINE)
        self.assertEqual([f"memory.{re.sub('[^a-z]+', '_', name.lower())}" for name in walked],
                         [entry.name for entry in CATALOG if entry.name.startswith("memory.")])
        without = printed({entry.name: None for entry in CATALOG
                           if entry.program == BROWSER_PROGRAM})
        status, output = self.run_check("compare", "night", measured=without)
        self.assertEqual(status, 0, output)
        status, output = self.run_check("show")
        self.assertEqual(status, 1)
        self.assertIn("PRF-8.3: memory.home was not measured", output)
        self.assertEqual(check_records.written(9_191_000.0, "bytes"), "9.19 MB")


class PublishedRecordsTest(unittest.TestCase):
    """The records of this repository."""

    def test_prf_8_1_the_page_of_this_repository_is_written_from_its_records(self):
        self.assertEqual(check_records.page_problems(ROOT), [])


if __name__ == "__main__":
    unittest.main()
