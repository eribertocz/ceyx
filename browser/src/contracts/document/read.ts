/**
 * Strict reading of a document, the part that does not depend on a contract's schema
 * (CON-1.2, CON-1.9, CON-1.12, CON-1.13, CON-1.19, CON-1.21), which accepts the values of
 * Accipiter at the places the schema marks (CON-1.27).
 */

import { markedPlacesOf } from "../../../generated/contracts/marks";
import { type MarkedPlaces, MarksCursor } from "./accipiter-value";
import type { ContractName } from "./contract-name";
import type { ContractVersion } from "./contract-version";
import { checkEnvelope } from "./envelope";
import { DocumentPosition, type ErrorCode, type Finding, type LimitBreach } from "./finding";
import { type Findings, findingsFrom } from "./findings";
import type { DocumentLimits } from "./limits";
import { parseDocument } from "./parse";
import { JsonPointer } from "./pointer";
import { positionIn } from "./position";
import type { RawObject } from "./raw";
import type { ObjectNode } from "./tree";
import { convertObject } from "./values";

/** A document strict reading accepted: its contract, its version and its tree. */
export class ReadDocument {
  /** The contract, the one the reading expected. */
  readonly contract: ContractName;
  /** The version, one of the supported ones. */
  readonly version: ContractVersion;
  /** The tree; its root is an object. */
  readonly tree: ObjectNode;
  /** The raw tree, which holds the positions of the values; none for a document in another. */
  readonly #raw: RawObject | undefined;

  /** The document of `contract` in `version`, whose tree is `tree`, parsed as `raw`. */
  constructor(contract: ContractName, version: ContractVersion, tree: ObjectNode, raw?: RawObject) {
    this.contract = contract;
    this.version = version;
    this.tree = tree;
    this.#raw = raw;
  }

  /**
   * The position of `place` in the document, to order findings (CON-1.19); its start for a document
   * read inside another (`readInside`).
   */
  positionOf(place: JsonPointer): DocumentPosition {
    return this.#raw === undefined ? START : positionIn(this.#raw, place);
  }
}

/** The position of the start of a document. */
const START = new DocumentPosition(0, false);

/** The outcome of reading: the document, or its findings (at least one). */
export type ReadResult =
  | { readonly ok: true; readonly document: ReadDocument }
  | { readonly ok: false; readonly findings: Findings };

/** The position of `place` in `document`, to order findings (CON-1.19). */
export function positionOf(document: ReadDocument, place: JsonPointer): DocumentPosition {
  return document.positionOf(place);
}

/**
 * Reads `bytes` strictly as a document of the contract `expected`, in one of
 * `supportedVersions`, within `limits`; `isNfc` tells whether a text is in NFC.
 *
 * A size or depth over the limits, bytes that are not one JSON value, a repeated property name
 * or a root that is not an object stop at once with that one finding; otherwise every `null`,
 * refused number, text not in NFC and wrong envelope is found, sorted and capped (CON-1.19).
 * `null` and numbers are accepted at the places the schema of `expected` marks as values of
 * Accipiter (CON-1.27).
 */
export function readDocument(
  bytes: Uint8Array,
  expected: ContractName,
  supportedVersions: readonly ContractVersion[],
  limits: DocumentLimits,
  isNfc: (text: string) => boolean,
): ReadResult {
  return readMarked(bytes, expected, supportedVersions, limits, isNfc, markedPlacesOf(expected));
}

/**
 * Reads `bytes` as [`readDocument`] does, with the places `marked` as values of Accipiter
 * (CON-1.27) instead of those of the schema of `expected`: for the tests of a test schema.
 */
export function readMarked(
  bytes: Uint8Array,
  expected: ContractName,
  supportedVersions: readonly ContractVersion[],
  limits: DocumentLimits,
  isNfc: (text: string) => boolean,
  marked: MarkedPlaces | undefined,
): ReadResult {
  if (bytes.length > limits.bytes) {
    return stop("CYX_CON_LIMIT", JsonPointer.root(), {
      name: "document_bytes",
      value: limits.bytes,
    });
  }
  const parsed = parseDocument(bytes, limits.depth);
  if (parsed.kind === "not_json") {
    return stop("CYX_CON_NOT_JSON", JsonPointer.root(), undefined);
  }
  if (parsed.kind === "too_deep") {
    return stop("CYX_CON_LIMIT", parsed.place, { name: "depth", value: limits.depth });
  }
  const raw = parsed.raw;
  if (raw.kind !== "object") {
    return stop("CYX_CON_VALUE_INVALID", JsonPointer.root(), undefined);
  }
  return readRaw(raw, expected, supportedVersions, isNfc, marked);
}

/**
 * Reads `raw`, a parsed object, as [`readMarked`] does once it is parsed: for the object a frame
 * holds a part of (CON-32.2).
 */
export function readRaw(
  raw: RawObject,
  expected: ContractName,
  supportedVersions: readonly ContractVersion[],
  isNfc: (text: string) => boolean,
  marked: MarkedPlaces | undefined,
): ReadResult {
  const values = convertObject(raw, JsonPointer.root(), isNfc, MarksCursor.of(marked));
  const envelope = checkEnvelope(raw, expected, supportedVersions);
  if (envelope.ok && values.findings.length === 0) {
    return { ok: true, document: new ReadDocument(expected, envelope.version, values.tree, raw) };
  }
  // Neither envelope finding is given where its field already has one (CON-1.2).
  const kept = envelope.ok
    ? []
    : envelope.findings.filter(
        (finding) => !values.findings.some((value) => value.place.isWithin(finding.place)),
      );
  return { ok: false, findings: findingsFrom([...values.findings, ...kept]) };
}

/**
 * The document of the contract `expected`, in one of `supportedVersions`, that `tree` is: an object
 * kept as strict reading accepted it inside another document, such as an item of a page (CON-64.2).
 * It was parsed and its values were checked there, so neither is done again; `undefined` when its
 * envelope is another.
 */
export function readInside(
  tree: ObjectNode,
  expected: ContractName,
  supportedVersions: readonly ContractVersion[],
): ReadDocument | undefined {
  const textOf = (name: string): string | undefined => {
    const node = tree.properties.find((property) => property.name === name)?.node;
    return node?.kind === "text" ? node.value : undefined;
  };
  const versionText = textOf("contract_version");
  const version = supportedVersions.find((supported) => supported.text === versionText);
  return version === undefined || textOf("contract") !== expected
    ? undefined
    : new ReadDocument(expected, version, tree);
}

/** The refusal of the one finding `code` at `place`, with the limit `limit` when one is over. */
function stop(code: ErrorCode, place: JsonPointer, limit: LimitBreach | undefined): ReadResult {
  const position = new DocumentPosition(0, false);
  const finding: Finding =
    limit === undefined
      ? { code, place, position, accepted: [] }
      : { code, place, position, accepted: [{ kind: "integer", value: limit.value }], limit };
  return { ok: false, findings: findingsFrom([finding]) };
}
