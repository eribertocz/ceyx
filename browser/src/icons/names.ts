/**
 * The icons of the application (DSG-8.1): the Lucide icons the base components and the frame
 * draw (DSG-8.2), by their Lucide names, and the three sizes. `scripts/copy-icons.mjs` copies
 * exactly these into `svg/` at build time, so that no runtime package draws them (technology 9.4).
 */

/** The names of the icons, as Lucide names them. */
export const ICON_NAMES = [
  "check",
  "chevron-down",
  "circle-check",
  "circle-exclamation-point",
  "clock",
  "globe",
  "house",
  "loader-circle",
  "lock",
  "log-in",
  "monitor",
  "moon",
  "panel-left-close",
  "panel-left-open",
  "smartphone",
  "sun",
  "tablet",
  "triangle-exclamation-point",
  "x",
] as const;

/** The name of an icon of the application. */
export type IconName = (typeof ICON_NAMES)[number];

/** The three sizes of an icon, in CSS px, each a token `icon.<size>` (DSG-8.1). */
export const ICON_SIZES = [16, 20, 24] as const;

/** A size of an icon. */
export type IconSize = (typeof ICON_SIZES)[number];

/** The address of the SVG file of the icon `name`, as the build serves it. */
export function iconAddress(name: IconName): string {
  return new URL(`./svg/${name}.svg`, import.meta.url).href;
}
