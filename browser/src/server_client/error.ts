/**
 * The reading of an error answer: the body of ERR-2.1, read strictly as a `ceyx.error` within
 * the limits of CON-13.12, with the keys of the texts of its code (CON-13.6).
 */
import {
  type ContractVersion,
  type DocumentLimits,
  type ObjectNode,
  type ReadDocument,
  type TypedContract,
  canonicalBytes,
  documentLimits,
  parseContractVersion,
  readContract,
  readDocument,
} from "../contracts/index";
import { type ErrorTextKeys, errorTextKeys } from "../texts/index";

/** The greatest size of an error body, in bytes: 64 KiB (CON-13.12). */
export const ERROR_BODY_BYTES = 65_536;

/** The greatest number of findings of an error (CON-13.12). */
export const ERROR_FINDINGS = 100;

/** The greatest depth of an error body (CON-13.12). */
export const ERROR_DEPTH = 4;

/** The members RFC 9457 adds to the fields of `ceyx.error` in an answer (CON-30.1). */
const PROBLEM_MEMBERS: readonly string[] = ["type", "title", "status"];

/** The versions of `ceyx.error` the browser application reads. */
const ERROR_VERSIONS: readonly ContractVersion[] = ["1.0.0"].flatMap(
  (text) => parseContractVersion(text) ?? [],
);

/** A `ceyx.error` read from an answer. */
export type ErrorDocument = Extract<TypedContract, { contract: "ceyx.error" }>["value"];

/**
 * An error of the server as the interface shows it: the document, for its fields and its
 * `request_id`, and the keys of the title and the action of its code (CON-13.6). The English
 * `message` of the document is for programs and logs; the interface shows the texts of the keys.
 * No keys when the code has no texts, such as a finding of the check (ERR-5.10).
 */
export interface ShownError {
  /** The error as the server sent it. */
  readonly error: ErrorDocument;
  /** The keys of its texts. */
  readonly texts: ErrorTextKeys | undefined;
}

/** The outcome of reading an error body: the error, or a body that is not one. */
export type ErrorReading =
  ({ readonly kind: "error" } & ShownError) | { readonly kind: "unreadable" };

/**
 * Reads `bytes`, the body of an error answer: a `ceyx.error` of at most 64 KiB and depth 4, with
 * at most 100 findings, besides the members `type`, `title` and `status` of RFC 9457; anything
 * else is unreadable.
 */
export function readErrorBody(bytes: Uint8Array): ErrorReading {
  const limits = documentLimits(ERROR_BODY_BYTES, ERROR_DEPTH);
  const first = limits === undefined ? undefined : readStrictly(bytes, limits);
  if (limits === undefined || first === undefined) {
    return { kind: "unreadable" };
  }
  const fields = readStrictly(canonicalBytes(withoutProblemMembers(first.tree)), limits);
  const reading = fields === undefined ? undefined : readContract(fields);
  if (reading === undefined || !reading.ok || reading.value.contract !== "ceyx.error") {
    return { kind: "unreadable" };
  }
  const error = reading.value.value;
  return { kind: "error", error, texts: errorTextKeys(error.code) };
}

/** The document of `bytes` read strictly as a `ceyx.error` within `limits`, if it is one. */
function readStrictly(bytes: Uint8Array, limits: DocumentLimits): ReadDocument | undefined {
  const read = readDocument(bytes, "ceyx.error", ERROR_VERSIONS, limits, isNfc);
  return read.ok ? read.document : undefined;
}

/** `tree` without the members RFC 9457 adds. */
function withoutProblemMembers(tree: ObjectNode): ObjectNode {
  return {
    kind: "object",
    properties: tree.properties.filter((property) => !PROBLEM_MEMBERS.includes(property.name)),
  };
}

/** Whether `text` is in NFC (CON-1.12). */
function isNfc(text: string): boolean {
  return text.normalize("NFC") === text;
}

/**
 * The bytes of `body`, read only while they fit in `limit`: `undefined` as soon as there are
 * more, and the rest is not read; `undefined` too when the body breaks. No body is no bytes.
 */
export async function readBounded(
  body: ReadableStream<Uint8Array> | null,
  limit: number,
): Promise<Uint8Array | undefined> {
  if (body === null) {
    return new Uint8Array();
  }
  try {
    return await readWithin(body.getReader(), limit);
  } catch {
    return undefined;
  }
}

/** The bytes of `reader` while they fit in `limit`, as [`readBounded`]. */
async function readWithin(
  reader: ReadableStreamDefaultReader<Uint8Array>,
  limit: number,
): Promise<Uint8Array | undefined> {
  const chunks: Uint8Array[] = [];
  let length = 0;
  for (;;) {
    const { done, value } = await reader.read();
    if (done) {
      break;
    }
    length += value.length;
    if (length > limit) {
      await reader.cancel();
      return undefined;
    }
    chunks.push(value);
  }
  const bytes = new Uint8Array(length);
  let offset = 0;
  for (const chunk of chunks) {
    bytes.set(chunk, offset);
    offset += chunk.length;
  }
  return bytes;
}
