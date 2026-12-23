/**
 * What the area Activity does with a whole range (NAV-15.6, CON-67.6, CON-67.7): verify its chains
 * and download its records. Both are asked by days, from the first day of the range to today, both
 * included, in the time zone of the device.
 */
import { textIn, type Text } from "../../base_components";
import type { ActivityVerificationDocument } from "../../server_client/calls/administration";
import type { Catalog, TextKey } from "../../texts";
import { type ActivityRange, rangeOf } from "../areas/range";
import { dayText } from "../people/person";

/** The first and the last day of a range, as dates. */
export interface Days {
  /** The first day. */
  readonly from: string;
  /** The last day, included. */
  readonly to: string;
}

/** The day of `instant` in `timeZone`, as a date `YYYY-MM-DD`. */
function dayOf(instant: number, timeZone: string): string {
  const parts = new Map(
    new Intl.DateTimeFormat("en-US", {
      timeZone,
      calendar: "iso8601",
      year: "numeric",
      month: "2-digit",
      day: "2-digit",
    })
      .formatToParts(instant)
      .map((part) => [part.type, part.value]),
  );
  return ["year", "month", "day"].map((name) => parts.get(name as "year")).join("-");
}

/** The days of `range` at `now`, in `timeZone` (NAV-15.6). */
export function daysOf(range: ActivityRange, now: number, timeZone: string): Days {
  return {
    from: dayOf(Date.parse(rangeOf(range, now, timeZone).from), timeZone),
    to: dayOf(now, timeZone),
  };
}

/** What was found wrong in the log. */
type Problem = NonNullable<ActivityVerificationDocument["first_problem"]>["what"];

/** The text of each problem of the log. */
const PROBLEM_TEXTS: Readonly<Record<Problem, TextKey>> = {
  missing_record: "admin.activity.what.missing_record",
  altered_record: "admin.activity.what.altered_record",
  missing_day: "admin.activity.what.missing_day",
  signature: "admin.activity.what.signature",
};

/** The notice of `verification`: whole, or its first problem with its day (CON-67.6). */
export function verificationNotice(
  verification: ActivityVerificationDocument,
  catalog: Catalog,
  formats: string,
): { readonly tone: "positive" | "negative"; readonly message: Text } {
  const problem = verification.first_problem;
  if (problem === undefined) {
    return { tone: "positive", message: "admin.activity.whole" };
  }
  return {
    tone: "negative",
    message: {
      key: "admin.activity.broken",
      arguments: {
        what: textIn(catalog, PROBLEM_TEXTS[problem.what]),
        day: dayText(problem.day, formats),
      },
    },
  };
}

/** The name of the file of the records of `days` (CON-67.7). */
export function fileNameOf(days: Days): string {
  return `ceyx-activity-${days.from}-${days.to}.ndjson`;
}

/** Hands `file` to the person as a download named `name`; nothing of it is kept (PRI-14). */
export function saveFile(file: Blob, name: string): void {
  const address = URL.createObjectURL(file);
  const link = document.createElement("a");
  link.href = address;
  link.download = name;
  link.click();
  URL.revokeObjectURL(address);
}
