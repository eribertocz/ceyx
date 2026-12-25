/**
 * The icons of the application (DSG-8.1): the Lucide icons the base components and the frame
 * draw (DSG-8.2, DSG-10.7, DSG-11.6) and those of the finished screens (NAV-21), by their Lucide names, and the three sizes. `scripts/copy-icons.mjs`
 * copies exactly these into `svg/` at build time, so that no runtime package draws them
 * (technology 9.4). The Trash bin of DSG-10.7, `trash-2`, is `trash` here: Lucide 1.88 keeps
 * `trash-2` only as another name of `trash`, the same drawing, and has no file of its own for it.
 */

/** The names of the icons, as Lucide names them. */
export const ICON_NAMES = [
  "activity",
  "badge-check",
  "check",
  "chevron-down",
  "chevron-right",
  "circle-check",
  "circle-exclamation-point",
  "circle-question-mark",
  "clock",
  "copy",
  "database",
  "download",
  "ellipsis",
  "file-up",
  "folder",
  "folder-input",
  "folder-lock",
  "folder-open",
  "folder-output",
  "folder-plus",
  "gauge",
  "globe",
  "heart-pulse",
  "house",
  "key-round",
  "keyboard",
  "layout-dashboard",
  "layout-grid",
  "library",
  "list",
  "list-tree",
  "loader-circle",
  "lock",
  "log-in",
  "log-out",
  "monitor",
  "moon",
  "panel-left-close",
  "panel-left-open",
  "pencil",
  "pin",
  "refresh-cw",
  "rss",
  "scroll-text",
  "search",
  "server",
  "settings-2",
  "shield",
  "shield-x",
  "shield-check",
  "smartphone",
  "star",
  "sun",
  "tablet",
  "tag",
  "trash",
  "triangle-exclamation-point",
  "undo-2",
  "user-x",
  "users",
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
  activity: new URL("./svg/activity.svg", import.meta.url),
  "badge-check": new URL("./svg/badge-check.svg", import.meta.url),
  check: new URL("./svg/check.svg", import.meta.url),
  "chevron-down": new URL("./svg/chevron-down.svg", import.meta.url),
  "chevron-right": new URL("./svg/chevron-right.svg", import.meta.url),
  "circle-check": new URL("./svg/circle-check.svg", import.meta.url),
  "circle-exclamation-point": new URL("./svg/circle-exclamation-point.svg", import.meta.url),
  "circle-question-mark": new URL("./svg/circle-question-mark.svg", import.meta.url),
  clock: new URL("./svg/clock.svg", import.meta.url),
  copy: new URL("./svg/copy.svg", import.meta.url),
  database: new URL("./svg/database.svg", import.meta.url),
  download: new URL("./svg/download.svg", import.meta.url),
  ellipsis: new URL("./svg/ellipsis.svg", import.meta.url),
  "file-up": new URL("./svg/file-up.svg", import.meta.url),
  folder: new URL("./svg/folder.svg", import.meta.url),
  "folder-input": new URL("./svg/folder-input.svg", import.meta.url),
  "folder-lock": new URL("./svg/folder-lock.svg", import.meta.url),
  "folder-open": new URL("./svg/folder-open.svg", import.meta.url),
  "folder-output": new URL("./svg/folder-output.svg", import.meta.url),
  "folder-plus": new URL("./svg/folder-plus.svg", import.meta.url),
  gauge: new URL("./svg/gauge.svg", import.meta.url),
  globe: new URL("./svg/globe.svg", import.meta.url),
  "heart-pulse": new URL("./svg/heart-pulse.svg", import.meta.url),
  house: new URL("./svg/house.svg", import.meta.url),
  "key-round": new URL("./svg/key-round.svg", import.meta.url),
  keyboard: new URL("./svg/keyboard.svg", import.meta.url),
  "layout-dashboard": new URL("./svg/layout-dashboard.svg", import.meta.url),
  "layout-grid": new URL("./svg/layout-grid.svg", import.meta.url),
  library: new URL("./svg/library.svg", import.meta.url),
  list: new URL("./svg/list.svg", import.meta.url),
  "list-tree": new URL("./svg/list-tree.svg", import.meta.url),
  "loader-circle": new URL("./svg/loader-circle.svg", import.meta.url),
  lock: new URL("./svg/lock.svg", import.meta.url),
  "log-in": new URL("./svg/log-in.svg", import.meta.url),
  "log-out": new URL("./svg/log-out.svg", import.meta.url),
  monitor: new URL("./svg/monitor.svg", import.meta.url),
  moon: new URL("./svg/moon.svg", import.meta.url),
  "panel-left-close": new URL("./svg/panel-left-close.svg", import.meta.url),
  "panel-left-open": new URL("./svg/panel-left-open.svg", import.meta.url),
  pencil: new URL("./svg/pencil.svg", import.meta.url),
  pin: new URL("./svg/pin.svg", import.meta.url),
  "refresh-cw": new URL("./svg/refresh-cw.svg", import.meta.url),
  rss: new URL("./svg/rss.svg", import.meta.url),
  "scroll-text": new URL("./svg/scroll-text.svg", import.meta.url),
  search: new URL("./svg/search.svg", import.meta.url),
  server: new URL("./svg/server.svg", import.meta.url),
  "settings-2": new URL("./svg/settings-2.svg", import.meta.url),
  shield: new URL("./svg/shield.svg", import.meta.url),
  "shield-x": new URL("./svg/shield-x.svg", import.meta.url),
  "shield-check": new URL("./svg/shield-check.svg", import.meta.url),
  smartphone: new URL("./svg/smartphone.svg", import.meta.url),
  star: new URL("./svg/star.svg", import.meta.url),
  sun: new URL("./svg/sun.svg", import.meta.url),
  tablet: new URL("./svg/tablet.svg", import.meta.url),
  tag: new URL("./svg/tag.svg", import.meta.url),
  trash: new URL("./svg/trash.svg", import.meta.url),
  "triangle-exclamation-point": new URL("./svg/triangle-exclamation-point.svg", import.meta.url),
  "undo-2": new URL("./svg/undo-2.svg", import.meta.url),
  "user-x": new URL("./svg/user-x.svg", import.meta.url),
  users: new URL("./svg/users.svg", import.meta.url),
  x: new URL("./svg/x.svg", import.meta.url),
};

/** The address of the SVG file of the icon `name`, as the build serves it. */
export function iconAddress(name: IconName): string {
  return ADDRESSES[name].href;
}
