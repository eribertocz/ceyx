/**
 * What an address shows (NAV-1.3, NAV-16.1, NAV-16.3). A folder or an entry the person may not
 * view, one in the trash bin and one that does not exist answer `CYX_LIB_NOT_FOUND`, and the screen
 * is the notice screen "Not found", one screen for all three. `/trash` is "Not found" for a person
 * whose capabilities do not hold `delete` (ROL-2.5). The place of an entry,
 * `/folders/<folder>?item=<entry>`, reads the folder and the entry (`GET /entries/{entry}`); an
 * entry that is not in that folder has no place there, and is "Not found" too.
 */

import type { Identifier } from "../contracts";
import type { Called, EntryDocument, FolderDocument } from "../server_client/calls/index";
import type { Address } from "./addresses";

/** The code that answers what does not exist and what the person may not view (CON-13.4). */
export const NOT_FOUND_CODE = "CYX_LIB_NOT_FOUND";

/** The action of the capabilities that the Trash bin needs (ROL-2.5). */
const TRASH_ACTION = "delete";

/** The reads an address needs. */
export interface AddressReads {
  /** Reads the folder `id`. */
  readonly folder: (id: Identifier, signal?: AbortSignal) => Promise<Called<FolderDocument>>;
  /** Reads the entry `id`. */
  readonly entry: (id: Identifier, signal?: AbortSignal) => Promise<Called<EntryDocument>>;
  /** Reads the actions of the person's capabilities (CON-12.2). */
  readonly may: () => Promise<Called<readonly string[]>>;
}

/** A read that failed otherwise than `CYX_LIB_NOT_FOUND`: its screen shows the Error state. */
export type FailedRead = Exclude<Called<unknown>, { readonly kind: "document" }>;

/**
 * What an address shows: `screen` the screen it names, with the folder and the entry it read when
 * it names a folder or a place; `not-found` the notice screen "Not found"; `failed` a read that
 * failed otherwise, which its screen shows with "Retry" in its place (NAV-18.5).
 */
export type Shown =
  | {
      readonly kind: "screen";
      readonly address: Address;
      readonly folder?: FolderDocument;
      readonly entry?: EntryDocument;
    }
  | { readonly kind: "not-found" }
  | { readonly kind: "failed"; readonly address: Address; readonly failure: FailedRead };

/** What "Not found" shows. */
const NOT_FOUND: Shown = { kind: "not-found" };

/** Whether `called` answers `CYX_LIB_NOT_FOUND`. */
function isNotFound(called: Called<unknown>): boolean {
  return called.kind === "error" && called.error.error.code === NOT_FOUND_CODE;
}

/** What a folder, and the place of `item` in it when given, show. */
async function folderShown(
  address: Address,
  folder: Identifier,
  item: Identifier | undefined,
  reads: AddressReads,
  signal: AbortSignal | undefined,
): Promise<Shown> {
  const [folderRead, entryRead] = await Promise.all([
    reads.folder(folder, signal),
    item === undefined ? undefined : reads.entry(item, signal),
  ]);
  if (isNotFound(folderRead) || (entryRead !== undefined && isNotFound(entryRead))) {
    return NOT_FOUND;
  }
  if (folderRead.kind !== "document") {
    return { kind: "failed", address, failure: folderRead };
  }
  if (entryRead === undefined) {
    return { kind: "screen", address, folder: folderRead.value };
  }
  if (entryRead.kind !== "document") {
    return { kind: "failed", address, failure: entryRead };
  }
  if (entryRead.value.folder?.text !== folder.text) {
    return NOT_FOUND;
  }
  return { kind: "screen", address, folder: folderRead.value, entry: entryRead.value };
}

/** What the Trash bin shows to a person of the actions `may`; a read that failed says so. */
function trashShown(address: Address, may: Called<readonly string[]>): Shown {
  if (may.kind !== "document") {
    return { kind: "failed", address, failure: may };
  }
  return may.value.includes(TRASH_ACTION) ? { kind: "screen", address } : NOT_FOUND;
}

/** What `address` shows, read through `reads` (NAV-1.3, NAV-16.1, NAV-16.3). */
export async function shownAt(
  address: Address,
  reads: AddressReads,
  signal?: AbortSignal,
): Promise<Shown> {
  switch (address.screen) {
    case "not-found":
      return NOT_FOUND;
    case "trash":
      return trashShown(address, await reads.may());
    case "folders":
      return address.folder === undefined
        ? { kind: "screen", address }
        : folderShown(address, address.folder, address.item, reads, signal);
    default:
      return { kind: "screen", address };
  }
}
