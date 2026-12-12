/**
 * The forms of the texts of the values of Accipiter (CON-1.27, Accipiter `contracts/result.md`,
 * the table of the types in JSON), each written for its form with no regular expression engine.
 * Each matches the whole text.
 */

/** The digits of 2^53 − 1, the largest integer a number of a value may hold. */
const LARGEST_NUMBER_DIGITS = "9007199254740991";
/** The length of a UUID in canonical form. */
const UUID_LENGTH = 36;
/** The places of the four hyphens of a UUID. */
const UUID_HYPHENS = [8, 13, 18, 23];
/** The length of a date `YYYY-MM-DD`. */
const DATE_LENGTH = 10;
/** The length of a time to the second `HH:MM:SS`. */
const SECONDS_LENGTH = 8;
/** The fraction digits of a `time`. */
const TIME_FRACTION_DIGITS = 6;
/** The size of a group of base64 characters. */
const BASE64_GROUP = 4;
/** The most padding characters of base64. */
const BASE64_PADDING = 2;
/** The days of each month of a year that is not a leap year. */
const MONTH_DAYS = [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];

/**
 * Whether `text` is an integer written as a string: decimal digits without a leading zero, with
 * a leading `-` when negative, whose absolute value is more than 2^53 − 1.
 */
export function isLargeIntegerText(text: string): boolean {
  const digits = text.startsWith("-") ? text.slice(1) : text;
  if (!isWholeNumber(digits)) {
    return false;
  }
  if (digits.length !== LARGEST_NUMBER_DIGITS.length) {
    return digits.length > LARGEST_NUMBER_DIGITS.length;
  }
  return digits > LARGEST_NUMBER_DIGITS;
}

/**
 * Whether `text` is a `decimal` of `precision` and `scale`: a leading `-` when negative, an
 * integer part without a leading zero before a non-zero integer part, exactly `scale` digits
 * after the point and no point when `scale` is 0, no `+` and no exponent; at most `precision`
 * digits in all, an integer part `0` counting none.
 */
export function isDecimalText(text: string, precision: number, scale: number): boolean {
  const unsigned = text.startsWith("-") ? text.slice(1) : text;
  const point = unsigned.indexOf(".");
  const integer = point < 0 ? unsigned : unsigned.slice(0, point);
  const fraction = point < 0 ? "" : unsigned.slice(point + 1);
  const pointed = scale === 0 ? point < 0 : point >= 0 && fraction.length === scale && isDigits(fraction);
  const integerDigits = integer === "0" ? 0 : integer.length;
  return pointed && isWholeNumber(integer) && integerDigits + scale <= precision;
}

/** Whether `text` is base64 with padding (RFC 4648, section 4). */
export function isBase64(text: string): boolean {
  if (text.length % BASE64_GROUP !== 0) {
    return false;
  }
  let end = text.length;
  while (end > 0 && text.charAt(end - 1) === "=") {
    end -= 1;
  }
  return text.length - end <= BASE64_PADDING && everyCharacter(text.slice(0, end), isBase64Character);
}

/** Whether `text` is a UUID in canonical form: 36 characters, lowercase hexadecimal digits and four hyphens. */
export function isCanonicalUuid(text: string): boolean {
  if (text.length !== UUID_LENGTH) {
    return false;
  }
  for (let place = 0; place < text.length; place += 1) {
    const character = text.charAt(place);
    const valid = UUID_HYPHENS.includes(place) ? character === "-" : isLowerHex(character);
    if (!valid) {
      return false;
    }
  }
  return true;
}

