/**
 * How a screen reader reads a card (KPI-1.14): one sentence, its clauses in a fixed order and each
 * from the text catalog (ENG-3.17), with the figures the card shows and no judgement of them; and
 * after it, once each, what the card shows and the sentence has no clause for.
 */
import type { Writing } from "../../../design_layer";
import type { TextKey } from "../../../texts";
import type { KpiTrend } from "./card";
import type { ShownComparison } from "./comparison";
import { wordsOf } from "./figures";
import type { MissingPart, ShownCard, ShownNamed } from "./shown";
import { periodsOf } from "./trend";

/** What of a card is read. */
export interface ReadCard {
  /** The sentence of the card: the name of its figure. */
  readonly sentence: string;
  /** What is read after it, each a text of its own. */
  readonly after: readonly string[];
}

/** A comparison that answered. */
type AnsweredComparison = Extract<ShownComparison, { readonly kind: "answered" }>;

/** The target of a card that is drawn. */
type DrawnTarget = Extract<ShownCard["target"], { readonly kind: "drawn" }>;

/** The trend of a card that is drawn. */
type DrawnTrend = Exclude<NonNullable<ShownCard["trend"]>, MissingPart>;

/** The clause of the title and of the value. */
function valueClause({ title, value }: ShownCard, isShort: boolean, writing: Writing): string {
  return value.kind === "figure"
    ? wordsOf(writing, "kpi.read.value", {
        title,
        value: ((isShort ? value.figure.short : undefined) ?? value.figure.whole).read,
      })
    : wordsOf(writing, "kpi.read.no_value", { title });
}

/** The clause of `comparison`; none when it has no change and no missing base to say. */
function comparisonClause(
  { label, changes, doubt }: AnsweredComparison,
  writing: Writing,
): string | undefined {
  const [change] = changes;
  if (change !== undefined) {
    return wordsOf(writing, "kpi.read.change", {
      direction: change.way,
      change: change.unsigned,
      label,
    });
  }
  return doubt?.kind === "no_basis" ? wordsOf(writing, "kpi.read.no_basis", { label }) : undefined;
}

/** What `comparison` shows and its clause does not say. */
function afterComparison(comparison: AnsweredComparison, writing: Writing): readonly string[] {
  const { label, value, doubt, changes } = comparison;
  const isInClause = doubt?.kind === "no_basis" && changes.length === 0;
  return [
    ...(value === undefined
      ? []
      : [wordsOf(writing, "kpi.read.value", { title: label, value: value.whole.read })]),
    ...(doubt === undefined || isInClause ? [] : [doubt.text]),
  ];
}

/** The clause of `target`; none when its percentage was not calculated. */
function targetClause({ percentage, value }: DrawnTarget, writing: Writing): string | undefined {
  return percentage === undefined
    ? undefined
    : wordsOf(writing, "kpi.read.target", { percentage: percentage.read, value: value.whole.read });
}

/** What `target` shows and its clause does not say. */
function afterTarget(target: DrawnTarget, writing: Writing): readonly string[] {
  const { percentage, doubt, value, isOfAuthor, inProgress } = target;
  const title = wordsOf(writing, "kpi.vs.target");
  return [
    ...(percentage === undefined
      ? [
          wordsOf(writing, "kpi.read.value", { title, value: value.whole.read }),
          ...(doubt === undefined ? [] : [doubt]),
        ]
      : []),
    ...(isOfAuthor ? [wordsOf(writing, "kpi.target.author")] : []),
    ...(inProgress === undefined
      ? []
      : [
          wordsOf(writing, "kpi.read.value", {
            title: wordsOf(writing, "kpi.in_progress"),
            value: inProgress,
          }),
        ]),
  ];
}

/** The clause of `trend`; none when no period has a value. */
function trendClause(
  { points, marks }: DrawnTrend,
  source: KpiTrend,
  writing: Writing,
): string | undefined {
  if (marks === undefined) {
    return undefined;
  }
  const readAt = (place: number): string =>
    points[place]?.value?.whole.read ?? wordsOf(writing, "kpi.no_value");
  return wordsOf(writing, "kpi.read.trend", {
    ...periodsOf(source, writing),
    first: readAt(0),
    last: readAt(points.length - 1),
    lowest: readAt(marks.lowest),
    highest: readAt(marks.highest),
  });
}

/** What is read of a figure with its name. */
function namedText({ name, figure }: ShownNamed, writing: Writing): string {
  return figure === undefined
    ? wordsOf(writing, "kpi.read.no_value", { title: name })
    : wordsOf(writing, "kpi.read.value", { title: name, value: figure.whole.read });
}

/** The comparisons of `card` that answered. */
function answeredOf({ comparisons }: ShownCard): readonly AnsweredComparison[] {
  return comparisons.filter((comparison) => comparison.kind === "answered");
}

/** The figures with a name of `card` that answered, in their order. */
function namedOf({ secondary, ranking }: ShownCard): readonly ShownNamed[] {
  const members = ranking?.kind === "drawn" ? ranking.members : [];
  return [...secondary.filter(({ failure }) => failure === undefined), ...members];
}

/**
 * The sentence of `card`, whose trend is `trend` and whose value `isShort` when it shows its short form:
 * each figure is read as it is shown. And what is read after it.
 */
export function readCard(
  card: ShownCard,
  trend: KpiTrend | undefined,
  writing: Writing,
  isShort = false,
): ReadCard {
  const { description, status, target, note, dataAsOf, hasOtherUnit } = card;
  const comparisons = answeredOf(card);
  const drawnTarget = target?.kind === "drawn" ? target : undefined;
  const drawnTrend = card.trend?.kind === "drawn" ? card.trend : undefined;
  const clauses = [
    card.value.kind === "missing" ? card.title : valueClause(card, isShort, writing),
    description,
    ...comparisons.map((comparison) => comparisonClause(comparison, writing)),
    drawnTarget && targetClause(drawnTarget, writing),
    status && wordsOf(writing, "kpi.read.status", { status: status.text }),
    drawnTrend && trend && trendClause(drawnTrend, trend, writing),
    dataAsOf,
  ];
  const otherUnit: readonly TextKey[] = hasOtherUnit ? ["kpi.other_unit"] : [];
  return {
    sentence: clauses.filter((clause) => clause !== undefined).join(" "),
    after: [
      ...comparisons.flatMap((comparison) => afterComparison(comparison, writing)),
      ...(drawnTarget === undefined ? [] : afterTarget(drawnTarget, writing)),
      ...(target?.kind === "no_value"
        ? [wordsOf(writing, "kpi.read.no_value", { title: wordsOf(writing, "kpi.vs.target") })]
        : []),
      ...otherUnit.map((key) => wordsOf(writing, key)),
      ...namedOf(card).map((named) => namedText(named, writing)),
      ...(note === undefined ? [] : [note]),
    ],
  };
}
