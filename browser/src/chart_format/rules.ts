/**
 * The rules by which an author gives a figure a status (`format_rules`, CON-3.9): ranges read on its
 * exact value, never on the rounded one, `from` included and `to` not (KPI-1.21).
 */
import { compareDecimals, type Decimal } from "../design_layer";

/** A status of a figure (CON-3.9). */
export type Status = "good" | "warning" | "bad" | "neutral";

/** What a rule reads: the value, its percentage of the target, or its change. */
export type RuleSubject = "value" | "percent_of_target" | "change";

/** A rule of the author. */
export interface FormatRule {
  /** What it reads. */
  readonly on: RuleSubject;
  /** The least it holds for; none when it has no lower bound. */
  readonly from?: Decimal;
  /** What it stops before; none when it has no upper bound. */
  readonly to?: Decimal;
  /** The status it gives. */
  readonly status: Status;
  /** What the author wrote for it. */
  readonly text?: string;
  /** The icon the author chose, by its name. */
  readonly icon?: string;
  /** The unit its bounds were typed in, when it reads the value (CON-3.10). */
  readonly unit?: string;
}

/** Whether `rule` holds for `exact`. */
function holds({ from, to }: FormatRule, exact: Decimal): boolean {
  const isFrom = from === undefined || compareDecimals(exact, from) >= 0;
  return isFrom && (to === undefined || compareDecimals(exact, to) < 0);
}

/** The first of `rules` that holds for `exact`. */
export function ruleFor(rules: readonly FormatRule[], exact: Decimal): FormatRule | undefined {
  return rules.find((rule) => holds(rule, exact));
}

/** The bounds of `rules`, which no rounding crosses (KPI-1.21). */
export function boundsOf(rules: readonly FormatRule[]): readonly Decimal[] {
  return rules.flatMap(({ from, to }) => [from, to].filter((bound) => bound !== undefined));
}