/** Whether `text` is `YYYY-MM-DD` and a real day of the Gregorian calendar. */
export function isRealDate(text: string): boolean {
  if (text.length !== DATE_LENGTH || text.charAt(4) !== "-" || text.charAt(7) !== "-") {
    return false;
  }
  const year = text.slice(0, 4);
  const month = text.slice(5, 7);
  const day = text.slice(8, 10);
  if (!isDigits(year) || !isDigits(month) || !isDigits(day)) {
    return false;
  }
  const monthNumber = Number(month);
  if (monthNumber < 1 || monthNumber > MONTH_DAYS.length) {
    return false;
  }
  const dayNumber = Number(day);
  return dayNumber >= 1 && dayNumber <= daysInMonth(Number(year), monthNumber);
}

/** Whether `text` is `HH:MM:SS.ffffff`: hours 00 to 23, minutes and seconds 00 to 59, six fraction digits. */
export function isTimeText(text: string): boolean {
  return isTimeOfDay(text.slice(0, SECONDS_LENGTH)) && hasFraction(text.slice(SECONDS_LENGTH), TIME_FRACTION_DIGITS);
}

/**
 * Whether `text` is an instant of a real day, `YYYY-MM-DDTHH:MM:SS`, with a fraction of exactly
 * `fractionDigits` digits (none when 0), ending with `Z` exactly when `withTimeZone`.
 */
export function isTimestampText(text: string, fractionDigits: number, withTimeZone: boolean): boolean {
  if (text.endsWith("Z") !== withTimeZone) {
    return false;
  }
  const local = withTimeZone ? text.slice(0, -1) : text;
  const time = local.slice(DATE_LENGTH + 1, DATE_LENGTH + 1 + SECONDS_LENGTH);
  return (
    isRealDate(local.slice(0, DATE_LENGTH)) &&
    local.charAt(DATE_LENGTH) === "T" &&
    isTimeOfDay(time) &&
    hasFraction(local.slice(DATE_LENGTH + 1 + SECONDS_LENGTH), fractionDigits)
  );
}

/** Whether `text` is one or more of `0` to `9`. */
export function isDigits(text: string): boolean {
  return text.length > 0 && everyCharacter(text, isDigit);
}

/** Whether `text` is `HH:MM:SS`, hours 00 to 23, minutes and seconds 00 to 59. */
function isTimeOfDay(text: string): boolean {
  return (
    text.length === SECONDS_LENGTH &&
    text.charAt(2) === ":" &&
    text.charAt(5) === ":" &&
    twoDigitsUpTo(text.slice(0, 2), 23) &&
    twoDigitsUpTo(text.slice(3, 5), 59) &&
    twoDigitsUpTo(text.slice(6, 8), 59)
  );
}

/** Whether `text` is a point and exactly `digits` digits, or empty when `digits` is 0. */
function hasFraction(text: string, digits: number): boolean {
  if (digits === 0) {
    return text === "";
  }
  return text.startsWith(".") && text.length === digits + 1 && isDigits(text.slice(1));
}

/** Whether `text` is two digits whose number is at most `highest`. */
function twoDigitsUpTo(text: string, highest: number): boolean {
  return text.length === 2 && isDigits(text) && Number(text) <= highest;
}

/** The days of the month `month` (1 to 12) of `year` in the Gregorian calendar. */
function daysInMonth(year: number, month: number): number {
  const leap = (year % 4 === 0 && year % 100 !== 0) || year % 400 === 0;
  const february = 2;
  return month === february && leap ? 29 : (MONTH_DAYS[month - 1] ?? 0);
}

/** Whether `text` matches `0|[1-9][0-9]*`. */
function isWholeNumber(text: string): boolean {
  return isDigits(text) && (text === "0" || !text.startsWith("0"));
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

/** Whether `character` is one of `0` to `9` and `a` to `f`. */
function isLowerHex(character: string): boolean {
  return isDigit(character) || (character.length === 1 && character >= "a" && character <= "f");
}

/** Whether `character` is of the base64 alphabet (RFC 4648, table 1), padding aside. */
function isBase64Character(character: string): boolean {
  const letter = (character >= "A" && character <= "Z") || (character >= "a" && character <= "z");
  return character.length === 1 && (letter || isDigit(character) || character === "+" || character === "/");
}
