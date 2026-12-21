/**
 * The documents of the invented library as the browser reads them (TST-1.5), for the tests of the
 * logic of the screens of folders.
 */
import type { EntryDocument, FolderDocument } from "../../src/server_client/calls/index";
import { ServerCalls } from "../../src/server_client/calls/index";
import { Library, type Sent, entry, folder } from "./library";
import { id } from "./ports.svelte";

/** The folder `folderId` of `library`, as read. */
export async function readFolder(library: Library, folderId: string): Promise<FolderDocument> {
  const called = await new ServerCalls(library.ports()).library().folder(id(folderId), "act");
  if (called.kind !== "document") {
    throw new Error(`no folder ${folderId}`);
  }
  return called.value;
}

/** The entry `entryId` of `library`, as read. */
export async function readEntry(library: Library, entryId: string): Promise<EntryDocument> {
  const called = await new ServerCalls(library.ports()).library().entry(id(entryId), "act");
  if (called.kind !== "document") {
    throw new Error(`no entry ${entryId}`);
  }
  return called.value;
}

/** A folder as read, made from the members of `folder`; one in the trash bin read from its list. */
export async function folderOf(...parts: Parameters<typeof folder>): Promise<FolderDocument> {
  const made = folder(...parts);
  const library = new Library([made]);
  if (made["trash"] === undefined) {
    return readFolder(library, String(made["id"]));
  }
  const page = await new ServerCalls(library.ports()).library().folders({ trash: true }, "act");
  const read = page.kind === "document" ? page.value.items[0] : undefined;
  if (read === undefined) {
    throw new Error("no folder in the trash bin");
  }
  return read;
}

/** An entry as read, made from the members of `entry`; one in the trash bin read from its list. */
export async function entryOf(...parts: Parameters<typeof entry>): Promise<EntryDocument> {
  const made: Sent = entry(...parts);
  const library = new Library([], [made]);
  if (made["trash"] === undefined) {
    return readEntry(library, String(made["id"]));
  }
  const page = await new ServerCalls(library.ports()).library().entries({ trash: true }, "act");
  const read = page.kind === "document" ? page.value.items[0] : undefined;
  if (read === undefined) {
    throw new Error("no entry in the trash bin");
  }
  return read;
}
