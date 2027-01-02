/**
 * How a figure is written (DSG-4.4 to DSG-4.6): `Intl` with the person's `formats` decides its marks
 * and where its unit stands, the catalog of texts the words of its short form, and its minus sign is
 * U+2212. Everything it needs is given: neither the language nor the clock of the machine is read
 * (ENG-4.1).
 */
import { formatText, type Catalog, type TextKey } from "../../texts";
import {
  absoluteOf,
  compareDecimals,
  decimalText,
  rounded,
  shifted,
  signOf,
  trimmed,
  type Decimal,
} from "./decimal";
import { decimalsThatKeep, type Kept } from "./side";

/**
 * What decides how figures and dates are written (DSG-4.12). It keeps each format of `Intl` it made, as
 * making one takes longer than writing a figure with it: the same one writes every figure of a card.
 */
export class Writing {
  /** The texts of the interface language: the words. */
  readonly catalog: Catalog;
  /** The locale of the marks, of the order of a date and of the place of a unit. */
  readonly formats: string;
  readonly #numbers = new Map<string, Intl.NumberFormat>();

  /** What writes with the words of `catalog` and the marks of the locale `formats`. */
  constructor(catalog: Catalog, formats: string) {
    this.catalog = catalog;
    this.formats = formats;
  }

  /** The format of numbers with `options`. */
  numbers(options: Intl.NumberFormatOptions = {}): Intl.NumberFormat {
    const key = JSON.stringify(options);
    const made = this.#numbers.get(key) ?? new Intl.NumberFormat(this.formats, options);
    this.#numbers.set(key, made);
    return made;
  }
}

/** The short forms of a figure, the smallest first. */
export const SHORT_FORMS = ["thousands", "millions", "billions"] as const;

/** A short form of a figure (DSG-4.5). */
export type ShortForm = (typeof SHORT_FORMS)[number];

/** How a figure is to be written. */
export interface NumberForm extends Kept {
  /** Its unit, as the catalog of the model gives it. */
  readonly unit?: string | undefined;
  /** How many decimals it has, or may have at most when `isTrimmed`. */
  readonly decimals: number;
  /** Its short form, if it has one. */
  readonly short?: ShortForm | undefined;
  /** Whether zeros at the end of its decimals are left out. */
  readonly isTrimmed?: boolean;
  /** Whether a plus sign is written before what is over zero: a change always has its sign. */
  readonly isSigned?: boolean;
}

/** A part of a written figure: the figure with its marks, or its unit. */
export interface FigurePart {
  /** What it is. */
  readonly kind: "figure" | "unit";
  /** Its text. */
  readonly text: string;
}

/** A figure written. */
export interface WrittenNumber {
  /** Its text, as it is shown. */
  readonly text: string;
  /** Its parts, in their order: a unit is drawn smaller than its figure. */
  readonly parts: readonly FigurePart[];
  /** Its text for a screen reader, which reads a minus sign in words (DSG-4.6). */
  readonly read: string;
  /** Its text without its sign, for where words say which way a change went. */
  readonly unsigned: string;
}

/** The unit of a percentage, as the catalog of a model writes it (KPI-1.4). */
export const PERCENT = "%";

/** The minus sign shown (DSG-4.6). */
const MINUS = "\u2212";

/** The space that joins a figure and its unit. */
const JOINING_SPACE = "\u00A0";

/** The places each short form moves the mark, and the key of its text. */
const SHORTENED: Readonly<Record<ShortForm, { readonly places: number; readonly key: TextKey }>> = {
  thousands: { places: 3, key: "kpi.short.thousand" },
  millions: { places: 6, key: "kpi.short.million" },
  billions: { places: 9, key: "kpi.short.billion" },
};

/** The form of the code of a currency of ISO 4217. */
const CURRENCY_CODE = /^[A-Z]{3}$/u;

/** Whether `unit` is the code of a currency. */
function isCurrency(unit: string): boolean {
  return CURRENCY_CODE.test(unit) && Intl.supportedValuesOf("currency").includes(unit);
}

/** The text of `key` with `value` in it. */
function textWith(catalog: Catalog, key: TextKey, value: string): string {
  const outcome = formatText(catalog, key, { value });
  return outcome.ok ? outcome.text : value;
}

/** The parts of a figure in `Intl` that are its digits and its marks. */
const DIGITS: readonly string[] = ["integer", "group", "decimal", "fraction"];

/** What `Intl` is asked for the place of `unit`. */
function styleOf(unit: string | undefined): Intl.NumberFormatOptions {
  if (unit === PERCENT) {
    return { style: "percent" };
  }
  return unit !== undefined && isCurrency(unit)
    ? { style: "currency", currency: unit, currencyDisplay: "code" }
    : {};
}

