/**
 * Who can view, edit and manage a shared folder (NAV-19.6, ROL-3.7): the folder's `effective`
 * grants, each with where it comes from, and its own `grants`, changed as a whole list. A folder
 * has at most 100 grants; at 100 the field of a new group is disabled.
 */
import type { Grant, GrantLevel } from "../../server_client/calls/index";
import type { TextKey } from "../../texts";
import type { LibraryItem } from "./items";

/** The most grants of a folder (CON-17.1). */
export const MOST_GRANTS = 100;

/** The levels of a grant, in their order. */
export const GRANT_LEVELS: readonly GrantLevel[] = ["view", "edit", "manage"];

/** The text of each level (`access.level.*`). */
export const LEVEL_TEXTS: Readonly<Record<GrantLevel, TextKey>> = {
  view: "access.level.view",
  edit: "access.level.edit",
  manage: "access.level.manage",
};

/** An effective grant as the List with columns shows it. */
export interface EffectiveRow {
  /** The group. */
  readonly group: string;
  /** Its level. */
  readonly level: GrantLevel;
  /** Where it comes from: this folder, or the name of the folder it is inherited from. */
  readonly from: { readonly kind: "here" } | { readonly kind: "from"; readonly name: string };
}

/** The effective grants of `item`, a folder, with the names of the folders `nameOf` knows. */
export function effectiveRows(
  item: LibraryItem,
  nameOf: (id: string) => string | undefined,
): readonly EffectiveRow[] {
  if (item.kind !== "folder") {
    return [];
  }
  const folder = item.folder;
  return (folder.effective ?? []).map((grant) => ({
    group: grant.group,
    level: grant.level,
    from:
      grant.from.text === folder.id.text
        ? { kind: "here" }
        : { kind: "from", name: nameOf(grant.from.text) ?? grant.from.text },
  }));
}

/** `grants` with `group` at `level` added at the end; unchanged when full, empty or present. */
export function withGrant(
  grants: readonly Grant[],
  typed: string,
  level: GrantLevel,
): readonly Grant[] {
  const group = typed.trim();
  if (group === "" || grants.length >= MOST_GRANTS || grants.some((each) => each.group === group)) {
    return grants;
  }
  return [...grants, { group, level }];
}

/** `grants` with the level of `group` changed to `level`. */
export function withLevel(
  grants: readonly Grant[],
  group: string,
  level: GrantLevel,
): readonly Grant[] {
  return grants.map((each) => (each.group === group ? { group, level } : each));
}

/** `grants` without `group`. */
export function withoutGrant(grants: readonly Grant[], group: string): readonly Grant[] {
  return grants.filter((each) => each.group !== group);
}

/** The own grants of `item`: those of a shared folder, none otherwise. */
export function grantsOf(item: LibraryItem): readonly Grant[] {
  return item.kind === "folder" ? (item.folder.grants ?? []) : [];
}

/** The level `value` names, or `current` when it names none. */
export function chosenLevel(value: string, current: GrantLevel): GrantLevel {
  return GRANT_LEVELS.find((level) => level === value) ?? current;
}
