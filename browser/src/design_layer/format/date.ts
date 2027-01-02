/**
 * How dates are written (DSG-4.4, DSG-4.5, DSG-4.12): `Intl` with the person's `formats` decides
 * their order and their marks, and the interface language their words. A date of a contract has no
 * time zone and none is given to it; an instant is written in the time zone it is given with, that
 * of the session (PRI-12), never in that of the machine.
 */
import { formatText, type MessageArguments, type TextKey } from "../../texts";
import type { Writing } from "./number";

/** A range of dates, both included, each as `2026-11-28`. */
export interface DateRange {
  /** Its first day. */
  readonly from: string;
  /** Its last day. */
  readonly to: string;
}

/** A date level of the model (CON-3.16), the shortest first. */
export type DateLevel = "day" | "week" | "month" | "quarter" | "year";

/** The time zone in which a date alone is what it says. */
const NO_ZONE = "UTC";

/** The first instant of the day `date`, where a date alone is read. */
function startOf(date: string): number {
  return Date.parse(`${date}T00:00:00Z`);
}

/** A part `Intl` wrote. */
type Part = Intl.DateTimeFormatPart & { readonly source?: string };

/** The month as `from` wrote it, in the words of `inWords`, which wrote the same dates. */
function wordOf(part: Part, inWords: readonly Part[]): string {
  const same = inWords.filter(({ type }) => type === part.type);
  return (same.find(({ source }) => source === part.source) ?? same[0])?.value ?? part.value;
}

/** What `write` gives in `formats`, its months in the words of the interface language. */
function written(
  { catalog, formats }: Writing,
  options: Intl.DateTimeFormatOptions,
  write: (format: Intl.DateTimeFormat) => readonly Part[],
): string {
  const language = catalog.pluralLanguage;
  const parts = write(new Intl.DateTimeFormat(formats, options));
  if (new Intl.Locale(formats).language === language) {
    return parts.map(({ value }) => value).join("");
  }
  const inWords = write(new Intl.DateTimeFormat(language, options));
  return parts.map((part) => (part.type === "month" ? wordOf(part, inWords) : part.value)).join("");
}

/** Whether a range is written with its years, or they are known from what is beside it. */
export type Years = "with_years" | "without_years";

/** The range `range`, as "1–8 Dec". */
export function writeRange({ from, to }: DateRange, years: Years, writing: Writing): string {
  const options: Intl.DateTimeFormatOptions = {
    day: "numeric",
    month: "short",
    ...(years === "with_years" ? { year: "numeric" } : {}),
    timeZone: NO_ZONE,
  };
  return written(writing, options, (format) =>
    format.formatRangeToParts(startOf(from), startOf(to)),
  );
}

/** What of a date names a period of each level that `Intl` names; the others have a text (DSG-4.5). */
const NAMED_BY: Readonly<
  Record<Exclude<DateLevel, "week" | "quarter">, Intl.DateTimeFormatOptions>
> = {
  day: { day: "numeric", month: "short", year: "numeric" },
  month: { month: "short", year: "numeric" },
  year: { year: "numeric" },
};

/** A day, in milliseconds. */
const DAY = 86_400_000;

/** The ISO week that starts on the day `monday`: its number, and the year most of its days are of. */
function weekOf(monday: string): { readonly week: number; readonly year: string } {
  const thursday = startOf(monday) + 3 * DAY;
  const named = new Intl.DateTimeFormat("en-US", { year: "numeric", timeZone: NO_ZONE });
  const year = named.format(thursday).padStart(4, "0");
  return { year, week: Math.floor((thursday - startOf(`${year}-01-01`)) / DAY / 7) + 1 };
}

/** The text `key` of a period. */
function periodText({ catalog }: Writing, key: TextKey, given: MessageArguments): string {
  const outcome = formatText(catalog, key, given);
  return outcome.ok ? outcome.text : key;
}

/** The name of the period `range` of the level `level`, as "Dec 2026" or "W05 2026". */
export function writePeriod({ from }: DateRange, level: DateLevel, writing: Writing): string {
  if (level === "week") {
    const { week, year } = weekOf(from);
    return periodText(writing, "panel.date.week", { week: String(week).padStart(2, "0"), year });
  }
  if (level === "quarter") {
    const quarter = String(Math.ceil(Number(from.slice(5, 7)) / 3));
    return periodText(writing, "panel.date.quarter", { quarter, year: from.slice(0, 4) });
  }
  return written(writing, { ...NAMED_BY[level], timeZone: NO_ZONE }, (format) =>
    format.formatToParts(startOf(from)),
  );
}

/** The levels a whole period can be of, the longest first. */
const WHOLE_LEVELS = ["year", "quarter", "month", "week"] as const;

/** The months of a level that has whole ones. */
const MONTHS = { year: 12, quarter: 3, month: 1 } as const;

/** The year, the month from 0 and the day of `date`. */
function partsOf(date: string): readonly [year: number, month: number, day: number] {
  return [Number(date.slice(0, 4)), Number(date.slice(5, 7)) - 1, Number(date.slice(8, 10))];
}

/** Whether `date` is the last day of its month: the day after it is the first of another. */
function endsMonth(date: string): boolean {
  const [year, month, day] = partsOf(date);
  return Date.UTC(year, month + 1, 1) - Date.UTC(year, month, day) === DAY;
}

/** Whether `range` is one whole period of `level`, from its first day to its last. */
function isWhole({ from, to }: DateRange, level: (typeof WHOLE_LEVELS)[number]): boolean {
  if (level === "week") {
    // The day 0 of an instant was a Thursday: three days later, those of a Monday are of seven.
    return (startOf(from) / DAY + 3) % 7 === 0 && startOf(to) - startOf(from) === 6 * DAY;
  }
  const [year, month, day] = partsOf(from);
  const [lastYear, lastMonth] = partsOf(to);
  const isOne = year * 12 + month + MONTHS[level] - 1 === lastYear * 12 + lastMonth;
  return day === 1 && month % MONTHS[level] === 0 && isOne && endsMonth(to);
}

/**
 * The name of `range` when it is one whole week, month, quarter or year of the calendar, as "October",
 * or "October 2025" beside what is not all of that year; none for any other range (KPI-1.10).
 */
export function wholePeriod(
  range: DateRange,
  beside: DateRange | undefined,
  writing: Writing,
): string | undefined {
  const level = WHOLE_LEVELS.find((one) => isWhole(range, one));
  if (level !== "month") {
    return level && writePeriod(range, level, writing);
  }
  const year = range.from.slice(0, 4);
  const isSame = beside?.from.startsWith(year) === true && beside.to.startsWith(year);
  const options: Intl.DateTimeFormatOptions = {
    month: "long",
    ...(isSame ? {} : { year: "numeric" }),
    timeZone: NO_ZONE,
  };
  return written(writing, options, (format) => format.formatToParts(startOf(range.from)));
}

/** The instant `instant`, of RFC 3339, to the minute in hours of 24, in the zone `timeZone`. */
export function writeInstant(instant: string, timeZone: string, writing: Writing): string {
  const options: Intl.DateTimeFormatOptions = {
    day: "numeric",
    month: "short",
    year: "numeric",
    hour: "2-digit",
    minute: "2-digit",
    hourCycle: "h23",
    timeZone,
  };
  return written(writing, options, (format) => format.formatToParts(Date.parse(instant)));
}
