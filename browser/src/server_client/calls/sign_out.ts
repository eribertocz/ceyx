/**
 * Sign-out (SGN-7.1): the request `POST /signout`, outside `/api`, without the header of
 * CON-29.1 (CON-29.2); the browser adds the same-origin `Origin` the route checks. The answer is
 * `ceyx.sign_out` (CON-45.6, CON-45.9), whose `address` is the provider's sign-out when there is
 * one. The request follows no redirection, so that no request of the page reaches the provider.
 */
import type { TypedContract } from "../../contracts/index";
import type { Ports } from "../ports";
import { outcomeOf } from "../request";
import { type Called, type Expected, calledOf } from "./answer";
import { OK } from "./statuses";

/** The path of sign-out (CON-27.3). */
export const SIGN_OUT_PATH = "/signout";

/**
 * The greatest size of a `ceyx.sign_out` read, in bytes. CON-45.9 states no limit of the
 * document; every document its schema accepts is far smaller.
 */
const SIGN_OUT_BYTES = 65_536;

/** A `ceyx.sign_out` read from an answer. */
type SignOutDocument = Extract<TypedContract, { contract: "ceyx.sign_out" }>["value"];

/**
 * A sign-out the server answered: `address` the provider's sign-out of the answer, when it has
 * one (CON-45.9).
 */
export interface SignOutSent {
  /** The sign-out was answered. */
  readonly kind: "sent";
  /** The provider's sign-out address, when the answer has one. */
  readonly address?: string;
}

/** The outcome of sign-out: `sent` when the server answered it, or why not. */
export type SignOutOutcome = Called<SignOutSent>;

/** What `POST /signout` answers. */
const SIGN_OUT: Expected<SignOutDocument> = {
  contract: "ceyx.sign_out",
  bytes: SIGN_OUT_BYTES,
  pick: (typed) => (typed.contract === "ceyx.sign_out" ? typed.value : undefined),
};

/** Signs out: one `POST /signout`, with no body, and nothing after it. */
export async function signOut(ports: Ports): Promise<SignOutOutcome> {
  let response: Response;
  try {
    response = await ports.fetch(SIGN_OUT_PATH, { method: "POST", redirect: "manual" });
  } catch {
    return { kind: "unreachable" };
  }
  const outcome = await outcomeOf(response);
  ports.acted?.(outcome);
  const called = await calledOf(outcome, SIGN_OUT, OK);
  return called.kind === "document" ? { kind: "document", value: sent(called.value) } : called;
}

/** The sign-out sent that `document` answers. */
function sent(document: SignOutDocument): SignOutSent {
  return document.address === undefined
    ? { kind: "sent" }
    : { kind: "sent", address: document.address };
}
