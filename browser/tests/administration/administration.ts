/**
 * What the invented library answers to the routes of Administration (CON-67.1, TST-1.5): the
 * people, their sessions and their personal folders, Health, and the verification and the download
 * of the activity log.
 */
import type { Received, Sent } from "./library";

/** The issuer of the invented people. */
const ISSUER = "https://identity.example.invalid";

/** The identity of the invented person `subject`. */
export function personId(subject: string): { issuer: string; subject: string } {
  return { issuer: ISSUER, subject };
}

/** The name of the sequence of the invented person whose digits repeat `pair`. */
export function sequence(pair: string): string {
  return pair.repeat(32);
}

/** The person `subject` of Administration, whose sequence repeats `pair`. */
export function person(subject: string, pair: string, more: Sent = {}): Sent {
  return {
    contract: "ceyx.admin_person",
    contract_version: "1.0.0",
    person: sequence(pair),
    id: personId(subject),
    last_sign_in: "2026-12-17",
    sessions_alive: 0,
    ...more,
  };
}

/** The personal folder `id` of the person `subject`, whose sequence repeats `pair`. */
export function personalFolder(id: string, subject: string, pair: string, more: Sent = {}): Sent {
  const { name, ...rest } = more;
  return {
    contract: "ceyx.admin_personal_folder",
    contract_version: "1.0.0",
    folder: id,
    owner: {
      person: sequence(pair),
      id: personId(subject),
      ...(name === undefined ? {} : { name }),
    },
    last_used: "2026-12-16",
    unused: false,
    ...rest,
  };
}

/** A session of a person, on `device`, whose handle repeats `pair`. */
export function session(device: string, pair: string, current = false): Sent {
  return {
    handle: pair.repeat(32),
    kind: "person",
    device,
    started: "2026-12-17T08:02:00Z",
    last_used: "2026-12-18T09:41:00Z",
    current,
  };
}

/** A whole Health of one server, with `more` in the place of its members. */
export function healthOf(more: Sent = {}): Sent {
  return {
    contract: "ceyx.health",
    contract_version: "1.0.0",
    identity_provider: { state: "reachable", checked_at: "2026-12-18T09:59:30Z" },
    storage: { state: "writable", last_proof_at: "2026-12-18T09:59:50Z", clock_offset_seconds: 1 },
    read_only: false,
    servers: [server("ceyx-a", "d4")],
    configurations_differ: false,
    feeds_lag_seconds: 2,
    index: { entries: 1250, memory_bytes: 18_874_368 },
    damage: [],
    limits: { requests_per_minute: 600, servers_alive: 1 },
    ...more,
  };
}

/** The server alive `name`, whose configuration repeats `pair`. */
export function server(name: string, pair: string, version = "0.3.0"): Sent {
  return {
    name,
    version,
    configuration: pair.repeat(32),
    last_sign_of_life: "2026-12-18T09:59:58Z",
  };
}

/** A verification of the log, whole unless `more` says otherwise. */
export function verificationOf(more: Sent = {}): Sent {
  return {
    contract: "ceyx.activity_verification",
    contract_version: "1.0.0",
    outcome: "whole",
    days: 7,
    ...more,
  };
}

/** An answer of `status` with the JSON `body`. */
function json(body: unknown): Response {
  return new Response(JSON.stringify(body), {
    status: 200,
    headers: { "Content-Type": "application/json" },
  });
}

/** What the routes of Administration answer, and what their acts changed. */
export class Installation {
  /** The people, in the order `name`. */
  people: Sent[] = [];
  /** The personal folders, the unused first. */
  personalFolders: Sent[] = [];
  /** The sessions of each person, by the name of their sequence. */
  readonly sessions = new Map<string, Sent[]>();
  /** What Health answers. */
  health: Sent = healthOf();
  /** What verifying the log answers. */
  verification: Sent = verificationOf();

  /** What a route of Administration answers to `request`, or none for another route. */
  answer(request: Received, page: (items: readonly Sent[]) => Response): Response | undefined {
    const [, root, area, name, part, handle] = request.path.split("/");
    if (root !== "admin") {
      return undefined;
    }
    if (request.method === "GET" && area === "personal_folders") {
      return page(this.personalFolders);
    }
    if (request.method === "GET" && area === "health") {
      return json(this.health);
    }
    if (area === "activity") {
      return name === "verify"
        ? json(this.verification)
        : new Response("{}\n", { headers: { "Content-Type": "application/x-ndjson" } });
    }
    return name === undefined
      ? page(this.#ordered(request.query.get("order")))
      : this.#ofPerson(name, part, handle);
  }

  /** The people in `order`: by name, or the latest sign-in first. */
  #ordered(order: string | null): readonly Sent[] {
    return order === "last_sign_in"
      ? [...this.people].sort((one, other) =>
          String(other["last_sign_in"]).localeCompare(String(one["last_sign_in"])),
        )
      : this.people;
  }

  /** The answer about the person `name`: their sessions, one ended, or forgetting them. */
  #ofPerson(name: string, part: string | undefined, handle: string | undefined): Response {
    const sessions = this.sessions.get(name) ?? [];
    if (part === "forget") {
      this.people = this.people.filter((each) => each["person"] !== name);
      return new Response(null, { status: 204 });
    }
    if (handle === undefined) {
      return json({ contract: "ceyx.sessions", contract_version: "1.0.0", sessions });
    }
    this.sessions.set(
      name,
      sessions.filter((each) => each["handle"] !== handle),
    );
    return new Response(null, { status: 204 });
  }
}
