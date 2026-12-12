/**
 * The limits of a document checked before it is read further (CON-1.13).
 */

/** The greatest depth a contract may set (CON-1.13). */
const DEEPEST = 100;

/** The limits of the document of one contract: its size in bytes and its depth. */
export class DocumentLimits {
  /** The maximum size, in bytes: a safe integer of at least 1. */
  readonly bytes: number;
  /** The maximum depth of nested objects and lists: 1 to 100. The root object has depth 1. */
  readonly depth: number;

  private constructor(bytes: number, depth: number) {
    this.bytes = bytes;
    this.depth = depth;
  }

  /** The limits of `bytes` and `depth`, or `undefined` when either is outside its range. */
  static of(bytes: number, depth: number): DocumentLimits | undefined {
    const bytesValid = Number.isSafeInteger(bytes) && bytes >= 1;
    const depthValid = Number.isInteger(depth) && depth >= 1 && depth <= DEEPEST;
    return bytesValid && depthValid ? new DocumentLimits(bytes, depth) : undefined;
  }
}

/** The limits of `bytes` and `depth`, or `undefined` when either is outside its range. */
export function documentLimits(bytes: number, depth: number): DocumentLimits | undefined {
  return DocumentLimits.of(bytes, depth);
}
