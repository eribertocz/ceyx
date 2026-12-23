/**
 * The ports the tests of the server client give it: a server that answers from a script, waits
 * that are recorded and end when the test says, and a seeded randomness.
 */
import type { Ports } from "../../src/server_client/index";

/** A request the fake server received. */
export interface SentRequest {
  /** The address asked. */
  readonly url: string;
  /** The method. */
  readonly method: string;
  /** Whether the cache of the browser may take part, as `fetch` was told. */
  readonly cache: RequestCache | undefined;
  /** The headers sent. */
  readonly headers: Headers;
}

/** How the fake server answers one request: an answer, or a failure of the network. */
export type ScriptedAnswer = Response | "network_failure";

/** A server that answers each request with the next answer of its script. */
export class FakeServer {
  /** Every request received, in order. */
  readonly sent: SentRequest[] = [];
  readonly #script: (ScriptedAnswer | ((request: SentRequest) => ScriptedAnswer))[];

  /** A server that answers with `script`, one answer per request. */
  constructor(script: (ScriptedAnswer | ((request: SentRequest) => ScriptedAnswer))[] = []) {
    this.#script = script;
  }

  /** Adds `answer` at the end of the script. */
  answerNext(answer: ScriptedAnswer | ((request: SentRequest) => ScriptedAnswer)): this {
    this.#script.push(answer);
    return this;
  }

  /** The `fetch` of the port. */
  readonly fetch = (url: string, init: RequestInit): Promise<Response> => {
    const request = {
      url,
      method: init.method ?? "GET",
      cache: init.cache,
      headers: new Headers(init.headers),
    };
    this.sent.push(request);
    const next = this.#script.shift();
    const answer = typeof next === "function" ? next(request) : next;
    if (answer === undefined || answer === "network_failure") {
      return Promise.reject(new TypeError("network failure"));
    }
    return Promise.resolve(answer);
  };
}

/** One wait asked of the port. */
export interface AskedWait {
  /** Its length, in milliseconds. */
  readonly milliseconds: number;
  /** Ends it. */
  readonly end: () => void;
}

/**
 * Waits that end at once, except those whose length `held` names, which end when the test
 * calls their `end` (or when their signal aborts).
 */
export class FakeTimers {
  /** Every wait asked, in order. */
  readonly asked: AskedWait[] = [];
  readonly #held: (milliseconds: number) => boolean;

  /** Timers that hold the waits for which `held` is true. */
  constructor(held: (milliseconds: number) => boolean = () => false) {
    this.#held = held;
  }

  /** The `wait` of the port. */
  readonly wait = (milliseconds: number, signal?: AbortSignal): Promise<void> =>
    new Promise((resolve) => {
      this.asked.push({ milliseconds, end: () => resolve() });
      if (!this.#held(milliseconds)) {
        resolve();
      }
      signal?.addEventListener("abort", () => resolve(), { once: true });
    });

  /** The lengths of the waits asked, except those of `except`. */
  lengths(except: (milliseconds: number) => boolean = () => false): number[] {
    return this.asked.map((wait) => wait.milliseconds).filter((length) => !except(length));
  }
}

/** A randomness in [0, 1) from a fixed seed (a linear congruential generator). */
export function seeded(seed: number): () => number {
  let state = seed >>> 0;
  return () => {
    state = (Math.imul(state, 1_664_525) + 1_013_904_223) >>> 0;
    return state / 4_294_967_296;
  };
}

/** The ports of `server`, `timers` and `random`. */
export function portsOf(server: FakeServer, timers: FakeTimers, random: () => number): Ports {
  return { fetch: server.fetch, wait: timers.wait, random, now: () => 0 };
}

/** Lets every pending promise run. */
export async function settle(): Promise<void> {
  for (let turn = 0; turn < 5; turn += 1) {
    await new Promise((resolve) => setTimeout(resolve, 0));
  }
}

/**
 * Lets pending promises run, one turn of the event loop at a time, until `condition` holds: a
 * test waits for the state it asserts, not for a number of turns that a slow machine may not
 * give enough of (TST-1.3).
 */
export async function settleUntil(condition: () => boolean): Promise<void> {
  while (!condition()) {
    await new Promise((resolve) => setTimeout(resolve, 0));
  }
}

const encoder = new TextEncoder();

/** The bytes of `text` in UTF-8. */
export function bytesOf(text: string): Uint8Array<ArrayBuffer> {
  return encoder.encode(text);
}

/** The members of a `ceyx.error` of the server, with `members` added or replaced. */
export function errorMembers(members: Record<string, unknown> = {}): Record<string, unknown> {
  return {
    contract: "ceyx.error",
    contract_version: "1.0.0",
    code: "CYX_ADM_OVERLOADED",
    class: "unavailable",
    source: "ceyx",
    message: "Ceyx has too much work right now. Try again in a moment.",
    request_id: "0190f4c1-7d2a-7f3b-9c8e-1a2b3c4d5e6f",
    retry_after_seconds: 2,
    ...members,
  };
}

/** The body of ERR-2.1 of `members`: the `ceyx.error` fields with `type`, `title`, `status`. */
export function problemBody(members: Record<string, unknown>, status: number): string {
  const code = String(members["code"]).toLowerCase();
  return JSON.stringify({
    ...members,
    type: `urn:ceyx:error:${code}`,
    title: members["message"],
    status,
  });
}

/** An error answer of `status` whose body is the error of `members`. */
export function errorAnswer(status: number, members: Record<string, unknown>): Response {
  return new Response(problemBody(members, status), {
    status,
    headers: { "Content-Type": "application/problem+json" },
  });
}

/** A successful JSON answer. */
export function documentAnswer(body: string): Response {
  return new Response(body, { status: 200, headers: { "Content-Type": "application/json" } });
}

/** An event stream answer whose body is `chunks`, then its end (or nothing more when open). */
export function streamAnswer(chunks: readonly string[], open = false): Response {
  const body = new ReadableStream<Uint8Array>({
    start(controller) {
      for (const chunk of chunks) {
        controller.enqueue(bytesOf(chunk));
      }
      if (!open) {
        controller.close();
      }
    },
  });
  return new Response(body, { status: 200, headers: { "Content-Type": "text/event-stream" } });
}
