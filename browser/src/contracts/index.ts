/**
 * The module Contracts of the browser application (8.6, module 1).
 *
 * It holds the part of strict reading that does not depend on any one contract's schema: the
 * size and depth of a document (CON-1.13), JSON itself and repeated property names (CON-1.2,
 * CON-1.12), `null` (CON-1.12), numbers (CON-1.9), NFC (CON-1.12), the envelope `contract` and
 * `contract_version` (CON-1.2, CON-1.21), identifiers (CON-1.6) and findings with their place
 * and order (CON-1.19). It also writes the canonical form (RFC 8785, CON-1.5) and the identity
 * of a document. It reads the same documents as the server's reader, with the same findings and
 * the same canonical bytes.
 *
 * It also holds the schema part of strict reading (CON-1.26): `readContract` reads a document
 * with the schema of its contract, through the types and schema tables the build of the browser
 * application generates from `contracts/schemas/` into `browser/generated/contracts/`
 * (CON-1.11). At the places a schema marks, the values of Accipiter are kept with their form
 * (CON-1.27).
 *
 * It reads the frames of a panel call (CON-32): `CallReader` takes the bytes of a response, cut
 * anywhere, and gives the answers of its asks.
 *
 * Two checks come from the caller, because their modules are above Contracts: whether a text is
 * in NFC (Text, module 5) and SHA-256. This module holds no NFC table and no hash.
 */

export type { TypedContract } from "../../generated/contracts/index";
export {
  type AccipiterProperty,
  type AccipiterValue,
  accipiterNumberText,
} from "./document/accipiter-value";
export { canonicalBytes, documentIdentity } from "./document/canonical";
export { ALL_CONTRACT_NAMES, type ContractName, contractNameFrom } from "./document/contract-name";
export { type ContractVersion, parseContractVersion } from "./document/contract-version";
export {
  ALL_ERROR_CODES,
  type AcceptedValue,
  type DocumentPosition,
  type ErrorCode,
  type Finding,
  type LimitBreach,
  type LimitName,
} from "./document/finding";
export { type Findings, findingsFrom } from "./document/findings";
export { type Identifier, parseIdentifier } from "./document/identifier";
export { type IdentifierItem, checkIdentifiers } from "./document/identifiers";
export { type DocumentLimits, documentLimits } from "./document/limits";
export { JsonPointer, type PointerStep } from "./document/pointer";
export {
  type ReadDocument,
  type ReadResult,
  positionOf,
  readDocument,
  readInside,
} from "./document/read";
export type {
  BooleanNode,
  IntegerNode,
  ListNode,
  Node,
  ObjectNode,
  Property,
  TextNode,
  ValueNode,
} from "./document/tree";
export type { FailedTail, StreamHead, StreamTail, VerifiedTail } from "./frames/answer";
export { type CallEvent, type CallFault, CallReader } from "./frames/call";
export type { FrameFault } from "./frames/frame";
export type { Reading } from "./schema/check";
export { type ContractReading, readAndWrite, readContract, writeContract } from "./schema/contract";
