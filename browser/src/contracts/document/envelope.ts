/**
 * The envelope of a document: `contract` and `contract_version` (CON-1.2, CON-1.17, CON-1.21).
 */

import type { ContractName } from "./contract-name";
import type { ContractVersion } from "./contract-version";
import type { AcceptedValue, ErrorCode, Finding } from "./finding";
import { JsonPointer } from "./pointer";
import { positionIn } from "./position";
import type { RawObject } from "./raw";

/** The version of the document, or the findings of its envelope (at least one). */
export type EnvelopeOutcome =
  | { readonly ok: true; readonly version: ContractVersion }
  | { readonly ok: false; readonly findings: readonly Finding[] };

/**
 * The envelope of the document whose root is `root`: `contract` must be exactly the text of
 * `expected`, and `contract_version` exactly the text of one of `supportedVersions`.
 */
export function checkEnvelope(
  root: RawObject,
  expected: ContractName,
  supportedVersions: readonly ContractVersion[],
): EnvelopeOutcome {
  const textOf = (name: string): string | undefined => {
    const raw = root.properties.find((property) => property.name === name)?.raw;
    return raw?.kind === "text" ? raw.value : undefined;
  };
  const at = (name: string, code: ErrorCode, accepted: readonly AcceptedValue[]): Finding => {
    const place = JsonPointer.root().property(name);
    return { code, place, position: positionIn(root, place), accepted };
  };
  const findings: Finding[] = [];
  if (textOf("contract") !== expected) {
    findings.push(at("contract", "CYX_CON_UNKNOWN_CONTRACT", [{ kind: "text", value: expected }]));
  }
  const versionText = textOf("contract_version");
  const version = supportedVersions.find((supported) => supported.text === versionText);
  if (version === undefined) {
    const accepted = supportedVersions.map((supported): AcceptedValue => ({
      kind: "text",
      value: supported.text,
    }));
    findings.push(at("contract_version", "CYX_CON_VERSION_UNSUPPORTED", accepted));
  }
  return version !== undefined && findings.length === 0
    ? { ok: true, version }
    : { ok: false, findings };
}
