// The server of a walk, in the page: it answers as the invented company does, after a delay, and
// does what the test asks of it meanwhile: hold its answers, refuse what is asked, lose the
// connection. It keeps every request, so that a test counts them (UXQ-1.6).
import { browserPorts, type Ports } from "../../../src/server_client";
import { session } from "../../administration/administration";
import { errorAnswer } from "../../administration/library";

/** How the server refuses: an error of the registry, or no answer at all. */
export type Refusal = "error" | "lost";

/** A request the server received. */
export interface Request {
  /** Its method. */
  readonly method: string;
  /** Its path. */
  readonly path: string;
}

/** What the server does when the page opens. */
export interface Opening {
  /** Whether the person is not signed in. */
  readonly isSignedOut: boolean;
  /** How long each answer takes, in milliseconds. */
  readonly delay: number;
}

/** The status of an error that says to try again, and the wait it asks for, in seconds. */
const UNAVAILABLE = 503;
const WAIT = 5;

/** The person's sessions: this computer, a phone and a tablet. */
const SESSIONS = [
  session("computer", "11", true),
  session("phone", "22"),
  session("tablet", "33"),
].map((each) => ({ ...each, handle: String(each["handle"]) }));

/** The status of an act done that answers nothing. */
const DONE = 204;

/** The status of an answer to a person who is not signed in. */
const NOT_SIGNED_IN = 401;

/** The server of a walk. */
export class SlowServer {
  /** Every request but the event stream, in order. */
  readonly received: Request[] = [];
  /** Every address the application left to. */
  readonly left: string[] = [];
  /** How long each answer takes, in milliseconds. */
  delay: number;
  /** How many requests have no answer yet, the event stream not counted. */
  awaited = 0;

  /** The person's sessions that were not ended, by their handle. */
  readonly #sessions = new Map(SESSIONS.map((each) => [each.handle, each]));
  readonly #company: Ports;
  readonly #isSignedOut: boolean;
  #refusal: { readonly method: string; readonly how: Refusal; left: number } | undefined;
  #holding: { readonly method: string; readonly end: Promise<void> } | undefined;
  #release: () => void = () => undefined;

  /** The server of `company`, as `opening` says. */
  constructor(company: Ports, opening: Opening) {
    this.#company = company;
    this.#isSignedOut = opening.isSignedOut;
    this.delay = opening.delay;
  }

  /** The ports of the application. */
  get ports(): Ports {
    // The waits of the application are real, so that what it waits for is seen waited for.
    return {
      ...this.#company,
      wait: browserPorts().wait,
      fetch: (url, init) => this.#count(url, init),
    };
  }

  /** Refuses the next `times` requests of `method` as `how` says. */
  refuse(method: string, how: Refusal, times: number): void {
    this.#refusal = { method, how, left: times };
  }

  /** Holds every answer to a request of `method` until [`release`]. */
  hold(method: string): void {
    const end = new Promise<void>((resolve) => {
      this.#release = resolve;
    });
    this.#holding = { method, end };
  }

  /** Gives the answers held, and holds no more. */
  release(): void {
    this.#holding = undefined;
    this.#release();
  }

  /** Answers one request, which is awaited until then. */
  async #count(url: string, init: RequestInit): Promise<Response> {
    if (url.endsWith("/events")) {
      return this.#company.fetch(url, init);
    }
    this.awaited += 1;
    try {
      return await this.#answer(url, init);
    } finally {
      this.awaited -= 1;
    }
  }

  /** Answers one request that is not the event stream. */
  async #answer(url: string, init: RequestInit): Promise<Response> {
    const { method = "GET" } = init;
    this.received.push({ method, path: new URL(url, location.origin).pathname });
    if (this.delay > 0) {
      await new Promise((resolve) => {
        setTimeout(resolve, this.delay);
      });
    }
    if (this.#holding?.method === method) {
      await this.#holding.end;
    }
    const refusal = this.#refusal;
    if (refusal !== undefined && refusal.left > 0 && refusal.method === method) {
      refusal.left -= 1;
      if (refusal.how === "lost") {
        throw new TypeError("network");
      }
      return errorAnswer("CYX_STO_UNAVAILABLE", "unavailable", UNAVAILABLE, WAIT);
    }
    const [, handle] = url.split("/me/sessions/");
    if (handle !== undefined) {
      this.#sessions.delete(handle);
      return new Response(null, { status: DONE });
    }
    if (url.endsWith("/me/sessions")) {
      return Response.json({
        contract: "ceyx.sessions",
        contract_version: "1.0.0",
        sessions: [...this.#sessions.values()],
      });
    }
    return this.#isSignedOut && url.endsWith("/me")
      ? errorAnswer("CYX_SIGN_REQUIRED", "not_signed_in", NOT_SIGNED_IN)
      : this.#company.fetch(url, init);
  }
}
