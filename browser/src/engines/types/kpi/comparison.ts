/**
 * What a comparison of a card says (KPI-1.2 to KPI-1.4, KPI-1.10, KPI-1.24): its change with its
 * sign, its icon and its color, or why it has none, and what it is compared with. Like with like: a
 * comparison in progress has no change to show, whatever the author asked.
 */
import type { PanelFailure } from "../../../chart_format";
import {
  PERCENT,
  signOf,
  wholePeriod,
  writeNumber,
  writeRange,
  type DateRange,
  type Decimal,
  type Writing,
  type WrittenNumber,
} from "../../../design_layer";
import type { TextKey } from "../../../texts";
import type { Against, Calculated, Compared, KpiComparison, KpiFigure, NotComputed } from "./card";
import {
  besideEachOther,
  shownFigure,
  shownPercentage,
  wordsOf,
  type ShownFigure,
} from "./figures";

/** Which way a change went. */
export type Way = "up" | "down" | "other";

/** The color of a change, by its direction and by which one is good (KPI-1.24). */
export type Tone = "positive" | "negative" | "neutral";

/** A change as the card shows it, always with its sign and an icon. */
export interface ShownChange {
  /** Which way it went. */
  readonly way: Way;
  /** Its color. */
  readonly tone: Tone;
  /** Its text, with its sign. */
  readonly text: string;
  /** Its text without its sign, for where words say which way it went. */
  readonly unsigned: string;
  /** Its exact value, when the text rounds it. */
  readonly exact?: string;
}

/** What a comparison could not calculate, said and never hidden. */
export interface Doubt {
  /** Which one it is. */
  readonly kind: NotComputed | "in_progress";
  /** Its text. */
  readonly text: string;
}

/** A comparison as the card shows it. */
export type ShownComparison =
  | { readonly kind: "missing"; readonly failure: PanelFailure }
  | {
      readonly kind: "answered";
      /** What it is compared with, and the dates of that. */
      readonly label: string;
      /** The two parts of the label, the dates in one piece; one that has its own words has no dates. */
      readonly name: string;
      readonly dates?: string;
      /** The ranges its label has, in their order: none breaks in two lines. */
      readonly ranges?: readonly string[];
      /** The dates its name stands for, when it is that of a whole period (KPI-1.10). */
      readonly exactDates?: string;
      /** The value it is compared with, whether the card shows it or not; none when it has none. */
      readonly compared?: ShownFigure;
      /** Its changes, the one the sentence reads first. */
      readonly changes: readonly ShownChange[];
      /** Why it has no change, or not the one asked. */
      readonly doubt?: Doubt;
      /** The value it is compared with, or its percentage of it, when it is shown. */
      readonly value?: ShownFigure;
    };

/** The label of each comparison that has one of its own (KPI-1.10). */
const LABELS: Readonly<Record<Exclude<Against["kind"], "metric">, TextKey>> = {
  previous_period: "kpi.vs.previous_period",
  last_year: "kpi.vs.last_year",
  target: "kpi.vs.target",
};

/** The text of each doubt. */
export const DOUBTS: Readonly<Record<Doubt["kind"], TextKey>> = {
  no_basis: "kpi.no_basis",
  negative_base: "kpi.negative_base",
  overflow: "kpi.overflow",
  in_progress: "kpi.in_progress",
};

/** The year `range` starts in and the one it ends in. */
function yearsOf({ from, to }: DateRange): string {
  return `${from.slice(0, 4)} ${to.slice(0, 4)}`;
}

/** Whether two ranges are told apart only with their years. */
function needYears(one: DateRange | undefined, other: DateRange): boolean {
  return one === undefined || yearsOf(one) !== yearsOf(other);
}

/** What `against` is called, before its dates. */
function nameOf(against: Against, writing: Writing): string {
  return against.kind === "metric"
    ? wordsOf(writing, "kpi.vs.metric", { name: against.name })
    : wordsOf(writing, LABELS[against.kind]);
}

/** The label of a comparison against `against` whose value covers `now` (KPI-1.2, KPI-1.10). */
function labelOf(
  against: Against,
  { change, range }: Compared,
  now: DateRange | undefined,
  writing: Writing,
): Pick<
  Extract<ShownComparison, { readonly kind: "answered" }>,
  "label" | "name" | "dates" | "ranges" | "exactDates"
