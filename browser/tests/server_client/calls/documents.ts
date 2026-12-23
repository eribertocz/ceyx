/**
 * The invented documents and the recording server of the tests of the calls of 0.2.0.
 */
import type { Ports } from "../../../src/server_client/index";
import { FakeServer, type FakeTimers, type ScriptedAnswer, type SentRequest } from "../fakes";

/** A request the server received, with its body and how redirections are handled. */
export interface RecordedRequest extends SentRequest {
  /** The body sent, as text; empty when there is none. */
  readonly body: string;
  /** How a redirection is handled. */
  readonly redirect: RequestRedirect | undefined;
}

/** A fake server that also records the body of each request. */
export class RecordingServer {
  /** Every request received, in order. */
  readonly recorded: RecordedRequest[] = [];
  readonly #server: FakeServer;

  /** A server that answers with `script`, one answer per request. */
  constructor(script: (ScriptedAnswer | ((request: SentRequest) => ScriptedAnswer))[] = []) {
    this.#server = new FakeServer(script);
  }

  /** Adds `answer` at the end of the script. */
  answerNext(answer: ScriptedAnswer): this {
    this.#server.answerNext(answer);
    return this;
  }

  /** The `fetch` of the port. */
  readonly fetch = (url: string, init: RequestInit): Promise<Response> => {
    const body = init.body instanceof Uint8Array ? new TextDecoder().decode(init.body) : "";
    const answer = this.#server.fetch(url, init);
    const sent = this.#server.sent[this.#server.sent.length - 1];
    if (sent !== undefined) {
      this.recorded.push({ ...sent, body, redirect: init.redirect });
    }
    return answer;
  };

  /** The method and the address of each request. */
  get routes(): string[][] {
    return this.recorded.map((request) => [request.method, request.url]);
  }

  /** The `Ceyx-Request` of each request. */
  get causes(): (string | null)[] {
    return this.recorded.map((request) => request.headers.get("Ceyx-Request"));
  }

  /** The body of each request, parsed. */
  get bodies(): unknown[] {
    return this.recorded.map((request) =>
      request.body === "" ? undefined : JSON.parse(request.body),
    );
  }
}

/** The ports of `server` and `timers`, with a randomness that always gives one half. */
export function recordingPorts(server: RecordingServer, timers: FakeTimers): Ports {
  return { fetch: server.fetch, wait: timers.wait, random: () => 0.5, now: () => 0 };
}

/** A JSON answer of `status` whose body is `value`, with `headers`. */
export function jsonAnswer(
  value: unknown,
  status = 200,
  headers: Record<string, string> = {},
): Response {
  return new Response(JSON.stringify(value), {
    status,
    headers: { "Content-Type": "application/json", ...headers },
  });
}

/** A `ceyx.person` with `preferences`. */
export function person(preferences: Record<string, unknown> = {}): Record<string, unknown> {
  return {
    contract: "ceyx.person",
    contract_version: "1.0.0",
    id: { issuer: "https://idp.example.invalid/realm", subject: "person-0001" },
    name: "Ana Quispe",
    last_sign_in: "2026-11-30",
    preferences,
  };
}

/** The identity of `text`, the canonical form of a document (CON-1.5). */
export async function identityOfCanonical(text: string): Promise<string> {
  const hash = await globalThis.crypto.subtle.digest("SHA-256", new TextEncoder().encode(text));
  const digits = Array.from(new Uint8Array(hash), (byte) => byte.toString(16).padStart(2, "0"));
  return `sha256:${digits.join("")}`;
}

/** The canonical form of [`person`] with no preferences. */
export const PERSON_CANONICAL =
  '{"contract":"ceyx.person","contract_version":"1.0.0","id":{"issuer":"https://idp.example.invalid/realm","subject":"person-0001"},"last_sign_in":"2026-11-30","name":"Ana Quispe","preferences":{}}';

/** A `ceyx.sessions` of a computer, the current one, and a phone. */
export const TWO_SESSIONS = {
  contract: "ceyx.sessions",
  contract_version: "1.0.0",
  sessions: [
    {
      handle: "7c".repeat(32),
      kind: "person",
      device: "computer",
      started: "2026-12-01T08:00:00Z",
      last_used: "2026-12-01T09:30:00Z",
      current: true,
    },
    {
      handle: "0e".repeat(32),
      kind: "person",
      device: "phone",
      started: "2026-11-30T18:10:00Z",
      last_used: "2026-11-30T21:45:00Z",
      current: false,
    },
  ],
};

/** A `ceyx.capabilities` of 0.2.0 for an author (CON-12.12), with `unicode` as its version. */
export function capabilities(unicode = "16.0.0"): Record<string, unknown> {
  return {
    contract: "ceyx.capabilities",
    contract_version: "1.0.0",
    ceyx_version: "0.2.0",
    keep_until: "2026-12-01T10:05:00Z",
    contracts: [{ contract: "ceyx.capabilities", major: 1 }],
    accipiter: { version: "0.8.0", contract_versions: {}, functions: [] },
    role: "author",
    may: ["own_activity"],
    panel_types: [],
    size_classes: [],
    operators: [],
    design_defaults: { sets: [] },
    palettes: [],
    themes: ["light", "dark", "high-contrast-light", "high-contrast-dark"],
    typefaces: [],
    unicode_version: unicode,
    export_formats: [],
    link_hosts: [],
    limits: { contracts: {}, use: {}, accipiter: {} },
    languages: {
      interface: ["es", "en"],
      locales: [
        "es-ES",
        "es-MX",
        "es-AR",
        "es-BO",
        "es-CL",
        "es-CO",
        "es-PE",
        "es-US",
        "en-US",
        "en-GB",
      ],
      language: "es",
      locale: "es-BO",
    },
    commands: [],
  };
}
