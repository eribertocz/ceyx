/**
 * The person's sessions (CON-44): the list, `GET /me/sessions`, answered by `ceyx.sessions`
 * (CON-44.1); and ending one, `DELETE /me/sessions/{handle}`, answered by 204 (CON-44.3).
 */
import type { TypedContract } from "../../contracts/index";
import type { Cause } from "../headers";
import type { Ports } from "../ports";
import { type RequestClient, send } from "../request";
import { type Called, type Expected, calledOf } from "./answer";
import { NO_CONTENT, OK } from "./statuses";

/** The path of the person's sessions, under the API (CON-27.1). */
export const SESSIONS_PATH = "/me/sessions";

/** The greatest size of a `ceyx.sessions`, in bytes: 64 KiB (CON-44.4). */
export const SESSIONS_BYTES = 65_536;

/** A `ceyx.sessions` read from an answer. */
export type SessionsDocument = Extract<TypedContract, { contract: "ceyx.sessions" }>["value"];

/** One session of the list (CON-44.2). */
export type Session = SessionsDocument["sessions"][number];

/** The outcome of ending a session: `ended`, or why not. */
export type Ending = Called<"ended">;

/** What `GET /me/sessions` and the sessions of a person in Administration answer. */
export const SESSIONS: Expected<SessionsDocument> = {
  contract: "ceyx.sessions",
  bytes: SESSIONS_BYTES,
  pick: (typed) => (typed.contract === "ceyx.sessions" ? typed.value : undefined),
};

/** Reads the person's sessions, caused by `cause` (CON-44.1). */
export async function listSessions(
  requests: RequestClient,
  cause: Cause,
  signal?: AbortSignal,
): Promise<Called<SessionsDocument>> {
  return calledOf(await requests.read(SESSIONS_PATH, cause, signal), SESSIONS, OK);
}

/**
 * Ends `session`, one of the list, caused by `cause` (CON-44.3): never retried by itself, as a
 * write (PRF-5.2). Ending the current one signs out of this device (SGN-7.1).
 */
export async function endSession(
  ports: Ports,
  base: string,
  session: Session,
  cause: Cause,
): Promise<Ending> {
  const url = `${base}${SESSIONS_PATH}/${session.handle}`;
  const outcome = await send(
    ports,
    { url, method: "DELETE", body: undefined, signal: undefined, writes: true },
    cause,
  );
  if (outcome.kind !== "answer") {
    return outcome;
  }
  const { status } = outcome.response;
  return status === NO_CONTENT
    ? { kind: "document", value: "ended" }
    : { kind: "unreadable", status };
}
