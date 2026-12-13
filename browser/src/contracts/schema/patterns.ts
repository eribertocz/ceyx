/**
 * The table of patterns of CON-1.26: one function per pattern, written for it, with no regular
 * expression engine. Each matches the whole text, as the anchors `^` and `$` of the pattern say,
 * and checks the pattern only: a calendar day or a leap second is not part of it.
 */

import { Identifier } from "../document/identifier";

/** The length of the digits of an identity. */
const IDENTITY_DIGITS = 64;
/** The length of a color `#rrggbb`, its `#` included. */
const COLOR_LENGTH = 7;
/** The start of the path of a brand file. */
const BRAND_PATH_START = "/brand/";
/** The length of a UUID. */
const UUID_LENGTH = 36;
/** The places of the four hyphens of a UUID. */
const UUID_HYPHENS = [8, 13, 18, 23];
/** The place of the version digit of a UUID. */
const UUID_VERSION = 14;
/** The place of the variant digit of a UUID. */
const UUID_VARIANT = 19;
/** The length of a date. */
const DATE_LENGTH = 10;
/** The length of a date and a time to the second, without zone. */
const SECONDS_LENGTH = 19;
/** The most digits of a fraction of a second. */
const FRACTION_DIGITS = 9;

/** Whether `text` matches `^[a-z][a-z0-9_]{1,63}$`, the form `id` (CON-1.6). */
export function isIdentifier(text: string): boolean {
  return Identifier.parse(text) !== undefined;
}

/**
 * Whether `text` matches `^(\$[1-9][0-9]{0,3}|[a-z][a-z0-9_]{1,63})$`, the form `draft_id`
 * (CON-1.23): an `id`, or the placeholder `$n` of an edit (CON-5.19), n from 1 to 9 999.
 */
export function isDraftIdentifier(text: string): boolean {
  if (!text.startsWith("$")) {
    return isIdentifier(text);
  }
  const number = text.slice(1);
  return number.length >= 1 && number.length <= 4 && isWholeNumber(number) && number !== "0";
}

/** Whether `text` matches `^sha256:[0-9a-f]{64}$`, the form `identity` (CON-1.5). */
export function isIdentity(text: string): boolean {
  const digits = text.slice("sha256:".length);
  return (
    text.startsWith("sha256:") &&
    digits.length === IDENTITY_DIGITS &&
    everyCharacter(digits, isLowerHex)
  );
}

/**
 * Whether `text` matches
 * `^[0-9a-f]{8}-[0-9a-f]{4}-7[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$`, the form `uuid`:
 * version 7, lower case.
 */
export function isUuidVersion7(text: string): boolean {
  if (text.length !== UUID_LENGTH) {
    return false;
  }
  for (let place = 0; place < text.length; place += 1) {
    const character = text.charAt(place);
    let valid: boolean;
    if (UUID_HYPHENS.includes(place)) {
      valid = character === "-";
    } else if (place === UUID_VERSION) {
      valid = character === "7";
    } else if (place === UUID_VARIANT) {
      valid = "89ab".includes(character);
    } else {
      valid = isLowerHex(character);
    }
    if (!valid) {
      return false;
    }
  }
  return true;
}

/** Whether `text` matches `^-?(0|[1-9][0-9]*)(\.[0-9]+)?$`, the form `decimal` (CON-1.9). */
export function isDecimal(text: string): boolean {
  const unsigned = text.startsWith("-") ? text.slice(1) : text;
  const dot = unsigned.indexOf(".");
  if (dot < 0) {
    return isWholeNumber(unsigned);
  }
  return isWholeNumber(unsigned.slice(0, dot)) && isDigits(unsigned.slice(dot + 1));
}

/** Whether `text` matches `^[0-9]{4}-(0[1-9]|1[0-2])-(0[1-9]|[12][0-9]|3[01])$`, the form `date`. */
export function isDate(text: string): boolean {
  return text.length === DATE_LENGTH && isDateStart(text);
}

/**
 * Whether `text` matches
 * `^[0-9]{4}-(0[1-9]|1[0-2])-(0[1-9]|[12][0-9]|3[01])T([01][0-9]|2[0-3]):[0-5][0-9]:[0-5][0-9](\.[0-9]{1,9})?Z$`,
 * the form `instant`.
 */
export function isInstant(text: string): boolean {
  if (!text.endsWith("Z")) {
    return false;
  }
  const beforeZone = text.slice(0, -1);
  if (beforeZone.length < SECONDS_LENGTH || !isDateStart(beforeZone)) {
    return false;
  }
  const time = beforeZone.slice(DATE_LENGTH, SECONDS_LENGTH);
  const fraction = beforeZone.slice(SECONDS_LENGTH);
  const clock =
    time.charAt(0) === "T" &&
    numberWithin(time.slice(1, 3), 0, 23) &&
    time.charAt(3) === ":" &&
    numberWithin(time.slice(4, 6), 0, 59) &&
    time.charAt(6) === ":" &&
    numberWithin(time.slice(7, 9), 0, 59);
  const digits = fraction.slice(1);
  const fractionValid =
    fraction === "" ||
    (fraction.startsWith(".") && digits.length <= FRACTION_DIGITS && isDigits(digits));
  return clock && fractionValid;
}

/**
 * Whether `text` matches `^[a-z]{2,3}(-[A-Z][a-z]{3})?(-([A-Z]{2}|[0-9]{3}))?$`, the form
 * `language`: a language, an optional script and an optional region.
 */
