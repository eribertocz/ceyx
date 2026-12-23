import { expect, test } from "vitest";

import { openDefects, verdictOf } from "./verdict";

test("prf_8_6_a_value_over_its_bound_fails_and_says_what_it_must_be", () => {
  const verdict = verdictOf("browser.press.Home", "p95 120 ms", ["answered in 100 ms"], {});
  expect(verdict).toEqual({
    line: "FAIL browser.press.Home: p95 120 ms; must be: answered in 100 ms",
    failures: ["answered in 100 ms"],
  });
});

test("prf_8_6_an_open_defect_is_printed_with_its_value_until_it_is_repaired", () => {
  const defects = { "browser.press.Home": 796 };
  const slow = verdictOf("browser.press.Home", "p95 120 ms", ["answered in 100 ms"], defects);
  expect(slow.failures).toEqual([]);
  expect(slow.line).toBe("defect #796 browser.press.Home: p95 120 ms; must be: answered in 100 ms");
  expect(verdictOf("browser.press.Home", "p95 90 ms", [], defects).line).toMatch(/^ok /);
});

test("prf_8_6_the_defects_of_this_repository_name_their_issues", () => {
  expect(Object.values(openDefects()).every((issue) => Number.isInteger(issue))).toBe(true);
});
