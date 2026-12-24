/**
 * An invented library served in memory (TST-1.5), for the tests of the screens of folders, Home,
 * the bars and Administration, in Vitest and on the test page: the reads of folders, entries and
 * search in pages of a cursor, the acts with and without `try`, import, the activity log and the
 * routes of Administration (`administration.ts`).
 * Each request is recorded; a test may have a route refused, once or always, with an error.
 */
import type { Ports } from "../../src/server_client/index";
import { Installation } from "./administration";

/** A document as the server sends it. */
export type Sent = Record<string, unknown>;

/** A request the library received. */
export interface Received {
  /** The method. */
  readonly method: string;
  /** The path under the API, without its query. */
  readonly path: string;
  /** The parameters of the query. */
  readonly query: URLSearchParams;
  /** The members of a JSON body, if any. */
  readonly body: Sent;
}

/** An answer the test puts in the place of what the library answers. */
export type Refusal = (request: Received) => Response | "network" | undefined;

/** The invented person. */
export const PERSON = { issuer: "https://identity.example.invalid", subject: "person-1" };

/** The base of the API. */
const API = "/api/v1";

/** An identity of a document, of one repeated pair of hexadecimal digits. */
export function identity(pair: string): string {
  return `sha256:${pair.repeat(32)}`;
}

/** A folder `id` named `name`, in `parent`, whose `may` holds `may`. */
export function folder(id: string, name: string, may: readonly string[], more: Sent = {}): Sent {
  const kind = id.startsWith("p_") ? "personal" : "shared";
  return {
    contract: "ceyx.folder",
    contract_version: "1.0.0",
    id,
    name,
    kind,
    ...(kind === "personal" ? { owner: PERSON } : {}),
    may,
    identity: identity("a1"),
    ...more,
  };
}

/** An entry `id` named `name`, in `folder`, whose `may` holds `may`. */
export function entry(
  id: string,
  name: string,
  folderId: string,
  may: readonly string[],
  more: Sent = {},
): Sent {
  return {
    contract: "ceyx.entry",
    contract_version: "1.0.0",
    id,
    kind: "dashboard",
    name,
    folder: folderId,
    may,
    created: { at: "2026-11-02T09:00:00Z", by: PERSON },
    identity: identity("b1"),
    ...more,
  };
}

/** The error `code` of class `kind`, answered with `status`, waiting `seconds` when given. */
export function errorAnswer(
  code: string,
  kind: string,
  status: number,
  seconds?: number,
): Response {
  const body = {
    contract: "ceyx.error",
    contract_version: "1.0.0",
    code,
    class: kind,
    source: "ceyx",
    message: "Refused.",
    request_id: "0194c3d2-1a2b-7c3d-8e4f-5a6b7c8d9e03",
    ...(seconds === undefined ? {} : { retry_after_seconds: seconds }),
  };
  return new Response(JSON.stringify(body), {
    status,
    headers: { "Content-Type": "application/json" },
  });
}

/** `CYX_LIB_NOT_FOUND`. */
export function notFound(): Response {
  return errorAnswer("CYX_LIB_NOT_FOUND", "not_found", 404);
}

/** An answer of `status` with the JSON `body`. */
function json(body: unknown, status = 200): Response {
  return new Response(JSON.stringify(body), {
    status,
    headers: { "Content-Type": "application/json" },
  });
}

/** The members of the JSON body `body`, or none. */
function membersOf(body: unknown): Sent {
  if (!(body instanceof Uint8Array)) {
    return {};
  }
  try {
    const value: unknown = JSON.parse(new TextDecoder().decode(body));
    return typeof value === "object" && value !== null ? (value as Sent) : {};
  } catch {
    return {};
  }
}

/** The person who did `record`, as the parameter `person` names them; none for no person. */
function actorOf(record: Sent): string | undefined {
  const person = (record["actor"] as Sent)["person"] as typeof PERSON | undefined;
  return person === undefined ? undefined : `${person.issuer} ${person.subject}`;
}

