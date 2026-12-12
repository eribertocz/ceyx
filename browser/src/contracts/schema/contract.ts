/**
 * The reader of a document with the schema of its contract (CON-1.26): the generated reader that
 * the contract of the document chooses.
 */

import { type TypedContract, readGenerated } from "../../../generated/contracts/index";
import type { ReadDocument } from "../document/read";
import type { Reading } from "./check";

/** The outcome of reading a document with its schema: the typed contract, or its findings. */
export type ContractReading = Reading<TypedContract>;

/**
 * Reads `document`, which strict reading without a schema accepted, with the schema of its
 * contract: the typed value of the contract with its name, or every finding of the schema, sorted
 * and capped with those of [`readDocument`] (CON-1.19). `undefined` when the contract has no
 * schema.
 */
export function readContract(document: ReadDocument): ContractReading | undefined {
  return readGenerated(document);
}
