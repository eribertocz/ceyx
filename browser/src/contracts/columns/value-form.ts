/**
 * The form of one value of Accipiter against the type of its column (CON-1.27): the type's form
 * in Accipiter's table of the types in JSON, read with the precisions of CON-1.27.
 */

import type { PanelResultElement, PanelResultElementPrecision } from "../../../generated/contracts/panel_result";
import type { AccipiterProperty, AccipiterValue } from "../document/accipiter-value";
import type { JsonPointer } from "../document/pointer";
import {
  isBase64,
  isCanonicalUuid,
  isDecimalText,
  isDigits,
  isLargeIntegerText,
  isRealDate,
  isTimeText,
  isTimestampText,
} from "./text-forms";

/**
 * The type of a value: the `type` of a column, or the `element` of a list, with its parameters.
 * A column has every field of an element.
 */
export type ValueType = PanelResultElement;

/** The fraction digits of a `timestamp` of each precision. */
const FRACTION_DIGITS = { s: 0, ms: 3, us: 6, ns: 9 } as const;

/** The fields of an `interval`, in byte order. */
const INTERVAL_FIELDS = ["days", "months", "nanoseconds"];

/**
 * The places, inside the value `value` at `place`, that are not in the form of `type`: none when
 * it is; `place` itself; or, for a list, each element that fails, at its own place. `null` is not
 * read here: the caller decides where it is accepted.
 */
export function failingPlaces(value: AccipiterValue, type: ValueType, place: JsonPointer): JsonPointer[] {
  if (type.type === "list") {
    return listFailures(value, type.element, place);
  }
  return hasForm(value, type) ? [] : [place];
}

/** The failing elements of the list `value` at `place`, whose elements are of `element`. */
function listFailures(value: AccipiterValue, element: ValueType | undefined, place: JsonPointer): JsonPointer[] {
  if (value.kind !== "list" || element === undefined) {
    return [place];
  }
  return value.items.flatMap((item, index) =>
    item.kind === "null" ? [] : failingPlaces(item, element, place.index(index)),
  );
}

/** Whether `value`, not a list, is in the form of `type`. */
function hasForm(value: AccipiterValue, type: ValueType): boolean {
  switch (type.type) {
    case "boolean":
      return value.kind === "boolean";
    case "integer":
      return value.kind === "number" ? isSafeWhole(value.value) : value.kind === "text" && isLargeIntegerText(value.value);
    case "decimal":
      return value.kind === "text" && isDecimalOf(value.value, type);
    case "float":
      return value.kind === "number" || (value.kind === "text" && isNonFiniteText(value.value));
    case "text":
      return value.kind === "text";
    case "binary":
      return value.kind === "text" && isBase64(value.value);
    case "uuid":
      return value.kind === "text" && isCanonicalUuid(value.value);
    case "date":
      return value.kind === "text" && isRealDate(value.value);
    case "time":
      return value.kind === "text" && isTimeText(value.value);
    case "timestamp":
      return value.kind === "text" && isTimestampOf(value.value, type);
    case "interval":
      return value.kind === "object" && isInterval(value.properties);
    case "list":
      return false;
  }
}

/** Whether `value` is a number without fraction of absolute value at most 2^53 − 1. */
function isSafeWhole(value: number): boolean {
  return Number.isSafeInteger(value);
}

/** Whether `text` is one of the strings of a `float` that is not finite. */
function isNonFiniteText(text: string): boolean {
  return text === "NaN" || text === "Infinity" || text === "-Infinity";
}

/** Whether `text` is a `decimal` of the precision and scale of `type`. */
function isDecimalOf(text: string, type: ValueType): boolean {
  const precision = type.precision?.kind === "Integer" ? type.precision.value : undefined;
  return precision !== undefined && type.scale !== undefined && isDecimalText(text, precision, type.scale);
}

/** Whether `text` is a `timestamp` of the precision and time zone of `type`. */
function isTimestampOf(text: string, type: ValueType): boolean {
  const digits = fractionDigitsOf(type.precision);
  return digits !== undefined && type.with_time_zone !== undefined && isTimestampText(text, digits, type.with_time_zone);
}

/** The fraction digits of the timestamp precision `precision`, or `undefined` when it is not one. */
function fractionDigitsOf(precision: PanelResultElementPrecision | undefined): number | undefined {
  return precision?.kind === "Text" ? FRACTION_DIGITS[precision.value] : undefined;
}

/**
 * Whether `properties` are those of an `interval`: exactly `months`, `days` and `nanoseconds`,
 * the first two numbers without fraction of absolute value at most 2^53 − 1, the last a string
 * of decimal digits.
 */
function isInterval(properties: readonly AccipiterProperty[]): boolean {
  const names = properties.map((property) => property.name).sort();
  if (names.length !== INTERVAL_FIELDS.length || names.some((name, index) => name !== INTERVAL_FIELDS[index])) {
    return false;
  }
  return properties.every((property) => {
    const value = property.value;
    if (property.name === "nanoseconds") {
      return value.kind === "text" && isDigits(value.value);
    }
    return value.kind === "number" && isSafeWhole(value.value);
  });
}
