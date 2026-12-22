/**
 * The items of the bars of 0.3.0 (NAV-16.2, NAV-2.7): at 640 px or more the left bar holds Home,
 * Folders, Favorites and Administration (NAV-15.1), in this order, then the pinned items; under
 * 640 px the bottom bar holds Home, Search and More, and More holds Folders, Favorites,
 * Administration and the pinned items. Administration is present only when the capabilities hold
 * at least one area. The Trash bin is not an item of the bars, and every other item of NAV-2.1
 * and NAV-2.3 is absent. The item of the screen shown has `aria-current="page"`.
 */
import type { IconName } from "../../icons";
import type { TextKey } from "../../texts";

/** An item of the bars of 0.3.0 that is a Link to a screen. */
export interface BarLink030 {
  /** What tells it from the others, and names the screen it opens. */
  readonly screen: "home" | "folders" | "favorites" | "administration";
  /** The address of its screen. */
  readonly href: string;
  /** The key of its text. */
  readonly text: TextKey;
  /** Its icon. */
  readonly icon: IconName;
}

/** Home, Folders, Favorites and Administration, in their order. */
const LINKS: readonly BarLink030[] = [
  { screen: "home", href: "/", text: "screen.home", icon: "house" },
  { screen: "folders", href: "/folders", text: "screen.folders", icon: "folder" },
  { screen: "favorites", href: "/#favorites", text: "home.favorites", icon: "star" },
  { screen: "administration", href: "/admin", text: "screen.administration", icon: "shield" },
];

/**
 * The Links of the left bar, before the pinned items: Administration only when `areas` holds at
 * least one area (NAV-15.1).
 */
export function leftLinks030(areas: readonly string[]): readonly BarLink030[] {
  return LINKS.filter((link) => link.screen !== "administration" || areas.length > 0);
}

/** The Links of More, before the pinned items: those of the left bar but Home. */
export function moreLinks030(areas: readonly string[]): readonly BarLink030[] {
  return leftLinks030(areas).filter((link) => link.screen !== "home");
}

/** The screen of the bars that `path` names, whose item has `aria-current="page"`. */
export function currentOf030(path: string, hash = ""): BarLink030["screen"] | undefined {
  if (path === "/") {
    return hash === "#favorites" ? "favorites" : "home";
  }
  if (path === "/folders" || path.startsWith("/folders/")) {
    return "folders";
  }
  return path === "/admin" || path.startsWith("/admin/") ? "administration" : undefined;
}

/** What More does when one of its items is chosen: nothing, since each is a Link. */
export function moreAct(): void {
  // Each item of More is a Link, which goes to its address by itself.
}
