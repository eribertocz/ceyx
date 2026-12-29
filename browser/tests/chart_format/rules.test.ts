// The rules of a status, read on the exact value (KPI-1.21, CON-3.9).
import { describe, expect, test } from "vitest";

import { boundsOf, ruleFor, type FormatRule } from "../../src/chart_format";
import { decimalOf, type Decimal } from "../../src/design_layer";

/** The decimal `text` writes. */
function decimal(text: string): Decimal {
  const read = decimalOf(text);
  if (read === undefined) {
    throw new Error(`${text} is not a number`);
  }
  return read;
}

const NINETY_FIVE = decimal("95");
const HUNDRED = decimal("100");

const RULES: readonly FormatRule[] = [
  { on: "percent_of_target", to: NINETY_FIVE, status: "bad" },
  { on: "percent_of_target", from: NINETY_FIVE, to: HUNDRED, status: "warning" },
  { on: "percent_of_target", from: HUNDRED, status: "good" },
];

describe("the rules of a status", () => {
  test.each([
    ["94.999999", "bad"],
    ["95", "warning"],
    ["99.96", "warning"],
    ["100", "good"],
    ["-3", "bad"],
  ])("kpi_1_21_%s_is_read_exact_with_from_in_and_to_out", (exact, status) => {
    expect(ruleFor(RULES, decimal(exact))?.status).toBe(status);
  });

  test("kpi_1_21_the_first_that_holds_wins_and_none_may_hold", () => {
    const wide: FormatRule = { on: "value", status: "neutral" };
    expect(ruleFor([wide, ...RULES], HUNDRED)?.status).toBe("neutral");
    expect(ruleFor(RULES.slice(1, 2), HUNDRED)).toBeUndefined();
  });

  test("kpi_1_21_its_bounds_are_those_that_were_given", () => {
    expect(boundsOf(RULES)).toEqual([NINETY_FIVE, NINETY_FIVE, HUNDRED, HUNDRED]);
  });
});
