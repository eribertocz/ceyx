/**
 * The items of the bars (NAV-16.2, NAV-2.7, NAV-21.1, NAV-21.2): at 640 px or more the left bar
 * holds Home, `screen.folders`, Favorites and Administration (NAV-15.1), in this order, then the
 * pinned items; under 640 px the bottom bar holds Home, `screen.folders`, Search and More, and More
 * holds Favorites, the Trash bin for a person who may open it, Administration and the pinned
 * items. Administration is present only when the capabilities hold at least one area. The item of
 * the screen shown has `aria-current="page"`.
 */
import type { IconName } from "../../icons";
import type { TextKey } from "../../texts";

/** A screen the bars lead to. */
export type BarScreen = "home" | "folders" | "favorites" | "search" | "trash" | "administration";

/** An item of the bars that is a Link to a screen. */
export interface BarItem {
  /** What tells it from the others, and names the screen it opens. */
  readonly screen: BarScreen;
  /** The address of its screen. */
  readonly href: string;
  /** The key of its text. */
  readonly text: TextKey;
  /** Its icon. */
  readonly icon: IconName;
}

/** What the items of the bars depend on: what the person's capabilities hold. */
export interface BarReach {
  /** The areas of Administration they may see (NAV-15.1). */
  readonly areas: readonly string[];
  /** Whether they may open the Trash bin (NAV-18.2). */
  readonly isTrashOpen: boolean;
}

/** Every item of the bars. */
const ITEMS: Readonly<Record<BarScreen, BarItem>> = {
  home: { screen: "home", href: "/", text: "screen.home", icon: "house" },
  folders: {
    screen: "folders",
    href: "/folders",
    text: "screen.folders",
    icon: "layout-dashboard",
  },
  favorites: { screen: "favorites", href: "/#favorites", text: "home.favorites", icon: "star" },
  search: { screen: "search", href: "/?search=", text: "frame.search", icon: "search" },
  trash: { screen: "trash", href: "/trash", text: "screen.trash", icon: "trash" },
  administration: {
    screen: "administration",
    href: "/admin",
    text: "screen.administration",
    icon: "shield",
  },
};

/** Home alone: what the bars of a frame with nobody signed in hold. */
export const HOME_ALONE: readonly BarItem[] = [ITEMS.home];

/** Administration, when `reach` holds at least one area (NAV-15.1). */
function administrationOf(reach: BarReach): readonly BarItem[] {
  return reach.areas.length > 0 ? [ITEMS.administration] : [];
}

/** The items of the left bar, before the pinned ones. */
export function leftItems(reach: BarReach): readonly BarItem[] {
  return [ITEMS.home, ITEMS.folders, ITEMS.favorites, ...administrationOf(reach)];
}

/** The items of the bottom bar, before More. */
export const BOTTOM_ITEMS: readonly BarItem[] = [ITEMS.home, ITEMS.folders, ITEMS.search];

/** The items of More, before the pinned ones. */
export function moreItems(reach: BarReach): readonly BarItem[] {
  return [ITEMS.favorites, ...(reach.isTrashOpen ? [ITEMS.trash] : []), ...administrationOf(reach)];
}

/** The screen of the bars that `path`, `query` and `hash` name, whose item is the current one. */
export function currentOf(path: string, query = "", hash = ""): BarScreen | undefined {
  if (path === "/") {
    if (new URLSearchParams(query).has("search")) {
      return "search";
    }
    return hash === "#favorites" ? "favorites" : "home";
  }
  if (path === "/folders" || path.startsWith("/folders/")) {
    return "folders";
  }
  if (path === "/trash") {
    return "trash";
  }
  return path === "/admin" || path.startsWith("/admin/") ? "administration" : undefined;
}
