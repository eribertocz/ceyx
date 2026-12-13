/**
 * The identifiers of a document: their form and their repetition (CON-1.6).
 */

import type { ErrorCode, Finding } from "./finding";
import { parseIdentifier } from "./identifier";
import type { JsonPointer } from "./pointer";
import type { ReadDocument } from "./read";

/** One identifier of a document: its place and its text. */
export interface IdentifierItem {
  /** The place of the identifier. */
  readonly place: JsonPointer;
  /** The text of the identifier. */
  readonly text: string;
}

/**
 * The findings of the identifiers `items` of `document`, given in document order:
 * `CYX_CON_ID_INVALID` for a text that is not an identifier, and `CYX_CON_ID_REPEATED` at the
 * later of two equal identifiers, whatever their kinds (CON-1.6). The findings come in the
 * order of `items`.
 */
export function checkIdentifiers(
  document: ReadDocument,
  items: readonly IdentifierItem[],
): Finding[] {
  const seen = new Set<string>();
  const findings: Finding[] = [];
  for (const { place, text } of items) {
    const identifier = parseIdentifier(text);
    let code: ErrorCode | undefined;
    if (identifier === undefined) {
      code = "CYX_CON_ID_INVALID";
    } else if (seen.has(identifier.text)) {
      code = "CYX_CON_ID_REPEATED";
    } else {
      seen.add(identifier.text);
    }
    if (code !== undefined) {
      findings.push({ code, place, position: document.positionOf(place), accepted: [] });
    }
  }
  return findings;
}
