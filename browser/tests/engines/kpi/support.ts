/**
 * What the tests of the KPI card share: figures of invented answers that were verified, and the
 * card as it is shown and read in a language.
 */
import { verifiedFigure, type VerifiedFigure } from "../../../src/chart_format";
import { Writing, decimalOf, type Decimal } from "../../../src/design_layer";
import type { KpiCard } from "../../../src/engines/types/kpi/card";
import { readCard, type ReadCard } from "../../../src/engines/types/kpi/sentence";
import { shownCard, type ShownCard } from "../../../src/engines/types/kpi/shown";
import type { SheetInput } from "../../../src/engines/sheet";
import { catalogOf } from "../../../src/texts";

/** The figure `exact`, as Receipt gives it once its answer was verified. */
export function figure(exact: string | null): VerifiedFigure {
  const made = verifiedFigure(exact);
  if (made === undefined) {
    throw new Error(`${String(exact)} is not a figure`);
  }
  return made;
}

/** The decimal `text`. */
export function decimal(text: string): Decimal {
  const value = decimalOf(text);
  if (value === undefined) {
    throw new Error(`${text} is not a decimal`);
  }
  return value;
}

/** The invented data of the tests, in each language. */
export const IN_ENGLISH: SheetInput = { figure, language: "en" };
export const IN_SPANISH: SheetInput = { figure, language: "es" };

export const ENGLISH = new Writing(catalogOf("en"), "en-GB");
export const SPANISH = new Writing(catalogOf("es"), "es-ES");

/** `text` with plain spaces, and none around a dash. */
export function plain(text: string): string {
  return text.replaceAll(/\s*–\s*/gu, "–").replaceAll(/\s/gu, " ");
}

/** `card` as it is shown. */
export function shown(card: KpiCard, writing = ENGLISH, showsDataAsOf = false): ShownCard {
  return shownCard(card, { showsDataAsOf }, writing);
}

/** What a screen reader reads of `card`, with plain spaces. */
export function read(card: KpiCard, writing = ENGLISH, showsDataAsOf = false): ReadCard {
  const trend = card.trend?.ok === true ? card.trend.part : undefined;
  const { sentence, after } = readCard(shown(card, writing, showsDataAsOf), trend, writing);
  return { sentence: plain(sentence), after: after.map(plain) };
}