/** The library: its folders, entries, records and access preview, and what it received. */
export class Library {
  /** Every request received, in order. */
  readonly received: Received[] = [];
  /** The folders, in the order `name`. */
  folders: Sent[];
  /** The entries, in the order `name`. */
  entries: Sent[];
  /** The records of the activity log, newest first. */
  records: Sent[] = [];
  /** The answer of an act tried. */
  preview: Sent = {
    contract: "ceyx.access_preview",
    contract_version: "1.0.0",
    act: "move",
    changes: [],
  };
  /** What the routes of Administration answer. */
  readonly installation = new Installation();
  /** The refusals the test set, tried in order before the library answers. */
  readonly refusals: Refusal[] = [];
  /** Reads that wait until they are released, by path, as a test of the Loading state asks. */
  readonly held = new Set<string>();
  readonly #waiting: (() => void)[] = [];
  /** How many acts were done. */
  #acts = 0;

  /** A library of `folders` and `entries`. */
  constructor(folders: Sent[], entries: Sent[] = []) {
    this.folders = folders;
    this.entries = entries;
  }

  /** The ports of the server client over this library, with waits that end at once. */
  ports(waits: number[] = []): Ports {
    return {
      fetch: (url, init) => this.fetch(url, init),
      random: () => 0,
      wait: (milliseconds) => {
        waits.push(milliseconds);
        return Promise.resolve();
      },
      now: () => Date.UTC(2026, 11, 18, 10),
    };
  }

  /** Answers a request. */
  fetch(url: string, init: RequestInit): Promise<Response> {
    const address = new URL(url, "https://library.invalid");
    const request: Received = {
      method: init.method ?? "GET",
      path: address.pathname.startsWith(API)
        ? address.pathname.slice(API.length)
        : address.pathname,
      query: address.searchParams,
      body: membersOf(init.body),
    };
    this.received.push(request);
    if (this.held.has(request.path)) {
      return new Promise((resolve) => {
        this.#waiting.push(() => resolve(this.#answer(request)));
      });
    }
    for (const refusal of this.refusals) {
      const answer = refusal(request);
      if (answer === "network") {
        return Promise.reject(new TypeError("network"));
      }
      if (answer !== undefined) {
        return Promise.resolve(answer);
      }
    }
    return Promise.resolve(this.#answer(request));
  }

  /** Answers every read held so far, and holds no more. */
  release(): void {
    this.held.clear();
    for (const answer of this.#waiting.splice(0)) {
      answer();
    }
  }

  /** Refuses the requests `matches` holds for with `answer`, the first `times` of them. */
  refuse(
    matches: (request: Received) => boolean,
    answer: () => Response | "network",
    times = Infinity,
  ): void {
    let left = times;
    this.refusals.push((request) => {
      if (left <= 0 || !matches(request)) {
        return undefined;
      }
      left -= 1;
      return answer();
    });
  }

  /** The requests received of `method` on paths that start with `path`. */
  sent(method: string, path: string): Received[] {
    return this.received.filter((each) => each.method === method && each.path.startsWith(path));
  }

  /** What the library answers to `request`. */
  #answer(request: Received): Response {
    const { method, path } = request;
    if (method === "POST" && path === "/search") {
      const text = String(request.body["text"] ?? "").toLowerCase();
      return this.#page(
        this.entries.filter(
          (each) =>
            String(each["name"]).toLowerCase().includes(text) && each["trash"] === undefined,
        ),
        request,
      );
    }
    const administered = this.installation.answer(request, (items) => this.#page(items, request));
    if (administered !== undefined) {
      return administered;
    }
    if (path === "/activity") {
      const { query } = request;
      const kept = this.records.filter(
        (record) =>
          ["act", "outcome"].every(
            (name) => !query.has(name) || record[name] === query.get(name),
          ) &&
          (!query.has("person") || actorOf(record) === query.get("person")),
      );
      return this.#page(kept, request);
    }
    if (method === "POST" && path === "/folders") {
      const made = folder(
        "f_made",
        String(request.body["name"]),
        ["view", "favorites", "folders", "create"],
        typeof request.body["parent"] === "string" ? { parent: request.body["parent"] } : {},
      );
      this.folders.push(made);
      return json(made, 201);
    }
    if (method === "POST" && path === "/entries") {
      const made = entry(
        "d_imported",
        "Imported dashboard",
        request.query.get("folder") ?? "p_own",
        ["view", "favorites"],
      );
      this.entries.push(made);
      return json(made, 201);
    }
    if (path.startsWith("/folders")) {
      return this.#items(request, "/folders", this.folders, "parent");
    }
    if (path.startsWith("/entries")) {
      return this.#items(request, "/entries", this.entries, "folder");
    }
    return errorAnswer("CYX_CON_ROUTE_UNKNOWN", "not_found", 404);
  }

