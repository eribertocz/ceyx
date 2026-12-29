/**
 * The scales of the trends of a grid (KPI-1.11): one for the cards of each unit, or its own for each.
 * A scale is never shared between units, which have nothing to compare.
 */
import { extentOf, type Extent } from "../../own/sparkline";
import type { KpiCard } from "./card";
import type { TrendScale } from "./options";
import { numberOf } from "./shown";

/** The unit of `card`, and the values of its trend. */
function seriesOf({ value, trend }: KpiCard) {
  const unit = value.ok ? value.part.unit : undefined;
  const points = trend?.ok === true ? trend.part.points : [];
  const periods = points.map(({ figure: { exact }, isInProgress }) => ({
    value: exact && numberOf(exact),
    isInProgress,
  }));
  return { unit, periods };
}

/** The scale of the trend of each of `cards`; none for one that has its own. */
export function sharedExtents(
  cards: readonly KpiCard[],
  scale: TrendScale,
): readonly (Extent | undefined)[] {
  if (scale === "own" || cards.length < 2) {
    return cards.map(() => undefined);
  }
  const series = cards.map(seriesOf);
  return series.map(({ unit }) =>
    extentOf(series.filter((other) => other.unit === unit).flatMap(({ periods }) => periods)),
  );
}
