/**
 * Server client (8.6, number 5): the only module that talks to the Ceyx server. Every request
 * to `/api` carries `Ceyx-Request` (`act` or `auto`, CON-29.1) and `Ceyx-Contract-Version`
 * (CON-29.4); an error answer is read as `ceyx.error` within its limits, with the keys of the
 * texts of its code (CON-13.6, CON-13.12); a read is retried once by itself (PRF-5.2, PRF-5.5);
 * the event stream is read with `fetch`, with `Last-Event-ID` and its reconnection (CON-33); the
 * version of the server that answers is heard from `Ceyx-Version` (ADM-11.2), and the
 * outcome of each act that writes by the read-only line (REL-6.4).
 * The network, randomness and waiting come through its [`Ports`] (ENG-4.2).
 */
export { ServerClient } from "./client";
export {
  type ErrorDocument,
  type ErrorReading,
  type ShownError,
  ERROR_BODY_BYTES,
  ERROR_DEPTH,
  ERROR_FINDINGS,
  readBounded,
  readErrorBody,
} from "./error";
export { type StreamItem, type StreamMessage, EventStreamParser } from "./events/parse";
export {
  type StreamListener,
  type StreamRefusal,
  EventStream,
  IDLE_MILLISECONDS,
} from "./events/stream";
export {
  type Cause,
  API_BASE,
  CONTRACT_MAJOR,
  CONTRACT_VERSION_HEADER,
  LAST_EVENT_ID_HEADER,
  REQUEST_HEADER,
} from "./headers";
export { type Fetch, type Ports, browserPorts } from "./ports";
export { type Outcome, type RetryListener, type WriteMethod, retryWait } from "./request";
export { SERVER_VERSION_HEADER, serverVersionOf, versionHeardPorts } from "./version";
