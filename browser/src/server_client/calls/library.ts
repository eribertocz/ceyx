/**
 * The reads of the library of 0.3.0 (CON-27.1, CON-64, CON-65): the folders, one folder, the
 * entries, one entry, and search. A list answers a page of `ceyx.folder` or `ceyx.entry`; a read of
 * one item answers its document.
 */
import type { Identifier, TypedContract } from "../../contracts/index";
import type { Cause } from "../headers";
import type { RequestClient } from "../request";
import { type Called, type Expected, calledOf } from "./answer";
import { libraryRequestBytes, queryOf } from "./body";
import { PAGE_BYTES, type Page, type PageItems, pageOf } from "./page";
import { OK } from "./statuses";

/** The path of the folders, under the API (CON-27.1). */
export const FOLDERS_PATH = "/folders";

/** The path of the entries, under the API (CON-27.1). */
export const ENTRIES_PATH = "/entries";

/** The path of search, under the API (CON-27.1). */
export const SEARCH_PATH = "/search";

/** A `ceyx.folder` read from an answer. */
export type FolderDocument = Extract<TypedContract, { contract: "ceyx.folder" }>["value"];

/** A `ceyx.entry` read from an answer. */
export type EntryDocument = Extract<TypedContract, { contract: "ceyx.entry" }>["value"];

/** A kind of entry a list or a search may name (CON-64.5, CON-65.1). */
export type ListedKind = "dashboard" | "pattern" | "library_panel";

/** The parameters of `GET /folders` (CON-64.4). */
export interface FolderQuery {
  /** Only the folders directly in this one. */
  readonly parent?: Identifier;
  /** Only the folders in the trash bin. */
  readonly trash?: boolean;
  /** The cursor of the page. */
  readonly after?: string;
  /** How many at most, 1 to 200; 50 when absent. */
  readonly limit?: number;
}

/**
 * The parameters of `GET /entries` (CON-64.5) that 0.3.0 answers: the order `opened` and the
 * parameter `broken` come with later versions (CON-62.5).
 */
export interface EntryQuery {
  /** Only the entries directly in this folder, or, with `trash`, those that came from it. */
  readonly folder?: Identifier;
  /** Only the entries of this kind. */
  readonly kind?: ListedKind;
  /** The order: `name` when absent. */
  readonly order?: "name" | "changed";
  /** Only the entries in the trash bin. */
  readonly trash?: boolean;
  /** The cursor of the page. */
  readonly after?: string;
  /** How many at most, 1 to 200; 50 when absent. */
  readonly limit?: number;
}

/** A search (CON-65.1). */
export interface SearchQuery {
  /** The text, 1 to 200 characters. */
  readonly text: string;
  /** Only the entries of this kind. */
  readonly kind?: ListedKind;
  /** The cursor of the page. */
  readonly after?: string;
  /** How many at most, 1 to 200; 50 when absent. */
  readonly limit?: number;
}

/** What a read of one folder answers. */
export const FOLDER: Expected<FolderDocument> = {
  contract: "ceyx.folder",
  bytes: PAGE_BYTES,
  pick: (typed) => (typed.contract === "ceyx.folder" ? typed.value : undefined),
};

/** What a read of one entry answers. */
export const ENTRY: Expected<EntryDocument> = {
  contract: "ceyx.entry",
  bytes: PAGE_BYTES,
  pick: (typed) => (typed.contract === "ceyx.entry" ? typed.value : undefined),
};

/** The items of a page of folders. */
const FOLDER_ITEMS: PageItems<FolderDocument> = FOLDER;

/** The items of a page of entries. */
const ENTRY_ITEMS: PageItems<EntryDocument> = ENTRY;

/** The path of the item `id` under `base`, its `id` percent-encoded. */
export function itemPath(base: string, id: Identifier): string {
  return `${base}/${encodeURIComponent(id.text)}`;
}

/** The reads of the library. */
export class LibraryReads {
  readonly #requests: RequestClient;

  /** The reads sent through `requests`. */
  constructor(requests: RequestClient) {
    this.#requests = requests;
  }

  /** A page of the folders the person may view (`GET /folders`, CON-64.4). */
  async folders(
    query: FolderQuery,
    cause: Cause,
    signal?: AbortSignal,
  ): Promise<Called<Page<FolderDocument>>> {
    const path =
      FOLDERS_PATH +
      queryOf([
        ["parent", query.parent?.text],
        ["trash", query.trash],
        ["after", query.after],
        ["limit", query.limit],
      ]);
    return pageOf(await this.#requests.read(path, cause, signal), FOLDER_ITEMS);
  }

  /** The folder `id` (`GET /folders/{folder}`). */
  async folder(
    id: Identifier,
    cause: Cause,
    signal?: AbortSignal,
  ): Promise<Called<FolderDocument>> {
    const outcome = await this.#requests.read(itemPath(FOLDERS_PATH, id), cause, signal);
    return calledOf(outcome, FOLDER, OK);
  }

  /** A page of the entries the person may view (`GET /entries`, CON-64.5). */
  async entries(
    query: EntryQuery,
    cause: Cause,
    signal?: AbortSignal,
  ): Promise<Called<Page<EntryDocument>>> {
    const path =
      ENTRIES_PATH +
      queryOf([
        ["folder", query.folder?.text],
        ["kind", query.kind],
        ["order", query.order],
        ["trash", query.trash],
        ["after", query.after],
        ["limit", query.limit],
      ]);
    return pageOf(await this.#requests.read(path, cause, signal), ENTRY_ITEMS);
  }

  /** The entry `id` (`GET /entries/{entry}`). */
  async entry(id: Identifier, cause: Cause, signal?: AbortSignal): Promise<Called<EntryDocument>> {
    const outcome = await this.#requests.read(itemPath(ENTRIES_PATH, id), cause, signal);
    return calledOf(outcome, ENTRY, OK);
  }

  /** A page of the entries that match a search (`POST /search`, CON-65.1). */
  async search(
    query: SearchQuery,
    cause: Cause,
    signal?: AbortSignal,
  ): Promise<Called<Page<EntryDocument>>> {
    const body = libraryRequestBytes("search", {
      text: query.text,
      kind: query.kind,
      after: query.after,
      limit: query.limit,
    });
    return pageOf(await this.#requests.query(SEARCH_PATH, body, cause, signal), ENTRY_ITEMS);
  }
}
