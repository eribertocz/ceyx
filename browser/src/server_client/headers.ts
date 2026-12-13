/**
 * The headers the browser application sends on every request to `/api`: the anti-forgery
 * header with what caused the request (CON-29.1) and the contract major (CON-29.4).
 */

/** The path under which the API of the browser application lives (CON-27.1). */
export const API_BASE = "/api/v1";

/** The anti-forgery header (CON-29.1). */
export const REQUEST_HEADER = "Ceyx-Request";

/** The header of the contract major version (CON-29.4). */
export const CONTRACT_VERSION_HEADER = "Ceyx-Contract-Version";

/** The contract major the browser application speaks (CON-1.17). */
export const CONTRACT_MAJOR = "1";

/** The header of the last event received on a stream (CON-33.2). */
export const LAST_EVENT_ID_HEADER = "Last-Event-ID";

/**
 * What caused a request (CON-29.1, SGN-4.8): `act` an act of the person; `auto` a timer, a
 * reconnection, a retry or screen mode.
 */
export type Cause = "act" | "auto";

/** The headers of every request to `/api` caused by `cause`, with `more` added. */
export function requestHeaders(cause: Cause, more: Readonly<Record<string, string>> = {}): Headers {
  const headers = new Headers(more);
  headers.set(REQUEST_HEADER, cause);
  headers.set(CONTRACT_VERSION_HEADER, CONTRACT_MAJOR);
  return headers;
}