> {
  const write = (dates: DateRange, beside: DateRange | undefined): string =>
    writeRange(dates, needYears(beside, dates) ? "with_years" : "without_years", writing);
  if (change.kind === "calculated" && change.toDate !== undefined) {
    const { now: current, before } = change.toDate;
    // The text names its second range `then`, which no object of its own may have.
    const ranges = new Map([["now", write(current, before)]]).set("then", write(before, current));
    const label = wordsOf(writing, "kpi.vs.ranges", Object.fromEntries(ranges));
    return { label, name: label, ranges: [...ranges.values()] };
  }
  const name = nameOf(against, writing);
  if (range === undefined) {
    return { label: name, name };
  }
  const dates = write(range, now);
  // Only a comparison by moved dates is called by its dates: a target or a metric has its name.
  const isMoved = against.kind === "previous_period" || against.kind === "last_year";
  const period = isMoved ? wholePeriod(range, now, writing) : undefined;
  if (period !== undefined) {
    const label = wordsOf(writing, "kpi.vs.period", { period });
    return { label, name: label, exactDates: writeRange(range, "with_years", writing) };
  }
  return { label: besideEachOther(writing, [name, dates]), name, dates, ranges: [dates] };
}

/** Which way `exact` went. */
function wayOf(exact: Decimal): Way {
  const sign = signOf(exact);
  return sign > 0 ? "up" : sign < 0 ? "down" : "other";
}

/** The color of a change that went `way`, by the `direction` of its comparison. */
function toneOf(way: Way, direction: KpiComparison["direction"]): Tone {
  if (way === "other" || direction === "neutral") {
    return "neutral";
  }
  return (way === "up") === (direction === "up_is_good") ? "positive" : "negative";
}

/** What writes the changes of a comparison. */
interface ChangeWriter {
  /** How figures are written. */
  readonly writing: Writing;
  /** The value of the card, whose unit and decimals a difference has. */
  readonly value: Omit<KpiFigure, "figure">;
  /** Which way is good. */
  readonly direction: KpiComparison["direction"];
  /** The bounds of the rules on the change (KPI-1.21). */
  readonly bounds: readonly Decimal[];
}

/** The change `exact`, written by `write` with the decimals it is given. */
function shownChange(
  exact: Decimal,
  { direction }: ChangeWriter,
  write: (exact: Decimal, isWhole: boolean) => Pick<WrittenNumber, "text" | "unsigned">,
): ShownChange {
  const way = wayOf(exact);
  const { text, unsigned } = write(exact, false);
  const whole = write(exact, true).text;
  return {
    way,
    tone: toneOf(way, direction),
    text,
    unsigned,
    ...(whole === text ? {} : { exact: whole }),
  };
}

/** The difference `exact`, in percentage points for a value that is a percentage (KPI-1.4). */
function shownDifference(exact: Decimal, writer: ChangeWriter): ShownChange {
  const { writing, value, bounds } = writer;
  const isPercentage = value.unit === PERCENT;
  return shownChange(exact, writer, (difference, isWhole) => {
    const written = writeNumber(difference, writing, {
      unit: isPercentage ? undefined : value.unit,
      decimals: isWhole ? difference.scale : (value.decimals ?? difference.scale),
      ...(isWhole ? {} : { short: value.short, bounds, keepsItsSign: true }),
      isSigned: true,
    });
    const inPoints = (text: string): string =>
      isPercentage ? wordsOf(writing, "kpi.points", { value: text }) : text;
    return { text: inPoints(written.text), unsigned: inPoints(written.unsigned) };
  });
}

/** The percentage difference `exact`. */
function shownPercentDifference(exact: Decimal, writer: ChangeWriter): ShownChange {
  const { writing, bounds } = writer;
  return shownChange(exact, writer, (percentage, isWhole) =>
    isWhole
      ? writeNumber(percentage, writing, {
          unit: PERCENT,
          decimals: percentage.scale,
          isSigned: true,
          isTrimmed: true,
        })
      : shownPercentage(percentage, writing, { bounds, keepsItsSign: true, isSigned: true }),
  );
}

/** The exact value of `calculated`; none when it was not calculated. */
export function exactOf(calculated: Calculated | undefined): Decimal | undefined {
  return calculated === undefined || typeof calculated === "string" ? undefined : calculated.exact;
}

