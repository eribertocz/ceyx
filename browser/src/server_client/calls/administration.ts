/**
 * The calls of Administration of 0.3.0 whose answers have their contracts (CON-67.1): the sessions
 * of a person, ending one of them, forgetting a person, and downloading the records of a range of
 * days. A person is named in a path by the name of their sequence, 64 lowercase hexadecimal digits;
 * a session by its `handle`. The lists of people and of personal folders, Health and the
 * verification of the log answer contracts that enter with their own issue.
 */
import type { Cause } from "../headers";
import type { RequestClient } from "../request";
import { type Called, calledOf } from "./answer";
import { queryOf } from "./body";
import { SESSIONS, type SessionsDocument } from "./sessions";
import { NO_CONTENT, OK } from "./statuses";

/** The path of Administration, under the API (CON-67.1). */
export const ADMINISTRATION_PATH = "/admin";

/** The media type of the records downloaded (CON-67.7). */
export const RECORDS_MEDIA_TYPE = "application/x-ndjson";

/** The form of the name of a person's sequence (STO-2.3). */
const PERSON_NAME_FORM = /^[0-9a-f]{64}$/u;

/** The name of a person's sequence: 64 lowercase hexadecimal digits (STO-2.3). */
export class PersonName {
  /** The 64 digits. */
  readonly text: string;

  private constructor(text: string) {
    this.text = text;
  }

  /** `text` as the name of a person's sequence, or `undefined` when it is not of that form. */
  static parse(text: string): PersonName | undefined {
    return PERSON_NAME_FORM.test(text) ? new PersonName(text) : undefined;
  }
}

/** What an act with no body answers: done, or why not. */
export type Done = Called<"done">;

/** The path of the person `person` under Administration. */
function personPath(person: PersonName): string {
  return `${ADMINISTRATION_PATH}/people/${person.text}`;
}

/** The outcome `done` of an answer of 204, else unreadable. */
function doneOf(outcome: Awaited<ReturnType<RequestClient["act"]>>): Done {
  if (outcome.kind !== "answer") {
    return outcome;
  }
  const { status } = outcome.response;
  return status === NO_CONTENT
    ? { kind: "document", value: "done" }
    : { kind: "unreadable", status };
}

/** The calls of Administration. */
export class AdministrationCalls {
  readonly #requests: RequestClient;

  /** The calls sent through `requests`. */
  constructor(requests: RequestClient) {
    this.#requests = requests;
  }

  /**
   * The sessions of `person` (`GET /admin/people/{person}/sessions`): `ceyx.sessions`, whose
   * `current` is `true` only for the session of the request (CON-44.2).
   */
  async sessions(
    person: PersonName,
    cause: Cause,
    signal?: AbortSignal,
  ): Promise<Called<SessionsDocument>> {
    const outcome = await this.#requests.read(`${personPath(person)}/sessions`, cause, signal);
    return calledOf(outcome, SESSIONS, OK);
  }

  /** Ends the session `handle` of `person`: 204 (the act `sessions_ended`). */
  async endSession(person: PersonName, handle: string, cause: Cause): Promise<Done> {
    const path = `${personPath(person)}/sessions/${encodeURIComponent(handle)}`;
    return doneOf(await this.#requests.act("DELETE", path, cause));
  }

  /** Forgets `person`: 204 (the act `forget_person`, CON-19.3). */
  async forget(person: PersonName, cause: Cause): Promise<Done> {
    return doneOf(await this.#requests.act("POST", `${personPath(person)}/forget`, cause));
  }

  /**
   * The records of the days from `from` to `to`, dates of at most 31 days
   * (`GET /admin/activity/download`, CON-67.7): the file the person saves, of `ceyx.activity_record`
   * per line, which the browser hands over without reading it.
   */
  async download(from: string, to: string, cause: Cause): Promise<Called<Blob>> {
    const path = `${ADMINISTRATION_PATH}/activity/download${queryOf([
      ["from", from],
      ["to", to],
    ])}`;
    const outcome = await this.#requests.read(path, cause);
    if (outcome.kind !== "answer") {
      return outcome;
    }
    const { response } = outcome;
    const type = response.headers.get("Content-Type") ?? "";
    if (response.status !== OK || type.split(";")[0]?.trim() !== RECORDS_MEDIA_TYPE) {
      return { kind: "unreadable", status: response.status };
    }
    return { kind: "document", value: await response.blob() };
  }
}
