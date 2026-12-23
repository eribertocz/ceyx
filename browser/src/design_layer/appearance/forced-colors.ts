/**
 * Forced colors (DSG-1.7), a mode of its own. Under `forced-colors: active` the system colors
 * take the place of the theme: text `CanvasText`, surfaces `Canvas`, links and actions
 * `LinkText`, text on an action `Canvas` (the engine's own pair of a link, reversed), controls
 * `ButtonFace` and `ButtonText`, focus and selection `Highlight` with
 * `HighlightText`, disabled `GrayText`. The roles of the tokens that are text, surfaces, action,
 * focus and selection are given those colors, so that what reads them draws in system colors;
 * the elements are given them too. Nothing has a shadow (DSG-12.2), also where the browser leaves
 * the shadows alone. The focus ring is an outline, never a shadow. The stylesheet
 * follows those of the themes and of the brand, which it overrides.
 */

import { customPropertyName } from "../tokens";

/** The roles of DSG-2.3 and the system color each takes under forced colors. */
const ROLE_COLORS: readonly (readonly [role: string, systemColor: string])[] = [
  ["text", "CanvasText"],
  ["text-muted", "CanvasText"],
  ["text-dimmed", "CanvasText"],
  ["surface-sunken", "Canvas"],
  ["surface", "Canvas"],
  ["surface-raised-1", "Canvas"],
  ["surface-raised-2", "Canvas"],
  ["surface-dimmed", "Canvas"],
  ["action", "LinkText"],
  ["text-on-action", "Canvas"],
  ["focus", "Highlight"],
  ["selection", "Highlight"],
  ["bar-surface", "Canvas"],
  ["bar-glow", "Canvas"],
  ["bar-text", "CanvasText"],
  ["bar-selected-surface", "Canvas"],
  ["bar-selected-text", "CanvasText"],
  ["hero-surface", "Canvas"],
  ["hero-glow", "Canvas"],
  ["hero-text", "CanvasText"],
];

/** The shadows of the tokens (DSG-12.2), none of which is drawn. */
const SHADOWS: readonly string[] = ["panel", "raised", "over"];

/** The rules for elements: each selector and its declarations. */
const ELEMENT_RULES: readonly (readonly [selector: string, declarations: readonly string[]])[] = [
  ["a", ["color: LinkText"]],
  ['button, [role="button"]', ["background-color: ButtonFace", "color: ButtonText"]],
  ["::selection", ["background-color: Highlight", "color: HighlightText"]],
  [':disabled, [aria-disabled="true"]', ["color: GrayText"]],
  [
    ":focus-visible",
    [
      "outline: var(--stroke-focus) solid Highlight",
      "outline-offset: var(--stroke-focus-offset)",
      "box-shadow: none",
    ],
  ],
];

/** One rule, indented inside the media query. */
function nestedRule(selector: string, declarations: readonly string[]): string {
  const lines = declarations.map((declaration) => `    ${declaration};\n`).join("");
  return `  ${selector} {\n${lines}  }\n`;
}

/** The stylesheet of forced colors. */
export const forcedColorsStylesheet: string = [
  "@media (forced-colors: active) {\n",
  nestedRule("[data-theme]", [
    ...ROLE_COLORS.map(
      ([role, systemColor]) => `${customPropertyName(["color", role])}: ${systemColor}`,
    ),
    ...SHADOWS.map((shadow) => `${customPropertyName(["shadow", shadow])}: none`),
  ]),
  ...ELEMENT_RULES.map(([selector, declarations]) => nestedRule(selector, declarations)),
  "}\n",
].join("");
