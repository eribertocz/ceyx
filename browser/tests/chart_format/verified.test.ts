// A figure whose receipt was verified: what makes one, and that it prints nothing (PRI-4, ENG-3.10).
import { inspect } from "node:util";
import { describe, expect, test } from "vitest";

import { VerifiedFigure, verifiedFigure } from "../../src/chart_format";
import { plainNumber } from "../../src/design_layer";

describe("a figure with a verified receipt", () => {
  test("rct_1_1_kpi_1_22_it_keeps_the_exact_value_of_the_cell", () => {
    const exact = verifiedFigure("12345678901234567890.123456789")?.exact;
    expect(exact === undefined ? "" : plainNumber(exact, "en-GB")).toBe(
      "12345678901234567890.123456789",
    );
  });

  test("kpi_1_7_no_value_is_a_figure_that_is_not_zero", () => {
    const none = verifiedFigure(null);
    expect(none).toBeInstanceOf(VerifiedFigure);
    expect(none?.exact).toBeUndefined();
    expect(verifiedFigure("0")?.exact).toBeDefined();
  });

  test("rct_1_1_a_text_that_is_no_number_is_no_figure", () => {
    expect(verifiedFigure("")).toBeUndefined();
    expect(verifiedFigure("12,5")).toBeUndefined();
    expect(verifiedFigure("NaN")).toBeUndefined();
  });

  test("eng_3_10_printed_it_shows_nothing_of_its_value", () => {
    const figure = verifiedFigure("987654");
    const printed = [String(figure), JSON.stringify(figure), inspect(figure, { showHidden: true })];
    expect(printed.join(" ")).not.toContain("987");
  });
});