export function isLanguage(text: string): boolean {
  const parts = text.split("-");
  const language = parts[0] ?? "";
  if (language.length < 2 || language.length > 3 || !everyCharacter(language, isLowercase)) {
    return false;
  }
  let next = 1;
  if (parts[next] !== undefined && isScript(parts[next] ?? "")) {
    next += 1;
  }
  if (parts[next] !== undefined && isRegion(parts[next] ?? "")) {
    next += 1;
  }
  return next === parts.length;
}

/** Whether `text` matches `^1\.[0-9]+\.[0-9]+$`, a contract version of major 1. */
export function isContractVersionOfMajor1(text: string): boolean {
  if (!text.startsWith("1.")) {
    return false;
  }
  const rest = text.slice(2);
  const dot = rest.indexOf(".");
  return dot >= 0 && isDigits(rest.slice(0, dot)) && isDigits(rest.slice(dot + 1));
}

/**
 * Whether `text` matches `^(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)$`, a version
 * `MAJOR.MINOR.PATCH`.
 */
export function isVersion(text: string): boolean {
  const parts = text.split(".");
  return parts.length === 3 && parts.every(isWholeNumber);
}

/** Whether `text` matches `^CYX_[A-Z0-9_]*[A-Z0-9]$`, an error code of Ceyx. */
export function isErrorCode(text: string): boolean {
  const rest = text.slice("CYX_".length);
  return (
    text.startsWith("CYX_") &&
    everyCharacter(rest, (character) => isCodeCharacter(character) || character === "_") &&
    isCodeCharacter(rest.charAt(rest.length - 1))
  );
}

/** Whether `text` matches `^[0-9a-f]{64}$`, a SHA-256 in lowercase hexadecimal (CON-44.2). */
export function isSha256Hex(text: string): boolean {
  return text.length === IDENTITY_DIGITS && everyCharacter(text, isLowerHex);
}

/** Whether `text` matches `^#[0-9a-f]{6}$`, a color `#rrggbb` in lowercase (CON-43.2). */
export function isColor(text: string): boolean {
  return (
    text.length === COLOR_LENGTH &&
    text.startsWith("#") &&
    everyCharacter(text.slice(1), isLowerHex)
  );
}

/** Whether `text` matches `^/brand/[0-9a-f]{64}$`, the path of a brand file (CON-43.3). */
export function isBrandPath(text: string): boolean {
  return text.startsWith(BRAND_PATH_START) && isSha256Hex(text.slice(BRAND_PATH_START.length));
}

/** Whether every character of `text` satisfies `test`. */
function everyCharacter(text: string, test: (character: string) => boolean): boolean {
  for (let index = 0; index < text.length; index += 1) {
    if (!test(text.charAt(index))) {
      return false;
    }
  }
  return true;
}

/** Whether `character` is one of `0` to `9`. */
function isDigit(character: string): boolean {
  return character.length === 1 && character >= "0" && character <= "9";
}

/** Whether `character` is one of `a` to `z`. */
function isLowercase(character: string): boolean {
  return character.length === 1 && character >= "a" && character <= "z";
}

/** Whether `character` is one of `A` to `Z`. */
function isUppercase(character: string): boolean {
  return character.length === 1 && character >= "A" && character <= "Z";
}

/** Whether `character` is one of `0` to `9` and `a` to `f`. */
function isLowerHex(character: string): boolean {
  return isDigit(character) || (character.length === 1 && character >= "a" && character <= "f");
}

/** Whether `character` is one of `A` to `Z` and `0` to `9`. */
function isCodeCharacter(character: string): boolean {
  return isUppercase(character) || isDigit(character);
}

/** Whether `text` is one or more of `0` to `9`. */
function isDigits(text: string): boolean {
  return text.length > 0 && everyCharacter(text, isDigit);
}

/** Whether `text` matches `0|[1-9][0-9]*`. */
function isWholeNumber(text: string): boolean {
  return isDigits(text) && (text === "0" || !text.startsWith("0"));
}

/** Whether `text` matches `[A-Z][a-z]{3}`, a script. */
function isScript(text: string): boolean {
  return (
    text.length === 4 && isUppercase(text.charAt(0)) && everyCharacter(text.slice(1), isLowercase)
  );
}

/** Whether `text` matches `[A-Z]{2}|[0-9]{3}`, a region. */
function isRegion(text: string): boolean {
  return (
    (text.length === 2 && everyCharacter(text, isUppercase)) ||
    (text.length === 3 && everyCharacter(text, isDigit))
  );
}

/** Whether the first ten characters of `text` match the pattern of `date`. */
function isDateStart(text: string): boolean {
  return (
    text.length >= DATE_LENGTH &&
    isDigits(text.slice(0, 4)) &&
    text.charAt(4) === "-" &&
    numberWithin(text.slice(5, 7), 1, 12) &&
    text.charAt(7) === "-" &&
    numberWithin(text.slice(8, 10), 1, 31)
  );
}

/** Whether `digits` are two of `0` to `9` whose number is from `lowest` to `highest`. */
function numberWithin(digits: string, lowest: number, highest: number): boolean {
  if (digits.length !== 2 || !isDigits(digits)) {
    return false;
  }
  const number = Number(digits);
  return number >= lowest && number <= highest;
}
