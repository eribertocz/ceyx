/**
 * The status of a card (KPI-1.21, KPI-2.1): the first rule of its author that holds, read on exact
 * values, always with an icon and a word (DSG-2.6).
 */
import {
  boundsOf,
  ruleFor,
  type FormatRule,
  type RuleSubject,
  type Status,
} from "../../../chart_format";
import type { Decimal, Writing } from "../../../design_layer";
import { ICON_NAMES, type IconName } from "../../../icons";
import type { TextKey } from "../../../texts";
import { wordsOf } from "./figures";

/** The status of a card as it is shown. */
export interface ShownStatus {
  /** Which one it is. */
  readonly status: Status;
  /** Its icon. */
  readonly icon: IconName;
  /** Its word: the author's, or that of the status. */
  readonly text: string;
}

/** The word of each status whose rule has no text of its author. */
const WORDS: Readonly<Record<Status, TextKey>> = {
  good: "kpi.status.good",
  warning: "kpi.status.warning",
  bad: "kpi.status.bad",
  neutral: "kpi.status.neutral",
};

/** The icon of each status whose rule names none of the set. */
const ICONS: Readonly<Record<Status, IconName>> = {
  good: "circle-check",
  warning: "triangle-exclamation-point",
  bad: "circle-exclamation-point",
  neutral: "circle-minus",
};

/** The icon of the set named `name`; none when the set has no such icon. */
export function iconNamed(name: string | undefined): IconName | undefined {
  return ICON_NAMES.find((known) => known === name);
}

/** What the rules of a card read. */
export type Subjects = Readonly<Partial<Record<RuleSubject, Decimal>>>;

/** The rules of `rules` whose bounds are in the `unit` of the value, and whether one was not. */
export function rulesInUnit(
  rules: readonly FormatRule[],
  unit: string | undefined,
): { readonly rules: readonly FormatRule[]; readonly hasOther: boolean } {
  const kept = rules.filter((rule) => rule.on !== "value" || rule.unit === unit);
  return { rules: kept, hasOther: kept.length < rules.length };
}

/** The bounds of the rules of `rules` that read `subject`. */
export function boundsOn(rules: readonly FormatRule[], subject: RuleSubject): readonly Decimal[] {
  return boundsOf(rules.filter(({ on }) => on === subject));
}

/** All of a target, in percent. */
const WHOLE: Decimal = { digits: 100n, scale: 0 };

/** What no rounding of a percentage of a target crosses: all of it, and the bounds of `rules` on it. */
export function targetBounds(rules: readonly FormatRule[]): readonly Decimal[] {
  return [WHOLE, ...boundsOn(rules, "percent_of_target")];
}

/** The status `rules` give what `subjects` holds; none when none holds. */
export function shownStatus(
  rules: readonly FormatRule[],
  subjects: Subjects,
  writing: Writing,
): ShownStatus | undefined {
  for (const rule of rules) {
    const exact = subjects[rule.on];
    if (exact !== undefined && ruleFor([rule], exact) !== undefined) {
      const { status, text, icon } = rule;
      return {
        status,
        icon: iconNamed(icon) ?? ICONS[status],
        text: text ?? wordsOf(writing, WORDS[status]),
      };
    }
  }
  return undefined;
}
