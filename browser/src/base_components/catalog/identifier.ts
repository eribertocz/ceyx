/**
 * An identifier for machines as a person reads it (DSG-11.6): its first 8 characters, after the
 * name of its algorithm when it has one (`d4d4d4d4` of `sha256:d4d4…`).
 */

/** How many characters of an identifier are in sight. */
const SHOWN = 8;

/** The characters of `identifier` in sight. */
export function shortIdentifier(identifier: string): string {
  const algorithm = /^[a-z][a-z0-9-]*:/u.exec(identifier)?.[0] ?? "";
  return identifier.slice(algorithm.length, algorithm.length + SHOWN);
}
