/**
 * The calls of Administration of 0.3.0 (CON-67.1): the pages of people and of personal folders, the
 * sessions of a person, ending one of them, forgetting a person, Health, verifying the chains of a
 * range of days and downloading its records. A person is named in a path by the name of their
 * sequence, 64 lowercase hexadecimal digits; a session by its `handle`. Each answer is read
 * strictly as its contract.
 */
import type { TypedContract } from "../../contracts/index";
import type { Cause } from "../headers";
import type { RequestClient } from "../request";
import { type Called, type Expected, calledOf } from "./answer";
import { documentBytes, queryOf } from "./body";
import { type Page, type PageItems, pageOf } from "./page";
import { SESSIONS, type SessionsDocument } from "./sessions";
import { NO_CONTENT, OK } from "./statuses";

/** The path of Administration, under the API (CON-67.1). */
export const ADMINISTRATION_PATH = "/admin";

/** The media type of the records downloaded (CON-67.7). */
export const RECORDS_MEDIA_TYPE = "application/x-ndjson";

/**
 * The greatest size of `ceyx.health` and of `ceyx.activity_verification` read, in bytes: above
 * what their schemas accept (CON-67.5, CON-67.6).
 */
export const ADMINISTRATION_BYTES = 1_048_576;

/** A `ceyx.admin_person` read from an answer (CON-67.3). */
export type AdminPersonDocument = Extract<
  TypedContract,
  { contract: "ceyx.admin_person" }
>["value"];

/** A `ceyx.admin_personal_folder` read from an answer (CON-67.4). */
export type AdminPersonalFolderDocument = Extract<
  TypedContract,
  { contract: "ceyx.admin_personal_folder" }
>["value"];

/** A `ceyx.health` read from an answer (CON-67.5). */
export type HealthDocument = Extract<TypedContract, { contract: "ceyx.health" }>["value"];

/** A `ceyx.activity_verification` read from an answer (CON-67.6). */
export type ActivityVerificationDocument = Extract<
  TypedContract,
  { contract: "ceyx.activity_verification" }
>["value"];

/** The order of the page of people (CON-67.3): by name, the default, or latest sign-in first. */
export type PeopleOrder = "name" | "last_sign_in";

/** The items of a page of people. */
const PEOPLE: PageItems<AdminPersonDocument> = {
  contract: "ceyx.admin_person",
  pick: (typed) => (typed.contract === "ceyx.admin_person" ? typed.value : undefined),
};

/** The items of a page of personal folders. */
const PERSONAL_FOLDERS: PageItems<AdminPersonalFolderDocument> = {
  contract: "ceyx.admin_personal_folder",
  pick: (typed) => (typed.contract === "ceyx.admin_personal_folder" ? typed.value : undefined),
};

/** What `GET /admin/health` answers. */
const HEALTH: Expected<HealthDocument> = {
  contract: "ceyx.health",
  bytes: ADMINISTRATION_BYTES,
  pick: (typed) => (typed.contract === "ceyx.health" ? typed.value : undefined),
};

/** What `POST /admin/activity/verify` answers. */
const VERIFICATION: Expected<ActivityVerificationDocument> = {
  contract: "ceyx.activity_verification",
  bytes: ADMINISTRATION_BYTES,
  pick: (typed) => (typed.contract === "ceyx.activity_verification" ? typed.value : undefined),
};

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

  /** A page of people (`GET /admin/people`), in `order`, from the cursor `after` (CON-67.3). */
  async people(
    order: PeopleOrder,
    after: string | undefined,
    cause: Cause,
    signal?: AbortSignal,
  ): Promise<Called<Page<AdminPersonDocument>>> {
    const path = `${ADMINISTRATION_PATH}/people${queryOf([
      ["order", order],
      ["after", after],
    ])}`;
    return pageOf(await this.#requests.read(path, cause, signal), PEOPLE);
  }

  /**
   * A page of personal folders (`GET /admin/personal_folders`), unused first, from the cursor
   * `after` (CON-67.4).
   */
  async personalFolders(
    after: string | undefined,
    cause: Cause,
    signal?: AbortSignal,
  ): Promise<Called<Page<AdminPersonalFolderDocument>>> {
    const path = `${ADMINISTRATION_PATH}/personal_folders${queryOf([["after", after]])}`;
    return pageOf(await this.#requests.read(path, cause, signal), PERSONAL_FOLDERS);
  }

  /** What Health shows (`GET /admin/health`, CON-67.5). */
  async health(cause: Cause, signal?: AbortSignal): Promise<Called<HealthDocument>> {
    const outcome = await this.#requests.read(`${ADMINISTRATION_PATH}/health`, cause, signal);
    return calledOf(outcome, HEALTH, OK);
  }

  /**
   * Verifies the chains of the days from `from` to `to`, dates of at most 31 days
   * (`POST /admin/activity/verify`, CON-67.6); it writes nothing.
   */
  async verify(
    from: string,
    to: string,
    cause: Cause,
    signal?: AbortSignal,
  ): Promise<Called<ActivityVerificationDocument>> {
    const body = documentBytes("ceyx.library_request", { request: "verify", from, to });
    const outcome = await this.#requests.query(
      `${ADMINISTRATION_PATH}/activity/verify`,
      body,
      cause,
      signal,
    );
    return calledOf(outcome, VERIFICATION, OK);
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
