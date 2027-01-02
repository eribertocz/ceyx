/**
 * What the trend of a card says (KPI-1.8, KPI-1.20, KPI-2.1): its periods with their figures, the
 * lowest, the highest and the latest of them, and how many there are. Its drawing is `sparkline.ts`.
 */
import {
  PERCENT,
  compareDecimals,
  writePeriod,
  type Decimal,
  type Writing,
} from "../../../design_layer";
import type { KpiFigure, KpiTrend } from "./card";
import { shownFigure, wordsOf, type ShownFigure } from "./figures";

/** A period of the trend as it is shown. */
export interface ShownPoint {
  /** The name of its period. */
  readonly period: string;
  /** Its exact value; none when it has none. */
  readonly exact?: Decimal;
  /** Its value; none when it has none. */
  readonly value?: ShownFigure;
  /** Its value as its mark says it: short, and without a unit the value of the card has said. */
  readonly mark?: string;
  /** Whether it is in progress. */
  readonly isInProgress: boolean;
}

/** The marks of a trend, each the place of its point. */
export interface TrendMarks {
  /** The lowest, the first of them when there are several. */
  readonly lowest: number;
  /** The highest, the first of them when there are several. */
  readonly highest: number;
  /** The latest that has a value. */
  readonly last: number;
}

/** The trend of a card as it is shown. */
export interface ShownTrend {
  /** What it covers: "last 12 months". */
  readonly caption: string;
  /** Its periods. */
  readonly points: readonly ShownPoint[];
  /** Its marks; none when no period has a value. */
  readonly marks?: TrendMarks;
}

/** The place of the first point whose value `isBefore` every other. */
function placeOf(
  points: readonly ShownPoint[],
  isBefore: (one: Decimal, other: Decimal) => boolean,
): number {
  let found = -1;
  points.forEach(({ exact }, place) => {
    const best = points[found]?.exact;
    if (exact !== undefined && (best === undefined || isBefore(exact, best))) {
      found = place;
    }
  });
  return found;
}

/** The marks of `points`; none when none has a value. */
function marksOf(points: readonly ShownPoint[]): TrendMarks | undefined {
  const last = points.findLastIndex(({ exact }) => exact !== undefined);
  return last < 0
    ? undefined
    : {
        lowest: placeOf(points, (one, other) => compareDecimals(one, other) < 0),
        highest: placeOf(points, (one, other) => compareDecimals(one, other) > 0),
        last,
      };
}

/** The count of the periods of `trend`, as a message takes it. */
export function periodsOf({ level, points }: KpiTrend, writing: Writing) {
  const count = points.length;
  return { period: level, count: { count, shown: writing.numbers().format(count) } };
}

/** What the mark of `exact` says; a percentage keeps its sign, which is part of how it is read. */
function markOf(exact: Decimal, { unit, ...form }: Omit<KpiFigure, "figure">, writing: Writing) {
  const own = unit === PERCENT ? { ...form, unit: PERCENT } : form;
  const { short, whole } = shownFigure(exact, own, writing);
  return (short ?? whole).text;
}

/** The trend `trend` of a card whose value is written as `of`, as the card shows it. */
export function shownTrend(
  trend: KpiTrend,
  of: Omit<KpiFigure, "figure">,
  writing: Writing,
): ShownTrend {
  // Each text is written when it is asked: a trend of 60 periods shows a few of them.
  const points = trend.points.map(({ range, figure: { exact }, isInProgress }): ShownPoint => {
    const named = {
      isInProgress,
      get period() {
        return writePeriod(range, trend.level, writing);
      },
    };
    return exact === undefined
      ? named
      : {
          isInProgress,
          exact,
          get period() {
            return named.period;
          },
          get value() {
            return shownFigure(exact, of, writing);
          },
          get mark() {
            return markOf(exact, of, writing);
          },
        };
  });
  const marks = marksOf(points);
  return {
    caption: wordsOf(writing, "kpi.trend.range", periodsOf(trend, writing)),
    points,
    ...(marks === undefined ? {} : { marks }),
  };
}
