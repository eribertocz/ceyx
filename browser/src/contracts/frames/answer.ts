/**
 * The JSON payloads of the frames (CON-32.2). `head` and `tail` hold fields of
 * `ceyx.panel_result` with the forms of that contract (CON-10.15), so each is read as the document
 * it would be with the fields it lacks: the schema is the only authority on their form
 * (CON-1.11).
 */

import type { ErrorDocument } from "../../../generated/contracts/error";
import { markedPlacesOf } from "../../../generated/contracts/marks";
import {
  type PanelResultDocument,
  readPanelResult,
} from "../../../generated/contracts/panel_result";
import { parseContractVersion } from "../document/contract-version";
import { documentLimits } from "../document/limits";
import { parseDocument } from "../document/parse";
import type { RawObject, RawProperty } from "../document/raw";
import { readDocument, readRaw } from "../document/read";
import { readContract } from "../schema/contract";
import { hasRowsOf } from "../schema/rows";
import { MOST_JSON_BYTES } from "./frame";

/** The contract of an answer. */
const CONTRACT = "ceyx.panel_result";
/** The versions of it this application reads (CON-1.17). */
const VERSIONS = [parseContractVersion("1.0.0")].filter((version) => version !== undefined);
/** The deepest payload read. */
const DEPTH = 100;

/** The fields every answer has, whose values a `tail` does not repeat. */
const IDENTITY = `"contract":"${CONTRACT}","contract_version":"1.0.0","ask":"a","panel":"panel","part":"values","sequence":0`;
/** The fields a `head` lacks to be a document. */
const AFTER_ROWS =
  '{"state":"ready","rows":[],"confidence":"verifiable","notices":[],"receipts":[{"role":"values","receipt":"r","id":"r","from_cache":false}],"timing":{"ceyx_ms":0,"waited_ms":0}}';
/** The fields a `tail` lacks to be a document with rows, with none, and without a result. */
const BEFORE_ROWS = `{${IDENTITY},"columns":[],"rows":[]}`;
const WITHOUT_ROWS = `{${IDENTITY},"columns":[]}`;
const WITHOUT_RESULT = `{${IDENTITY},"state":"error"}`;

/** The fields a `head` has (CON-10.16). */
const HEAD_NAMES = ["ask", "columns", "contract", "contract_version", "panel", "part", "sequence"];
/** The fields a `tail` that says `verified` may have, besides the verdict (CON-10.17). */
const VERIFIED_NAMES = [
  "calculated",
  "confidence",
  "data_as_of",
  "fallback",
  "more",
  "notices",
  "partial",
  "receipts",
  "state",
  "then",
  "timing",
];
/** The fields a `tail` that says `failed` has, besides the verdict. */
const FAILED_NAMES = ["error", "timing"];

/** What is known of an answer before its rows. */
export interface StreamHead extends Pick<PanelResultDocument, "ask" | "part" | "sequence"> {
  /** The panel it answers: the members of a filter never travel as a stream. */
  readonly panel: NonNullable<PanelResultDocument["panel"]>;
  /** The columns of its rows. */
  readonly columns: NonNullable<PanelResultDocument["columns"]>;
}

/** What is known of an answer once its receipts were verified: its rows may be drawn. */
export interface VerifiedTail extends Pick<
  PanelResultDocument,
  "calculated" | "data_as_of" | "fallback" | "more" | "partial" | "state" | "then" | "timing"
> {
  /** The verdict of the server. */
  readonly verdict: "verified";
  /** The receipts. */
  readonly receipts: NonNullable<PanelResultDocument["receipts"]>;
  /** The weakest confidence of the receipts. */
  readonly confidence: NonNullable<PanelResultDocument["confidence"]>;
  /** The notices of every receipt. */
  readonly notices: NonNullable<PanelResultDocument["notices"]>;
}

/** The end of an answer whose rows are not those the receipts sign: they are dropped. */
export interface FailedTail {
  /** The verdict of the server. */
  readonly verdict: "failed";
  /** Why. */
  readonly error: ErrorDocument;
  /** The times. */
  readonly timing: PanelResultDocument["timing"];
}

/** The end of an answer that travels as a stream. */
export type StreamTail = VerifiedTail | FailedTail;

/** The whole answer `payload`, or `undefined` when it is not one. */
export function readWhole(
  payload: Uint8Array,
  isNfc: (text: string) => boolean,
): PanelResultDocument | undefined {
  const limits = documentLimits(MOST_JSON_BYTES, DEPTH);
  const read =
    limits === undefined ? undefined : readDocument(payload, CONTRACT, VERSIONS, limits, isNfc);
  const reading = read?.ok === true ? readContract(read.document) : undefined;
  return reading?.ok === true && reading.value.contract === CONTRACT
    ? reading.value.value
    : undefined;
}

