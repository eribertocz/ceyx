/**
 * The exact value of every figure a card rounds (KPI-1.22, PRI-3): the rows of its detail window,
 * which shows on the pointer and on the focus. Where a name does not fit, the row has it whole.
 */
import type { Writing } from "../../../design_layer";
import type { DetailRow } from "../../panel/DetailWindow.svelte";
import { wordsOf, type ShownFigure } from "./figures";
import type { ShownCard, ShownNamed } from "./shown";

/** The exact text of `figure`. */
export function exactTextOf({ exact, whole }: ShownFigure): string {
  return exact ?? whole.text;
}

/** The row of a figure when it is rounded, or when the card shows it in its short form. */
function rowOf(name: string, figure: ShownFigure, isAsked: boolean): readonly DetailRow[] {
  return isAsked || figure.exact !== undefined ? [{ name, value: exactTextOf(figure) }] : [];
}

/**
 * The rows of the comparisons of `card`: each change the card rounds, and always what it is compared with,
 * with the dates its name stands for (KPI-1.10), which the card shows only when its author asked.
 */
function comparisonRows({ comparisons }: ShownCard, writing: Writing): readonly DetailRow[] {
  return comparisons.flatMap((comparison) => {
    if (comparison.kind === "missing") {
      return [];
    }
    const { label, ranges, changes, value, compared, exactDates } = comparison;
    const exact = [...changes, ...(value === undefined ? [] : [value])].flatMap(
      (figure) => figure.exact ?? [],
    );
    const own = compared === undefined ? undefined : exactTextOf(compared);
    return [
      ...exact.filter((text) => text !== own).map((text) => ({ name: label, value: text })),
      { name: label, ranges, value: own ?? wordsOf(writing, "kpi.no_value"), note: exactDates },
    ];
  });
}

/** The rows of the figures with a name of `card`: all of them when a name is cut. */
function namedRows({ secondary, ranking }: ShownCard, isCut: boolean): readonly DetailRow[] {
  const members = ranking?.kind === "drawn" ? ranking.members : [];
  return [...secondary, ...members].flatMap(({ name, figure }: ShownNamed) =>
    figure === undefined ? [] : rowOf(name, figure, isCut),
  );
}

/** The rows of the target of `card`. */
function targetRows({ target }: ShownCard, writing: Writing): readonly DetailRow[] {
  if (target?.kind !== "drawn") {
    return [];
  }
  const name = wordsOf(writing, "kpi.vs.target");
  const note = target.isOfAuthor ? wordsOf(writing, "kpi.target.author") : undefined;
  return [
    ...(target.exact === undefined ? [] : [{ name, value: target.exact }]),
    { name, value: exactTextOf(target.value), note },
  ];
}

/** What of a card does not show its whole. */
export interface Shortened {
  /** Whether its value is in its short form. */
  readonly isShort: boolean;
  /** Whether one of its names is cut. */
  readonly isCut: boolean;
}

/** The rows of the detail window of `card`; none when it shows all of them whole. */
export function detailRows(
  card: ShownCard,
  { isShort, isCut }: Shortened,
  writing: Writing,
): readonly DetailRow[] {
  const { title, value } = card;
  return [
    ...(value.kind === "figure" ? rowOf(title, value.figure, isShort || isCut) : []),
    ...comparisonRows(card, writing),
    ...targetRows(card, writing),
    ...namedRows(card, isCut),
  ];
}
