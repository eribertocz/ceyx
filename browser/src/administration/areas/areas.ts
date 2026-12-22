/**
 * The areas of Administration of 0.3.0 (NAV-15.1, ADM-3.1): `/admin/folders`, `/admin/people`,
 * `/admin/library`, `/admin/activity` and `/admin/health`, in this order; `/admin` opens the first
 * the person may see. An area the person's capabilities do not hold answers "Not found", like any
 * address that does not exist; that is the router's, which Administration never imports.
 */
import type { TextKey } from "../../texts";

/** The areas of 0.3.0, in their order. */
export const AREAS = ["folders", "people", "library", "activity", "health"] as const;

/** An area of Administration. */
export type Area = (typeof AREAS)[number];

/** The text of each area, the name of its Link and its `h2`. */
export const AREA_TEXTS: Readonly<Record<Area, TextKey>> = {
  folders: "admin.area.folders",
  people: "admin.area.people",
  library: "admin.area.library",
  activity: "admin.area.activity",
  health: "admin.area.health",
};

/** Whether `name` names an area. */
function isArea(name: string): name is Area {
  return AREAS.some((area) => area === name);
}

/** The areas `held` names, the person's capabilities, in the order of the areas. */
export function areasHeld(held: readonly string[]): readonly Area[] {
  return AREAS.filter((area) => held.includes(area));
}

/** The area `/admin` opens: the first the person may see; none when they may see none. */
export function firstArea(held: readonly string[]): Area | undefined {
  return areasHeld(held)[0];
}

/** `name` as an area the person may see, or none (NAV-15.1). */
export function shownArea(name: string, held: readonly string[]): Area | undefined {
  return isArea(name) && held.includes(name) ? name : undefined;
}

/** The area `value` names among those `held`, or `current` when it names none. */
export function chosenArea(value: string, held: readonly string[], current: Area): Area {
  return shownArea(value, held) ?? current;
}
