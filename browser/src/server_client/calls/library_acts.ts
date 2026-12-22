/**
 * The writes of the library of 0.3.0 (CON-62, CON-63, EXP-7.8): creating a folder, the acts on a
 * folder and on an entry, each named `on` the `identity` of its item (CON-16.9), the same acts
 * tried (`try`, CON-62.3), and importing a dashboard file. A write is never sent again by itself
 * (PRF-5.2). The acts of later versions (`publish`, `restore`, `download_definition`,
 * `create_dashboard`, `save_library_panel`, CON-62.5) are not offered.
 */
import type { Identifier, TypedContract } from "../../contracts/index";
import type { Cause } from "../headers";
import type { RequestClient } from "../request";
import { type Called, type Expected, calledOf } from "./answer";
import { libraryRequestBytes, queryOf } from "./body";
import {
  ENTRIES_PATH,
  ENTRY,
  type EntryDocument,
  FOLDER,
  FOLDERS_PATH,
  type FolderDocument,
  itemPath,
} from "./library";
import { CREATED, OK } from "./statuses";

/** The path of the acts of an item, after its own path (CON-27.1). */
const ACTS_PATH = "/acts";

/** The greatest size of a `ceyx.access_preview`, in bytes: 2 MiB (CON-63.4). */
export const ACCESS_PREVIEW_BYTES = 2_097_152;

/** The media type of a dashboard file sent to import (EXP-7.8). */
export const IMPORT_MEDIA_TYPE = "application/zip";

/** A `ceyx.access_preview` read from an answer. */
export type AccessPreviewDocument = Extract<
  TypedContract,
  { contract: "ceyx.access_preview" }
>["value"];

/** A level of access of a grant (CON-62.2). */
export type GrantLevel = "view" | "edit" | "manage";

/** One grant of a folder: a group and its level. */
export interface Grant {
  /** The group, 1 to 256 characters. */
  readonly group: string;
  /** Its level. */
  readonly level: GrantLevel;
}

/** A person, by the identity of their identity provider. */
export interface PersonIdentity {
  /** The issuer. */
  readonly issuer: string;
  /** The subject. */
  readonly subject: string;
}

/** An act on a folder (CON-62.2), without `on`. */
export type FolderAct =
  | { readonly request: "rename_folder"; readonly name: string }
  | { readonly request: "move_folder"; readonly parent?: Identifier }
  | { readonly request: "delete_folder" }
  | { readonly request: "recover_folder" }
  | { readonly request: "set_grants"; readonly grants: readonly Grant[] }
  | { readonly request: "reassign_personal_folder"; readonly owner: PersonIdentity };

/** An act on a folder that can be tried (CON-62.3). */
export type TriedFolderAct = Extract<FolderAct, { readonly request: "move_folder" | "set_grants" }>;

/** An act on an entry (CON-62.2), without `on`. */
export type EntryAct =
  | { readonly request: "rename"; readonly name: string; readonly description?: string }
  | { readonly request: "set_tags"; readonly tags: readonly string[] }
  | { readonly request: "move"; readonly folder: Identifier }
  | { readonly request: "delete" }
  | { readonly request: "recover" }
  | { readonly request: "endorse" }
  | { readonly request: "remove_endorsement" };

/** An act on an entry that can be tried (CON-62.3). */
export type TriedEntryAct = Extract<EntryAct, { readonly request: "move" }>;

/** An item an act is on: its `id` for the path and its `identity` for `on` (CON-16.9). */
export interface ActedOn {
  /** The `id` of the item. */
  readonly id: Identifier;
  /** The `identity` of the item as read. */
  readonly identity: string;
}

/** What an act tried answers. */
const ACCESS_PREVIEW: Expected<AccessPreviewDocument> = {
  contract: "ceyx.access_preview",
  bytes: ACCESS_PREVIEW_BYTES,
  pick: (typed) => (typed.contract === "ceyx.access_preview" ? typed.value : undefined),
};

/** The fields of the body of `act` on `item`, with `try` when `tried`. */
function folderFields(item: ActedOn, act: FolderAct, tried: boolean) {
  const base = { on: item.identity, try: tried ? true : undefined };
  switch (act.request) {
    case "rename_folder":
      return { ...base, name: act.name };
    case "move_folder":
      return { ...base, parent: act.parent?.text };
    case "set_grants":
      return { ...base, grants: act.grants.map((grant) => ({ ...grant })) };
    case "reassign_personal_folder":
      return { ...base, owner: { ...act.owner } };
    case "delete_folder":
    case "recover_folder":
      return base;
  }
}

