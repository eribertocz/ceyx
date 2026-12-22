/**
 * What a failed call shows (NAV-16.5, NAV-18.5, NAV-19.1, ERR-5.10): an error answer the title of
 * its code and its `request_id`; no answer at all `connection.lost`; an answer that cannot be read
 * `common.error`, with no request identifier. A refusal of an act shows the same text under the
 * field the error names, else at the top of its dialog; a refusal because the item changed
 * meanwhile (`CYX_LIB_STATE_CHANGED`) has the item read again.
 */
import type { Called } from "../../server_client/calls/index";
import type { TextKey } from "../../texts";

/** A call that did not answer its document. */
export type CallFailure = Exclude<Called<unknown>, { readonly kind: "document" }>;

/** What the Error state of a failed read shows: its cause and, after an answer, its identifier. */
export interface ShownFailure {
  /** The text of the cause. */
  readonly cause: TextKey;
  /** The identifier of the request, when an error answer gave one. */
  readonly requestId?: string;
}

/** The code of a refusal because the item changed since it was read (CON-16.9). */
const STATE_CHANGED = "CYX_LIB_STATE_CHANGED";

/** The code of an item that does not exist or that the person may not view (CON-13.4). */
export const NOT_FOUND_CODE = "CYX_LIB_NOT_FOUND";

/** The text of `failure`. */
export function failureText(failure: CallFailure): TextKey {
  if (failure.kind === "error" && failure.error.texts !== undefined) {
    return failure.error.texts.title;
  }
  return failure.kind === "unreachable" ? "connection.lost" : "common.error";
}

/** What the Error state of `failure` shows. */
export function shownFailure(failure: CallFailure): ShownFailure {
  const cause = failureText(failure);
  return failure.kind === "error"
    ? { cause, requestId: failure.error.error.request_id }
    : { cause };
}

/** Whether `called` answers `CYX_LIB_NOT_FOUND`. */
export function isNotFound(called: Called<unknown>): boolean {
  return called.kind === "error" && called.error.error.code === NOT_FOUND_CODE;
}

/** A refusal of an act, as its dialog shows it. */
export interface Refusal {
  /** The text of its code. */
  readonly text: TextKey;
  /** The field it names, of those of the dialog; none for the top of the dialog. */
  readonly field: string | undefined;
  /** Whether the item changed meanwhile, and is read again. */
  readonly changed: boolean;
}

/** The field of `fields` the pointer of `failure` names, as `/<field>` or `/<field>/...`. */
function fieldOf(failure: CallFailure, fields: readonly string[]): string | undefined {
  const pointer = failure.kind === "error" ? failure.error.error.location?.pointer : undefined;
  const first = pointer?.split("/")[1];
  return fields.find((field) => field === first);
}

/** The refusal `failure` of an act of a dialog whose fields are `fields`. */
export function refusalOf(failure: CallFailure, fields: readonly string[] = []): Refusal {
  return {
    text: failureText(failure),
    field: fieldOf(failure, fields),
    changed: failure.kind === "error" && failure.error.error.code === STATE_CHANGED,
  };
}
