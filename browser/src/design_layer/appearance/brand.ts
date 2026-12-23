/**
 * The brand scale of the installation (CON-43.1, DSG-2.2) in place of the blue scale. The scale
 * has nine steps, light to dark, as the blue scale of DSG-2.6; each role of DSG-2.3 that the
 * blue scale gives in a theme (`action`, `focus`, `selection`, the two colors of `chip-filter`
 * and, from DSG-12.1, those of the bar and of the hero) takes the brand step of the same number (DSG-2.5). `text-on-action` and the
 * high-contrast surface of `chip-filter` are not blue steps, so they stay. The brand was
 * accepted by the server (DSG-2.5); nothing else changes with it.
 */

import { THEMES, customPropertyName, type Theme } from "../tokens";

/** The roles of DSG-2.3 that take a step of the blue scale in some theme. */
type BrandRole =
  | "action"
  | "focus"
  | "selection"
  | "chip-filter-surface"
  | "chip-filter-text"
  | "bar-surface"
  | "bar-glow"
  | "bar-text"
  | "bar-selected-surface"
  | "hero-surface"
  | "hero-glow";

/** The step of the blue scale (1 to 9) of each role, per theme, as DSG-2.3 and DSG-12.1 give them. */
const BLUE_STEPS: Readonly<Record<Theme, Readonly<Partial<Record<BrandRole, number>>>>> = {
  light: {
    action: 6,
    focus: 6,
    selection: 1,
    "chip-filter-surface": 1,
    "chip-filter-text": 8,
    "bar-surface": 9,
    "bar-glow": 8,
    "bar-text": 2,
    "bar-selected-surface": 7,
    "hero-surface": 9,
    "hero-glow": 6,
  },
  dark: {
    action: 4,
    focus: 4,
    selection: 9,
    "chip-filter-surface": 9,
    "chip-filter-text": 2,
    "bar-glow": 9,
    "bar-selected-surface": 7,
    "hero-surface": 9,
    "hero-glow": 7,
  },
  "high-contrast-light": {
    action: 7,
    focus: 7,
    selection: 1,
    "chip-filter-text": 7,
    "bar-selected-surface": 1,
  },
  "high-contrast-dark": {
    action: 3,
    focus: 3,
    selection: 9,
    "chip-filter-text": 3,
    "bar-selected-surface": 9,
  },
};

/** The number of steps of a scale (DSG-2.5). */
const SCALE_STEPS = 9;

/** A step written `#rrggbb`, as the contract writes it. */
const STEP = /^#[0-9a-f]{6}$/;

/**
 * The colors the brand `scale` gives, per theme and role, in the order of the roles above; none
 * when the scale is not nine steps written `#rrggbb`.
 */
export function brandColors(
  scale: readonly string[],
): ReadonlyMap<Theme, ReadonlyMap<string, string>> {
  const colors = new Map<Theme, ReadonlyMap<string, string>>();
  if (scale.length !== SCALE_STEPS || !scale.every((step) => STEP.test(step))) {
    return colors;
  }
  for (const theme of THEMES) {
    const roles = new Map<string, string>();
    for (const [role, step] of Object.entries(BLUE_STEPS[theme])) {
      const color = scale[step - 1];
      if (color !== undefined) {
        roles.set(role, color);
      }
    }
    colors.set(theme, roles);
  }
  return colors;
}

/**
 * The stylesheet that puts the brand `scale` in place of the blue scale: one rule per theme, to
 * follow the stylesheet of the tokens. Empty when `brandColors` gives none.
 */
export function brandStylesheet(scale: readonly string[]): string {
  const rules: string[] = [];
  for (const [theme, roles] of brandColors(scale)) {
    const lines = [...roles].map(
      ([role, color]) => `  ${customPropertyName([theme, "color", role])}: ${color};\n`,
    );
    rules.push(`[data-theme="${theme}"] {\n${lines.join("")}}\n`);
  }
  return rules.join("\n");
}
