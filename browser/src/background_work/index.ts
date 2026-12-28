/**
 * Background work (8.6, number 7): runs decoding of results, reduction of lines and map buffers in
 * workers (PRF-3.26).
 *
 * It gives the form of the decoding of a stream: the rows a `CallReader` hands over go to a worker
 * without a copy, and a result comes back once its `tail` said `verified` (CON-32.5). The decoder
 * itself, with its library, enters with the first screen that shows a stream.
 */

import type { AccipiterValue, StreamHead } from "../contracts/index";

/** Why rows are not a result; it holds nothing of them. */
export type DecodingFault =
  /** The bytes are not an Arrow stream. */
  | "not_arrow"
  /** The stream has no end marker. */
  | "cut"
  /** Its columns are not those of the `head`. */
  | "other_columns"
  /** The worker ended before its answer. */
  | "stopped";

/** A result decoded, held only in the memory of the open window (PRI-14). */
export interface DecodedResult {
  /** The number of its rows. */
  readonly rowCount: number;
  /** The value of the row `row` in the column `column`, both from 0; `undefined` out of them. */
  valueAt(row: number, column: number): AccipiterValue | undefined;
}

/** What came of a decoding. */
export type Decoding =
  | { readonly ok: true; readonly result: DecodedResult }
  | { readonly ok: false; readonly fault: DecodingFault };

/** The decoding of one stream, off the main thread. */
export interface StreamDecoding {
  /** Takes the next bytes of the stream: their memory goes to the worker, and is no longer here. */
  push(bytes: Uint8Array<ArrayBuffer>): void;
  /** Ends a stream whose `tail` said `verified`, and gives its result. */
  finish(): Promise<Decoding>;
  /** Drops the stream and what was decoded of it: its `tail` said `failed`, or the call broke. */
  drop(): void;
}

/** Decodes streams, at most as many at once as PRF-3.26 allows workers. */
export interface ResultDecoder {
  /** Starts the decoding of a stream whose columns are `columns`. */
  start(columns: StreamHead["columns"]): StreamDecoding;
}