  /** The reads and acts of `items` under `base`, listed by `parent`. */
  #items(request: Received, base: string, items: Sent[], parent: string): Response {
    const [, id, acts] = request.path.slice(base.length).split("/");
    if (request.method === "GET" && id === undefined) {
      const trash = request.query.has("trash");
      const wanted = request.query.get(parent);
      const listed = items.filter(
        (each) =>
          (each["trash"] !== undefined) === trash &&
          (wanted === null ||
            (trash ? (each["trash"] as Sent)["from"] === wanted : each[parent] === wanted)),
      );
      const order = request.query.get("order");
      const sorted = order === "changed" ? [...listed].reverse() : listed;
      return this.#page(sorted, request);
    }
    const found = items.find((each) => each["id"] === id);
    if (found === undefined) {
      return notFound();
    }
    if (request.method === "GET") {
      return found["trash"] === undefined ? json(found) : notFound();
    }
    if (acts === "acts" && request.body["try"] === true) {
      return json(this.preview);
    }
    return json(this.#acted(found, request.body));
  }

  /** `item` after the act `body`, which the library keeps. */
  #acted(item: Sent, body: Sent): Sent {
    const request = String(body["request"]);
    // Another state of the item has another identity (CON-16.9).
    this.#acts += 1;
    item["identity"] = `sha256:${this.#acts.toString(16).padStart(64, "0")}`;
    if (request === "rename" || request === "rename_folder") {
      item["name"] = body["name"];
    } else if (request === "set_tags") {
      item["tags"] = body["tags"];
    } else if (request === "set_grants") {
      item["grants"] = body["grants"];
    } else if (request === "move") {
      item["folder"] = body["folder"];
    } else if (request === "move_folder") {
      item["parent"] = body["parent"];
    } else if (request === "delete" || request === "delete_folder") {
      item["trash"] = {
        since: "2026-12-18T09:00:00Z",
        until: "2027-01-17T09:00:00Z",
        from: item["folder"] ?? item["parent"],
      };
    } else if (request === "recover" || request === "recover_folder") {
      delete item["trash"];
    } else if (request === "reassign_personal_folder") {
      item["owner"] = body["owner"];
    } else if (request === "endorse") {
      item["endorsed"] = { by: PERSON, at: "2026-12-18T09:00:00Z" };
    } else if (request === "remove_endorsement") {
      delete item["endorsed"];
    }
    return item;
  }

  /** The page of `items` asked by `request`: `limit` of them (50 when absent) after its cursor. */
  #page(items: readonly Sent[], request: Received): Response {
    const from = Number(request.query.get("after") ?? request.body["after"] ?? 0);
    const limit = Number(request.query.get("limit") ?? request.body["limit"] ?? 50);
    const shown = items.slice(from, from + limit).map((each) => {
      const copy = { ...each };
      if (
        copy["trash"] !== undefined &&
        copy["trash"] !== null &&
        (copy["trash"] as Sent)["from"] === undefined
      ) {
        delete (copy["trash"] as Sent)["from"];
      }
      return copy;
    });
    const after = from + limit < items.length ? String(from + limit) : undefined;
    return json({
      contract: "ceyx.page",
      contract_version: "1.0.0",
      items: shown,
      ...(after === undefined ? {} : { after }),
    });
  }
}
