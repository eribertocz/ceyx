/**
 * What another person changed in the open folder (NAV-21.17): the items on the screen compared with
 * the same part of the folder read again. An item is told by its key, and a change of it by its
 * `identity` (CON-16.9).
 */
import type { StandingOut } from "../../base_components";
import type { TextKey } from "../../texts";
import { type LibraryItem, identityOf, keyOf, nameOf } from "./items";

/** What happened to an item that is still there. */
export type ItemChange = "added" | "edited";

/** The word of each change, on the chip beside the name of its item. */
export const CHANGE_TEXTS: Readonly<Record<ItemChange, TextKey>> = {
  added: "folders.changed.added",
  edited: "folders.changed.edited",
};

/** What another person changed among the items of a list, which stands out for a while. */
export interface ItemNews extends StandingOut {
  /** What happened to the item of `key`; none when nothing did. */
  readonly changeOf: (key: string) => ItemChange | undefined;
}

/** The difference between what is shown and what was read. */
export interface Changes {
  /** The items added and changed, by their key. */
  readonly items: ReadonlyMap<string, ItemChange>;
  /** Their names: of those added and changed, in the order of the folder, then of those removed. */
  readonly names: readonly string[];
  /** How many items were added, changed and removed. */
  readonly count: number;
  /** What tells them from other changes, of the same items too. */
  readonly state: string;
}

/** No difference. */
export const NO_CHANGES: Changes = { items: new Map(), names: [], count: 0, state: "" };

/**
 * The changes between the items `shown` and those `read`, both in the order of the folder. The read
 * may hold more than what is shown when `hasMore` items follow it: an item after the last one shown is
 * not on the screen, so it is no change; and the last ones shown that a new one pushed out of the part
 * read were not removed.
 */
export function changesBetween(
  shown: readonly LibraryItem[],
  read: readonly LibraryItem[],
  hasMore: boolean,
): Changes {
  const before = new Map(shown.map((item) => [keyOf(item), identityOf(item)]));
  const after = new Set(read.map(keyOf));
  const end = hasMore ? lastShown(read, before) : read.length;
  const items = new Map<string, ItemChange>();
  for (const [index, item] of read.entries()) {
    const known = before.get(keyOf(item));
    if (known === undefined && index < end) {
      items.set(keyOf(item), "added");
    } else if (known !== undefined && known !== identityOf(item)) {
      items.set(keyOf(item), "edited");
    }
  }
  const missing = shown.filter((item) => !after.has(keyOf(item)));
  const pushed = hasMore ? Math.min(missingAtEnd(shown, after), addedIn(items)) : 0;
  const gone = missing.slice(0, missing.length - pushed);
  const states = read.filter((item) => items.has(keyOf(item)));
  return {
    items,
    names: [...states, ...gone].map(nameOf),
    count: items.size + gone.length,
    state: [
      ...states.map((item) => `${keyOf(item)} ${identityOf(item)}`),
      ...gone.map((item) => `gone ${keyOf(item)}`),
    ].join("\n"),
  };
}

/** The place in `read` of the last item that is among those shown, `before`. */
function lastShown(read: readonly LibraryItem[], before: ReadonlyMap<string, string>): number {
  return read.findLastIndex((item) => before.has(keyOf(item)));
}

/** How many of the last items of `shown` in a row are not in `after`. */
function missingAtEnd(shown: readonly LibraryItem[], after: ReadonlySet<string>): number {
  return shown.length - 1 - shown.findLastIndex((item) => after.has(keyOf(item)));
}

/** How many of `items` were added. */
function addedIn(items: Changes["items"]): number {
  return [...items.values()].filter((change) => change === "added").length;
}
