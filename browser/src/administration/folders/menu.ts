/**
 * The menu of an item (NAV-18.4): its items, in this order, each present only when the item's
 * `may` holds its action and its act exists in the version (ROL-9.1). Renaming, moving and
 * deleting a folder need `folders` on its parent, or, at the top, in the person's capabilities
 * (ROL-9.4). A separator stands before `item.rename` and before `item.delete`. With 20 pinned,
 * `item.pin.add` is disabled, with the tooltip `item.pin.full`.
 */
import type { Identifier } from "../../contracts";
import type { IconName } from "../../icons";
import type { TextKey } from "../../texts";
import { type Action, type LibraryItem, idOf, itemMay } from "./items";
import type { PersonLists } from "./ports";

/** The most items a person may pin (CON-19.5). */
export const MOST_PINNED = 20;

/** An act of the menu of an item. */
export type ItemAct =
  | "favorite"
  | "unfavorite"
  | "pin"
  | "unpin"
  | "rename"
  | "tags"
  | "move"
  | "access"
  | "endorse"
  | "unendorse"
  | "delete";

/** An item of the menu, as the Menu button draws it. */
export interface ItemMenuEntry {
  /** The act. */
  readonly value: ItemAct;
  /** Its text. */
  readonly text: TextKey;
  /** Its icon (DSG-10.7). */
  readonly icon: IconName;
  /** Whether it takes something away (DSG-12.6). */
  readonly removes?: boolean;
  /** Whether it cannot be done now. */
  readonly disabled?: boolean;
  /** Why, its tooltip while it is disabled. */
  readonly why?: TextKey;
  /** Whether a separator stands before it. */
  readonly separated?: boolean;
}

/** What the menu of an item is made from. */
export interface MenuFacts {
  /** The item. */
  readonly item: LibraryItem;
  /** The actions the parent of a folder holds, or, at the top, the person's capabilities. */
  readonly parentMay: readonly string[];
  /** The person's favorites and pinned items. */
  readonly lists: PersonLists;
}

/** Whether `list` holds `id`. */
export function holds(list: readonly Identifier[], id: Identifier): boolean {
  return list.some((each) => each.text === id.text);
}

/** The favorite and the pin of the item of `facts`. */
function favoriteAndPin(facts: MenuFacts): readonly ItemMenuEntry[] {
  const id = idOf(facts.item);
  if (!itemMay(facts.item, "favorites")) {
    return [];
  }
  const favorite: ItemMenuEntry = holds(facts.lists.favorites, id)
    ? { value: "unfavorite", text: "item.favorite.remove", icon: "star" }
    : { value: "favorite", text: "item.favorite.add", icon: "star" };
  if (holds(facts.lists.pinned, id)) {
    return [favorite, { value: "unpin", text: "item.pin.remove", icon: "pin" }];
  }
  const full = facts.lists.pinned.length >= MOST_PINNED;
  return [
    favorite,
    full
      ? { value: "pin", text: "item.pin.add", icon: "pin", disabled: true, why: "item.pin.full" }
      : { value: "pin", text: "item.pin.add", icon: "pin" },
  ];
}

/** Whether the act needing `entryAction` on an entry, or `folders` on a folder's parent, may be done. */
function mayOrganize(facts: MenuFacts, entryAction: Action): boolean {
  return facts.item.kind === "folder"
    ? facts.parentMay.includes("folders")
    : itemMay(facts.item, entryAction);
}

/** The endorsement of a dashboard. */
function endorsement(item: LibraryItem): readonly ItemMenuEntry[] {
  if (item.kind !== "entry" || item.entry.kind !== "dashboard" || !itemMay(item, "endorse")) {
    return [];
  }
  return item.entry.endorsed === undefined
    ? [{ value: "endorse", text: "item.endorse", icon: "badge-check" }]
    : [{ value: "unendorse", text: "item.endorse.remove", icon: "badge-check" }];
}

/** The items of the menu of the item of `facts`, in their order (NAV-18.4). */
export function itemMenuOf(facts: MenuFacts): readonly ItemMenuEntry[] {
  const { item } = facts;
  const entries: ItemMenuEntry[] = [...favoriteAndPin(facts)];
  if (mayOrganize(facts, "organize")) {
    entries.push({ value: "rename", text: "item.rename", icon: "pencil", separated: true });
  }
  if (item.kind === "entry" && itemMay(item, "organize")) {
    entries.push({ value: "tags", text: "item.tags", icon: "tag" });
  }
  if (mayOrganize(facts, "organize")) {
    entries.push({ value: "move", text: "item.move", icon: "folder-input" });
  }
  if (item.kind === "folder" && item.folder.kind === "shared" && itemMay(item, "grant")) {
    entries.push({ value: "access", text: "item.access", icon: "users" });
  }
  entries.push(...endorsement(item));
  if (mayOrganize(facts, "delete")) {
    entries.push({
      value: "delete",
      text: "item.delete",
      icon: "trash",
      removes: true,
      separated: true,
    });
  }
  return entries;
}

/** The list `list` with `id` added at its end, or taken out. */
function toggled(list: readonly Identifier[], id: Identifier, add: boolean): readonly Identifier[] {
  const without = list.filter((each) => each.text !== id.text);
  return add ? [...without, id] : without;
}

/** A change of the person's lists: which list, the whole list after it, and what it says. */
export interface ListChange {
  /** The list changed. */
  readonly list: "favorites" | "pinned";
  /** The whole list after the change (CON-19.5). */
  readonly items: readonly Identifier[];
  /** What the polite live region says. */
  readonly said: TextKey;
}

/** The change of `act`, a favorite or a pin, on `id`, from `lists` (NAV-18.4). */
export function listChangeOf(
  act: "favorite" | "unfavorite" | "pin" | "unpin",
  id: Identifier,
  lists: PersonLists,
): ListChange {
  switch (act) {
    case "favorite":
      return {
        list: "favorites",
        items: toggled(lists.favorites, id, true),
        said: "item.favorite.added",
      };
    case "unfavorite":
      return {
        list: "favorites",
        items: toggled(lists.favorites, id, false),
        said: "item.favorite.removed",
      };
    case "pin":
      return { list: "pinned", items: toggled(lists.pinned, id, true), said: "item.pin.added" };
    case "unpin":
      return { list: "pinned", items: toggled(lists.pinned, id, false), said: "item.pin.removed" };
  }
}

/** Calls `then` with the act of `entries` that `value` names; nothing for another value. */
export function whenAct(
  entries: readonly ItemMenuEntry[],
  value: string,
  then: (act: ItemAct) => void,
): void {
  const entry = entries.find((each) => each.value === value);
  if (entry !== undefined) {
    then(entry.value);
  }
}
