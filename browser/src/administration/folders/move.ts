/**
 * Move (NAV-19.5): a Tree of the folders without the item itself and, for a folder, without the
 * folders under it. The Primary Button `dialog.move.check` is enabled when the folder chosen is
 * not the current one and its `may` holds the action of the move; otherwise the line
 * `dialog.move.not_allowed` stands under the tree. It sends the act with `try` and shows what it
 * would change; then the Primary Button is `dialog.move.confirm`, which sends the act without
 * `try`. Choosing another folder goes back to `dialog.move.check`.
 */
import type { Identifier } from "../../contracts";
import type { FolderDocument } from "../../server_client/calls/index";
import { type LibraryItem, idOf, nameOf, placeOf } from "./items";
import { type FolderTree, folderAndUnder, folderNameIn } from "./tree";

/** The step of the dialog: choosing and checking, or confirming what was shown. */
export type MoveStep = "check" | "confirm";

/** The folders a move of `item` may not choose: itself, and for a folder those under it. */
export function leftOutOfMove(tree: FolderTree, item: LibraryItem): ReadonlySet<string> {
  return item.kind === "folder" ? folderAndUnder(tree, item.folder.id) : new Set();
}

/** The action of the move of `item` that the folder chosen must hold (NAV-18.4). */
function moveAction(item: LibraryItem): FolderDocument["may"][number] {
  return item.kind === "folder" ? "folders" : "organize";
}

/** Whether `item` may be moved into `chosen`: another folder, whose `may` holds its action. */
export function mayMoveInto(item: LibraryItem, chosen: FolderDocument | undefined): boolean {
  if (chosen === undefined) {
    return false;
  }
  const current: Identifier | undefined = placeOf(item);
  return chosen.id.text !== current?.text && chosen.may.includes(moveAction(item));
}

/** The name of the folder or the entry `id` of a preview of the move of `item` (NAV-19.7). */
export function previewNameOf(tree: FolderTree, item: LibraryItem): (id: string) => string {
  return (id) => (id === idOf(item).text ? nameOf(item) : folderNameIn(tree, id));
}
