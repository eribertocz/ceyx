import { describe, expect, test } from "vitest";

import {
  TOKENS_DOCUMENT,
  designStylesheet,
  forcedColorsStylesheet,
} from "../../../src/design_layer";

/** The system colors of CSS Color 4 that DSG-1.7 names. */
const SYSTEM_COLORS = [
  "CanvasText",
  "Canvas",
  "LinkText",
  "ButtonFace",
  "ButtonText",
  "Highlight",
  "HighlightText",
  "GrayText",
];

/** The value of every declaration of `css`, in order. */
function declaredValues(css: string): string[] {
  return [...css.matchAll(/^\s*([a-z0-9-]+):\s*([^;]+);$/gm)].map(
    (match) => `${match[1]}: ${match[2]}`,
  );
}

describe("forced colors (DSG-1.7)", () => {
  test("dsg_1_7_everything_is_inside_forced_colors_active", () => {
    expect(forcedColorsStylesheet.startsWith("@media (forced-colors: active) {\n")).toBe(true);
    expect(forcedColorsStylesheet.endsWith("}\n")).toBe(true);
  });

  test("dsg_1_7_every_color_is_a_system_color", () => {
    const colors = declaredValues(forcedColorsStylesheet)
      .filter((declaration) => !/^(outline-offset|box-shadow|--shadow-)/.test(declaration))
      .map((declaration) =>
        declaration.replace(/^[a-z0-9-]+: /, "").replace(/^var\(--stroke-focus\) solid /, ""),
      );
    expect(colors.length).toBeGreaterThan(0);
    for (const color of colors) {
      expect(SYSTEM_COLORS).toContain(color);
    }
  });

  test("dsg_1_7_each_role_takes_the_system_color_the_rule_names", () => {
    const values = declaredValues(forcedColorsStylesheet);
    for (const expected of [
      "--color-text: CanvasText",
      "--color-text-muted: CanvasText",
      "--color-text-dimmed: CanvasText",
      "--color-surface-sunken: Canvas",
      "--color-surface: Canvas",
      "--color-surface-raised-1: Canvas",
      "--color-surface-raised-2: Canvas",
      "--color-surface-dimmed: Canvas",
      "--color-action: LinkText",
      "--color-focus: Highlight",
      "--color-selection: Highlight",
      "--color-bar-surface: Canvas",
      "--color-bar-glow: Canvas",
      "--color-bar-text: CanvasText",
      "--color-bar-selected-surface: Canvas",
      "--color-bar-selected-text: CanvasText",
      "--color-hero-surface: Canvas",
      "--color-hero-glow: Canvas",
      "--color-hero-text: CanvasText",
      "color: LinkText",
      "background-color: ButtonFace",
      "color: ButtonText",
      "background-color: Highlight",
      "color: HighlightText",
      "color: GrayText",
    ]) {
      expect(values).toContain(expected);
    }
  });

  test("dsg_1_7_dsg_12_2_no_shadow_of_the_tokens_is_drawn", () => {
    const names = Object.keys(TOKENS_DOCUMENT.light.shadow);
    const values = declaredValues(forcedColorsStylesheet);
    expect(values.filter((each) => each.startsWith("--shadow-"))).toEqual(
      names.map((name) => `--shadow-${name}: none`),
    );
  });

  test("dsg_1_7_text_on_an_action_takes_canvas", () => {
    expect(declaredValues(forcedColorsStylesheet)).toContain("--color-text-on-action: Canvas");
  });

  test("dsg_1_7_the_focus_ring_is_an_outline_never_a_shadow", () => {
    const values = declaredValues(forcedColorsStylesheet);
    expect(values).toContain("outline: var(--stroke-focus) solid Highlight");
    expect(values).toContain("outline-offset: var(--stroke-focus-offset)");
    expect(values).toContain("box-shadow: none");
    expect(forcedColorsStylesheet).toContain(":focus-visible {");
  });

  test("dsg_1_7_forced_colors_come_after_the_themes_and_the_brand", () => {
    const css = designStylesheet([
      "#eef3fb",
      "#dbe6f6",
      "#b9cdee",
      "#8daee2",
      "#628fd6",
      "#3a6fc4",
      "#2c569b",
      "#23447b",
      "#1c375f",
    ]);
    expect(css.indexOf(forcedColorsStylesheet)).toBeGreaterThan(css.indexOf("#3a6fc4"));
    expect(css.indexOf(forcedColorsStylesheet)).toBeGreaterThan(
      css.indexOf('[data-theme="high-contrast-dark"]'),
    );
  });
});
