/**
 * Contrast (DSG-2.1, DSG-1.5): the contrast ratio of two colors by the formula of WCAG 2.2, and
 * the least ratio each kind of pair needs in a theme. Text needs 4.5:1, large text 3:1, marks,
 * the borders of controls and the focus ring 3:1; in high contrast text needs 7:1 (large text
 * included, since DSG-1.5 names text without a size) and borders and marks 4.5:1.
 */

import type { Theme } from "../tokens";

/** The kinds of foreground a pair has (DSG-2.1, DSG-2.4). */
export type PairKind = "text" | "large-text" | "mark";

/** A color written `#rrggbb`. */
const HEX_COLOR = /^#[0-9a-fA-F]{6}$/;

/** The relative luminance of a `#rrggbb` color (WCAG 2.2), or undefined for another text. */
function relativeLuminance(hex: string): number | undefined {
  if (!HEX_COLOR.test(hex)) {
    return undefined;
  }
  const [red, green, blue] = [1, 3, 5].map((start) => {
    const channel = Number.parseInt(hex.slice(start, start + 2), 16) / 255;
    return channel <= 0.04045 ? channel / 12.92 : ((channel + 0.055) / 1.055) ** 2.4;
  });
  return 0.2126 * (red ?? 0) + 0.7152 * (green ?? 0) + 0.0722 * (blue ?? 0);
}

/**
 * The contrast ratio of two `#rrggbb` colors, in either order, from 1 to 21; undefined when
 * either is not written `#rrggbb`.
 */
export function contrastRatio(foreground: string, background: string): number | undefined {
  const first = relativeLuminance(foreground);
  const second = relativeLuminance(background);
  if (first === undefined || second === undefined) {
    return undefined;
  }
  return (Math.max(first, second) + 0.05) / (Math.min(first, second) + 0.05);
}

/** The least contrast ratio a pair of `kind` needs in `theme`. */
export function leastContrast(kind: PairKind, theme: Theme): number {
  const highContrast = theme === "high-contrast-light" || theme === "high-contrast-dark";
  if (highContrast) {
    return kind === "mark" ? 4.5 : 7;
  }
  return kind === "text" ? 4.5 : 3;
}
