/**
 * Dates and moments in the person's formats (DSG-4.12, NAV-14.5): a date short and numeric; a
 * moment the date with the hours and minutes of 24 hours, in the device's time zone.
 */

/** The date of `instant`, an instant of RFC 3339, short and numeric in `formats`. */
export function dateText(instant: string, formats: string): string {
  return new Intl.DateTimeFormat(formats, {
    year: "numeric",
    month: "2-digit",
    day: "2-digit",
  }).format(Date.parse(instant));
}

/** The moment `instant`, to the minute, in hours of 24, in `formats` (NAV-14.5). */
export function momentText(instant: string | number, formats: string): string {
  return new Intl.DateTimeFormat(formats, {
    year: "numeric",
    month: "2-digit",
    day: "2-digit",
    hour: "2-digit",
    minute: "2-digit",
    hourCycle: "h23",
  }).format(typeof instant === "string" ? Date.parse(instant) : instant);
}

/** `count` written in `formats`, as a count of a message (DSG-4.5). */
export function countOf(count: number, formats: string): { count: number; shown: string } {
  return { count, shown: new Intl.NumberFormat(formats).format(count) };
}