/** The changes of `compared` that its author shows, and why there are not more. */
function changesOf(
  { change }: Compared,
  show: KpiComparison["show"],
  writer: ChangeWriter,
): { readonly changes: readonly ShownChange[]; readonly doubt?: Doubt["kind"] } {
  if (change.kind === "in_progress") {
    return { changes: [], doubt: "in_progress" };
  }
  const isPercentage = writer.value.unit === PERCENT;
  const asksPercentage = show.includes("percent_difference");
  const difference = exactOf(change.difference);
  const written = difference === undefined ? [] : [shownDifference(difference, writer)];
  if (asksPercentage && !isPercentage) {
    const percentage = exactOf(change.percentage);
    if (percentage !== undefined) {
      const beside = show.includes("difference") ? written : [];
      return { changes: [shownPercentDifference(percentage, writer), ...beside] };
    }
    const reason = typeof change.percentage === "string" ? change.percentage : "no_basis";
    return { changes: reason === "no_basis" ? [] : written, doubt: reason };
  }
  if (!asksPercentage && !show.includes("difference")) {
    return { changes: [] };
  }
  if (typeof change.difference === "string") {
    return { changes: [], doubt: change.difference };
  }
  return difference === undefined ? { changes: [], doubt: "no_basis" } : { changes: written };
}

/** The changes of `compared`, and why one its author shows was not calculated. */
function saidOf(
  compared: Compared,
  show: KpiComparison["show"],
  writer: ChangeWriter,
): { readonly changes: readonly ShownChange[]; readonly doubt?: Doubt["kind"] } {
  const said = changesOf(compared, show, writer);
  const { change } = compared;
  const isAsked = show.includes("percent_of") && change.kind === "calculated";
  if (!isAsked || said.doubt !== undefined || exactOf(change.percentOf) !== undefined) {
    return said;
  }
  return { ...said, doubt: typeof change.percentOf === "string" ? change.percentOf : "no_basis" };
}

/** The percentage `exact` the value is of what it is compared with, rounded on its side of `bounds`. */
function shownPercentOf(exact: Decimal, bounds: readonly Decimal[], writing: Writing): ShownFigure {
  const whole = shownPercentage(exact, writing, { bounds });
  const written = writeNumber(exact, writing, {
    unit: PERCENT,
    decimals: exact.scale,
    isTrimmed: true,
  }).text;
  return { whole, ...(written === whole.text ? {} : { exact: written }) };
}

/** The value beside the change: what the card is compared with, or its percentage of it. */
function besideOf(
  { change, value }: Compared,
  show: KpiComparison["show"],
  bounds: readonly Decimal[],
  writing: Writing,
): ShownFigure | undefined {
  const percentOf = change.kind === "calculated" ? exactOf(change.percentOf) : undefined;
  if (show.includes("percent_of") && percentOf !== undefined) {
    return shownPercentOf(percentOf, bounds, writing);
  }
  const { exact } = value.figure;
  const isAsked = show.includes("value") || change.kind === "in_progress";
  return isAsked && exact !== undefined ? shownFigure(exact, value, writing) : undefined;
}

/** What a card has beside the comparison it shows. */
export interface BesideComparison {
  /** The value of the card, for the unit and the decimals of a difference. */
  readonly value: Omit<KpiFigure, "figure">;
  /** The dates of the value of the card. */
  readonly now: DateRange | undefined;
  /** The bounds of its rules on the change. */
  readonly bounds: readonly Decimal[];
  /** What the percentage of a target does not cross when it is rounded. */
  readonly targetBounds: readonly Decimal[];
}

/** The comparison `comparison` as the card shows it. */
export function shownComparison(
  { against, show, direction, answer }: KpiComparison,
  { value, now, bounds, targetBounds }: BesideComparison,
  writing: Writing,
): ShownComparison {
  if (!answer.ok) {
    return { kind: "missing", failure: answer.failure };
  }
  const compared = answer.part;
  const { changes, doubt } = saidOf(compared, show, { writing, value, direction, bounds });
  const ofTarget = against.kind === "target" ? targetBounds : [];
  const beside = besideOf(compared, show, ofTarget, writing);
  const { exact } = compared.value.figure;
  return {
    kind: "answered",
    ...labelOf(against, compared, now, writing),
    changes,
    ...(exact === undefined ? {} : { compared: shownFigure(exact, compared.value, writing) }),
    ...(doubt === undefined
      ? {}
      : { doubt: { kind: doubt, text: wordsOf(writing, DOUBTS[doubt]) } }),
    ...(beside === undefined ? {} : { value: beside }),
  };
}
