/**
 * A figure whose receipt was verified (PRI-4, RCT-2): the only form in which a component takes one.
 * The module Receipt alone makes them, once an answer says it was verified; `boundaries` fails when
 * another module does. Nothing of a figure shows when it is printed (ENG-3.10).
 */
import { decimalOf, type Decimal } from "../design_layer";

/** A figure with a verified receipt: an exact decimal, or "no value" (KPI-1.7). */
export class VerifiedFigure {
  readonly #exact: Decimal | undefined;

  private constructor(exact: Decimal | undefined) {
    this.#exact = exact;
  }

  /** The figure `exact` of an answer that was verified: for the module Receipt alone. */
  static ofReceipt(exact: Decimal | undefined): VerifiedFigure {
    return new VerifiedFigure(exact);
  }

  /** Its exact value; none when the query answered that there is no value. */
  get exact(): Decimal | undefined {
    return this.#exact;
  }
}

/**
 * The figure the text `exact` writes, a cell of an answer that was verified, or the one that says
 * "no value"; none when the text is not a number. For the module Receipt alone.
 */
export function verifiedFigure(exact: string | null): VerifiedFigure | undefined {
  if (exact === null) {
    return VerifiedFigure.ofReceipt(undefined);
  }
  const decimal = decimalOf(exact);
  return decimal === undefined ? undefined : VerifiedFigure.ofReceipt(decimal);
}
