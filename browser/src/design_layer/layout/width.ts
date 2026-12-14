/**
 * Screen widths (DSG-5.6), in CSS px: narrow under 640, medium 640 to 1023, computer 1024 to
 * 1439, wide 1440 or more. The bounds are the breakpoints of the tokens document (DSG-5.10). A
 * width only rearranges a screen; it never removes a function.
 */

import { TOKENS_DOCUMENT } from "../tokens";
import { isToken } from "../tokens/document";

/** The four screen widths, narrowest first. */
export const SCREEN_WIDTHS = ["narrow", "medium", "computer", "wide"] as const;

/** A screen width of DSG-5.6. */
export type ScreenWidth = (typeof SCREEN_WIDTHS)[number];

/** The breakpoint token whose value is the least width of each width above narrow. */
const LEAST_WIDTHS: readonly (readonly [width: ScreenWidth, breakpoint: string])[] = [
  ["wide", "wide"],
  ["computer", "computer"],
  ["medium", "medium"],
];

/** The CSS px of the breakpoint token `name`, or infinity when it is not a size in px. */
function breakpointPixels(name: string): number {
  const token = TOKENS_DOCUMENT.breakpoint[name];
  if (token === undefined || !isToken(token)) {
    return Number.POSITIVE_INFINITY;
  }
  const measure = token.$value;
  return typeof measure === "object" && measure.unit === "px"
    ? measure.value
    : Number.POSITIVE_INFINITY;
}

/** The screen width of a viewport `cssPixels` wide. */
export function widthOf(cssPixels: number): ScreenWidth {
  for (const [width, breakpoint] of LEAST_WIDTHS) {
    if (cssPixels >= breakpointPixels(breakpoint)) {
      return width;
    }
  }
  return "narrow";
}
