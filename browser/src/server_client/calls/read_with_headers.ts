/**
 * A read of the API with headers of its own, such as `If-None-Match` (CON-29.6), retried once by
 * itself as every read is (PRF-5.2, PRF-5.5).
 */
import { type Cause, requestHeaders } from "../headers";
import type { Ports } from "../ports";
import { type Outcome, outcomeOf, retryWait } from "../request";

/** Sends one `GET` of `url` with `more` headers, caused by `cause`. */
async function sendOnce(
  ports: Ports,
  url: string,
  more: Readonly<Record<string, string>>,
  cause: Cause,
  signal: AbortSignal | undefined,
): Promise<Outcome> {
  let response: Response;
  try {
    response = await ports.fetch(url, {
      method: "GET",
      headers: requestHeaders(cause, more),
      ...(signal === undefined ? {} : { signal }),
    });
  } catch {
    return signal?.aborted === true ? { kind: "stopped" } : { kind: "unreachable" };
  }
  return outcomeOf(response);
}

/**
 * Reads `url` with `more` headers, caused by `cause`. A read whose error states a wait is retried
 * once by itself, after that wait, as `auto` (PRF-5.2).
 */
export async function readWithHeaders(
  ports: Ports,
  url: string,
  more: Readonly<Record<string, string>>,
  cause: Cause,
  signal?: AbortSignal,
): Promise<Outcome> {
  const first = await sendOnce(ports, url, more, cause, signal);
  const wait = retryWait(first, ports.random);
  if (wait === undefined) {
    return first;
  }
  await ports.wait(wait, signal);
  if (signal?.aborted === true) {
    return { kind: "stopped" };
  }
  return sendOnce(ports, url, more, "auto", signal);
}
