/**
 * The reader of a document with the schema of its contract (CON-1.26): the generated reader that
 * the contract of the document chooses; and its writer, the generated writer of the contract
 * (CON-1.18).
 */

import {
  type TypedContract,
  readGenerated,
  writeGenerated,
} from "../../../generated/contracts/index";
import type { ReadDocument } from "../document/read";
import type { Node } from "../document/tree";
import type { Reading } from "./check";
import { rowFindings } from "./rows";

/** The outcome of reading a document with its schema: the typed contract, or its findings. */
export type ContractReading = Reading<TypedContract>;

/**
 * Reads `document`, which strict reading without a schema accepted, with the schema of its
 * contract: the typed value of the contract with its name, or every finding of the schema, sorted
 * and capped with those of [`readDocument`] (CON-1.19); then, for a `ceyx.panel_result`, that each
 * row has one cell for each column and each calculated column one value for each row (CON-10.15). `undefined` when the contract has no schema.
 */
export function readContract(document: ReadDocument): ContractReading | undefined {
  const reading = readGenerated(document);
  if (reading?.ok !== true || reading.value.contract !== "ceyx.panel_result") {
    return reading;
  }
  const findings = rowFindings(reading.value.value, (place) => document.positionOf(place));
  return findings === undefined ? reading : { ok: false, findings };
}

/**
 * Writes the typed contract `typed`: the tree whose canonical form (CON-1.5) is the document of
 * that value (CON-1.18).
 */
export function writeContract(typed: TypedContract): Node {
  return writeGenerated(typed);
}

/**
 * Reads `document` with the schema of its contract and writes the typed value again (CON-1.18):
 * the tree written, or the findings of reading when the document is refused. `undefined` when
 * the contract has no schema.
 */
export function readAndWrite(document: ReadDocument): Reading<Node> | undefined {
  const reading = readContract(document);
  if (reading === undefined) {
    return undefined;
  }
  return reading.ok ? { ok: true, value: writeContract(reading.value) } : reading;
}
