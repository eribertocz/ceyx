/**
 * The findings of one document, sorted, without repeats and capped (CON-1.19).
 */

import type { Finding } from "./finding";

/** The most findings one answer carries (CON-1.19). */
const MAXIMUM_FINDINGS = 100;

/** The findings of one document, in order, and how many were left out. */
export interface Findings {
  /** The findings kept, in order: at most 100. */
  readonly items: readonly Finding[];
  /** How many findings were left out after dropping repeats: 0 when 100 or fewer. */
  readonly omitted: number;
}

/**
 * The findings of `findings`: sorted by position, then by the text of the code, then by the
 * text of the place; a finding equal in code and place to one before it is dropped; the first
 * 100 are kept and the rest counted (CON-1.19).
 */
export function findingsFrom(findings: Iterable<Finding>): Findings {
  const sorted = [...findings].sort(
    (left, right) =>
      left.position.compare(right.position) ||
      compareTexts(left.code, right.code) ||
      compareTexts(left.place.text, right.place.text),
  );
  const seen = new Set<string>();
  const unique = sorted.filter((finding) => {
    const key = `${finding.code} ${finding.place.text}`;
    if (seen.has(key)) {
      return false;
    }
    seen.add(key);
    return true;
  });
  return {
    items: unique.slice(0, MAXIMUM_FINDINGS),
    omitted: Math.max(0, unique.length - MAXIMUM_FINDINGS),
  };
}

/** The order of two texts as sequences of UTF-16 code units. */
function compareTexts(left: string, right: string): number {
  if (left === right) {
    return 0;
  }
  return left < right ? -1 : 1;
}
