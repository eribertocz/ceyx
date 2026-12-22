/**
 * What a failed read of Home shows (NAV-17.2, NAV-16.5, ERR-5.10): an error answer the title of
 * its code and its `request_id`; no answer `connection.lost`; an answer that cannot be read
 * `common.error`, with no request identifier.
 */
import type { Called } from "../../server_client/calls/index";
import type { TextKey } from "../../texts";

/** A call that did not answer its document. */
export type HomeFailure = Exclude<Called<unknown>, { readonly kind: "document" }>;

/** What the Error state shows. */
export interface ShownHomeFailure {
  /** The text of the cause. */
  readonly cause: TextKey;
  /** The identifier of the request, after an error answer. */
  readonly requestId?: string;
}

/** The code of an item that does not exist or may not be viewed (CON-13.4). */
const NOT_FOUND_CODE = "CYX_LIB_NOT_FOUND";

/** What the Error state of `failure` shows. */
export function shownHomeFailure(failure: HomeFailure): ShownHomeFailure {
  if (failure.kind === "error") {
    const cause = failure.error.texts?.title ?? "common.error";
    return { cause, requestId: failure.error.error.request_id };
  }
  return { cause: failure.kind === "unreachable" ? "connection.lost" : "common.error" };
}

/** Whether `called` answers `CYX_LIB_NOT_FOUND`: an item left out without a count (NAV-12.2). */
export function leftOut(called: Called<unknown>): boolean {
  return called.kind === "error" && called.error.error.code === NOT_FOUND_CODE;
}
