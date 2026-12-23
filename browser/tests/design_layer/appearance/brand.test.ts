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

/** The blue scale of DSG-2.6, light to dark. */
const BLUE = PRIMITIVE_SCALES["blue"] ?? [];

/** The roles the brand scale takes the place of the blue scale in (DSG-2.5, DSG-12.1). */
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

describe("the brand scale in place of the blue scale (DSG-2.1, CON-43.1)", () => {
  test("dsg_2_1_dsg_12_1_the_blue_scale_as_brand_gives_the_values_of_the_tokens_document", () => {
    const colors = brandColors(BLUE);
    for (const theme of THEMES) {
      const roles = TOKENS_DOCUMENT[theme].color;
      for (const [role, hex] of colors.get(theme) ?? []) {
        expect(`${theme} ${role} ${hex}`).toBe(`${theme} ${role} ${tokenValue(roles[role])?.hex}`);
      }
    }
  });

  test("dsg_2_1_every_blue_role_takes_its_step_of_the_brand_and_nothing_else_changes", () => {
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
      action: scale[6],
      focus: scale[6],
      selection: scale[0],
      "chip-filter-text": scale[6],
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
        `  --color-action: ${scale[6]};`,
        `  --color-focus: ${scale[6]};`,
        `  --color-selection: ${scale[0]};`,
        `  --color-chip-filter-text: ${scale[6]};`,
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
    expect(brandStylesheet(BLUE.slice(0, 8))).toBe("");
    expect(brandStylesheet([...BLUE.slice(0, 8), "blue"])).toBe("");
  });

  test("dsg_2_1_the_brand_comes_after_the_tokens_and_without_one_the_blue_scale_stays", () => {
    const scale = installationWithBrand.scale;
    const withBrand = designStylesheet(scale);
    expect(withBrand.startsWith(designTokensStylesheet)).toBe(true);
    expect(withBrand.indexOf(brandStylesheet(scale))).toBeGreaterThan(0);
    expect(designStylesheet()).not.toContain(scale[5]);
    expect(designStylesheet(undefined)).toBe(designStylesheet([]));
  });
});
