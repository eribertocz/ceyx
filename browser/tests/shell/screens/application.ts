/**
 * The application started over the invented library (TST-1.5): the ports answer the installation
 * values, the person's record, their capabilities and an event stream that stays open, and every
 * other route from the library, for the tests of the screens at their addresses.
 */
import type { Ports } from "../../../src/server_client/index";
import { CAPABILITIES, INSTALLATION, SESSIONS } from "../../../src/server_client/test_server/data";
import { Library, PERSON, entry, folder, type Sent } from "../../administration/library";

/** What the application of a test answers besides its library. */
export interface Answers {
  /** The actions of the capabilities. */
  readonly may: readonly string[];
  /** The areas of Administration of the capabilities. */
  readonly areas: readonly string[];
  /** The members the person's record holds besides the required ones. */
  readonly person: Sent;
}

/** An administrator with a favorite and a pinned item. */
export const ADMINISTRATOR: Answers = {
  may: ["view", "favorites", "delete", "folders", "own_activity"],
  areas: ["folders", "library"],
  person: { favorites: ["d_budget"], pinned: ["f_sales", "d_cash"] },
};

/** A reader who sees neither Administration nor the Trash bin. */
export const READER: Answers = { may: ["view", "favorites"], areas: [], person: {} };

/** The invented library: two shared folders and three dashboards. */
export function invented(): Library {
  const may = ["view", "favorites", "edit", "organize", "delete", "folders", "create"];
  return new Library(
    [folder("f_finance", "Finance", may), folder("f_sales", "Sales", may)],
    [
      entry("d_budget", "Budget review", "f_sales", may),
      entry("d_cash", "Cash", "f_finance", may),
      entry("d_margin", "Margin", "f_sales", may),
    ],
  );
}

/** An answer of 200 with the JSON `body`. */
function answer(body: unknown): Response {
  return new Response(JSON.stringify(body), {
    status: 200,
    headers: { "Content-Type": "application/json" },
  });
}

/** The ports of the application over `library` for the person of `answers`. */
export function applicationPorts(library: Library, answers: Answers): Ports {
  const ports = library.ports();
  let record: Sent = {
    contract: "ceyx.person",
    contract_version: "1.0.0",
    id: PERSON,
    last_sign_in: "2026-12-01",
    preferences: {},
    ...answers.person,
  };
  const documents: Readonly<Record<string, () => unknown>> = {
    "/installation": () => INSTALLATION,
    "/api/v1/me": () => record,
    "/api/v1/me/sessions": () => SESSIONS,
    "/api/v1/capabilities": () => ({
      ...CAPABILITIES,
      may: answers.may,
      ...(answers.areas.length === 0 ? {} : { administration: answers.areas }),
    }),
  };
  return {
    ...ports,
    fetch: async (url, init) => {
      if (url === "/api/v1/events") {
        return new Promise<Response>(() => undefined);
      }
      if (url === "/api/v1/me" && init.method === "PATCH" && init.body instanceof Uint8Array) {
        const change = JSON.parse(new TextDecoder().decode(init.body)) as Sent;
        delete change["on"];
        record = { ...record, ...change };
      }
      const document = documents[url];
      return document === undefined ? ports.fetch(url, init) : answer(document());
    },
  };
}
