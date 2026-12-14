import { describe, expect, test } from "vitest";

import { TOKENS_DOCUMENT, densityStylesheet, designStylesheet } from "../../../src/design_layer";
import { tokenValue } from "../token-value";

/** The pixels of a size token of the tokens document, at 16 px to 1 rem (DSG-4.7). */
function pixels(measure: { readonly value: number; readonly unit: string }): number {
  return measure.unit === "rem" ? measure.value * 16 : measure.value;
}

/** The value of the custom property `name` in the rule `selector` of `css`. */
function declared(css: string, selector: string, name: string): string | undefined {
  const start = css.indexOf(`${selector} {\n`);
  const end = css.indexOf("}", start);
  const rule = start < 0 ? "" : css.slice(start, end);
  return new RegExp(`\\s${name}: ([^;]+);`).exec(rule)?.[1];
}

describe("densities and targets (DSG-5.4)", () => {
  test("dsg_5_4_rows_of_44_comfortable_and_32_compact", () => {
    const row = TOKENS_DOCUMENT.row;
    expect(pixels(tokenValue(row.comfortable) ?? { value: 0, unit: "px" })).toBe(44);
    expect(pixels(tokenValue(row.compact) ?? { value: 0, unit: "px" })).toBe(32);
  });

  test("dsg_5_4_a_16_px_icon_button_with_a_fine_pointer_is_a_24_target_design_system_case_23", () => {
    expect(declared(densityStylesheet, ":root", "--target")).toBe("var(--space-24)");
    expect(tokenValue(TOKENS_DOCUMENT.space["24"])).toEqual({
      value: 24,
      unit: "px",
    });
  });

  test("dsg_5_4_a_coarse_pointer_in_compact_density_gives_44_by_44_design_system_case_23", () => {
    const coarse = densityStylesheet.slice(densityStylesheet.indexOf("@media (pointer: coarse)"));
    expect(coarse.length).toBeGreaterThan(0);
    expect(declared(coarse, "  :root", "--target")).toBe("var(--row-comfortable)");
    expect(declared(coarse, "  [data-density]", "--row-target")).toBe("var(--row-comfortable)");
  });

  test("dsg_5_4_a_row_that_is_a_target_has_the_row_of_its_density_with_a_fine_pointer", () => {
    expect(declared(densityStylesheet, "[data-density]", "--row-target")).toBe("var(--row)");
  });

  test("dsg_5_4_the_density_rules_come_after_the_tokens", () => {
    const css = designStylesheet();
    expect(css.indexOf(densityStylesheet)).toBeGreaterThan(css.indexOf('[data-density="compact"]'));
  });
});