/** The fields of the body of `act` on `item`, with `try` when `tried`. */
function entryFields(item: ActedOn, act: EntryAct, tried: boolean) {
  const base = { on: item.identity, try: tried ? true : undefined };
  switch (act.request) {
    case "rename":
      return { ...base, name: act.name, description: act.description };
    case "set_tags":
      return { ...base, tags: act.tags };
    case "move":
      return { ...base, folder: act.folder.text };
    case "delete":
    case "recover":
    case "endorse":
    case "remove_endorsement":
      return base;
  }
}

/** The acts of the library. */
export class LibraryActs {
  readonly #requests: RequestClient;

  /** The acts sent through `requests`. */
  constructor(requests: RequestClient) {
    this.#requests = requests;
  }

  /** Creates the folder `name` in `parent`, or at the top (`POST /folders`, 201). */
  async createFolder(
    name: string,
    parent: Identifier | undefined,
    cause: Cause,
  ): Promise<Called<FolderDocument>> {
    const body = libraryRequestBytes("create_folder", { name, parent: parent?.text });
    return calledOf(await this.#requests.write("POST", FOLDERS_PATH, body, cause), FOLDER, CREATED);
  }

  /** Does `act` on the folder `item`: the folder after it (CON-62.4). */
  async onFolder(item: ActedOn, act: FolderAct, cause: Cause): Promise<Called<FolderDocument>> {
    const body = libraryRequestBytes(act.request, folderFields(item, act, false));
    const outcome = await this.#requests.write("POST", this.#folderActs(item), body, cause);
    return calledOf(outcome, FOLDER, OK);
  }

  /** Tries `act` on the folder `item`: what it would change, and nothing changed (CON-63). */
  async tryOnFolder(
    item: ActedOn,
    act: TriedFolderAct,
    cause: Cause,
  ): Promise<Called<AccessPreviewDocument>> {
    const body = libraryRequestBytes(act.request, folderFields(item, act, true));
    const outcome = await this.#requests.write("POST", this.#folderActs(item), body, cause);
    return calledOf(outcome, ACCESS_PREVIEW, OK);
  }

  /** Does `act` on the entry `item`: the entry after it (CON-62.4). */
  async onEntry(item: ActedOn, act: EntryAct, cause: Cause): Promise<Called<EntryDocument>> {
    const body = libraryRequestBytes(act.request, entryFields(item, act, false));
    const outcome = await this.#requests.write("POST", this.#entryActs(item), body, cause);
    return calledOf(outcome, ENTRY, OK);
  }

  /** Tries `act` on the entry `item`: what it would change, and nothing changed (CON-63). */
  async tryOnEntry(
    item: ActedOn,
    act: TriedEntryAct,
    cause: Cause,
  ): Promise<Called<AccessPreviewDocument>> {
    const body = libraryRequestBytes(act.request, entryFields(item, act, true));
    const outcome = await this.#requests.write("POST", this.#entryActs(item), body, cause);
    return calledOf(outcome, ACCESS_PREVIEW, OK);
  }

  /**
   * Imports the dashboard file `file` into `folder`, or into the person's personal folder
   * (`POST /entries?way=import`, EXP-7.8): the `ceyx.entry` of the new draft, 201.
   */
  async importFile(
    file: Uint8Array<ArrayBuffer>,
    folder: Identifier | undefined,
    cause: Cause,
  ): Promise<Called<EntryDocument>> {
    const path =
      ENTRIES_PATH +
      queryOf([
        ["way", "import"],
        ["folder", folder?.text],
      ]);
    const outcome = await this.#requests.upload(path, file, IMPORT_MEDIA_TYPE, cause);
    return calledOf(outcome, ENTRY, CREATED);
  }

  /** The path of the acts of the folder `item`. */
  #folderActs(item: ActedOn): string {
    return itemPath(FOLDERS_PATH, item.id) + ACTS_PATH;
  }

  /** The path of the acts of the entry `item`. */
  #entryActs(item: ActedOn): string {
    return itemPath(ENTRIES_PATH, item.id) + ACTS_PATH;
  }
}