/** The `head` of `payload`, or `undefined` when it is not one. */
export function readHead(
  payload: Uint8Array,
  isNfc: (text: string) => boolean,
): StreamHead | undefined {
  const result = completed(objectOf(payload), HEAD_NAMES, AFTER_ROWS, isNfc);
  if (result?.panel === undefined || result.columns === undefined) {
    return undefined;
  }
  const { ask, columns, panel, part, sequence } = result;
  return { ask, columns, panel, part, sequence };
}

/**
 * The `tail` of `payload`, of a stream of the columns `columns`, or `undefined` when it is not one. That
 * each calculated column has one value for each row (CON-10.15) is not known here: whoever decodes
 * the rows checks it.
 */
export function readTail(
  payload: Uint8Array,
  columns: StreamHead["columns"],
  isNfc: (text: string) => boolean,
): StreamTail | undefined {
  const whole = objectOf(payload);
  const verdict = textOf(whole, "verdict");
  const rest = without(whole, "verdict");
  if (verdict === "failed") {
    const { error, timing } = completed(rest, FAILED_NAMES, WITHOUT_RESULT, isNfc) ?? {};
    return error === undefined || timing === undefined ? undefined : { verdict, error, timing };
  }
  const lacks = textOf(rest, "state") === "no_results" ? WITHOUT_ROWS : BEFORE_ROWS;
  const result = verdict === "verified" ? completed(rest, VERIFIED_NAMES, lacks, isNfc) : undefined;
  return result === undefined || !hasRowsOf(result.then?.rows, columns)
    ? undefined
    : verifiedTail(result);
}

/** The most asks of a call (CON-9.16). */
const MOST_ASKS = 120;

/** How many asks the `end` of `payload` says were answered, or `undefined` when it is not one. */
export function readAnswered(payload: Uint8Array): number | undefined {
  const properties = objectOf(payload)?.properties ?? [];
  const [only] = properties;
  const answered = only?.raw.kind === "number" ? only.raw.integer : undefined;
  return properties.length === 1 &&
    only?.name === "answered" &&
    answered !== undefined &&
    answered >= 0 &&
    answered <= MOST_ASKS
    ? answered
    : undefined;
}

/** The `tail` whose fields are those of `result`, without the ones it lacked. */
function verifiedTail(result: PanelResultDocument): VerifiedTail | undefined {
  const {
    ask: _ask,
    columns: _columns,
    contract: _contract,
    contract_version: _version,
    panel: _panel,
    part: _part,
    rows: _rows,
    sequence: _sequence,
    ...tail
  } = result;
  const { confidence, notices, receipts } = tail;
  return confidence === undefined || notices === undefined || receipts === undefined
    ? undefined
    : { ...tail, verdict: "verified", confidence, notices, receipts };
}

/**
 * The answer that has the fields of `part`, all of `names`, and those of `lacking`, the text of an
 * object; `undefined` when `part` has another field, or the whole is not an answer.
 */
function completed(
  part: RawObject | undefined,
  names: readonly string[],
  lacking: string,
  isNfc: (text: string) => boolean,
): PanelResultDocument | undefined {
  const rest = objectOf(new TextEncoder().encode(lacking));
  const hasOnlyNames = part?.properties.every(({ name }) => names.includes(name)) === true;
  if (part === undefined || rest === undefined || !hasOnlyNames) {
    return undefined;
  }
  const raw: RawObject = { ...part, properties: [...part.properties, ...rest.properties] };
  const read = readRaw(raw, CONTRACT, VERSIONS, isNfc, markedPlacesOf(CONTRACT));
  const reading = read.ok ? readPanelResult(read.document) : undefined;
  return reading?.ok === true ? reading.value : undefined;
}

/** The object `payload` is, or `undefined`. */
function objectOf(payload: Uint8Array): RawObject | undefined {
  const parsed = parseDocument(payload, DEPTH);
  return parsed.kind === "parsed" && parsed.raw.kind === "object" ? parsed.raw : undefined;
}

/** The text of the property `name` of `object`, if it has one. */
function textOf(object: RawObject | undefined, name: string): string | undefined {
  const raw = object?.properties.find((property) => property.name === name)?.raw;
  return raw?.kind === "text" ? raw.value : undefined;
}

/** `object` without its property `name`. */
function without(object: RawObject | undefined, name: string): RawObject | undefined {
  const isOther = (property: RawProperty): boolean => property.name !== name;
  return object === undefined
    ? undefined
    : { ...object, properties: object.properties.filter(isOther) };
}
