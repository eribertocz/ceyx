import { describe, expect, test } from "vitest";

import tokensDocument from "../../../../contracts/design-tokens/ceyx.design_tokens.json" with { type: "json" };
import {
  THEMES,
  brandColors,
  contrastRatio,
  leastContrast,
  type Theme,
} from "../../../src/design_layer";
import installationWithBrand from "../../../../contracts/examples/ceyx.installation/with_brand.json" with { type: "json" };

/** The hex of the color `role` of `theme` in the tokens document. */
function tokenHex(theme: Theme, role: string): string {
  const token: unknown = (tokensDocument[theme].color as Record<string, unknown>)[role];
  if (typeof token === "object" && token !== null && "$value" in token) {
    const value: unknown = token.$value;
    if (typeof value === "object" && value !== null && "hex" in value) {
      return String(value.hex);
    }
  }
  return "";
}

/** The declared pairs of every theme that fail, with `hexOf` giving the color of a role. */
function failingPairs(hexOf: (theme: Theme, role: string) => string): string[] {
  const failing: string[] = [];
  for (const theme of THEMES) {
    for (const { foreground, background, kind } of tokensDocument[theme].$extensions.ceyx.pairs) {
      const pairKind = kind === "text" ? "text" : "mark";
      const ratio = contrastRatio(hexOf(theme, foreground), hexOf(theme, background));
      if (ratio === undefined || ratio < leastContrast(pairKind, theme)) {
        failing.push(`${theme} ${foreground} on ${background}`);
      }
    }
  }
  return failing;
}

describe("contrast (DSG-2.1, DSG-1.5)", () => {
  test("dsg_2_1_the_contrast_of_wcag_2_2", () => {
    expect(contrastRatio("#000000", "#ffffff")).toBe(21);
    expect(contrastRatio("#ffffff", "#ffffff")).toBe(1);
    expect(contrastRatio("#0e1116", "#ffffff")?.toFixed(2)).toBe("18.91");
    expect(contrastRatio("#1463c9", "#ffffff")).toBe(contrastRatio("#ffffff", "#1463c9"));
    expect(contrastRatio("blue", "#ffffff")).toBeUndefined();
  });

  test("dsg_2_1_least_contrast_of_text_large_text_marks_borders_and_focus", () => {
    expect(leastContrast("text", "light")).toBe(4.5);
    expect(leastContrast("large-text", "dark")).toBe(3);
    expect(leastContrast("mark", "light")).toBe(3);
  });

  test("dsg_1_5_in_high_contrast_text_7_borders_and_marks_4_5", () => {
    expect(leastContrast("text", "high-contrast-light")).toBe(7);
    expect(leastContrast("large-text", "high-contrast-dark")).toBe(7);
    expect(leastContrast("mark", "high-contrast-dark")).toBe(4.5);
  });

  test("dsg_2_1_dsg_1_5_every_declared_pair_four_themes_design_system_test_case_2", () => {
    expect(failingPairs(tokenHex)).toEqual([]);
  });

  test("dsg_2_1_every_declared_pair_with_the_brand_scale_in_place_of_the_blue_scale", () => {
    const brand = brandColors(installationWithBrand.scale);
    const hexOf = (theme: Theme, role: string): string =>
      brand.get(theme)?.get(role) ?? tokenHex(theme, role);
    expect(failingPairs(hexOf)).toEqual([]);
  });
});
