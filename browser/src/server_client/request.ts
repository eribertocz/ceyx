/**
 * Requests to the API of the browser application: the headers of every request (CON-29.1,
 * CON-29.4), the reading of an error answer (CON-13), and the one retry of a read (PRF-5.2,
 * PRF-5.5). A read is a `GET`, or a `POST` that changes nothing and answers a list, such as
 * search (CON-65.1).
 */
import { ERROR_BODY_BYTES, type ShownError, readBounded, readErrorBody } from "./error";
import { type Cause, requestHeaders } from "./headers";
import type { Ports } from "./ports";

/** The status of an answer to a conditional request whose document did not change (CON-29.6). */
const NOT_MODIFIED = 304;

/** Milliseconds in a second. */
const MILLISECONDS_PER_SECOND = 1000;

/** The largest random part of a retry's wait, as a share of the wait the answer states (PRF-5.2). */
const RANDOM_SHARE = 0.5;

/** The media type of a request body, unless the request names another. */
const JSON_MEDIA_TYPE = "application/json";

/** The methods of a write. */
export type WriteMethod = "POST" | "PUT" | "PATCH" | "DELETE";

/**
 * The outcome of a request: `answer` a successful answer (or 304), whose body the caller reads;
 * `error` an error answer read as `ceyx.error`; `unreadable` an error answer whose body is not
 * one within its limits; `unreachable` no answer at all; `stopped` the caller's signal aborted.
 */
export type Outcome =
  | { readonly kind: "answer"; readonly response: Response }
  | { readonly kind: "error"; readonly status: number; readonly error: ShownError }
  | { readonly kind: "unreadable"; readonly status: number }
  | { readonly kind: "unreachable" }
  | { readonly kind: "stopped" };

/** One request, as it is sent. */
interface Request {
  /** Whether it asks to write something; a read, an act only tried or a verification does not. */
  readonly writes?: boolean;
  readonly url: string;
  readonly method: string;
  readonly body: Uint8Array<ArrayBuffer> | undefined;
  readonly signal: AbortSignal | undefined;
  /** The media type of the body; JSON when absent. */
  readonly mediaType?: string;
}

/** Sends `request`, caused by `cause`, reads its answer, and tells it when it is of a write. */
export async function send(ports: Ports, request: Request, cause: Cause): Promise<Outcome> {
  const outcome = await answered(ports, request, cause);
  if (request.writes === true) {
    ports.acted?.(outcome);
  }
  return outcome;
}

/** The outcome of `request`, caused by `cause`. */
async function answered(ports: Ports, request: Request, cause: Cause): Promise<Outcome> {
  const more: Record<string, string> =
    request.body === undefined ? {} : { "Content-Type": request.mediaType ?? JSON_MEDIA_TYPE };
  let response: Response;
  try {
    response = await ports.fetch(request.url, {
      method: request.method,
      headers: requestHeaders(cause, more),
      ...(request.body === undefined ? {} : { body: request.body }),
      ...(request.signal === undefined ? {} : { signal: request.signal }),
    });
  } catch {
    return request.signal?.aborted === true ? { kind: "stopped" } : { kind: "unreachable" };
  }
  return outcomeOf(response);
}

/** The outcome of `response`. */
export async function outcomeOf(response: Response): Promise<Outcome> {
  if (response.ok || response.status === NOT_MODIFIED) {
    return { kind: "answer", response };
  }
  const bytes = await readBounded(response.body, ERROR_BODY_BYTES);
  const reading = bytes === undefined ? undefined : readErrorBody(bytes);
  if (reading === undefined || reading.kind === "unreadable") {
    return { kind: "unreadable", status: response.status };
  }
  return {
    kind: "error",
    status: response.status,
    error: { error: reading.error, texts: reading.texts },
  };
}

/**
 * The wait before the browser retries a read that ended in `outcome`, in milliseconds: the
 * `retry_after_seconds` of the error plus a random 0 to 50 % of it (PRF-5.2), from the
 * randomness port (PRF-5.5). None when the error states no wait, or says that the server already
 * retried (`retried`, PRF-5.5).
 */
