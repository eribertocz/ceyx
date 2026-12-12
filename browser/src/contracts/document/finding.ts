/**
 * One finding of strict reading: a code of the registry, its place, its position and what is
 * accepted (CON-1.19, CON-13.9).
 */

import type { JsonPointer } from "./pointer";

/**
 * The codes of the registry that strict reading gives: its common part, and the schema part
 * (CON-1.26), with the codes the schemas name in `x-ceyx-code`.
 */
export const ALL_ERROR_CODES = [
  "CYX_CON_NOT_JSON",
  "CYX_CON_LIMIT",
  "CYX_CON_VALUE_INVALID",
  "CYX_CON_NUMBER_INVALID",
  "CYX_CON_TEXT_NOT_NORMALIZED",
  "CYX_CON_UNKNOWN_CONTRACT",
  "CYX_CON_VERSION_UNSUPPORTED",
  "CYX_CON_ID_INVALID",
  "CYX_CON_ID_REPEATED",
  "CYX_CON_UNKNOWN_FIELD",
  "CYX_CON_FIELD_MISSING",
  "CYX_CON_TYPE_UNKNOWN",
  "CYX_CON_PLACE_UNKNOWN",
  "CYX_EDIT_OPERATION_UNKNOWN",
  "CYX_EXP_FORMAT",
  "CYX_VIEW_PART_INVALID",
] as const;

/** A code of the registry that strict reading gives. */
export type ErrorCode = (typeof ALL_ERROR_CODES)[number];

/** A value that would have been accepted: a text, a safe integer or a boolean (CON-13.9). */
export type AcceptedValue =
  | { readonly kind: "text"; readonly value: string }
  | { readonly kind: "integer"; readonly value: number }
  | { readonly kind: "boolean"; readonly value: boolean };

/**
 * The identifier of a limit (CON-1.13): `document_bytes` and `depth`, checked before a document
 * is read further, or the limit of a field, its name followed by `_length` for a text and by
 * `_items` for a list.
 */
export type LimitName = "document_bytes" | "depth" | `${string}_length` | `${string}_items`;

/** The limit a document is over: its identifier and its value (CON-1.13). */
export interface LimitBreach {
  /** The identifier of the limit. */
  readonly name: LimitName;
  /** The value of the limit. */
  readonly value: number;
}

/**
 * Where a place is in document order (CON-1.19). Opaque; only its order means something.
 *
 * A value of the document has its rank in document order (the root is 0). A place that is not
 * in the document comes just after the last value inside its nearest ancestor that is, and
 * before any value that follows that ancestor.
 */
export class DocumentPosition {
  /** The rank of the value, or of the last value inside the nearest ancestor. */
  readonly #rank: number;
  /** Whether the place is absent, and so just after `#rank`. */
  readonly #after: boolean;

  /** The position of the value of rank `rank`, or just after it when `after`. */
  constructor(rank: number, after: boolean) {
    this.#rank = rank;
    this.#after = after;
  }

  /** Negative when this position comes before `other`, positive after it, 0 when equal. */
  compare(other: DocumentPosition): number {
    if (this.#rank !== other.#rank) {
      return this.#rank < other.#rank ? -1 : 1;
    }
    return Number(this.#after) - Number(other.#after);
  }
}

/** One finding: a code of the registry, its place and position, and what is accepted. */
export interface Finding {
  /** The code of the registry. */
  readonly code: ErrorCode;
  /** The place, as a JSON Pointer. */
  readonly place: JsonPointer;
  /** The position of the place in the document. */
  readonly position: DocumentPosition;
  /** The values that would have been accepted; empty when none are known. */
  readonly accepted: readonly AcceptedValue[];
  /** The limit the document is over, for `CYX_CON_LIMIT` only. */
  readonly limit?: LimitBreach;
}
