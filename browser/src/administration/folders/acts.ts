/**
 * The acts the menu of an item and its dialogs send (NAV-18.4, NAV-19, NAV-20.3, CON-62): each on
 * the item as read, named by its `identity` (CON-16.9), each answering the item after it. A move
 * and a change of grants can be tried first (`try`, CON-17.4).
 */
import type { Identifier } from "../../contracts";
import type {
  AccessPreviewDocument,
  Called,
  EntryDocument,
  Grant,
  ServerCalls,
} from "../../server_client/calls/index";
import { type LibraryItem, entryItem, folderItem, idOf, identityOf } from "./items";

/** The outcome of an act: the item after it, or the failure. */
export type ItemCalled = Called<LibraryItem>;

/** `called` with its document as an item. */
function asItem<T>(called: Called<T>, item: (value: T) => LibraryItem): ItemCalled {
  return called.kind === "document" ? { kind: "document", value: item(called.value) } : called;
}

/** The item an act is on: its `id` and its `identity`. */
function actedOn(item: LibraryItem) {
  return { id: idOf(item), identity: identityOf(item) };
}

/** Reads `item` again, for its new `identity` after a refusal (NAV-19.1). */
export async function readAgain(calls: ServerCalls, item: LibraryItem): Promise<ItemCalled> {
  return item.kind === "folder"
    ? asItem(await calls.library().folder(item.folder.id, "act"), folderItem)
    : asItem(await calls.library().entry(item.entry.id, "act"), entryItem);
}

/** Creates the folder `name` in `parent`, or at the top (NAV-19.2). */
export async function createFolder(
  calls: ServerCalls,
  name: string,
  parent: Identifier | undefined,
): Promise<ItemCalled> {
  return asItem(await calls.libraryActs().createFolder(name, parent, "act"), folderItem);
}

/** Renames `item` to `name`; an entry keeps its `description` (NAV-19.3). */
export async function rename(
  calls: ServerCalls,
  item: LibraryItem,
  name: string,
): Promise<ItemCalled> {
  const acts = calls.libraryActs();
  if (item.kind === "folder") {
    return asItem(
      await acts.onFolder(actedOn(item), { request: "rename_folder", name }, "act"),
      folderItem,
    );
  }
  const description = item.entry.description;
  const act = {
    request: "rename",
    name,
    ...(description === undefined ? {} : { description }),
  } as const;
  return asItem(await acts.onEntry(actedOn(item), act, "act"), entryItem);
}

/** Sets the whole list of tags of the entry `item` (NAV-19.4). */
export async function setTags(
  calls: ServerCalls,
  item: LibraryItem,
  tags: readonly string[],
): Promise<ItemCalled> {
  return asItem(
    await calls.libraryActs().onEntry(actedOn(item), { request: "set_tags", tags }, "act"),
    entryItem,
  );
}

/** Moves `item` into `folder`, or tries it and answers what it would change (NAV-19.5). */
export async function tryMove(
  calls: ServerCalls,
  item: LibraryItem,
  folder: Identifier,
): Promise<Called<AccessPreviewDocument>> {
  const acts = calls.libraryActs();
  return item.kind === "folder"
    ? acts.tryOnFolder(actedOn(item), { request: "move_folder", parent: folder }, "act")
    : acts.tryOnEntry(actedOn(item), { request: "move", folder }, "act");
}

/** Moves `item` into `folder` (NAV-19.5). */
export async function move(
  calls: ServerCalls,
  item: LibraryItem,
  folder: Identifier,
): Promise<ItemCalled> {
  const acts = calls.libraryActs();
  return item.kind === "folder"
    ? asItem(
        await acts.onFolder(actedOn(item), { request: "move_folder", parent: folder }, "act"),
        folderItem,
      )
    : asItem(await acts.onEntry(actedOn(item), { request: "move", folder }, "act"), entryItem);
}

/** Tries the whole list `grants` on the folder `item`: what it would change (NAV-19.6). */
export async function tryGrants(
  calls: ServerCalls,
  item: LibraryItem,
  grants: readonly Grant[],
): Promise<Called<AccessPreviewDocument>> {
  return calls.libraryActs().tryOnFolder(actedOn(item), { request: "set_grants", grants }, "act");
}

/** Sets the whole list `grants` of the folder `item` (NAV-19.6). */
export async function setGrants(
  calls: ServerCalls,
  item: LibraryItem,
  grants: readonly Grant[],
): Promise<ItemCalled> {
  return asItem(
    await calls.libraryActs().onFolder(actedOn(item), { request: "set_grants", grants }, "act"),
    folderItem,
  );
}

/** The acts that need no dialog, or whose dialog only confirms. */
export type PlainAct = "delete" | "recover" | "endorse" | "unendorse";

/** The request of `act` on an entry. */
const ENTRY_REQUESTS = {
  delete: "delete",
  recover: "recover",
  endorse: "endorse",
  unendorse: "remove_endorsement",
} as const;

/** Sends `act` on `item`: delete, recover, endorse or its removal (CON-17.7, NAV-18.4). */
export async function plainAct(
  calls: ServerCalls,
  item: LibraryItem,
  act: PlainAct,
): Promise<ItemCalled> {
  const acts = calls.libraryActs();
  if (item.kind === "entry") {
    return asItem(
      await acts.onEntry(actedOn(item), { request: ENTRY_REQUESTS[act] }, "act"),
      entryItem,
    );
  }
  const request = act === "recover" ? "recover_folder" : "delete_folder";
  return asItem(await acts.onFolder(actedOn(item), { request }, "act"), folderItem);
}

/** Imports the dashboard file `file` into `folder`: the new draft (NAV-19.9, EXP-7.8). */
export async function importFile(
  calls: ServerCalls,
  file: Uint8Array<ArrayBuffer>,
  folder: Identifier,
): Promise<Called<EntryDocument>> {
  return calls.libraryActs().importFile(file, folder, "act");
}