export function retryWait(outcome: Outcome, random: () => number): number | undefined {
  if (outcome.kind !== "error") {
    return undefined;
  }
  const { retry_after_seconds: seconds, retried } = outcome.error.error;
  if (seconds === undefined || retried === true) {
    return undefined;
  }
  const stated = seconds * MILLISECONDS_PER_SECOND;
  return Math.round(stated + random() * RANDOM_SHARE * stated);
}

/**
 * Told, before the browser waits to retry a read, the `retry_after_seconds` the error states
 * (NAV-16.5): the interface says once that it tries again.
 */
export type RetryListener = (seconds: number) => void;

/** The client of the API of the browser application. */
export class RequestClient {
  readonly #ports: Ports;
  readonly #base: string;
  readonly #retrying: RetryListener | undefined;

  /**
   * A client that sends through `ports` to the routes under `base`, telling `retrying` of each
   * read it waits to retry.
   */
  constructor(ports: Ports, base: string, retrying?: RetryListener) {
    this.#ports = ports;
    this.#base = base;
    this.#retrying = retrying;
  }

  /**
   * Reads `path` (a `GET`) for a request caused by `cause`. A read whose error states a wait is
   * retried once by itself, after that wait, as `auto`; a second failure is the outcome, and the
   * interface then offers "Retry" (PRF-5.2).
   */
  read(path: string, cause: Cause, signal?: AbortSignal): Promise<Outcome> {
    return this.#readRetried(
      { url: this.#base + path, method: "GET", body: undefined, signal },
      cause,
    );
  }

  /**
   * Reads with a `POST` of the JSON `body` to `path`, for a read that names what it asks in a body
   * (CON-65.1): retried once by itself as a read is (PRF-5.2).
   */
  query(
    path: string,
    body: Uint8Array<ArrayBuffer>,
    cause: Cause,
    signal?: AbortSignal,
  ): Promise<Outcome> {
    return this.#readRetried({ url: this.#base + path, method: "POST", body, signal }, cause);
  }

  /** Sends `request`, and once more after the wait its error states (PRF-5.2). */
  async #readRetried(request: Request, cause: Cause): Promise<Outcome> {
    const { signal } = request;
    const first = await send(this.#ports, request, cause);
    const wait = retryWait(first, this.#ports.random);
    if (wait === undefined || first.kind !== "error") {
      return first;
    }
    this.#retrying?.(first.error.error.retry_after_seconds ?? 0);
    await this.#ports.wait(wait, signal);
    if (signal?.aborted === true) {
      return { kind: "stopped" };
    }
    return send(this.#ports, request, "auto");
  }

  /** Sends the JSON `body` to `path` with `method`; never retried by itself (PRF-5.2). */
  write(
    method: WriteMethod,
    path: string,
    body: Uint8Array<ArrayBuffer>,
    cause: Cause,
    signal?: AbortSignal,
  ): Promise<Outcome> {
    const url = this.#base + path;
    return send(this.#ports, { url, method, body, signal, writes: true }, cause);
  }

  /**
   * Sends `body` of `mediaType` to `path` with `method`, such as a file (EXP-7.8); never retried
   * by itself (PRF-5.2).
   */
  upload(
    path: string,
    body: Uint8Array<ArrayBuffer>,
    mediaType: string,
    cause: Cause,
    signal?: AbortSignal,
  ): Promise<Outcome> {
    return send(
      this.#ports,
      { url: this.#base + path, method: "POST", body, signal, mediaType, writes: true },
      cause,
    );
  }

  /**
   * Asks `path`, with a `POST` of the JSON `body` if any, for something that writes nothing, such as
   * what an act would change (CON-63) or a verification (CON-67.6); never retried by itself, as the
   * act it stands for is not (PRF-5.2).
   */
  attempt(
    path: string,
    body: Uint8Array<ArrayBuffer> | undefined,
    cause: Cause,
    signal?: AbortSignal,
  ): Promise<Outcome> {
    return send(this.#ports, { url: this.#base + path, method: "POST", body, signal }, cause);
  }

  /** Sends `method` to `path` with no body; never retried by itself (PRF-5.2). */
  act(method: WriteMethod, path: string, cause: Cause, signal?: AbortSignal): Promise<Outcome> {
    const url = this.#base + path;
    return send(this.#ports, { url, method, body: undefined, signal, writes: true }, cause);
  }
}
