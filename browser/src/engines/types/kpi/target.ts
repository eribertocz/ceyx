/**
 * The target of a card (KPI-2.1): how much of it the value is, drawn as a bar and written so that its
 * rounding never says it was reached when it was not (KPI-1.21). A constant whose unit is no longer
 * that of the value is not drawn, and the card says so (KPI-1.5).
 */
import type { FormatRule } from "../../../chart_format";
import {
  PERCENT,
  absoluteOf,
  writeNumber,
  writeRange,
  type Decimal,
  type Writing,
  type WrittenNumber,
} from "../../../design_layer";
import type { KpiFigure, KpiTarget } from "./card";
import { exactOf } from "./comparison";
import { shownFigure, shownPercentage, wordsOf, type ShownFigure } from "./figures";
import { boundsOn } from "./status";

/** The target of a card as it is shown. */
export type ShownTarget =
  /** Its unit is no longer that of the value: it is said, and not drawn. */
  | { readonly kind: "other_unit" }
  | {
      readonly kind: "drawn";
      /** The target. */
      readonly value: ShownFigure;
      /** How much of it the value is; none when it was not calculated. */
      readonly percentage?: WrittenNumber;
      /** The exact percentage, when the text rounds it. */
      readonly exact?: string;
      /** The part of the bar that is full, from 0 to 1. */
      readonly part: number;
      /** Whether it is a constant of the author. */
      readonly isOfAuthor: boolean;
      /** The dates the value covers, when its period is in progress. */
      readonly inProgress?: string;
    };

/** All of a target, in percent. */
const WHOLE: Decimal = { digits: 100n, scale: 0 };

/** The part of the bar that is full for `percentage`: drawing only, never shown as a figure. */
function partOf(percentage: Decimal | undefined): number {
  if (percentage === undefined || percentage.digits < 0n) {
    return 0;
  }
  const { digits, scale } = absoluteOf(percentage);
  return Math.min(1, Number(digits) / 10 ** (scale + 2));
}

/** The figure of the target, or none when it has no value. */
function figureOf(
  { value }: KpiTarget,
  of: Omit<KpiFigure, "figure">,
): { exact: Decimal; form: Omit<KpiFigure, "figure"> } | undefined {
  if (value.kind === "author") {
    return { exact: value.constant, form: of };
  }
  const { exact } = value.figure.figure;
  return exact === undefined ? undefined : { exact, form: value.figure };
}

/** The target `target` of a card whose value is written as `of`, as the card shows it. */
export function shownTarget(
  target: KpiTarget,
  of: Omit<KpiFigure, "figure">,
  rules: readonly FormatRule[],
  writing: Writing,
): ShownTarget | undefined {
  const { value, inProgress } = target;
  if (value.kind === "author" && value.unit !== of.unit) {
    return { kind: "other_unit" };
  }
  const figure = figureOf(target, of);
  if (figure === undefined) {
    return undefined;
  }
  const exact = exactOf(target.percentage);
  const bounds = [WHOLE, ...boundsOn(rules, "percent_of_target")];
  const percentage = exact && shownPercentage(exact, writing, { bounds });
  const whole =
    exact &&
    writeNumber(exact, writing, { unit: PERCENT, decimals: exact.scale, isTrimmed: true }).text;
  return {
    kind: "drawn",
    value: shownFigure(figure.exact, figure.form, writing),
    ...(percentage === undefined ? {} : { percentage }),
    ...(whole === undefined || whole === percentage?.text ? {} : { exact: whole }),
    part: partOf(exact),
    isOfAuthor: value.kind === "author",
    ...(inProgress === undefined
      ? {}
      : { inProgress: writeRange(inProgress, "without_years", writing) }),
  };
}

/** What the target says of its percentage: "96.2 % of the target". */
export function targetText(percentage: WrittenNumber, writing: Writing): string {
  return wordsOf(writing, "kpi.target", { percentage: percentage.text });
}
