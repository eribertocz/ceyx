/**
 * The form of a value of Accipiter for the type of its column (CON-1.27): the table of the types in
 * JSON of Accipiter's `contracts/result.md`, with the precisions CON-1.27 gives. The reader of the
 * server decides the same.
 */

import type {
  PanelResultColumn,
  PanelResultElement,
} from "../../../generated/contracts/panel_result";
import type { AccipiterProperty, AccipiterValue } from "../document/accipiter-value";
import type { JsonPointer } from "../document/pointer";
import { isDate, isDecimal, isInstant } from "./patterns";

/** What says the type of a value: a column, or the `element` of a list. */
type TypeOfCell = PanelResultColumn | PanelResultElement;

/** The digits of 2^53 − 1: an integer written as a string is over it. */
const LARGEST_NUMBER_DIGITS = String(Number.MAX_SAFE_INTEGER);
/** The values of a `float` that JSON has no number for. */
const FLOAT_TEXTS = ["NaN", "Infinity", "-Infinity"];
/** The places of the hyphens of a UUID. */
const UUID_HYPHENS = [8, 13, 18, 23];
/** The length of a UUID. */
const UUID_LENGTH = 36;
/** The characters of a time to the microsecond, `HH:MM:SS.ffffff`. */
const TIME_LENGTH = 15;
/** The characters of a date. */
const DATE_LENGTH = 10;
/** The characters of an instant to the second, without its zone. */
const SECONDS_LENGTH = 19;
/** The characters of the fraction of a second, its point included, by precision. */
const FRACTION_LENGTHS = new Map<number | string | undefined, number>([
  ["s", 0],
  ["ms", 4],
  ["us", 7],
  ["ns", 10],
]);

/**
 * The places of what in `value`, at `place`, is not of the type `type` says: the value itself, or
 * each element of a list. `null` is of no type.
 */
export function refusedPlaces(
  value: AccipiterValue,
  type: TypeOfCell,
  place: JsonPointer,
): readonly JsonPointer[] {
  const { element } = type;
  if (type.type !== "list" || element === undefined || value.kind !== "list") {
    return isOfType(value, type) ? [] : [place];
  }
  return value.items.flatMap((item, index) =>
    item.kind === "null" ? [] : refusedPlaces(item, element, place.index(index)),
  );
}

/** Whether `value` is of the type `type` says, which is not a list. */
function isOfType(value: AccipiterValue, type: TypeOfCell): boolean {
  switch (value.kind) {
    case "boolean":
      return type.type === "boolean";
    case "number":
      return type.type === "float" || (type.type === "integer" && isWhole(value.value));
    case "text":
      return isTextOfType(value.value, type);
    case "object":
      return type.type === "interval" && isInterval(value.properties);
    case "null":
    case "list":
      return false;
  }
}

/** Whether `text` is of the type `type` says. */
function isTextOfType(text: string, type: TypeOfCell): boolean {
  switch (type.type) {
    case "text":
      return true;
    case "integer":
      return isLargeInteger(text);
    case "decimal":
      return isDecimalOf(text, type.precision?.value, type.scale);
    case "float":
      return FLOAT_TEXTS.includes(text);
    case "binary":
      return isBase64(text);
    case "uuid":
      return isUuid(text);
    case "date":
      return isRealDay(text);
    case "time":
      return text.length === TIME_LENGTH && isInstant(`2000-01-01T${text}Z`);
    case "timestamp":
      return isTimestamp(text, type.precision?.value, type.with_time_zone === true);
    case "boolean":
    case "interval":
    case "list":
      return false;
  }
}

/** Whether `number` has no fraction and is at most 2^53 − 1 in magnitude. */
function isWhole(number: number): boolean {
  return Number.isSafeInteger(number);
}

/** `text` without its sign. */
function unsigned(text: string): string {
  return text.startsWith("-") ? text.slice(1) : text;
}

