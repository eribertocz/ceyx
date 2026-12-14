import { describe, expect, test } from "vitest";

import { TOKENS_DOCUMENT, designStylesheet } from "../../../src/design_layer";
import { tokenValue } from "../token-value";

describe("sizes of type in rem (DSG-4.7)", () => {
  test("dsg_4_7_every_size_of_type_is_in_rem", () => {
    for (const [name, size] of Object.entries(TOKENS_DOCUMENT.font.size)) {
      expect(`${name} ${tokenValue(size)?.fontSize.unit}`).toBe(`${name} rem`);
    }
  });

  test("dsg_4_7_every_height_that_contains_text_is_in_rem_design_system_case_20", () => {
    for (const group of [TOKENS_DOCUMENT.row, TOKENS_DOCUMENT["panel-header"]]) {
      for (const [density, token] of Object.entries(group)) {
        expect(`${density} ${tokenValue(token)?.unit}`).toBe(`${density} rem`);
      }
    }
  });

  test("dsg_4_7_the_design_layer_sets_no_font_size_and_no_height_in_px", () => {
    const css = designStylesheet();
    expect(css).not.toMatch(/^\s*font-size:\s*[0-9.]+px/m);
    expect(css).not.toMatch(/^\s*(min-)?height:\s*[0-9.]+px/m);
  });
});
