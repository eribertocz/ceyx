// Exact decimals as texts (ENG-4.4) and the decimals that keep a figure on its side (KPI-1.21).
import { describe, expect, test } from "vitest";

import {
  compareDecimals,
  decimalOf,
  decimalText,
  rounded,
  shifted,
  signOf,
  trimmed,
  type Decimal,
} from "../../../src/design_layer/format/decimal";
import { decimalsThatKeep } from "../../../src/design_layer/format/side";

/** The decimal `text` writes. */
function exact(text: string): Decimal {
  const value = decimalOf(text);
  if (value === undefined) {
    throw new Error(`${text} is not a decimal`);
  }
  return value;
}

describe("an exact decimal", () => {
  test("dsg_4_5_eng_4_4_a_decimal_is_written_back_as_it_was_read", () => {
    for (const text of ["0", "-0.05", "1234567890.12", "12.500", "99999999999999999999.99"]) {
      expect(decimalText(exact(text))).toBe(text);
    }
    expect(decimalText(exact("1.5e+21"))).toBe("1500000000000000000000");
    expect(decimalText(exact("2.5e-7"))).toBe("0.00000025");
  });

  test("dsg_4_5_what_is_not_a_number_is_none", () => {
    for (const text of ["", "abc", "1,5", "NaN", "Infinity", "1.", ".5", "0x10"]) {
      expect(decimalOf(text)).toBeUndefined();
    }
  });

  test("eng_4_4_kpi_1_21_two_decimals_are_compared_exactly_whatever_their_scale", () => {
    expect(compareDecimals(exact("0.5"), exact("0.4999"))).toBe(1);
    expect(compareDecimals(exact("0.50"), exact("0.5"))).toBe(0);
    expect(compareDecimals(exact("-3"), exact("2.99"))).toBe(-1);
    // Two numbers that binary floating point does not tell apart.
    expect(compareDecimals(exact("9007199254740993"), exact("9007199254740992"))).toBe(1);
    expect([signOf(exact("-0.1")), signOf(exact("0.00")), signOf(exact("7"))]).toEqual([-1, 0, 1]);
  });

  test("dsg_4_5_a_half_is_rounded_away_from_zero_and_nothing_else_changes", () => {
    const shown = (text: string, decimals: number) => decimalText(rounded(exact(text), decimals));
    expect(shown("2.345", 2)).toBe("2.35");
    expect(shown("-2.345", 2)).toBe("-2.35");
    expect(shown("999.95", 1)).toBe("1000.0");
    expect(shown("12", 3)).toBe("12");
    expect(decimalText(shifted(exact("1234567"), 6))).toBe("1.234567");
    expect(decimalText(trimmed(exact("40.00")))).toBe("40");
    expect(decimalText(trimmed(exact("400")))).toBe("400");
  });
});

describe("the decimals a figure needs (KPI-1.21)", () => {
  test("kpi_1_21_the_test_cases_14_and_15_a_figure_stays_on_its_side_of_a_bound", () => {
    const keeps = (text: string, decimals: number, bound: string) =>
      decimalsThatKeep(exact(text), decimals, { bounds: [exact(bound)] });
    expect(keeps("99.96", 0, "100")).toBe(2);
    expect(keeps("0.4999", 2, "0.5")).toBe(4);
    expect(keeps("99.4", 0, "100")).toBe(0);
    // What is over a bound may be shown as the bound, which is of its side (CON-3.9).
    expect(keeps("100.04", 0, "100")).toBe(0);
  });

  test("kpi_1_21_a_change_that_is_not_zero_is_never_shown_as_zero", () => {
    expect(decimalsThatKeep(exact("-0.04"), 1, { keepsItsSign: true })).toBe(2);
    expect(decimalsThatKeep(exact("0.00"), 1, { keepsItsSign: true })).toBe(1);
  });
});
