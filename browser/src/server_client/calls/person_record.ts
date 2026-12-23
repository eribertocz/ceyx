/**
 * The person's own record kept by the browser application, and the writing of its changes
 * (CON-19.8, CON-19.9): one `PATCH /me` at most every 2 seconds, counted from when the last
 * write was sent; the changes made meanwhile wait and are sent together when the 2 seconds end,
 * a later change of a preference replacing the one that waits; a write that fails keeps its
 * changes for the next one, which a new change starts, but a list the server refused, which is again
 * the one it holds (NAV-21.5); `CYX_PERSON_STATE_CHANGED` is resolved by reading `GET /me` again and
 * sending once more, on the state read, only the changes refused.
 */
import type { Cause } from "../headers";
import type { Ports } from "../ports";
import type { RequestClient } from "../request";
import type { Called } from "./answer";
import { type PersonChange, type PersonState, readMe, writeMe } from "./person";

/** The shortest time between two writes of the record, in milliseconds (CON-19.8). */
export const WRITE_INTERVAL_MILLISECONDS = 2000;

/** The code of a change made on a state that is no longer the record's (CON-19.9). */
const STATE_CHANGED = "CYX_PERSON_STATE_CHANGED";

/** What the record tells its owner. */
export interface PersonListener {
  /** The record as the server now holds it, after a read or a write. */
  changed(state: PersonState): void;
  /** A write of `changes` that failed; they wait for the next one, but a list that was refused. */
  failed(
    failure: Exclude<Called<PersonState>, { readonly kind: "document" }>,
    changes: PersonChange,
  ): void;
}

/** `newer` laid over `older`: a preference, or a list, of `newer` replaces that of `older`. */
export function mergeChanges(older: PersonChange, newer: PersonChange): PersonChange {
  const preferences =
    older.preferences === undefined && newer.preferences === undefined
      ? undefined
      : { ...older.preferences, ...newer.preferences };
  const favorites = newer.favorites ?? older.favorites;
  const pinned = newer.pinned ?? older.pinned;
  return {
    ...(preferences === undefined ? {} : { preferences }),
    ...(favorites === undefined ? {} : { favorites }),
    ...(pinned === undefined ? {} : { pinned }),
  };
}

/** Whether `change` changes nothing. */
function isEmpty(change: PersonChange): boolean {
  const preferences = change.preferences === undefined ? 0 : Object.keys(change.preferences).length;
  return preferences === 0 && change.favorites === undefined && change.pinned === undefined;
}

/** `change` without its lists. */
function withoutLists(change: PersonChange): PersonChange {
  return change.preferences === undefined ? {} : { preferences: change.preferences };
}

/** The person's own record, read and changed through the API. */
export class PersonRecord {
  readonly #ports: Ports;
  readonly #requests: RequestClient;
  readonly #listener: PersonListener;
  #state: PersonState | undefined;
  #waiting: PersonChange = {};
  #kept: PersonChange = {};
  #intervalRunning = false;
  #sending = false;

  /** The record read and written through `requests`, waiting through `ports`. */
  constructor(ports: Ports, requests: RequestClient, listener: PersonListener) {
    this.#ports = ports;
    this.#requests = requests;
    this.#listener = listener;
  }

  /** The record as last read or written, if any. */
  get state(): PersonState | undefined {
    return this.#state;
  }

  /** Reads the record (`GET /me`), as at sign-in (CON-19.8). */
  async read(cause: Cause, signal?: AbortSignal): Promise<Called<PersonState>> {
    const called = await readMe(this.#requests, cause, signal);
    if (called.kind === "document") {
      this.#keep(called.value);
      this.#sendWaiting("auto");
    }
    return called;
  }

  /**
   * Changes the record by `change`, an act of the person: sent at once when no write was sent in
   * the last 2 seconds, otherwise when they end, with the other changes that wait. Nothing is
   * sent before the record was read, since a change names the state it was made on: what waits
   * then is sent once it is read.
   */
  change(change: PersonChange): void {
    this.#waiting = mergeChanges(this.#waiting, change);
    this.#sendWaiting("act");
  }

  /**
   * Sends the changes that wait, caused by `cause`, when a write may be sent now, with those a
   * failed write kept; those alone are never sent by themselves (PRF-5.2).
   */
  #sendWaiting(cause: Cause): void {
    if (this.#intervalRunning || this.#sending || this.#state === undefined) {
      return;
    }
    if (isEmpty(this.#waiting)) {
      return;
    }
    const changes = mergeChanges(this.#kept, this.#waiting);
    this.#waiting = {};
    this.#kept = {};
    void this.#write(this.#state, changes, cause);
  }

  /** Sends `changes` made on `state`, then sends what waits when the interval allows. */
  async #write(state: PersonState, changes: PersonChange, cause: Cause): Promise<void> {
    this.#sending = true;
    this.#startInterval();
    const called = await writeMe(this.#requests, state, changes, cause);
    const ended =
      called.kind === "error" && called.error.error.code === STATE_CHANGED
        ? await this.#sendAgain(changes)
        : called;
    this.#sending = false;
    this.#settle(ended, changes);
    this.#sendWaiting("auto");
  }

  /** Reads the record again and sends `changes` once more on the state read (CON-19.9). */
  async #sendAgain(changes: PersonChange): Promise<Called<PersonState>> {
    const read = await readMe(this.#requests, "auto");
    if (read.kind !== "document") {
      return read;
    }
    this.#keep(read.value);
    return writeMe(this.#requests, read.value, changes, "auto");
  }

  /** Keeps the state `called` answered, or `changes` for the next write when it failed. */
  #settle(called: Called<PersonState>, changes: PersonChange): void {
    if (called.kind === "document") {
      this.#keep(called.value);
      return;
    }
    this.#kept = called.kind === "error" ? withoutLists(changes) : changes;
    this.#listener.failed(called, changes);
  }

  /** Counts the 2 seconds from a write sent; when they end, what waits is sent. */
  #startInterval(): void {
    this.#intervalRunning = true;
    void this.#ports.wait(WRITE_INTERVAL_MILLISECONDS).then(() => {
      this.#intervalRunning = false;
      this.#sendWaiting("auto");
    });
  }

  /** Keeps `state` as the record and tells the listener. */
  #keep(state: PersonState): void {
    this.#state = state;
    this.#listener.changed(state);
  }
}