/** The parts of the number `sample`, whose digits are replaced by `figure`, in the place of `unit`. */
function placed(
  figure: string,
  writing: Writing,
  { unit, isSigned = false }: NumberForm,
  sample: number,
): FigurePart[] {
  const options = styleOf(unit);
  const format = writing.numbers({
    ...options,
    maximumFractionDigits: 0,
    signDisplay: isSigned ? "exceptZero" : "negative",
  });
  const parts: FigurePart[] = [];
  let isWritten = false;
  for (const { type, value } of format.formatToParts(sample)) {
    if (DIGITS.includes(type)) {
      parts.push(...(isWritten ? [] : [{ kind: "figure", text: figure } as const]));
      isWritten = true;
    } else if (type === "currency" || type === "percentSign") {
      parts.push({ kind: "unit", text: value });
    } else {
      parts.push({ kind: "figure", text: type === "minusSign" ? MINUS : value });
    }
  }
  if (unit !== undefined && options.style === undefined) {
    parts.push({ kind: "figure", text: JOINING_SPACE }, { kind: "unit", text: unit });
  }
  return joined(parts);
}

/** `parts` with those of one kind that follow each other as one. */
function joined(parts: readonly FigurePart[]): FigurePart[] {
  const result: FigurePart[] = [];
  for (const part of parts) {
    const last = result.at(-1);
    if (last?.kind === part.kind) {
      result[result.length - 1] = { kind: part.kind, text: last.text + part.text };
    } else {
      result.push(part);
    }
  }
  return result;
}

/** The most decimals `Intl` writes. */
const MOST_DECIMALS = 100;

/** `value`, over zero, with more decimals than `Intl` writes: its whole part, the mark and each digit. */
function longText(value: Decimal, decimals: number, writing: Writing): string {
  const [whole = "", part = ""] = decimalText(value).split(".");
  const ones = writing.numbers({ useGrouping: "always" });
  const mark = ones.formatToParts(0.5).find(({ type }) => type === "decimal")?.value ?? ".";
  const digits = [...part.padEnd(decimals, "0")].map((digit) => ones.format(Number(digit)));
  return `${ones.format(BigInt(whole))}${mark}${digits.join("")}`;
}

/** The digits and the marks of `value`, without its sign, with exactly `decimals` decimals. */
function figureText(value: Decimal, decimals: number, writing: Writing): string {
  if (decimals > MOST_DECIMALS) {
    return longText(absoluteOf(value), decimals, writing);
  }
  const options = { useGrouping: "always", minimumFractionDigits: decimals } as const;
  return writing
    .numbers({ ...options, maximumFractionDigits: decimals })
    .format(decimalText(absoluteOf(value)));
}

/** `value` in its short form, if it has one, rounded as `form` says, and its decimals. */
function shownAs(value: Decimal, form: NumberForm): { shown: Decimal; decimals: number } {
  const places = form.short === undefined ? 0 : SHORTENED[form.short].places;
  const bounds = (form.bounds ?? []).map((bound) => shifted(bound, places));
  const short = shifted(value, places);
  const decimals = decimalsThatKeep(short, form.decimals, { ...form, bounds });
  const shown = rounded(short, decimals);
  return { shown, decimals: form.isTrimmed === true ? trimmed(shown).scale : decimals };
}

/** Writes `value` in `writing`, as `form` says. */
export function writeNumber(value: Decimal, writing: Writing, form: NumberForm): WrittenNumber {
  const { shown, decimals } = shownAs(value, form);
  const digits = figureText(shown, decimals, writing);
  const figure =
    form.short === undefined
      ? digits
      : textWith(writing.catalog, SHORTENED[form.short].key, digits);
  const sign = signOf(shown);
  // A percentage is asked of `Intl` as a part of one: any sample that rounds to a whole will do.
  const sample = form.unit === PERCENT ? sign / 100 : sign;
  const parts = placed(figure, writing, form, sample);
  const textOf = (some: readonly FigurePart[]): string => some.map(({ text }) => text).join("");
  const unsigned = textOf(placed(figure, writing, { ...form, isSigned: false }, Math.abs(sample)));
  const read = sign < 0 ? textWith(writing.catalog, "kpi.negative", unsigned) : textOf(parts);
  return { text: textOf(parts), parts, read, unsigned };
}

/** The decimals of a short form nobody chose (KPI-1.6). */
const SHORT_DECIMALS = 1;

/**
 * The short form of `value` when the author chose none: the largest whose unit it reaches once it
 * is rounded, with at most one decimal; none for what is under a thousand.
 */
export function shortFormOf(value: Decimal, decimals = SHORT_DECIMALS): ShortForm | undefined {
  const one: Decimal = { digits: 1n, scale: 0 };
  return SHORT_FORMS.findLast((form) => {
    const { places } = SHORTENED[form];
    // 999 950 is one million once it is rounded as thousands are, never a thousand thousands.
    const asSmaller = rounded(shifted(absoluteOf(value), places - 3), decimals);
    return compareDecimals(shifted(asSmaller, 3), one) >= 0;
  });
}

/** The exact value of a figure as a copy holds it: no grouping, no unit, ASCII minus (DSG-4.6). */
export function plainNumber(value: Decimal, formats: string): string {
  const [mark = "."] = new Intl.NumberFormat(formats)
    .formatToParts(0.5)
    .flatMap((part) => (part.type === "decimal" ? [part.value] : []));
  return decimalText(value).replace(".", mark);
}
