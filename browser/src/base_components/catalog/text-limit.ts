/**
 * The limit of a Text field (DSG-10.3): it is said under the field once 90 % of it is reached.
 */

/** The share of the limit from which it is said. */
const SAID_FROM = 0.9;

/** Whether the limit `limit` is said under a field holding `count` characters. */
export function limitIsSaid(count: number, limit: number): boolean {
  return count >= limit * SAID_FROM;
}

/** The number of characters of `text`, as a person counts them: one per code point. */
export function characterCount(text: string): number {
  return Array.from(text).length;
}
