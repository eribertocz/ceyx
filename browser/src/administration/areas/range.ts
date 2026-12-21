/**
 * The ranges of the activity log (NAV-15.6, NAV-15.7): `today`, the last 7 days and the last 31,
 * counted in days of the device's time zone, as NAV-14.5 writes moments. `from` is the start of
 * today, or of the day 6 or 30 days before, and `to` the start of tomorrow, both instants of
 * RFC 3339 in UTC. The instant now comes from the clock of the server client (ENG-4.2).
 */

/** A range of the Select `activity.range`. */
export type ActivityRange = "today" | "7_days" | "31_days";

/** The ranges, in their order. */
export const RANGES: readonly ActivityRange[] = ["today", "7_days", "31_days"];

/** The days before today each range starts at. */
const DAYS_BEFORE: Readonly<Record<ActivityRange, number>> = {
  today: 0,
  "7_days": 6,
  "31_days": 30,
};

/** Milliseconds in a minute. */
const MINUTE = 60_000;

/** The parts of a moment: year, month (1 to 12), day, hour, minute and second. */
interface Parts {
  readonly year: number;
  readonly month: number;
  readonly day: number;
  readonly hour: number;
  readonly minute: number;
  readonly second: number;
}

/** The parts of `instant` in `timeZone`. */
function partsOf(instant: number, timeZone: string): Parts {
  const found = new Map<string, number>(
    new Intl.DateTimeFormat("en-US", {
      timeZone,
      hourCycle: "h23",
      year: "numeric",
      month: "numeric",
      day: "numeric",
      hour: "numeric",
      minute: "numeric",
      second: "numeric",
    })
      .formatToParts(instant)
      .map((part) => [part.type, Number(part.value)]),
  );
  const part = (name: string) => Number(found.get(name));
  return {
    year: part("year"),
    month: part("month"),
    day: part("day"),
    hour: part("hour"),
    minute: part("minute"),
    second: part("second"),
  };
}

/** How far `timeZone` is ahead of UTC at `instant`, in milliseconds, to the minute. */
function offsetAt(instant: number, timeZone: string): number {
  const parts = partsOf(instant, timeZone);
  const wall = Date.UTC(
    parts.year,
    parts.month - 1,
    parts.day,
    parts.hour,
    parts.minute,
    parts.second,
  );
  return Math.round((wall - instant) / MINUTE) * MINUTE;
}

/** The instant the day `daysAfter` days after the day of `now` starts, in `timeZone`. */
function startOfDay(now: number, daysAfter: number, timeZone: string): number {
  const today = partsOf(now, timeZone);
  const midnight = Date.UTC(today.year, today.month - 1, today.day + daysAfter);
  const guess = midnight - offsetAt(midnight, timeZone);
  return midnight - offsetAt(guess, timeZone);
}

/** `instant` as an instant of RFC 3339 in UTC, to the second. */
export function instantText(instant: number): string {
  const parts = partsOf(instant, "UTC");
  const two = (value: number) => String(value).padStart(2, "0");
  const date = `${String(parts.year).padStart(4, "0")}-${two(parts.month)}-${two(parts.day)}`;
  return `${date}T${two(parts.hour)}:${two(parts.minute)}:${two(parts.second)}Z`;
}

/** The `from` and the `to` of `range` at `now`, in `timeZone` (NAV-15.6). */
export function rangeOf(
  range: ActivityRange,
  now: number,
  timeZone: string,
): { readonly from: string; readonly to: string } {
  return {
    from: instantText(startOfDay(now, -DAYS_BEFORE[range], timeZone)),
    to: instantText(startOfDay(now, 1, timeZone)),
  };
}

/** The time zone of the device. */
export function deviceTimeZone(): string {
  return new Intl.DateTimeFormat().resolvedOptions().timeZone;
}
