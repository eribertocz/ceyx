/**
 * What a card shows (KPI-2.1): every text of its parts, from what it is given and from how the person
 * reads figures, and from nothing else (ENG-4.1). The component only draws it; which parts fit is
 * `fit.ts`.
 */
import type { PanelFailure } from "../../../chart_format";
import { writeInstant, type Decimal, type Writing } from "../../../design_layer";
import type { IconName } from "../../../icons";
import type { KpiCard, KpiFigure, KpiSecondary, NamedFigure } from "./card";
import { exactOf, shownComparison, type ShownComparison } from "./comparison";
import { shownFigure, wordsOf, type ShownFigure } from "./figures";
import type { KpiOptions } from "./options";
import {
  boundsOn,
  iconNamed,
  rulesInUnit,
  shownStatus,
  targetBounds,
  type ShownStatus,
} from "./status";
import { shownTarget, type ShownTarget } from "./target";
import { shownTrend, type ShownTrend } from "./trend";

/** A part that did not answer: its card says why, in its place (KPI-1.18). */
export interface MissingPart {
  /** What it is told from the others by. */
  readonly kind: "missing";
  /** Why. */
  readonly failure: PanelFailure;
}

/** The value of a card as it is shown. */
export type ShownValue =
  | MissingPart
  | { readonly kind: "no_value" }
  | { readonly kind: "figure"; readonly figure: ShownFigure };

/** A figure with its name as it is shown; without a figure it has no value. */
export interface ShownNamed {
  /** Its name. */
  readonly name: string;
  /** Its figure. */
  readonly figure?: ShownFigure;
  /** Why it did not answer. */
  readonly failure?: PanelFailure;
  /** The part of its bar that is full, from 0 to 1, in a ranking. */
  readonly part?: number;
}

/** A card as it is shown. */
export interface ShownCard {
  /** Its title. */
  readonly title: string;
  /** Its icon. */
  readonly icon?: IconName;
  /** Its description. */
  readonly description?: string;
  /** Its value. */
  readonly value: ShownValue;
  /** Its status. */
  readonly status?: ShownStatus;
  /** Whether a constant of its author is in another unit, and is not drawn (KPI-1.5). */
  readonly hasOtherUnit: boolean;
  /** Its comparisons. */
  readonly comparisons: readonly ShownComparison[];
  /** Its target. */
  readonly target?: MissingPart | Exclude<ShownTarget, { readonly kind: "other_unit" }>;
  /** Its trend. */
  readonly trend?: MissingPart | (ShownTrend & { readonly kind: "drawn" });
  /** Its secondary values. */
  readonly secondary: readonly ShownNamed[];
  /** Its ranking. */
  readonly ranking?:
    MissingPart | { readonly kind: "drawn"; readonly members: readonly ShownNamed[] };
  /** The note of its author. */
  readonly note?: string;
  /** "Data as of", when the card shows it. */
  readonly dataAsOf?: string;
}

/** How the value of `card` is written: its unit, its decimals and its short form. */
function formOf({ value }: KpiCard): Omit<KpiFigure, "figure"> {
  if (!value.ok) {
    return {};
  }
  const { unit, decimals, short } = value.part;
  return {
    ...(unit === undefined ? {} : { unit }),
    ...(decimals === undefined ? {} : { decimals }),
    ...(short === undefined ? {} : { short }),
  };
}

/** The value of `card` as it is shown, its rounding on its side of `bounds`. */
function valueOf({ value }: KpiCard, bounds: readonly Decimal[], writing: Writing): ShownValue {
  if (!value.ok) {
    return { kind: "missing", failure: value.failure };
  }
  const { exact } = value.part.figure;
  return exact === undefined
    ? { kind: "no_value" }
    : { kind: "figure", figure: shownFigure(exact, value.part, writing, { bounds }) };
}

/**
 * The change of `card` its rules read (KPI-1.21): that of the first comparison that has one, its
 * percentage or, when it has none, its difference.
 */
function changeOf({ comparisons = [] }: KpiCard, unit: string | undefined): Decimal | undefined {
  for (const { answer, show } of comparisons) {
    if (answer.ok && answer.part.change.kind === "calculated") {
      const { percentage, difference } = answer.part.change;
      const isPercentage = unit !== "%" && show.includes("percent_difference");
      const exact = (isPercentage ? exactOf(percentage) : undefined) ?? exactOf(difference);
      if (exact !== undefined) {
        return exact;
      }
    }
  }
  return undefined;
}

/** A secondary value as it is shown. */
function secondaryOf({ name, answer }: KpiSecondary, writing: Writing): ShownNamed {
  if (!answer.ok) {
    return { name, failure: answer.failure };
  }
  const { exact } = answer.part.figure;
  return exact === undefined
    ? { name }
    : { name, figure: shownFigure(exact, answer.part, writing) };
}

