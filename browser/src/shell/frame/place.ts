/**
 * The place of the screen shown, for the Breadcrumb of the top bar (NAV-21.1): in Folders the path
 * of the open folder; in the Trash bin `screen.folders` and its name; in Administration
 * `screen.administration` and the open area; on any other screen its name.
 */
import type { PathFolder, Shown } from "../../base_components";
import type { TextKey } from "../../texts";
import type { PathScreen } from "./screens";

/** The name of each screen that has no path of its own, and its address. */
const NAMES: Readonly<
  Record<Exclude<PathScreen, "folders" | "administration">, PathFolder<Shown>>
> = {
  home: { name: "screen.home", href: "/" },
  search: { name: "frame.search", href: "/?search=" },
  trash: { name: "screen.trash", href: "/trash" },
  activity: { name: "screen.activity", href: "/activity" },
  preferences: { name: "screen.preferences", href: "/preferences" },
  "not-found": { name: "notice.not_found.title", href: "" },
};

/** The first folder of every path: the top of the tree. */
const TOP: PathFolder<Shown> = { name: "screen.folders", href: "/folders" };

/**
 * The place of `screen`, the screen itself last: with `area` the name of the open area of
 * Administration, and `folders` the path of the open folder, once the screen gave it.
 */
export function placeOf(
  screen: PathScreen,
  area: TextKey | undefined,
  folders: readonly PathFolder<Shown>[],
): readonly PathFolder<Shown>[] {
  if (screen === "folders") {
    return folders.length === 0 ? [TOP] : folders;
  }
  if (screen === "administration") {
    const administration: PathFolder<Shown> = { name: "screen.administration", href: "/admin" };
    return area === undefined ? [administration] : [administration, { name: area, href: "" }];
  }
  return screen === "trash" ? [TOP, NAMES.trash] : [NAMES[screen]];
}
