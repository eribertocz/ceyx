/**
 * The calls of the server client. Of 0.2.0: the installation values (CON-43.1), the person's own
 * record and its changes (CON-19.8, CON-19.9), the person's sessions (CON-44.1, CON-44.3), the
 * capabilities (CON-12.1, CON-12.3) and sign-out (SGN-7.1). Of 0.3.0: the reads and the acts of
 * the library (CON-62 to CON-65), import (EXP-7.8), the activity log (CON-15.15) and the calls of
 * Administration whose answers have their contracts (CON-67.1). Each reads its answer strictly as
 * the contract of its route.
 */
import { API_BASE, type Cause } from "../headers";
import { type Ports, browserPorts } from "../ports";
import { RequestClient, type RetryListener } from "../request";
import { type ActivityQuery, type ActivityRecordDocument, readActivity } from "./activity";
import { AdministrationCalls } from "./administration";
import type { Called } from "./answer";
import { Capabilities } from "./capabilities";
import { type InstallationDocument, readInstallation } from "./installation";
import { LibraryReads } from "./library";
import { LibraryActs } from "./library_acts";
import type { Page } from "./page";
import { type PersonListener, PersonRecord } from "./person_record";
import {
  type Ending,
  type Session,
  type SessionsDocument,
  endSession,
  listSessions,
} from "./sessions";
import { type SignOutOutcome, signOut } from "./sign_out";

export {
  type ActedOnKind,
  type ActivityAct,
  type ActivityObject,
  type ActivityQuery,
  type ActivityRecordDocument,
  type DeliveredOutcome,
} from "./activity";
export { AdministrationCalls, type Done, PersonName, RECORDS_MEDIA_TYPE } from "./administration";
export type { Called } from "./answer";
export {
  CAPABILITIES_BYTES,
  Capabilities,
  type CapabilitiesDocument,
  type EventDocument,
} from "./capabilities";
export { type InstallationDocument } from "./installation";
export {
  type EntryDocument,
  type EntryQuery,
  type FolderDocument,
  type FolderQuery,
  LibraryReads,
  type ListedKind,
  type SearchQuery,
} from "./library";
export {
  ACCESS_PREVIEW_BYTES,
  type AccessPreviewDocument,
  type ActedOn,
  type EntryAct,
  type FolderAct,
  type Grant,
  type GrantLevel,
  IMPORT_MEDIA_TYPE,
  LibraryActs,
  type PersonIdentity,
  type TriedEntryAct,
  type TriedFolderAct,
} from "./library_acts";
export { PAGE_BYTES, type Page } from "./page";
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

  /**
   * The calls sent through `ports`, the browser's when none is given, telling `retrying` of each
   * read waited to retry (NAV-16.5).
   */
  constructor(ports: Ports = browserPorts(), retrying?: RetryListener) {
    this.#ports = ports;
    this.#requests = new RequestClient(ports, API_BASE, retrying);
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

  /** The reads of the library: folders, entries and search (CON-64, CON-65). */
  library(): LibraryReads {
    return new LibraryReads(this.#requests);
  }

  /** The acts of the library and import (CON-62, EXP-7.8). */
  libraryActs(): LibraryActs {
    return new LibraryActs(this.#requests);
  }

  /** Reads a page of the activity log (CON-15.15). */
  activity(
    query: ActivityQuery,
    cause: Cause,
    signal?: AbortSignal,
  ): Promise<Called<Page<ActivityRecordDocument>>> {
    return readActivity(this.#requests, query, cause, signal);
  }

  /** The calls of Administration (CON-67.1). */
  administration(): AdministrationCalls {
    return new AdministrationCalls(this.#requests);
  }
}
