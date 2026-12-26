/**
 * The reading of the answer of a call: the outcome of the request, and the body of a successful
 * answer read strictly as the contract the route answers (CON-1.13, CON-1.26), within the size of
 * that contract.
 */
import {
  type ContractName,
  type ContractVersion,
  type ReadDocument,
  type TypedContract,
  documentLimits,
  parseContractVersion,
  readContract,
  readDocument,
} from "../../contracts/index";
import { type ShownError, readBounded } from "../error";
import type { Outcome } from "../request";
import { BYTES_AT_ONCE, Turns } from "./turns";

/** The versions of the contracts of these calls the browser application reads. */
const READ_VERSIONS: readonly ContractVersion[] = ["1.0.0"].flatMap(
  (text) => parseContractVersion(text) ?? [],
);

/**
 * The greatest depth of an answer read by these calls: deeper than any document their schemas
 * accept, so that only the schema decides.
 */
const ANSWER_DEPTH = 32;

/**
 * The outcome of a call: `document` the contract it answers, read; `error` an error answer read
 * as `ceyx.error`; `unreadable` an answer, of `status`, whose body is not what the route answers;
 * `unreachable` no answer at all; `stopped` the caller's signal aborted.
 */
export type Called<T> =
  | { readonly kind: "document"; readonly value: T }
  | { readonly kind: "error"; readonly status: number; readonly error: ShownError }
  | { readonly kind: "unreadable"; readonly status: number }
  | { readonly kind: "unreachable" }
  | { readonly kind: "stopped" };

/** What a route answers: its contract, the greatest size of its document and its typed value. */
export interface Expected<T> {
  /** The contract of the answer. */
  readonly contract: ContractName;
  /** The greatest size of the answer, in bytes (the limits rule of the contract). */
  readonly bytes: number;
  /** The typed value of `typed`, when it is the contract expected. */
  readonly pick: (typed: TypedContract) => T | undefined;
}

/** A document read from an answer: its typed value and its strict reading. */
export interface ReadAnswer<T> {
  /** The typed value. */
  readonly value: T;
  /** The document as strict reading accepted it, for its canonical form. */
  readonly document: ReadDocument;
}

/**
 * Reads the body of `response` as `expected`: the document, or `undefined` when the body is
 * larger than its size, is not that contract or breaks. A long one is read in `turns`; one that
 * arrived during a movement is read, and so drawn, when it ends (UXQ-5.2).
 */
export async function readAnswer<T>(
  response: Response,
  expected: Expected<T>,
  turns = new Turns(),
): Promise<ReadAnswer<T> | undefined> {
  const limits = documentLimits(expected.bytes, ANSWER_DEPTH);
  const bytes = limits === undefined ? undefined : await readBounded(response.body, expected.bytes);
  if (limits === undefined || bytes === undefined) {
    return undefined;
  }
  await turns.still();
  const isLong = bytes.length > BYTES_AT_ONCE;
  await (isLong ? turns.giveWay() : undefined);
  const read = readDocument(bytes, expected.contract, READ_VERSIONS, limits, isNfc);
  await (isLong ? turns.giveWay() : undefined);
  const reading = read.ok ? readContract(read.document) : undefined;
  const value = reading?.ok === true ? expected.pick(reading.value) : undefined;
  return read.ok && value !== undefined ? { value, document: read.document } : undefined;
}

/**
 * The call of `outcome`: its document, read as `expected`, when the answer has the status
 * `status`; otherwise unreadable; or the failure of `outcome`. It is read in
 * `turns`.
 */
export async function calledOf<T>(
  outcome: Outcome,
  expected: Expected<T>,
  status: number,
  turns = new Turns(),
): Promise<Called<T>> {
  if (outcome.kind !== "answer") {
    return outcome;
  }
  const { response } = outcome;
  const read = response.status === status ? await readAnswer(response, expected, turns) : undefined;
  return read === undefined
    ? { kind: "unreadable", status: response.status }
    : { kind: "document", value: read.value };
}

/** Whether `text` is in NFC (CON-1.12). */
function isNfc(text: string): boolean {
  return text.normalize("NFC") === text;
}
