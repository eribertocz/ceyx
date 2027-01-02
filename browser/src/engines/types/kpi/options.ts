/**
 * The options of a KPI card and their defaults (CON-38.6, CON-38.9): with none touched, the card is
 * the finished work (UXQ-3.4).
 */

/** How the trend is drawn. */
export type TrendStyle = "line" | "area" | "bars";

/** The surface a panel is drawn on (KPI-2.2). */
export type Background = "plain" | "highlighted";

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
  /** The surface of the whole panel. */
  readonly background: Background;
  /** How the trend is drawn. */
  readonly trendStyle: TrendStyle;
  /**
   * Whether the trends of a grid share their scale; when nobody said, the members of one metric share
   * it and different metrics have their own (KPI-1.11).
   */
  readonly trendScale?: TrendScale;
  /** Whether the trend has the marks of its lowest and its highest, each with its figure. */
  readonly showsTrendMarks: boolean;
  /** Whether the description is on the card, and not only in its detail window (KPI-1.23). */
  readonly showsDescription: boolean;
  /** Whether the card shows "Data as of". */
  readonly showsDataAsOf: boolean;
  /** The parts that hide, in the order they go. */
  readonly hideOrder: readonly HidingPart[];
}

/** The options nobody touched. */
export const DEFAULT_OPTIONS: KpiOptions = {
  background: "plain",
  trendStyle: "line",
  showsTrendMarks: false,
  showsDescription: false,
  showsDataAsOf: false,
  hideOrder: HIDE_ORDER,
};
