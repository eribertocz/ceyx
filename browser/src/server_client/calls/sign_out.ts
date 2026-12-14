/**
 * Sign-out (SGN-7.1): the request `POST /signout`, outside `/api`, without the header of
 * CON-29.1 (CON-29.2); the browser adds the same-origin `Origin` the route checks. The answer
 * sends the person on to the provider's sign-out; the request does not follow it, so that no
 * request of the page reaches the provider.
 */
import type { Ports } from "../ports";
import { outcomeOf } from "../request";
import type { Called } from "./answer";

/** The path of sign-out (CON-27.3). */
export const SIGN_OUT_PATH = "/signout";

/** The kind of an answer that is a redirection not followed (Fetch). */
const NOT_FOLLOWED = "opaqueredirect";

/** The first and the last status of a redirection (RFC 9110). */
const REDIRECTION = { first: 300, last: 399 } as const;

/** The outcome of sign-out: `sent` when the server answered it, or why not. */
export type SignOutOutcome = Called<"sent">;

/** Signs out: one `POST /signout`, with no body, and nothing after it. */
export async function signOut(ports: Ports): Promise<SignOutOutcome> {
  let response: Response;
  try {
    response = await ports.fetch(SIGN_OUT_PATH, { method: "POST", redirect: "manual" });
  } catch {
    return { kind: "unreachable" };
  }
  if (response.ok || response.type === NOT_FOLLOWED || isRedirection(response.status)) {
    return { kind: "document", value: "sent" };
  }
  const outcome = await outcomeOf(response);
  return outcome.kind === "answer" ? { kind: "unreadable", status: response.status } : outcome;
}

/** Whether `status` is a redirection. */
function isRedirection(status: number): boolean {
  return status >= REDIRECTION.first && status <= REDIRECTION.last;
}
