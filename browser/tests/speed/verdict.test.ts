import { expect, test } from "vitest";

import { figuresOf, measuredNames } from "./figures";
import { openDefects, verdictOf, type Figure } from "./verdict";

/** The first answer of Home, in `value` milliseconds. */
function answered(value: number): Figure {
  return { name: "browser.press.Home.answered", value, bound: 100, unit: "ms" };
}

/** An open defect of it, found where the fixed work took 100 ms. */
const DEFECTS = { "browser.press.Home.answered": { issue: 795, value: 120, fixed_work: 100 } };

test("prf_8_6_a_value_over_its_bound_fails_and_says_what_it_must_be", () => {
  expect(verdictOf(answered(120), {})).toEqual({
    line: "FAIL browser.press.Home.answered: 120.0 ms, at most 100.0 ms",
    passes: false,
  });
  expect(verdictOf(answered(100), {}).passes).toBe(true);
});

test("prf_8_6_an_open_defect_is_printed_with_its_value_until_it_is_repaired", () => {
  expect(verdictOf(answered(137), DEFECTS, 100)).toEqual({
    line:
      "defect browser.press.Home.answered: 137.0 ms, at most 100.0 ms; " +
      "defect #795, found at 120.0 ms",
    passes: true,
  });
  expect(verdictOf(answered(90), DEFECTS, 100).line).toMatch(/^ok .* repaired: take it out of/);
});

test("prf_8_3_prf_8_6_an_open_defect_more_than_15_percent_worse_fails", () => {
  const worse = verdictOf(answered(139), DEFECTS, 100);
  expect(worse.passes).toBe(false);
  expect(worse.line).toMatch(/^FAIL .* defect #795, found at 120\.0 ms$/);
});

test("prf_8_3_test_case_2a_a_slower_machine_allows_as_much_more_and_no_more_than_half", () => {
  expect(verdictOf(answered(165), DEFECTS, 120).passes).toBe(true);
  expect(verdictOf(answered(166), DEFECTS, 120).passes).toBe(false);
  expect(verdictOf(answered(139), DEFECTS, 50).passes).toBe(false);
  const tooSlow = verdictOf(answered(120), DEFECTS, 160);
  expect(tooSlow.passes).toBe(false);
  expect(tooSlow.line).toMatch(/; not measured: fixed work 160\.0 ms, and 100 ms then$/);
  expect(verdictOf(answered(120), DEFECTS).line).toMatch(/not measured: fixed work no ms/);
  expect(verdictOf(answered(101), {}, 150).passes).toBe(false);
});

test("prf_8_3_what_does_not_depend_on_the_machine_is_allowed_no_more", () => {
  const rows = { name: "browser.scroll.People.rows", value: 300, bound: 200, unit: "rows" };
  const defects = { [rows.name]: { issue: 822, value: 250, fixed_work: null } };
  expect(verdictOf(rows, defects, 140).passes).toBe(false);
  expect(verdictOf({ ...rows, value: 280 }, defects, 140).passes).toBe(true);
});

test("prf_8_6_a_defect_names_one_exact_measurement", () => {
  const other = { ...answered(120), name: "browser.press.Home, a search.answered" };
  expect(verdictOf(other, DEFECTS, 100).passes).toBe(false);
  const names = measuredNames();
  expect(names).toContain("browser.press.Home.answered");
  expect(names).toContain("browser.scroll.People.rows");
  const defects = Object.keys(openDefects()).filter((name) => name.startsWith("browser."));
  expect(defects.filter((name) => !names.includes(name))).toEqual([]);
});

test("prf_1_1_uxq_6_2_each_figure_has_its_bound", () => {
  const values = { late_frames: 4, longest_frame: 60, rows: 186 };
  expect(figuresOf("scroll", "People", values)).toEqual([
    { name: "browser.scroll.People.late_frames", value: 4, bound: 5, unit: "% of the frames" },
    { name: "browser.scroll.People.longest_frame", value: 60, bound: 50, unit: "ms" },
    { name: "browser.scroll.People.rows", value: 186, bound: 200, unit: "rows" },
  ]);
});
