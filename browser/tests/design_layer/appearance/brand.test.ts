import { describe, expect, test } from "vitest";

import {
  THEMES,
  TOKENS_DOCUMENT,
  brandColors,
  brandStylesheet,
  designStylesheet,
  designTokensStylesheet,
} from "../../../src/design_layer";
import installationWithBrand from "../../../../contracts/examples/ceyx.installation/with_brand.json" with { type: "json" };
import { tokenValue } from "../token-value";
import { PRIMITIVE_SCALES } from "../tokens/specification";

/** The indigo of DSG-2.6, light to dark (IDY-2.1). */
const INDIGO = PRIMITIVE_SCALES["indigo"] ?? [];

/** The roles in which the brand scale takes the place of the indigo (DSG-2.5, DSG-12.1). */
const ROLES = [
  "action",
  "focus",
  "selection",
  "chip-filter-surface",
  "chip-filter-text",
  "bar-surface",
  "bar-glow",
  "bar-text",
  "bar-selected-surface",
  "hero-surface",
  "hero-glow",
];

describe("the brand scale in place of the indigo (DSG-2.1, CON-43.1)", () => {
  test("idy_2_4_dsg_2_5_each_indigo_role_has_a_step_of_the_brand_and_no_other_role_has", () => {
    const colors = brandColors(installationWithBrand.scale);
    for (const theme of THEMES) {
      const indigo = ROLES.filter((role) =>
        INDIGO.includes(tokenValue(TOKENS_DOCUMENT[theme].color[role])?.hex ?? ""),
      );
      expect([...(colors.get(theme)?.keys() ?? [])]).toEqual(indigo);
    }
  });

  test("dsg_2_1_every_indigo_role_takes_its_step_of_the_brand_and_nothing_else_changes", () => {
    const scale = installationWithBrand.scale;
    const colors = brandColors(scale);
    expect(Object.fromEntries(colors.get("light") ?? [])).toEqual({
      action: scale[5],
      focus: scale[5],
      selection: scale[0],
      "chip-filter-surface": scale[0],
      "chip-filter-text": scale[7],
      "bar-surface": scale[8],
      "bar-glow": scale[7],
      "bar-text": scale[1],
      "bar-selected-surface": scale[6],
      "hero-surface": scale[8],
      "hero-glow": scale[5],
    });
    expect(Object.fromEntries(colors.get("dark") ?? [])).toEqual({
      action: scale[3],
      focus: scale[3],
      selection: scale[8],
      "chip-filter-surface": scale[8],
      "chip-filter-text": scale[1],
      "bar-glow": scale[8],
      "bar-selected-surface": scale[6],
      "hero-surface": scale[8],
      "hero-glow": scale[6],
    });
    expect(Object.fromEntries(colors.get("high-contrast-light") ?? [])).toEqual({
      action: scale[7],
      focus: scale[7],
      selection: scale[0],
      "chip-filter-text": scale[7],
      "bar-selected-surface": scale[0],
    });
    expect(Object.fromEntries(colors.get("high-contrast-dark") ?? [])).toEqual({
      action: scale[2],
      focus: scale[2],
      selection: scale[8],
      "chip-filter-text": scale[2],
      "bar-selected-surface": scale[8],
    });
    for (const theme of THEMES) {
      for (const role of colors.get(theme)?.keys() ?? []) {
        expect(ROLES).toContain(role);
      }
    }
  });

  test("dsg_2_1_the_brand_stylesheet_declares_each_role_on_its_theme", () => {
    const scale = installationWithBrand.scale;
    expect(brandStylesheet(scale)).toBe(
      [
        '[data-theme="light"] {',
        `  --color-action: ${scale[5]};`,
        `  --color-focus: ${scale[5]};`,
        `  --color-selection: ${scale[0]};`,
        `  --color-chip-filter-surface: ${scale[0]};`,
        `  --color-chip-filter-text: ${scale[7]};`,
        `  --color-bar-surface: ${scale[8]};`,
        `  --color-bar-glow: ${scale[7]};`,
        `  --color-bar-text: ${scale[1]};`,
        `  --color-bar-selected-surface: ${scale[6]};`,
        `  --color-hero-surface: ${scale[8]};`,
        `  --color-hero-glow: ${scale[5]};`,
        "}",
        "",
        '[data-theme="dark"] {',
        `  --color-action: ${scale[3]};`,
        `  --color-focus: ${scale[3]};`,
        `  --color-selection: ${scale[8]};`,
        `  --color-chip-filter-surface: ${scale[8]};`,
        `  --color-chip-filter-text: ${scale[1]};`,
        `  --color-bar-glow: ${scale[8]};`,
        `  --color-bar-selected-surface: ${scale[6]};`,
        `  --color-hero-surface: ${scale[8]};`,
        `  --color-hero-glow: ${scale[6]};`,
        "}",
        "",
        '[data-theme="high-contrast-light"] {',
        `  --color-action: ${scale[7]};`,
        `  --color-focus: ${scale[7]};`,
        `  --color-selection: ${scale[0]};`,
        `  --color-chip-filter-text: ${scale[7]};`,
        `  --color-bar-selected-surface: ${scale[0]};`,
        "}",
        "",
        '[data-theme="high-contrast-dark"] {',
        `  --color-action: ${scale[2]};`,
        `  --color-focus: ${scale[2]};`,
        `  --color-selection: ${scale[8]};`,
        `  --color-chip-filter-text: ${scale[2]};`,
        `  --color-bar-selected-surface: ${scale[8]};`,
        "}",
        "",
      ].join("\n"),
    );
  });

  test("dsg_2_1_a_scale_not_of_nine_colors_changes_nothing", () => {
    expect(brandStylesheet(installationWithBrand.scale.slice(0, 8))).toBe("");
    expect(brandStylesheet([...installationWithBrand.scale.slice(0, 8), "blue"])).toBe("");
  });

  test("dsg_2_1_the_brand_comes_after_the_tokens_and_without_one_the_indigo_stays", () => {
    const scale = installationWithBrand.scale;
    const withBrand = designStylesheet(scale);
    expect(withBrand.startsWith(designTokensStylesheet)).toBe(true);
    expect(withBrand.indexOf(brandStylesheet(scale))).toBeGreaterThan(0);
    expect(designStylesheet()).not.toContain(scale[5]);
    expect(designStylesheet(undefined)).toBe(designStylesheet([]));
  });
});
