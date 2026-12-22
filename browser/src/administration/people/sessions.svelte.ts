/**
 * The sessions of a person in the area People (NAV-15.4, NAV-14.5, CON-67.1): one row per session
 * of `GET /admin/people/{person}/sessions`, in its order. The session of the request itself is
 * marked and has no button; any other can be ended, and then reads "Session ended" in its place.
 */
import type { IconName } from "../../icons";
import type {
  AdministrationCalls,
  Called,
  PersonName,
  ServerCalls,
  Session,
} from "../../server_client/calls/index";
import type { TextKey } from "../../texts";
import { type ShownFailure, failureText, shownFailure } from "../folders/failure";

/** What a row of the list is. */
export type RowState = "current" | "open" | "ending" | "ended";

/** A row of the list. */
export interface SessionRow {
  /** The session. */
  readonly session: Session;
  /** What it is now. */
  readonly state: RowState;
}

/** The text of each device kind (SGN-4.15). */
export const DEVICE_TEXTS: Readonly<Record<Session["device"], TextKey>> = {
  computer: "preferences.sessions.device.computer",
  tablet: "preferences.sessions.device.tablet",
  phone: "preferences.sessions.device.phone",
  unknown: "preferences.sessions.device.unknown",
};

/** The icon of each device kind, as Preferences draws it; none for `unknown`. */
export const DEVICE_ICONS: Readonly<Record<Session["device"], IconName | undefined>> = {
  computer: "monitor",
  tablet: "tablet",
  phone: "smartphone",
  unknown: undefined,
};

/** The outcome of asking about a person whose name is not one: an answer that cannot be read. */
const NO_PERSON = { kind: "unreadable", status: 404 } as const;

/** The sessions of one person. */
export class PersonSessions {
  /** The rows of the list. */
  rows: readonly SessionRow[] = $state([]);
  /** Whether the list is being read, read, or failed. */
  state: "loading" | "ready" | "failed" = $state("loading");
  /** What the Error state shows, when the list could not be read. */
  failure: ShownFailure | undefined = $state();
  /** The text of the last end refused, until another is asked. */
  refusal: TextKey | undefined = $state();

  readonly #calls: ServerCalls;
  readonly #person: PersonName | undefined;

  /** The sessions of `person`, read and ended through `calls`. */
  constructor(calls: ServerCalls, person: PersonName | undefined) {
    this.#calls = calls;
    this.#person = person;
  }

  /** Whether a session was ended, so that the list of people changed. */
  get changed(): boolean {
    return this.rows.some((row) => row.state === "ended");
  }

  /** Reads the list. */
  async load(): Promise<void> {
    this.state = "loading";
    this.failure = undefined;
    const called = await this.#ask((calls, person) => calls.sessions(person, "act"));
    if (called.kind !== "document") {
      this.failure = shownFailure(called);
      this.state = "failed";
      return;
    }
    this.rows = called.value.sessions.map((session) => ({
      session,
      state: session.current ? "current" : "open",
    }));
    this.state = "ready";
  }

  /** Ends the session of `row`: ended, or open again with the text of the refusal. */
  async end(row: SessionRow): Promise<void> {
    const { handle } = row.session;
    this.refusal = undefined;
    this.#set(handle, "ending");
    const called = await this.#ask((calls, person) => calls.endSession(person, handle, "act"));
    if (called.kind !== "document") {
      this.refusal = failureText(called);
      this.#set(handle, "open");
      return;
    }
    this.#set(handle, "ended");
  }

  /** Asks `call` of the person. */
  async #ask<T>(
    call: (calls: AdministrationCalls, person: PersonName) => Promise<Called<T>>,
  ): Promise<Called<T>> {
    return this.#person === undefined
      ? NO_PERSON
      : call(this.#calls.administration(), this.#person);
  }

  /** Puts the row of `handle` in `state`. */
  #set(handle: string, state: RowState): void {
    this.rows = this.rows.map((row) => (row.session.handle === handle ? { ...row, state } : row));
  }
}