/** Whether `text` is an integer, without a leading zero, over 2^53 − 1 in magnitude. */
function isLargeInteger(text: string): boolean {
  const digits = unsigned(text);
  const isLonger = digits.length > LARGEST_NUMBER_DIGITS.length;
  const isOver = digits.length === LARGEST_NUMBER_DIGITS.length && digits > LARGEST_NUMBER_DIGITS;
  return isDecimal(text) && !text.includes(".") && (isLonger || isOver);
}

/**
 * Whether `text` is a decimal with exactly `scale` digits after the point, without a point for 0,
 * and at most `precision` digits; the `0` before the point of a value under 1 is no digit of it.
 */
function isDecimalOf(
  text: string,
  precision: number | string | undefined,
  scale: number | undefined,
): boolean {
  const [integer = "", fraction = ""] = unsigned(text).split(".");
  const integerDigits = integer === "0" ? 0 : integer.length;
  return (
    isDecimal(text) &&
    typeof precision === "number" &&
    fraction.length === scale &&
    integerDigits + scale <= precision
  );
}

/** Whether every character of `text` is one of `accepted`. */
function hasOnly(text: string, accepted: string): boolean {
  return Array.from(text).every((character) => accepted.includes(character));
}

/** The digits. */
const DIGITS = "0123456789";
/** The characters of base64 but its padding (RFC 4648, section 4). */
const BASE64 = `ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz${DIGITS}+/`;

/** Whether `text` is base64 with padding (RFC 4648, section 4). */
function isBase64(text: string): boolean {
  const padding = text.endsWith("==") ? 2 : Number(text.endsWith("="));
  return text.length % 4 === 0 && hasOnly(text.slice(0, text.length - padding), BASE64);
}

/** Whether `text` is the canonical text of a UUID, in lower case. */
function isUuid(text: string): boolean {
  return (
    text.length === UUID_LENGTH &&
    Array.from(text).every((character, place) =>
      UUID_HYPHENS.includes(place) ? character === "-" : `${DIGITS}abcdef`.includes(character),
    )
  );
}

/** Whether `text` is a day `YYYY-MM-DD` that exists. */
function isRealDay(text: string): boolean {
  const [year, month, day] = text.split("-").map(Number);
  return isDate(text) && (day ?? 0) <= daysOf(year ?? 0, month ?? 0);
}

/** The days of the month `month` of `year`. */
function daysOf(year: number, month: number): number {
  if (month === 2) {
    return year % 4 === 0 && (year % 100 !== 0 || year % 400 === 0) ? 29 : 28;
  }
  return [4, 6, 9, 11].includes(month) ? 30 : 31;
}

/**
 * Whether `text` is an instant of a real day with the digits of `precision` after the second, and
 * `Z` exactly when it is `withTimeZone`.
 */
function isTimestamp(
  text: string,
  precision: number | string | undefined,
  withTimeZone: boolean,
): boolean {
  const instant = withTimeZone ? text : `${text}Z`;
  const fraction = FRACTION_LENGTHS.get(precision);
  return (
    fraction !== undefined &&
    isInstant(instant) &&
    instant.length === SECONDS_LENGTH + fraction + 1 &&
    isRealDay(text.slice(0, DATE_LENGTH))
  );
}

/**
 * Whether `properties` are exactly those of an interval: whole `months` and `days`, and
 * `nanoseconds`, the string of a signed integer of 64 bits.
 */
function isInterval(properties: readonly AccipiterProperty[]): boolean {
  return (
    properties.length === 3 &&
    properties.every(({ name, value }) => {
      if (value.kind === "number") {
        return (name === "months" || name === "days") && isWhole(value.value);
      }
      return name === "nanoseconds" && value.kind === "text" && isSigned64(value.value);
    })
  );
}

/** Whether `text` is an integer of 64 bits with a sign, in its one form: no `+`, no leading zero and no `-0`. */
function isSigned64(text: string): boolean {
  const digits = unsigned(text);
  if (digits === "" || !hasOnly(digits, DIGITS)) {
    return false;
  }
  const number = BigInt(text);
  return String(number) === text && BigInt.asIntN(64, number) === number;
}
