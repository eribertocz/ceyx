/**
 * The calls of 0.2.0 of the server client: the installation values (CON-43.1), the person's own
 * record and its changes (CON-19.8, CON-19.9), the person's sessions (CON-44.1, CON-44.3), the
 * capabilities (CON-12.1, CON-12.3) and sign-out (SGN-7.1). Each reads its answer strictly as
 * the contract of its route.
 */
import { API_BASE, type Cause } from "../headers";
import { type Ports, browserPorts } from "../ports";
import { RequestClient } from "../request";
import type { Called } from "./answer";
import { Capabilities } from "./capabilities";
import { type InstallationDocument, readInstallation } from "./installation";
import { type PersonListener, PersonRecord } from "./person_record";
import {
  type Ending,
  type Session,
  type SessionsDocument,
  endSession,
  listSessions,
} from "./sessions";
import { type SignOutOutcome, signOut } from "./sign_out";

export type { Called } from "./answer";
export {
  CAPABILITIES_BYTES,
  Capabilities,
  type CapabilitiesDocument,
  type EventDocument,
} from "./capabilities";
export { type InstallationDocument } from "./installation";
export {
  PERSON_BYTES,
  type PersonChange,
  type PersonDocument,
  type PersonState,
  type Preferences,
} from "./person";
export {
  type PersonListener,
  PersonRecord,
  WRITE_INTERVAL_MILLISECONDS,
  mergeChanges,
} from "./person_record";
export { type Ending, SESSIONS_BYTES, type Session, type SessionsDocument } from "./sessions";
export { type SignOutOutcome } from "./sign_out";

/** The calls of the browser application to the Ceyx server. */
export class ServerCalls {
  readonly #ports: Ports;
  readonly #requests: RequestClient;

  /** The calls sent through `ports`, the browser's when none is given. */
  constructor(ports: Ports = browserPorts()) {
    this.#ports = ports;
    this.#requests = new RequestClient(ports, API_BASE);
  }

  /** Reads the installation values, before any session (CON-43.1). */
  installation(signal?: AbortSignal): Promise<Called<InstallationDocument>> {
    return readInstallation(this.#ports, signal);
  }

  /** The person's own record, whose changes go to `listener`; read with its `read`. */
  person(listener: PersonListener): PersonRecord {
    return new PersonRecord(this.#ports, this.#requests, listener);
  }

  /** The capabilities, asked with their `ask` and again on `capabilities_changed`. */
  capabilities(): Capabilities {
    return new Capabilities(this.#ports, API_BASE);
  }

  /** Reads the person's sessions (CON-44.1). */
  sessions(cause: Cause, signal?: AbortSignal): Promise<Called<SessionsDocument>> {
    return listSessions(this.#requests, cause, signal);
  }

  /** Ends `session` of the person's sessions (CON-44.3). */
  endSession(session: Session, cause: Cause): Promise<Ending> {
    return endSession(this.#ports, API_BASE, session, cause);
  }

  /** Signs out: `POST /signout` (SGN-7.1). */
  signOut(): Promise<SignOutOutcome> {
    return signOut(this.#ports);
  }
}