/** The members of a ranking as they are shown, each bar a part of the longest (PRI-2: drawing). */
function membersOf(members: readonly NamedFigure[], writing: Writing): readonly ShownNamed[] {
  const sizes = members.map(({ value }) => sizeOf(value.figure.exact));
  const longest = Math.max(...sizes, 0);
  return members.map(({ name, value }, place) => {
    const { exact } = value.figure;
    const part = longest === 0 ? 0 : (sizes[place] ?? 0) / longest;
    return exact === undefined
      ? { name, part }
      : { name, part, figure: shownFigure(exact, value, writing) };
  });
}

/** The size of `exact` for a bar, which grows from zero: drawing only (ENG-4.4). */
export function sizeOf(exact: Decimal | undefined): number {
  return exact === undefined ? 0 : Math.abs(numberOf(exact));
}

/** `exact` as a number to place a mark, never to show a figure (ENG-4.4). */
export function numberOf({ digits, scale }: Decimal): number {
  return Number(digits) / 10 ** scale;
}

/** The moment of the data of `card`, written, when it is known. */
export function momentOf({ dataAsOf }: KpiCard, writing: Writing): string | undefined {
  return (
    dataAsOf &&
    wordsOf(writing, "kpi.read.data_as_of", {
      instant: writeInstant(dataAsOf.instant, dataAsOf.timeZone, writing),
    })
  );
}

/** The trend, the ranking and what else of `card` stands under its figures. */
function lowerPartsOf(
  { trend, ranking, note }: KpiCard,
  form: Omit<KpiFigure, "figure">,
  writing: Writing,
): Pick<ShownCard, "trend" | "ranking" | "note"> {
  return {
    ...(trend === undefined
      ? {}
      : {
          trend: trend.ok
            ? { kind: "drawn", ...shownTrend(trend.part, form, writing) }
            : { kind: "missing", failure: trend.failure },
        }),
    ...(ranking === undefined
      ? {}
      : {
          ranking: ranking.ok
            ? { kind: "drawn", members: membersOf(ranking.part, writing) }
            : { kind: "missing", failure: ranking.failure },
        }),
    ...(note === undefined ? {} : { note }),
  };
}

/** The target of `card` as it is shown, or why it is not. */
function targetOf(
  { target }: KpiCard,
  form: Omit<KpiFigure, "figure">,
  rules: KpiCard["rules"] = [],
  writing: Writing,
): { readonly target?: NonNullable<ShownCard["target"]>; readonly isOtherUnit: boolean } {
  if (target === undefined) {
    return { isOtherUnit: false };
  }
  if (!target.ok) {
    return { target: { kind: "missing", failure: target.failure }, isOtherUnit: false };
  }
  const shown = shownTarget(target.part, form, rules, writing);
  return shown.kind === "other_unit"
    ? { isOtherUnit: true }
    : { target: shown, isOtherUnit: false };
}

/** What the rules of `card` read, exact; nothing of a target that `isOtherUnit` (KPI-1.5). */
function subjectsOf(card: KpiCard, unit: string | undefined, isOtherUnit: boolean) {
  const value = card.value.ok ? card.value.part.figure.exact : undefined;
  const target = card.target?.ok === true && !isOtherUnit ? card.target.part : undefined;
  const percentage = exactOf(target?.percentage);
  const change = changeOf(card, unit);
  return {
    ...(value === undefined ? {} : { value }),
    ...(percentage === undefined ? {} : { percent_of_target: percentage }),
    ...(change === undefined ? {} : { change }),
  };
}

/** The card `card` as it is shown, written in `writing`. */
export function shownCard(
  card: KpiCard,
  { showsDataAsOf }: Pick<KpiOptions, "showsDataAsOf">,
  writing: Writing,
): ShownCard {
  const form = formOf(card);
  const { rules, hasOther } = rulesInUnit(card.rules ?? [], form.unit);
  const { target, isOtherUnit } = targetOf(card, form, rules, writing);
  const status = shownStatus(rules, subjectsOf(card, form.unit, isOtherUnit), writing);
  const beside = {
    value: form,
    now: card.range,
    bounds: boundsOn(rules, "change"),
    targetBounds: targetBounds(rules),
  };
  const icon = iconNamed(card.icon);
  const dataAsOf = showsDataAsOf ? momentOf(card, writing) : undefined;
  return {
    title: card.title,
    ...(icon === undefined ? {} : { icon }),
    ...(card.description === undefined ? {} : { description: card.description }),
    value: valueOf(card, boundsOn(rules, "value"), writing),
    ...(status === undefined ? {} : { status }),
    hasOtherUnit: hasOther || isOtherUnit,
    comparisons: (card.comparisons ?? []).map((comparison) =>
      shownComparison(comparison, beside, writing),
    ),
    ...(target === undefined ? {} : { target }),
    ...lowerPartsOf(card, form, writing),
    secondary: (card.secondary ?? []).map((value) => secondaryOf(value, writing)),
    ...(dataAsOf === undefined ? {} : { dataAsOf }),
  };
}
