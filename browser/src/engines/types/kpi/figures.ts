/**
 * How the figures of a card are written (DSG-4.5, KPI-1.6, KPI-1.21): each whole, in its short form
 * for when it does not fit, and exact, for the pointer and the focus (KPI-1.22).
 */
import {
  PERCENT,
  shortFormOf,
  writeNumber,
  type Decimal,
  type NumberForm,
  type Writing,
  type WrittenNumber,
} from "../../../design_layer";
import { formatText, type MessageArguments, type TextKey } from "../../../texts";
import type { KpiFigure } from "./card";

/** A figure as the card shows it. */
export interface ShownFigure {
  /** As the author has it written. */
  readonly whole: WrittenNumber;
  /** Its short form, for when the whole does not fit; none under a thousand. */
  readonly short?: WrittenNumber;
  /** Its exact value, when what is shown is not it. */
  readonly exact?: string;
}

/** What the rounding of a figure keeps, beside its bounds. */
type Keeping = Pick<NumberForm, "bounds" | "keepsItsSign">;

/** The text of `key` in the interface language. */
export function wordsOf({ catalog }: Writing, key: TextKey, given: MessageArguments = {}): string {
  const outcome = formatText(catalog, key, given);
  return outcome.ok ? outcome.text : key;
}

/** `texts` one after another, as one text of the interface language (ENG-3.17). */
export function besideEachOther({ catalog }: Writing, texts: readonly string[]): string {
  const list = new Intl.ListFormat(catalog.pluralLanguage, { type: "unit", style: "narrow" });
  return list.format(texts);
}

/** The decimals of a short form nobody chose, and of a percentage of Ceyx, at most. */
const FEW_DECIMALS = 1;

/** The exact value `exact`, whole, with its unit. */
function exactText(exact: Decimal, unit: string | undefined, writing: Writing): string {
  return writeNumber(exact, writing, { decimals: exact.scale, unit }).text;
}

/** `exact`, the value of `figure`, as the card shows it, its rounding keeping what `kept` says. */
export function shownFigure(
  exact: Decimal,
  { unit, decimals = exact.scale, short }: Omit<KpiFigure, "figure">,
  writing: Writing,
  kept: Keeping = {},
): ShownFigure {
  const whole = writeNumber(exact, writing, { ...kept, unit, decimals, short });
  const own = short === undefined ? shortFormOf(exact) : undefined;
  const written = exactText(exact, unit, writing);
  return {
    whole,
    ...(own === undefined
      ? {}
      : {
          short: writeNumber(exact, writing, {
            ...kept,
            unit,
            decimals: FEW_DECIMALS,
            short: own,
            isTrimmed: true,
          }),
        }),
    ...(written === whole.text ? {} : { exact: written }),
  };
}

/** The percentage `exact` the server calculated, with few decimals and what `kept` needs. */
export function shownPercentage(
  exact: Decimal,
  writing: Writing,
  kept: Keeping & Pick<NumberForm, "isSigned"> = {},
): WrittenNumber {
  return writeNumber(exact, writing, {
    ...kept,
    unit: PERCENT,
    decimals: FEW_DECIMALS,
    isTrimmed: true,
  });
}
