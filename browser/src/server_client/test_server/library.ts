/**
 * The answers of the test implementation to the calls of 0.3.0 (CIN-3.6): the reads of the
 * library, search, the activity log, the acts of the library and import, and the calls of
 * Administration whose answers have their contracts, each from the invented data
 * ([`library_data`](./library_data.ts)). An act changes nothing: it answers its item as the data
 * holds it. An item the data does not hold answers `CYX_LIB_NOT_FOUND`.
 */
import { ACTIVITY_PATH } from "../calls/activity";
import { ADMINISTRATION_PATH, RECORDS_MEDIA_TYPE } from "../calls/administration";
import { HEALTH, PEOPLE, PERSONAL_FOLDERS, VERIFICATION } from "./administration_data";
import { ENTRIES_PATH, FOLDERS_PATH, SEARCH_PATH } from "../calls/library";
import { CREATED, NO_CONTENT, OK } from "../calls/statuses";
import { API_BASE } from "../headers";
import {
  ACCESS_PREVIEW,
  CREATED_ENTRY,
  CREATED_FOLDER,
  ENTRIES,
  FOLDERS,
  NOT_FOUND,
  PERSON_SESSIONS,
  RECORDS,
} from "./library_data";

/** A document as the server sends it, before it is read. */
type SentDocument = Readonly<Record<string, unknown>>;

/** The media type of every JSON answer. */
const JSON_MEDIA_TYPE = "application/json";

/** The status of `CYX_LIB_NOT_FOUND` (ERR-2.1). */
const NOT_FOUND_STATUS = 404;

/** A request as the test implementation reads it. */
export interface TestRequest {
  /** The method. */
  readonly method: string;
  /** The path under the API, without its query. */
  readonly path: string;
  /** The parameters of the query. */
  readonly query: URLSearchParams;
  /** The members of a JSON body, when it has one. */
  readonly body: SentDocument;
}

/** An answer of `status` with the JSON `body`. */
function json(body: unknown, status = OK): Response {
  return new Response(JSON.stringify(body), {
    status,
    headers: { "Content-Type": JSON_MEDIA_TYPE },
  });
}

/** A page of `items` (CON-64.2), all on one page. */
function page(items: readonly SentDocument[]): Response {
  return json({ contract: "ceyx.page", contract_version: "1.0.0", items });
}

/** The document of `items` whose `id` is `id`, or the error of an item not found. */
function itemOf(items: readonly SentDocument[], id: string | undefined): Response {
  const item = items.find((candidate) => candidate["id"] === id);
  return item === undefined ? json(NOT_FOUND, NOT_FOUND_STATUS) : json(item);
}

/** The items of `items` whose member `name` is `value`, or all of them without `value`. */
function holding(
  items: readonly SentDocument[],
  name: string,
  value: string | null,
): readonly SentDocument[] {
  return value === null ? items : items.filter((item) => item[name] === value);
}

/** Whether the entry `entry` matches the search `text` by its name, description or tags. */
function matches(entry: SentDocument, text: unknown): boolean {
  if (typeof text !== "string") {
    return false;
  }
  const wanted = text.toLowerCase();
  const tags = Array.isArray(entry["tags"]) ? entry["tags"] : [];
  return [entry["name"], entry["description"], ...tags].some(
    (value) => typeof value === "string" && value.toLowerCase().includes(wanted),
  );
}

/**
 * The answer of the reads and the acts on `items` under `base`, a list filtered by the parameter
 * `parentMember`, or none for another route.
 */
function libraryAnswer(
  request: TestRequest,
  base: string,
  items: readonly SentDocument[],
  parentMember: string,
): Response | undefined {
  const [, id, acts] = request.path.slice(base.length).split("/");
  if (request.method === "GET" && request.path === base) {
    const listed = request.query.has("trash") ? [] : items;
    return page(holding(listed, parentMember, request.query.get(parentMember)));
  }
  if (request.method === "GET" && acts === undefined) {
    return itemOf(items, id);
  }
  if (request.method === "POST" && acts === "acts") {
    return request.body["try"] === true ? json(ACCESS_PREVIEW) : itemOf(items, id);
  }
  return undefined;
}

/** The answer of the calls of Administration, or none for another route. */
function administrationAnswer(request: TestRequest): Response | undefined {
  const parts = request.path.slice(ADMINISTRATION_PATH.length).split("/");
  const read = readAnswer(request.method, parts);
  if (read !== undefined) {
    return read;
  }
  if (request.method === "GET" && parts[1] === "people" && parts[3] === "sessions") {
    return json(PERSON_SESSIONS);
  }
  if (request.method === "DELETE" || (request.method === "POST" && parts[3] === "forget")) {
    return new Response(null, { status: NO_CONTENT });
  }
  if (request.method === "GET" && parts[2] === "download") {
    const lines = RECORDS.map((record) => `${JSON.stringify(record)}\n`).join("");
    return new Response(lines, { status: OK, headers: { "Content-Type": RECORDS_MEDIA_TYPE } });
  }
  return undefined;
}

/** The answer of the reads of Administration of `method` and the parts of their path. */
function readAnswer(method: string, parts: readonly string[]): Response | undefined {
  const only = parts.length === 2 ? parts[1] : undefined;
  if (method === "GET" && only === "people") {
    return page(PEOPLE);
  }
  if (method === "GET" && only === "personal_folders") {
    return page(PERSONAL_FOLDERS);
  }
  if (method === "GET" && only === "health") {
    return json(HEALTH);
  }
  if (method === "POST" && parts[1] === "activity" && parts[2] === "verify") {
    return json(VERIFICATION);
  }
  return undefined;
}

/** The answer to `request`, a call of 0.3.0, or none when it is no call the data answers. */
export function answerOf030(request: TestRequest): Response | undefined {
  const { method, path } = request;
  if (path.startsWith(ADMINISTRATION_PATH)) {
    return administrationAnswer(request);
  }
  if (method === "GET" && path === ACTIVITY_PATH) {
    return page(RECORDS);
  }
  if (method === "POST" && path === SEARCH_PATH) {
    return page(ENTRIES.filter((entry) => matches(entry, request.body["text"])));
  }
  if (method === "POST" && path === FOLDERS_PATH) {
    return json(CREATED_FOLDER, CREATED);
  }
  if (method === "POST" && path === ENTRIES_PATH) {
    return json(CREATED_ENTRY, CREATED);
  }
  if (path.startsWith(FOLDERS_PATH)) {
    return libraryAnswer(request, FOLDERS_PATH, FOLDERS, "parent");
  }
  if (path.startsWith(ENTRIES_PATH)) {
    return libraryAnswer(request, ENTRIES_PATH, ENTRIES, "folder");
  }
  return undefined;
}

/** `url` under the API as a request of `method` with `body`, or none outside the API. */
export function testRequestOf(
  url: string,
  method: string,
  body: SentDocument,
): TestRequest | undefined {
  if (!url.startsWith(API_BASE)) {
    return undefined;
  }
  const address = new URL(url.slice(API_BASE.length), "https://preview.invalid");
  return { method, path: address.pathname, query: address.searchParams, body };
}
