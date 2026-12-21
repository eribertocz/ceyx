/**
 * The items of the library as the screens of folders draw them (NAV-16.3, NAV-17.2, NAV-18.3): a
 * folder or an entry, its icon and the text of its kind.
 */
import type { Identifier } from "../../contracts";
import type { IconName } from "../../icons";
import type { EntryDocument, FolderDocument } from "../../server_client/calls/index";
import type { TextKey } from "../../texts";

/** An action an item's `may` may hold (CON-16.8). */
export type Action = FolderDocument["may"][number];

/** An item of the library: a folder or an entry, as read. */
export type LibraryItem =
  | { readonly kind: "folder"; readonly folder: FolderDocument }
  | { readonly kind: "entry"; readonly entry: EntryDocument };

/** `folder` as an item. */
export function folderItem(folder: FolderDocument): LibraryItem {
  return { kind: "folder", folder };
}

/** `entry` as an item. */
export function entryItem(entry: EntryDocument): LibraryItem {
  return { kind: "entry", entry };
}

/** The `id` of `item`. */
export function idOf(item: LibraryItem): Identifier {
  return item.kind === "folder" ? item.folder.id : item.entry.id;
}

/** What tells `item` from every other item: its kind and its `id`. */
export function keyOf(item: LibraryItem): string {
  return `${item.kind} ${idOf(item).text}`;
}

/** The name of `item`, as its author wrote it. */
export function nameOf(item: LibraryItem): string {
  return item.kind === "folder" ? item.folder.name : item.entry.name;
}

/** The actions `item`'s `may` holds. */
export function mayOf(item: LibraryItem): readonly Action[] {
  return item.kind === "folder" ? item.folder.may : item.entry.may;
}

/** Whether `item`'s `may` holds `action`. */
export function itemMay(item: LibraryItem, action: Action): boolean {
  return mayOf(item).includes(action);
}

/** The `identity` of `item` as read, which its acts name (CON-16.9). */
export function identityOf(item: LibraryItem): string {
  return item.kind === "folder" ? item.folder.identity : item.entry.identity;
}

/**
 * The folder `item` is in: the parent of a folder, none at the top, or the folder of an entry.
 */
export function placeOf(item: LibraryItem): Identifier | undefined {
  return item.kind === "folder" ? item.folder.parent : item.entry.folder;
}

/** The icon of the kind of `item` (NAV-16.4): a folder, a personal folder or an entry. */
export function iconOf(item: LibraryItem): IconName {
  if (item.kind === "entry") {
    return "layout-dashboard";
  }
  return item.folder.kind === "personal" ? "folder-lock" : "folder";
}

/** The text of each kind of entry (`kind.*`, NAV-17.3); a view is never listed. */
const ENTRY_KINDS: Readonly<Record<EntryDocument["kind"], TextKey>> = {
  dashboard: "kind.dashboard",
  pattern: "kind.pattern",
  library_panel: "kind.library_panel",
  view: "kind.dashboard",
};

/** The text of the kind of `item` (`kind.*`). */
export function kindTextOf(item: LibraryItem): TextKey {
  return item.kind === "folder" ? "kind.folder" : ENTRY_KINDS[item.entry.kind];
}

/**
 * What a control does whose act never comes, such as the action of an Empty state of a list never
 * drawn empty, or the opening of a Tree whose levels are all read: nothing.
 */
export function nothingToDo(): void {
  // Nothing is asked of the screen.
}
