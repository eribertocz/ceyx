/**
 * The folders whose own folders an act on an item changes, which are read again after it (NAV-18.1):
 * none for an act on an entry, which no tree holds.
 */
import type { Identifier } from "../../contracts";
import type { LibraryItem } from "./items";
import { placeOf } from "./items";

/**
 * The folders, the top where one is `undefined`, that held the item `before` an act or hold it
 * `after`: one that was moved left one of them and reached the other.
 */
export function touchedBy(
  before: LibraryItem,
  after: LibraryItem,
): readonly (Identifier | undefined)[] {
  if (after.kind === "entry") {
    return [];
  }
  const [left, reached] = [placeOf(before), placeOf(after)];
  return left?.text === reached?.text ? [reached] : [left, reached];
}
