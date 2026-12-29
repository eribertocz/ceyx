/**
 * The options of a KPI card and their defaults (CON-38.6, CON-38.9): with none touched, the card is
 * the finished work (UXQ-3.4).
 */

/** How the trend is drawn. */
export type TrendStyle = "line" | "area" | "bars";

/** Whether the trends of a grid share their scale (KPI-1.11). */
export type TrendScale = "shared" | "own";

/** The parts that may hide, in the default order: the first goes first (KPI-1.12). */
export const HIDE_ORDER = [
  "note",
  "ranking",
  "secondary",
  "description",
  "marks",
  "status_text",
  "comparison_3",
  "comparison_2",
  "trend",
  "icon",
  "target_bar",
  "comparison_1",
  "title",
] as const;

/** A part of the card that may hide. */
export type HidingPart = (typeof HIDE_ORDER)[number];

/** The options of a KPI card that change what is drawn. */
export interface KpiOptions {
  /** How the trend is drawn. */
  readonly trendStyle: TrendStyle;
  /** Whether the trends of a grid share their scale. */
  readonly trendScale: TrendScale;
  /** Whether the card shows "Data as of". */
  readonly showsDataAsOf: boolean;
  /** The parts that hide, in the order they go. */
  readonly hideOrder: readonly HidingPart[];
}

/** The options nobody touched. */
export const DEFAULT_OPTIONS: KpiOptions = {
  trendStyle: "line",
  trendScale: "shared",
  showsDataAsOf: false,
  hideOrder: HIDE_ORDER,
};
