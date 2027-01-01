/**
 * What a KPI card is given (KPI-2.1): its parts, each with the figures whose receipt was verified
 * (PRI-4). The card asks nothing and calculates nothing: a difference and a percentage come from the
 * Ceyx server (PRI-2, CON-10.6), or the reason why there is none.
 */
import type { Answered, FormatRule, VerifiedFigure } from "../../../chart_format";
import type { DateLevel, DateRange, Decimal, ShortForm } from "../../../design_layer";

/** A figure of the card, and how its author has it written (CON-3.9). */
export interface KpiFigure {
  /** The figure. */
  readonly figure: VerifiedFigure;
  /** Its unit, as the catalog of the model gives it. */
  readonly unit?: string;
  /** The decimals the author chose; those of its type when absent (DSG-4.5). */
  readonly decimals?: number;
  /** The short form the author chose. */
  readonly short?: ShortForm;
}

/** Why the server calculated no difference or no percentage (CON-10.6). */
export type NotComputed = "no_basis" | "negative_base" | "overflow";

/** A figure the server calculated, or why it did not. */
export type Calculated = VerifiedFigure | NotComputed;

/** What a comparison is made against (KPI-1.10). */
export type Against =
  | { readonly kind: "previous_period" }
  | { readonly kind: "last_year" }
  | { readonly kind: "target" }
  | { readonly kind: "metric"; readonly name: string };

/** What an author shows of a comparison (CON-3.20). */
export type ComparisonShow = "value" | "difference" | "percent_difference" | "percent_of";

/** Which way of a change is good (KPI-1.24). */
export type Direction = "up_is_good" | "down_is_good" | "neutral";

/** The change of a comparison (KPI-1.2). */
export type Change =
  /** Its period is in progress and nothing of the model makes the two alike: there is no change. */
  | { readonly kind: "in_progress" }
  | {
      readonly kind: "calculated";
      readonly difference: Calculated;
      readonly percentage: Calculated;
      /** The percentage of the value over what it is compared with. */
      readonly percentOf?: Calculated;
      /** The two ranges, when a metric to date of the model made them alike. */
      readonly toDate?: { readonly now: DateRange; readonly before: DateRange };
    };

/** What a comparison answered. */
export interface Compared {
  /** The value it is compared with. */
  readonly value: KpiFigure;
  /** The dates of that value, when it has them. */
  readonly range?: DateRange;
  /** The change. */
  readonly change: Change;
}

/** A comparison (KPI-1.24). */
export interface KpiComparison {
  /** What it is made against. */
  readonly against: Against;
  /** What the author shows of it. */
  readonly show: readonly ComparisonShow[];
  /** Which way of its change is good. */
  readonly direction: Direction;
  /** What it answered. */
  readonly answer: Answered<Compared>;
}

/** The target of the card (KPI-2.1). */
export interface KpiTarget {
  /** What it is: a figure of the model, or a constant of the author with the unit it was typed in. */
  readonly value:
    | { readonly kind: "metric"; readonly figure: KpiFigure }
    | { readonly kind: "author"; readonly constant: Decimal; readonly unit?: string };
  /** The percentage of the target the value is. */
  readonly percentage: Calculated;
  /** The dates the value covers, when its period is in progress (KPI-1.2). */
  readonly inProgress?: DateRange;
}

/** A period of the trend. */
export interface TrendPoint {
  /** Its first and its last day. */
  readonly range: DateRange;
  /** Its figure. */
  readonly figure: VerifiedFigure;
  /** Whether it is in progress (KPI-1.8). */
  readonly isInProgress: boolean;
}

/** The trend of the card: the last periods of its value, the oldest first (KPI-1.20). */
export interface KpiTrend {
  /** Its date level. */
  readonly level: DateLevel;
  /** Its periods, each with its place even without a value. */
  readonly points: readonly TrendPoint[];
}

/** A figure with a name: a secondary value, or a member of the ranking. */
export interface NamedFigure {
  /** Its name, as the model or the data gives it. */
  readonly name: string;
  /** Its figure. */
  readonly value: KpiFigure;
}

/** A secondary value (KPI-2.1). */
export interface KpiSecondary {
  /** The name of its metric. */
  readonly name: string;
  /** What it answered. */
  readonly answer: Answered<KpiFigure>;
}

/** A KPI card: only its title and its value are always there. */
export interface KpiCard {
  /** What tells it from the others of its grid. */
  readonly id: string;
  /** Its title: the name of its metric, or the author's (KPI-1.23). */
  readonly title: string;
  /** Its description, that of its metric or the author's (KPI-1.23). */
  readonly description?: string;
  /** The icon the author chose, by its name. */
  readonly icon?: string;
  /** Its value. */
  readonly value: Answered<KpiFigure>;
  /** The dates of its value, when it has them. */
  readonly range?: DateRange;
  /** Its comparisons, at most three. */
  readonly comparisons?: readonly KpiComparison[];
  /** Its target. */
  readonly target?: Answered<KpiTarget>;
  /** Its trend. */
  readonly trend?: Answered<KpiTrend>;
  /** The rules of its status, in the order they are read. */
  readonly rules?: readonly FormatRule[];
  /** Its secondary values, at most three. */
  readonly secondary?: readonly KpiSecondary[];
  /** The first members of a field by the value, at most three. */
  readonly ranking?: Answered<readonly NamedFigure[]>;
  /** The note of the author. */
  readonly note?: string;
  /** The moment of its data, in the time zone of the session. */
  readonly dataAsOf?: { readonly instant: string; readonly timeZone: string };
}

/** What a panel of the type is given: one card, or those of a grid (KPI-1.13). */
export interface KpiData {
  /** The title of a grid; a card alone has its own. */
  readonly title?: string;
  /** Its cards, in their order; at least one. */
  readonly cards: readonly [KpiCard, ...KpiCard[]];
  /** Whether its cards are one metric repeated per member, and not several metrics. */
  readonly isPerMember?: boolean;
}
