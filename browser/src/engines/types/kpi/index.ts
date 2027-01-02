/**
 * The KPI card (KPI-1, KPI-2): how it is drawn, its options, its texts and its sheet, in this folder
 * and nowhere else (UXQ-3.5).
 */
export type {
  Against,
  Calculated,
  Change,
  Compared,
  ComparisonShow,
  Direction,
  KpiCard,
  KpiComparison,
  KpiData,
  KpiFigure,
  KpiSecondary,
  KpiTarget,
  KpiTrend,
  NamedFigure,
  NotComputed,
  TrendPoint,
} from "./card";
export { default as Panel } from "./KpiPanel.svelte";
export {
  DEFAULT_OPTIONS,
  HIDE_ORDER,
  type HidingPart,
  type KpiOptions,
  type TrendScale,
  type TrendStyle,
} from "./options";
