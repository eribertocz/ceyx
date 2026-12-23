/**
 * The application started over the invented library (TST-1.5): the ports answer the installation
 * values, the person's record, their capabilities and an event stream that stays open, and every
 * other route from the library, for the tests of the screens at their addresses.
 */
import type { Ports } from "../../../src/server_client/index";
import { CAPABILITIES, INSTALLATION, SESSIONS } from "../../../src/server_client/test_server/data";
import { startShell, type ShellEnvironment } from "../../../src/shell";
import { Library, PERSON, entry, folder, type Sent } from "../../administration/library";

/** What the application of a test answers besides its library. */
export interface Answers {
  /** The actions of the capabilities. */
  readonly may: readonly string[];
  /** The areas of Administration of the capabilities. */
  readonly areas: readonly string[];
  /** The members the person's record holds besides the required ones. */
  readonly person: Sent;
  /** The installation values besides those of the test server. */
  readonly installation?: Sent;
  /** What the event stream sends once it is open. */
  readonly events?: string;
}

/** An administrator with a favorite and a pinned item. */
export const ADMINISTRATOR: Answers = {
  may: ["view", "favorites", "delete", "folders", "own_activity"],
  areas: ["folders", "library", "people", "activity", "health"],
  person: { favorites: ["d_budget"], pinned: ["f_sales", "d_cash"] },
};

/** A reader who sees neither Administration nor the Trash bin. */
export const READER: Answers = { may: ["view", "favorites"], areas: [], person: {} };

/** The invented library: two shared folders and three dashboards. */
export function invented(): Library {
  const may = ["view", "favorites", "edit", "organize", "delete", "folders", "create", "endorse"];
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

/** An event stream that sends `text` and stays open. */
function stream(text: string): Response {
  const body = new ReadableStream<Uint8Array>({
    start: (controller) => {
      controller.enqueue(new TextEncoder().encode(text));
    },
  });
  return new Response(body, { status: 200, headers: { "Content-Type": "text/event-stream" } });
}

/** The longest wait of a request or a write, in milliseconds. */
const LONGEST_WAIT = 10_000;

/** What removes each application a test started. */
const stops: (() => void)[] = [];

/** Removes every application started, and what it drew. */
export function stopAll(): void {
  for (const stop of stops.splice(0)) {
    stop();
  }
  document.body.replaceChildren();
}

/** What answers a request before the application's own ports; none leaves it to them. */
interface Interceptor {
  readonly fetch: (url: string, init: RequestInit) => Promise<Response> | undefined;
}

/** Starts the application at `address` over `library`, in a window `width` CSS px wide. */
export async function start(
  library: Library,
  address: string,
  answers: Answers = ADMINISTRATOR,
  width = 1440,
  before: Interceptor = { fetch: () => undefined },
): Promise<void> {
  globalThis.innerWidth = width;
  const url = new URL(address, "https://ceyx.invalid");
  const ports = applicationPorts(library, answers);
  const environment: ShellEnvironment = {
    ports: {
      ...ports,
      fetch: (called, init) => before.fetch(called, init) ?? ports.fetch(called, init),
    },
    timeline: [{ entryType: "navigation", nextHopProtocol: "h2" }],
    system: { prefersDark: false, prefersMoreContrast: false },
    path: url.pathname,
    query: url.search,
    fragment: url.hash,
    leave: () => undefined,
  };
  stops.push(await startShell(document, document.body, environment));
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
    "/installation": () => ({ ...INSTALLATION, ...answers.installation }),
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
    // The waits of the library end at once; those of the event stream, longer, never do, or it
    // would fall silent and be opened again without end.
    wait: (milliseconds) =>
      milliseconds > LONGEST_WAIT ? new Promise(() => undefined) : Promise.resolve(),
    fetch: async (url, init) => {
      if (url === "/api/v1/events") {
        return stream(answers.events ?? "");
      }
      if (url === "/api/v1/me" && init.method === "PATCH" && init.body instanceof Uint8Array) {
        const change = JSON.parse(new TextDecoder().decode(init.body)) as Sent;
        library.received.push({
          method: "PATCH",
          path: "/me",
          query: new URLSearchParams(),
          body: { ...change },
        });
        delete change["on"];
        record = { ...record, ...change };
      }
      const document = documents[url];
      return document === undefined ? ports.fetch(url, init) : answer(document());
    },
  };
}
