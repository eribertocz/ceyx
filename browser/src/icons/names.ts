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

/**
 * The address of the SVG file of each icon. Each one is written whole, never built from the name,
 * so that the build gives each file its hashed address and the test page asks for each file where
 * it is, whether or not the files were copied when the page was first transformed.
 */
const ADDRESSES: Readonly<Record<IconName, URL>> = {
  check: new URL("./svg/check.svg", import.meta.url),
  "chevron-down": new URL("./svg/chevron-down.svg", import.meta.url),
  "circle-check": new URL("./svg/circle-check.svg", import.meta.url),
  "circle-exclamation-point": new URL("./svg/circle-exclamation-point.svg", import.meta.url),
  clock: new URL("./svg/clock.svg", import.meta.url),
  globe: new URL("./svg/globe.svg", import.meta.url),
  house: new URL("./svg/house.svg", import.meta.url),
  "loader-circle": new URL("./svg/loader-circle.svg", import.meta.url),
  lock: new URL("./svg/lock.svg", import.meta.url),
  "log-in": new URL("./svg/log-in.svg", import.meta.url),
  monitor: new URL("./svg/monitor.svg", import.meta.url),
  moon: new URL("./svg/moon.svg", import.meta.url),
  "panel-left-close": new URL("./svg/panel-left-close.svg", import.meta.url),
  "panel-left-open": new URL("./svg/panel-left-open.svg", import.meta.url),
  smartphone: new URL("./svg/smartphone.svg", import.meta.url),
  sun: new URL("./svg/sun.svg", import.meta.url),
  tablet: new URL("./svg/tablet.svg", import.meta.url),
  "triangle-exclamation-point": new URL("./svg/triangle-exclamation-point.svg", import.meta.url),
  x: new URL("./svg/x.svg", import.meta.url),
};

/** The address of the SVG file of the icon `name`, as the build serves it. */
export function iconAddress(name: IconName): string {
  return ADDRESSES[name].href;
}
