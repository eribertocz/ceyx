/**
 * The decimals a figure is shown with, so that its rounding says nothing its exact value does not
 * (KPI-1.21): never on the other side of a bound, and never zero for what is not.
 */
import { compareDecimals, rounded, signOf, type Decimal } from "./decimal";

/** What the rounding of a figure keeps. */
export interface Kept {
  /** The bounds it never crosses; what is equal to one is over it, as `from` is included (CON-3.9). */
  readonly bounds?: readonly Decimal[];
  /** Whether a figure that is not zero is never shown as zero: a change has a direction. */
  readonly keepsItsSign?: boolean;
}

/** Whether `one` and `other` are on the same side of `bound`. */
function isOneSide(one: Decimal, other: Decimal, bound: Decimal): boolean {
  return compareDecimals(one, bound) >= 0 === compareDecimals(other, bound) >= 0;
}

/** The decimals `value` needs, `decimals` or the fewest over them, to keep what `kept` says. */
export function decimalsThatKeep(value: Decimal, decimals: number, kept: Kept): number {
  const { bounds = [], keepsItsSign = false } = kept;
  for (let used = decimals; used < value.scale; used += 1) {
    const shown = rounded(value, used);
    const hasItsSign = !keepsItsSign || signOf(shown) === signOf(value);
    if (hasItsSign && bounds.every((bound) => isOneSide(value, shown, bound))) {
      return used;
    }
  }
  return Math.max(decimals, value.scale);
}
